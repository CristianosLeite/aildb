//! A search of an open index: every record that is in it scored for a
//! query and the nearest given back (`docs/format.md`, "Scores").

pub mod filter;
pub mod groups;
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
    /// In a segment that has groups, score only this many of them, the
    /// nearest. The result may then miss records.
    pub probes: Option<usize>,
    /// As `probes`, with the number that the table of each segment has
    /// for this share of the nearest records.
    pub recall: Option<f32>,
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
    if query.probes == Some(0) {
        return Err(Error::Usage("a search of 0 groups finds nothing".into()));
    }
    if query.recall.is_some_and(|r| !(r > 0.0 && r <= 1.0)) {
        return Err(Error::Usage(
            "the share of the nearest records is above 0 and at most 1".into(),
        ));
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

/// Records that are scored or left out together.
#[derive(Clone)]
struct Unit<'a> {
    n: usize,
    s: &'a Segment,
    ranges: Vec<(u64, u64)>,
    /// The least that a record of it can be far; no bound is the
    /// negative infinity.
    least: f32,
    /// For a group of a search by `recall`: how far its mean is, as
    /// `TopK` orders records, and its radius.
    group: Option<(f32, f32)>,
}

/// For a search by `recall`, which of the groups that the table did not
/// take are read too (`docs/format.md`, "A search by the groups").
///
/// Each of the nearest records that the groups of the table gave is
/// nearer to the query than the mean of its own group, by a share of
/// the radius of that group; `share` is the greatest of those shares.
/// A group is read if a record that is nearer than its mean by that
/// share of its radius would be among the nearest. The share is of
/// this query: one that is like the records of a group finds them
/// farther than their mean, and reads few other groups, and one that
/// is unlike every record reads many. It is at most 1, with which
/// this is the bound of an exact search. The groups of the table are
/// read whole before the others are chosen, so which thread scored
/// what changes nothing of the choice.
struct Reach {
    measure: Measure,
    /// The length of the query.
    length: f64,
    share: f64,
}

impl Reach {
    /// A value of `TopK` as a length that a radius is added to.
    fn line(&self, far: f32) -> f64 {
        match self.measure {
            Measure::L2 => f64::from(far.max(0.0)).sqrt(),
            Measure::Cosine | Measure::Dot => f64::from(far),
        }
    }

    fn scale(&self, radius: f32) -> f64 {
        match self.measure {
            Measure::L2 => f64::from(radius),
            Measure::Cosine | Measure::Dot => self.length * f64::from(radius),
        }
    }

    fn new(measure: Measure, q: &[f32], taken: &[Unit], top: &TopK) -> Reach {
        let length = q
            .iter()
            .map(|x| f64::from(*x) * f64::from(*x))
            .sum::<f64>()
            .sqrt();
        let mut reach = Reach {
            measure,
            length,
            share: 0.0,
        };
        let mut most: Option<f64> = None;
        for found in top.kept() {
            let of = taken.iter().find(|u| {
                u.n == found.segment as usize
                    && u.ranges
                        .iter()
                        .any(|(first, count)| (*first..first + count).contains(&found.record))
            });
            if let Some((mean, radius)) = of.and_then(|u| u.group) {
                let scale = reach.scale(radius);
                if scale > 0.0 {
                    let share = (reach.line(mean) - reach.line(found.far)) / scale;
                    most = Some(most.map_or(share, |m| m.max(share)));
                }
            }
        }
        reach.share = most.unwrap_or(0.0).min(1.0);
        reach
    }

    /// Whether a group may hold a record that is not farther than
    /// `bound`.
    fn can(&self, (mean, radius): (f32, f32), bound: f32) -> bool {
        self.line(mean) - self.share * self.scale(radius) <= self.line(bound)
    }
}

/// The records of the units cut into tasks.
fn tasks_of<'a>(units: &[Unit<'a>]) -> Vec<Task<'a>> {
    let mut tasks = Vec::new();
    for u in units {
        for &(first, count) in &u.ranges {
            let mut at = first;
            while at < first + count {
                let len = TASK.min(first + count - at);
                tasks.push((u.n, u.s, (at, len)));
                at += len;
            }
        }
    }
    tasks
}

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
    // the records that are to be scored, in units: a segment without
    // groups is one, and a group is one, with the least that a record
    // of it can be far
    let approximate = query.probes.is_some() || query.recall.is_some();
    let mut units: Vec<Unit> = Vec::new();
    for (n, s) in index.segments().iter().enumerate() {
        let Some(groups) = index.groups(s)? else {
            units.push(Unit {
                n,
                s,
                ranges: s.live_ranges(),
                least: f32::NEG_INFINITY,
                group: None,
            });
            continue;
        };
        let ranked = groups.ranked(measure, &q);
        let take = match (query.probes, query.recall) {
            (Some(p), _) => p,
            (None, Some(r)) => groups.probes_for(r),
            (None, None) => ranked.len(),
        };
        // with `recall`, a group after those of the table is read too
        // if `Reach` says so of it, once those of the table are read;
        // until then it is ordered by its mean
        let all = match query.probes {
            Some(_) => take,
            None => ranked.len(),
        };
        for (place, r) in ranked.iter().take(all).enumerate() {
            let (first, count) = groups.range(r.group);
            units.push(Unit {
                n,
                s,
                ranges: s.live_within(first, count),
                least: match (approximate, place < take) {
                    (true, true) => f32::NEG_INFINITY,
                    (true, false) => r.mean,
                    (false, _) => r.least,
                },
                group: (approximate && query.probes.is_none())
                    .then(|| (r.mean, groups.radius(r.group))),
            });
        }
    }
    units.sort_by(|a, b| a.least.total_cmp(&b.least).then(a.n.cmp(&b.n)));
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
    let run = |tasks: &[Task]| -> Result<(TopK, Counts)> {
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
    // the units that may hold the nearest records first, as many as
    // have the records that were asked for; what they give bounds what
    // the others must reach, and a unit that cannot reach it is left
    // out. Nothing of the result depends on it: a record that is left
    // out is farther than every record of the result.
    let work = || -> Result<(TopK, Counts)> {
        let mut held = 0u64;
        let split = units
            .iter()
            .position(|u| {
                let enough = held >= query.limit as u64 && u.least > f32::NEG_INFINITY;
                held += u.ranges.iter().map(|r| r.1).sum::<u64>();
                enough
            })
            .unwrap_or(units.len());
        let (mut top, mut counts) = run(&tasks_of(&units[..split]))?;
        let bound = top.bound().unwrap_or(f32::INFINITY);
        let reach = Reach::new(measure, &q, &units[..split], &top);
        let rest: Vec<Unit> = units[split..]
            .iter()
            .filter(|u| match u.group {
                Some(group) => reach.can(group, bound),
                None => u.least <= bound,
            })
            .cloned()
            .collect();
        let (more, read) = run(&tasks_of(&rest))?;
        top.merge(more);
        counts.passed += read.passed;
        counts.scored += read.scored;
        Ok((top, counts))
    };
    let (top, counts) = if query.threads == 0 {
        work()?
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
            .install(work)?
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
