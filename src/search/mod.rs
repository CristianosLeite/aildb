//! A search of an open index: every record that is in it scored for a
//! query and the nearest given back (`docs/format.md`, "Scores").

pub mod filter;
pub mod int8;
pub mod score;
pub mod topk;

use crate::error::{Error, Result};
use crate::format::Measure;
use crate::store::{Index, Segment};
use filter::Filter;
use rayon::prelude::*;
use topk::{Scored, TopK};

/// The most records a search gives back.
pub const MAX_LIMIT: usize = 65536;

pub struct Query<'a> {
    /// As many elements as the index has dimensions.
    pub vector: &'a [f32],
    /// How many records are wanted, 1 to `MAX_LIMIT`.
    pub limit: usize,
    /// A record is scored only if it passes every one of them.
    pub filters: &'a [Filter],
    /// Whether a segment that has integers of 8 bits is scored from
    /// them first. The result does not depend on it.
    pub integers: bool,
    /// On how many threads the records are scored; 0 is as many as
    /// the machine has processors. The result does not depend on it.
    pub threads: usize,
}

/// A record of a result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// The segment of the root, from 0, and the record in it.
    pub segment: usize,
    pub record: u64,
    pub score: f32,
}

/// The query as the scores are computed from it: checked, and for the
/// cosine normalized.
fn prepare(index: &Index, query: &Query) -> Result<Vec<f32>> {
    let header = index.header();
    if query.limit == 0 || query.limit > MAX_LIMIT {
        return Err(Error::Usage(format!(
            "the number of results {} is not 1 to {MAX_LIMIT}",
            query.limit
        )));
    }
    if query.vector.len() != header.dimension as usize {
        return Err(Error::invalid(format!(
            "the query has {} elements and the index the dimension {}",
            query.vector.len(),
            header.dimension
        )));
    }
    let mut q = query.vector.to_vec();
    if header.measure == Measure::Cosine {
        score::normalize(&mut q).map_err(|e| Error::invalid(format!("the query: {e}")))?;
    } else if q.iter().any(|x| !x.is_finite()) {
        return Err(Error::invalid(
            "the query: a vector has an element that is not finite",
        ));
    }
    Ok(q)
}

/// How far a record with the raw score `raw` is, less being nearer.
/// Adding +0 makes a zero of either sign the same zero, so that two
/// equal scores are told apart by the places of their records alone.
fn far(measure: Measure, raw: f32) -> f32 {
    match measure {
        Measure::L2 => raw + 0.0,
        Measure::Cosine | Measure::Dot => -raw + 0.0,
    }
}

/// The records `first` to `first + count - 1` of the segment `n`
/// scored into `top`.
fn scan(
    index: &Index,
    n: usize,
    s: &Segment,
    (first, count): (u64, u64),
    q: &[f32],
    filters: &[Filter],
    top: &mut TopK,
) -> Result<()> {
    let measure = index.header().measure;
    let records = match filters.is_empty() {
        true => None,
        false => Some(index.records(s)?),
    };
    let width = q.len() * 4;
    let vectors = index.vectors(s);
    // the head of the segment was checked: its vectors are as many as
    // its records, and a range of them is within the part
    let run = &vectors[first as usize * width..(first + count) as usize * width];
    for (i, v) in run.chunks_exact(width).enumerate() {
        if let Some(records) = &records {
            let record = records.get(first as usize + i)?;
            if !filters.iter().all(|f| f.matches(&record)) {
                continue;
            }
        }
        let raw = score::raw(measure, q, v);
        if !raw.is_finite() {
            return Err(Error::invalid(
                "a score is not finite: the query or a vector is too large",
            ));
        }
        top.push(Scored {
            far: far(measure, raw),
            segment: n as u32,
            record: first + i as u64,
        });
    }
    Ok(())
}

/// How many records one task of a scan scores.
const TASK: u64 = 4096;

/// How much of the index a search read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// The records that passed the filters.
    pub passed: u64,
    /// Those of them that were scored from their vectors of binary32.
    pub scored: u64,
}

type Task<'a> = (usize, &'a Segment, (u64, u64));

/// What one thread found in the first pass.
struct First {
    /// The nearest of the records that were scored from their vectors.
    exact: TopK,
    /// For every record, the most that it can be far: the nearest of
    /// those.
    most: TopK,
    /// For each task of a segment with integers, the least that each of
    /// its records can be far; a record that did not pass the filters
    /// is not a number.
    least: Vec<(usize, Vec<f32>)>,
    counts: Counts,
}

