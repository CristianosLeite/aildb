//! The evaluation of a large collection of `docs/evaluation.md`, in
//! two steps that `tools/eval-large.sh` runs:
//!
//! `eval_large cut DIRECTORY` reads the text of a collection of word
//! vectors from the standard input, a line `COUNT DIMENSION` and then
//! a line for each word, the word and its numbers with spaces between
//! them. Every thousandth word is a query and no record. It writes
//! `records.jsonl`, `vectors.f32`, `queries.f32` and `dimension` into
//! `DIRECTORY`, the input of `aildb build`.
//!
//! `eval_large search INDEX QUERIES` searches the index for each of
//! the queries, exactly and with `recall`, and prints the times and
//! the share of the ten nearest records that `recall` found.

use std::io::{BufRead, BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use aildb::error::{Error, Result};
use aildb::format::bytes::f32s;
use aildb::search::{Hit, Query, search_counted};
use aildb::store::Index;

/// Which words are queries: one of this many.
const EVERY: usize = 1000;
/// The shares that a search with `recall` is asked for.
const SHARES: [f32; 2] = [0.95, 0.99];

fn cut(dir: &Path) -> Result<()> {
    let create = |name: &str| -> Result<BufWriter<std::fs::File>> {
        let path = dir.join(name);
        std::fs::File::create(&path)
            .map(|f| BufWriter::with_capacity(1 << 20, f))
            .map_err(|e| Error::io(format!("cannot create {}", path.display()), e))
    };
    let failed = |e| Error::io(format!("cannot write into {}", dir.display()), e);
    let (mut records, mut vectors) = (create("records.jsonl")?, create("vectors.f32")?);
    let mut queries = create("queries.f32")?;
    let mut lines = std::io::stdin().lock().lines();
    let read = |e| Error::io("cannot read the collection", e);
    let head = lines
        .next()
        .ok_or_else(|| Error::invalid("the collection has no line"))?
        .map_err(read)?;
    let dimension: usize = head
        .split_whitespace()
        .nth(1)
        .and_then(|d| d.parse().ok())
        .ok_or_else(|| Error::invalid("the first line is not a count and a dimension"))?;
    let (mut kept, mut asked, mut left) = (0usize, 0usize, 0usize);
    let mut vector = Vec::with_capacity(dimension);
    let mut bytes = Vec::with_capacity(dimension * 4);
    for (i, line) in lines.enumerate() {
        let line = line.map_err(read)?;
        // some collections end a line with a space
        let line = line.trim_end();
        // the word is what is before the last `dimension` numbers
        let mut parts = line.rsplitn(dimension + 1, ' ');
        vector.clear();
        for text in parts.by_ref().take(dimension) {
            match text.parse::<f32>() {
                Ok(x) if x.is_finite() => vector.push(x),
                _ => break,
            }
        }
        let word = parts.next().unwrap_or("");
        // a line that is no word and its numbers, and a vector of the
        // length 0, which the cosine cannot take
        if vector.len() != dimension || word.is_empty() || vector.iter().all(|x| *x == 0.0) {
            left += 1;
            continue;
        }
        vector.reverse();
        bytes.clear();
        for x in &vector {
            bytes.extend_from_slice(&x.to_le_bytes());
        }
        if i % EVERY == EVERY - 1 {
            queries.write_all(&bytes).map_err(failed)?;
            asked += 1;
            continue;
        }
        vectors.write_all(&bytes).map_err(failed)?;
        let name = serde_json::Value::String(word.chars().take(1000).collect());
        writeln!(records, "{{\"name\":{name},\"fields\":{{\"rank\":{i}}}}}").map_err(failed)?;
        kept += 1;
    }
    for mut file in [records, vectors, queries] {
        file.flush().map_err(failed)?;
    }
    std::fs::write(dir.join("dimension"), format!("{dimension}\n")).map_err(failed)?;
    println!("{kept} records and {asked} queries of {dimension} dimensions, {left} lines left out");
    Ok(())
}

fn milliseconds(mut times: Vec<f64>) -> (f64, f64) {
    times.sort_by(f64::total_cmp);
    let at = |share: f64| times[((times.len() - 1) as f64 * share).round() as usize];
    (at(0.5), at(0.99))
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

fn search(index: &Path, queries: &Path) -> Result<()> {
    let index = Index::open(index)?;
    let dimension = index.header().dimension as usize;
    let bytes = std::fs::read(queries)
        .map_err(|e| Error::io(format!("cannot read {}", queries.display()), e))?;
    let queries: Vec<Vec<f32>> = bytes
        .chunks_exact(dimension * 4)
        .map(|q| f32s(q).collect())
        .collect();
    if queries.is_empty() {
        return Err(Error::invalid("there is no query"));
    }
    let query = |vector, recall| Query {
        vector,
        limit: 10,
        filters: &[],
        threads: 0,
        integers: true,
        probes: None,
        recall,
    };
    println!(
        "records {}, dimension {dimension}, segments {}, queries {}, threads {}",
        index.root().live(),
        index.segments().len(),
        queries.len(),
        std::thread::available_parallelism().map_or(1, |t| t.get())
    );
    // every page of the file is read before a time is taken
    for q in queries.iter().take(8) {
        search_counted(&index, &query(q, None))?;
    }
    let mut exact = Vec::with_capacity(queries.len());
    let mut times = Vec::with_capacity(queries.len());
    for q in &queries {
        let started = Instant::now();
        let (hits, _) = search_counted(&index, &query(q, None))?;
        times.push(started.elapsed().as_secs_f64() * 1000.0);
        exact.push(hits);
    }
    let (p50, p99) = milliseconds(times);
    println!("exact: p50 {p50:.2} ms, p99 {p99:.2} ms");
    for share in SHARES {
        let (mut found, mut wanted, mut passed) = (0usize, 0usize, 0u64);
        let mut times = Vec::with_capacity(queries.len());
        for (q, exact) in queries.iter().zip(&exact) {
            let started = Instant::now();
            let (hits, counts) = search_counted(&index, &query(q, Some(share)))?;
            times.push(started.elapsed().as_secs_f64() * 1000.0);
            found += shared(exact, &hits);
            wanted += exact.len();
            passed += counts.passed;
        }
        let (p50, p99) = milliseconds(times);
        println!(
            "recall {share}: found {:.4} of the ten nearest, p50 {p50:.2} ms, p99 {p99:.2} ms, read {:.4} of the records",
            found as f64 / wanted.max(1) as f64,
            passed as f64 / (queries.len() as u64 * index.root().live().max(1)) as f64
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args[..] {
        ["cut", dir] => cut(Path::new(dir)),
        ["search", index, queries] => search(Path::new(index), Path::new(queries)),
        _ => {
            eprintln!("usage: eval_large cut DIRECTORY | eval_large search INDEX QUERIES");
            return ExitCode::from(2);
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("eval_large: {e}");
            ExitCode::from(e.status() as u8)
        }
    }
}
