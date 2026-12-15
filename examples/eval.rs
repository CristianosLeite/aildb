//! The retrieval evaluation of `docs/evaluation.md`, for one corpus:
//! `cargo run --release --example eval -- DIRECTORY QUERIES`.
//!
//! `DIRECTORY` was indexed by `aildb index`, and `QUERIES` has a line
//! for each query: its words, a path and a line of that path, with tabs
//! between them. The place of a query is the rank, among all records,
//! of the first whose path is that path and whose lines have that
//! line. For each query its place is printed, and for all of them how
//! many have a place within 1, 5 and 10, the mean of 1/place, and the
//! share of the ten nearest records that a search with `recall 0.95`
//! and one without the integers of 8 bits found.
//!
//! A line may have a fourth part before the others, the kind of its
//! query, as those of `example/eval-pt` have; the path `-` is of a
//! query that nothing answers. The score of the first record of each
//! query is then printed too, the figures are given for each kind,
//! and the first scores of the queries without an answer are set
//! beside those of the queries whose first record is the right one:
//! what a least score would keep of the ones and leave out of the
//! others. The time of a query is that of its embedding and that of
//! its search, with the model loaded.

use std::path::Path;
use std::process::ExitCode;

use aildb::embed::Options;
use aildb::error::{Error, Result};
use aildb::format::record::ValueRef;
use aildb::index::{Texts, index_path};
use aildb::search::{Hit, MAX_LIMIT, Query, search};
use aildb::store::Index;

fn query(vector: &[f32], limit: usize, integers: bool, recall: Option<f32>) -> Query<'_> {
    Query {
        vector,
        limit,
        filters: &[],
        threads: 0,
        integers,
        probes: None,
        recall,
    }
}

/// Of the hits `exact`, how many `other` has.
fn shared(exact: &[Hit], other: &[Hit]) -> usize {
    exact
        .iter()
        .filter(|e| {
            other
                .iter()
                .any(|o| o.segment == e.segment && o.record == e.record)
        })
        .count()
}

fn run(dir: &Path, queries: &Path) -> Result<()> {
    let text = std::fs::read_to_string(queries)
        .map_err(|e| Error::io(format!("cannot read {}", queries.display()), e))?;
    let mut texts = Texts::open(dir, &Options::default())?;
    let index = Index::open(&index_path(dir))?;
    let records = index.root().live();
    let mut places: Vec<Option<usize>> = Vec::new();
    let (mut ten, mut approximate, mut plain) = (0, 0, 0);
    // for queries that have a kind: the kind, whether something
    // answers it, its place and the score of its first record
    let mut kinds: Vec<(String, bool, Option<usize>, f32)> = Vec::new();
    let (mut embedding, mut searching) = (Vec::new(), Vec::new());
    for (n, line) in text.lines().enumerate() {
        let parts: Vec<&str> = line.split('\t').collect();
        let (kind, words, path, at) = match parts[..] {
            [words, path, at] => (None, words, path, at),
            [kind, words, path, at] => (Some(kind), words, path, at),
            _ => {
                return Err(Error::invalid(format!(
                    "line {} of the queries is not words, a path and a line",
                    n + 1
                )));
            }
        };
        let at: i64 = at
            .parse()
            .map_err(|_| Error::invalid(format!("line {} of the queries has no line", n + 1)))?;
        let began = std::time::Instant::now();
        let vector = texts.query(words)?;
        embedding.push(began.elapsed().as_secs_f64() * 1000.0);
        let began = std::time::Instant::now();
        search(&index, &query(&vector, 10, true, None))?;
        searching.push(began.elapsed().as_secs_f64() * 1000.0);
        let hits = search(&index, &query(&vector, MAX_LIMIT, true, None))?;
        let mut place = None;
        for (rank, hit) in hits.iter().enumerate() {
            let s = &index.segments()[hit.segment];
            let record = index.records(s)?.get(hit.record as usize)?;
            let number = |key: &str| match record.field(key) {
                Some(ValueRef::Integer(n)) => n,
                _ => -1,
            };
            if record.field("path") == Some(ValueRef::Text(path))
                && number("start") <= at
                && at <= number("end")
            {
                place = Some(rank + 1);
                break;
            }
        }
        let first = hits.first().map_or(f32::NAN, |h| h.score);
        match (kind, place) {
            (None, Some(p)) => println!("{p:>6}  {words}"),
            (None, None) => println!("  none  {words}"),
            (Some(k), Some(p)) => println!("{p:>6}  {first:.3}  {k}  {words}"),
            (Some(k), None) => println!("  none  {first:.3}  {k}  {words}"),
        }
        if let Some(k) = kind {
            kinds.push((k.to_string(), path != "-", place, first));
            if path == "-" {
                // it has no place to be counted among those that have
                continue;
            }
        }
        places.push(place);
        let exact = &hits[..hits.len().min(10)];
        ten += exact.len();
        approximate += shared(
            exact,
            &search(&index, &query(&vector, 10, true, Some(0.95)))?,
        );
        plain += shared(exact, &search(&index, &query(&vector, 10, false, None))?);
    }
    let count = places.len().max(1) as f64;
    let within = |k: usize| places.iter().filter(|p| p.is_some_and(|p| p <= k)).count();
    let mrr: f64 = places
        .iter()
        .flatten()
        .map(|p| 1.0 / *p as f64)
        .sum::<f64>()
        / count;
    println!();
    println!("records {records}, queries {}", places.len());
    println!(
        "in the first 1: {}, 5: {}, 10: {}",
        within(1),
        within(5),
        within(10)
    );
    println!("mean reciprocal rank {mrr:.4}");
    let share = |n: usize| n as f64 / ten.max(1) as f64;
    println!(
        "of the ten nearest: recall 0.95 found {:.4}, a search without the integers {:.4}",
        share(approximate),
        share(plain)
    );
    if !kinds.is_empty() {
        by_kind(&kinds);
        println!(
            "a query embedded in {:.1} ms and searched in {:.3} ms, at the median with the model loaded",
            median(&mut embedding),
            median(&mut searching)
        );
    }
    Ok(())
}