/// One task of the first pass: its records scored from their vectors,
/// or bounded from their integers if the segment has them.
fn first(
    index: &Index,
    t: usize,
    &(n, s, (first, count)): &Task,
    q: &[f32],
    query: &Query,
    mut found: First,
) -> Result<First> {
    let measure = index.header().measure;
    let integers = match query.integers {
        true => index.integers(s)?,
        false => None,
    };
    let Some((scale, steps)) = integers else {
        let mut local = TopK::new(query.limit);
        scan(index, n, s, (first, count), q, query.filters, &mut local)?;
        found.counts.passed += local.pushed();
        found.counts.scored += local.pushed();
        // what was scored is as far as its score says, and no farther.
        // Each record is counted once: those of this task alone.
        found.most.absorb(&local, |far| {
            (int8::measured(measure, far) as f32).next_up()
        });
        found.exact.merge(local);
        return Ok(found);
    };
    let bounds = int8::Bounds::new(measure, q, scale);
    let records = match query.filters.is_empty() {
        true => None,
        false => Some(index.records(s)?),
    };
    let width = q.len();
    let run = &steps[first as usize * width..(first + count) as usize * width];
    let mut least = Vec::with_capacity(count as usize);
    for (i, v) in run.chunks_exact(width).enumerate() {
        if let Some(records) = &records {
            let record = records.get(first as usize + i)?;
            if !query.filters.iter().all(|f| f.matches(&record)) {
                least.push(f32::NAN);
                continue;
            }
        }
        let (lo, hi) = bounds.of(q, v);
        // rounded away from each other, so that binary32 keeps them
        // bounds
        least.push((lo as f32).next_down());
        found.most.push(Scored {
            far: (hi as f32).next_up(),
            segment: n as u32,
            record: first + i as u64,
        });
        found.counts.passed += 1;
    }
    found.least.push((t, least));
    Ok(found)
}

/// The `limit` nearest records of the index for the query, nearest
/// first.
pub fn search(index: &Index, query: &Query) -> Result<Vec<Hit>> {
    search_counted(index, query).map(|(hits, _)| hits)
}

/// `search`, and how much of the index it read.
pub fn search_counted(index: &Index, query: &Query) -> Result<(Vec<Hit>, Counts)> {
    let q = prepare(index, query)?;
    let measure = index.header().measure;
    // the records that are in the index, cut into tasks
    let mut tasks: Vec<Task> = Vec::new();
    for (n, s) in index.segments().iter().enumerate() {
        for (first, count) in s.live_ranges() {
            let mut at = first;
            while at < first + count {
                let len = TASK.min(first + count - at);
                tasks.push((n, s, (at, len)));
                at += len;
            }
        }
    }
    let empty = || First {
        exact: TopK::new(query.limit),
        most: TopK::new(query.limit),
        least: Vec::new(),
        counts: Counts::default(),
    };
    // each thread keeps the nearest of the tasks it took, and what the
    // threads kept is put together. The order of two records is that of
    // their scores and their places, so which thread scored which task
    // changes nothing of the result.
    let run = || -> Result<(TopK, Counts)> {
        let found = tasks
            .par_iter()
            .enumerate()
            .try_fold(empty, |found, (t, task)| {
                first(index, t, task, &q, query, found)
            })
            .try_reduce(empty, |mut a, b| {
                a.exact.merge(b.exact);
                a.most.merge(b.most);
                a.least.extend(b.least);
                a.counts.passed += b.counts.passed;
                a.counts.scored += b.counts.scored;
                Ok(a)
            })?;
        // a record that is at least farther than the last of the
        // nearest is at most cannot be in the result. With fewer
        // records than were asked for, every one is in it.
        let bound = found.most.bound().unwrap_or(f32::INFINITY);
        let (mut top, mut counts) = (found.exact, found.counts);
        let (again, scored) = found
            .least
            .par_iter()
            .try_fold(
                || (TopK::new(query.limit), 0u64),
                |(mut top, mut scored), (t, least)| {
                    let (n, s, (first, _)) = tasks[*t];
                    let can = |lo: &f32| *lo <= bound;
                    let mut at = 0;
                    while at < least.len() {
                        // a run of records that can be in the result
                        let Some(skip) = least[at..].iter().position(can) else {
                            break;
                        };
                        at += skip;
                        let len = least[at..]
                            .iter()
                            .position(|lo| !can(lo))
                            .unwrap_or(least.len() - at);
                        scan(
                            index,
                            n,
                            s,
                            (first + at as u64, len as u64),
                            &q,
                            &[],
                            &mut top,
                        )?;
                        scored += len as u64;
                        at += len;
                    }
                    Ok((top, scored))
                },
            )
            .try_reduce(
                || (TopK::new(query.limit), 0u64),
                |mut a, b| {
                    a.0.merge(b.0);
                    Ok((a.0, a.1 + b.1))
                },
            )?;
        top.merge(again);
        counts.scored += scored;
        Ok((top, counts))
    };
    let (top, counts) = if query.threads == 0 {
        run()?
    } else {
        rayon::ThreadPoolBuilder::new()
            .num_threads(query.threads)
            .build()
            .map_err(|e| {
                Error::io(
                    "cannot start the threads of a search",
                    std::io::Error::other(e),
                )
            })?
            .install(run)?
    };
    let hits = top
        .into_sorted()
        .into_iter()
        .map(|s| Hit {
            segment: s.segment as usize,
            record: s.record,
            // `far` is the raw score or its negative
            score: score::shown(
                measure,
                match measure {
                    Measure::L2 => s.far,
                    Measure::Cosine | Measure::Dot => -s.far + 0.0,
                },
            ),
        })
        .collect();
    Ok((hits, counts))
}
