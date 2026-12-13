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
    for (n, line) in text.lines().enumerate() {
        let parts: Vec<&str> = line.split('\t').collect();
        let [words, path, at] = parts[..] else {
            return Err(Error::invalid(format!(
                "line {} of the queries is not words, a path and a line",
                n + 1
            )));
        };
        let at: i64 = at
            .parse()
            .map_err(|_| Error::invalid(format!("line {} of the queries has no line", n + 1)))?;
        let vector = texts.query(words)?;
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
        match place {
            Some(p) => println!("{p:>6}  {words}"),
            None => println!("  none  {words}"),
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
    Ok(())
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