fn median(of: &mut [f64]) -> f64 {
    of.sort_by(f64::total_cmp);
    match of.len() {
        0 => f64::NAN,
        n => of[n / 2],
    }
}

/// The figures of each kind of query, and what the first scores say
/// of the queries that nothing answers.
fn by_kind(kinds: &[(String, bool, Option<usize>, f32)]) {
    let mut names: Vec<&str> = Vec::new();
    for (k, ..) in kinds {
        if !names.contains(&k.as_str()) {
            names.push(k);
        }
    }
    println!();
    for name in names {
        let of: Vec<_> = kinds.iter().filter(|(k, ..)| k == name).collect();
        if of.iter().any(|(_, answered, ..)| !answered) {
            let mut scores: Vec<f64> = of.iter().map(|(.., s)| f64::from(*s)).collect();
            let m = median(&mut scores);
            println!(
                "{name}: queries {}, no answer; first scores from {:.3} to {:.3}, median {m:.3}",
                of.len(),
                scores[0],
                scores[scores.len() - 1]
            );
            continue;
        }
        let within = |k: usize| {
            of.iter()
                .filter(|(_, _, p, _)| p.is_some_and(|p| p <= k))
                .count()
        };
        let mrr: f64 = of
            .iter()
            .filter_map(|(_, _, p, _)| *p)
            .map(|p| 1.0 / p as f64)
            .sum::<f64>()
            / of.len() as f64;
        println!(
            "{name}: queries {}, in the first 1: {}, 3: {}, 5: {}, 10: {}, mean reciprocal rank {mrr:.4}",
            of.len(),
            within(1),
            within(3),
            within(5),
            within(10)
        );
    }
    // a least score is of use if it tells the first record of a query
    // that is right from the first record of a query without an answer
    let mut right: Vec<f32> = kinds
        .iter()
        .filter(|(_, answered, p, _)| *answered && *p == Some(1))
        .map(|(.., s)| *s)
        .collect();
    let mut none: Vec<f32> = kinds
        .iter()
        .filter(|(_, answered, ..)| !answered)
        .map(|(.., s)| *s)
        .collect();
    if right.is_empty() || none.is_empty() {
        return;
    }
    right.sort_by(f32::total_cmp);
    none.sort_by(f32::total_cmp);
    let highest = none[none.len() - 1];
    println!(
        "right at the first place: {}, first scores from {:.3} to {:.3}",
        right.len(),
        right[0],
        right[right.len() - 1]
    );
    println!(
        "below the highest first score without an answer, {highest:.3}: {} of them",
        right.iter().filter(|s| **s <= highest).count()
    );
    // the least score that keeps the largest share of the ones and
    // leaves out the largest share of the others, the two shares
    // weighing the same
    let mut best = (f64::MIN, 0.0f32, 0, 0);
    let mut marks: Vec<f32> = right.iter().chain(&none).copied().collect();
    marks.sort_by(f32::total_cmp);
    for least in marks {
        let kept = right.iter().filter(|s| **s >= least).count();
        let left = none.iter().filter(|s| **s < least).count();
        let both = kept as f64 / right.len() as f64 + left as f64 / none.len() as f64;
        if both > best.0 {
            best = (both, least, kept, left);
        }
    }
    // the score as `search` prints one, with every digit that tells
    // it from the next: a score that is rounded up would leave out the
    // record it was taken from
    println!(
        "a least score of {} keeps {} of those {} and leaves out {} of the {} without an answer",
        best.1,
        best.2,
        right.len(),
        best.3,
        none.len()
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let [_, dir, queries] = &args[..] else {
        eprintln!("usage: eval DIRECTORY QUERIES");
        return ExitCode::from(2);
    };
    match run(Path::new(dir), Path::new(queries)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("eval: {e}");
            ExitCode::from(e.status() as u8)
        }
    }
}
