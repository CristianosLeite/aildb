//! A search of an open index: every record that is in it scored for a
//! query and the nearest given back (`docs/format.md`, "Scores").

pub mod filter;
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

/// The `limit` nearest records of the index for the query, nearest
/// first.
pub fn search(index: &Index, query: &Query) -> Result<Vec<Hit>> {
    let q = prepare(index, query)?;
    let measure = index.header().measure;
    // the records that are in the index, cut into tasks
    let mut tasks: Vec<(usize, &Segment, (u64, u64))> = Vec::new();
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
    // each thread keeps the nearest of the tasks it took, and what the
    // threads kept is put together. The order of two records is that of
    // their scores and their places, so which thread scored which task
    // changes nothing of the result.
    let run = || {
        tasks
            .par_iter()
            .try_fold(
                || TopK::new(query.limit),
                |mut top, &(n, s, range)| {
                    scan(index, n, s, range, &q, query.filters, &mut top).map(|()| top)
                },
            )
            .try_reduce(
                || TopK::new(query.limit),
                |mut a, b| {
                    a.merge(b);
                    Ok(a)
                },
            )
    };
    let top = if query.threads == 0 {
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
    Ok(top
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
        .collect())
}
