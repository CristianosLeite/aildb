//! The evaluation of a large collection of texts of
//! `docs/evaluation.md`, in two steps that `tools/eval-text.sh` runs:
//!
//! `eval_text embed DIRECTORY MODEL COUNT` reads three files of
//! `DIRECTORY`: `collection.tsv`, a line for each passage, its number
//! and its text with a tab between them, the numbers from 0 in their
//! order; `queries.dev.small.tsv`, a line for each query, its number
//! and its words; and `qrels.dev.small.tsv`, a line for each passage
//! that answers a query, the number of the query, a 0, the number of
//! the passage and a 1. The first `COUNT` passages are embedded by the
//! model, and the queries that have an answer among them. It writes
//! `records.jsonl`, `vectors.f32` and `dimension`, the input of `aildb
//! build`, and `queries.f32` with `answers.tsv`, a line for each query
//! with the numbers of its answers. The vectors are added to as they
//! are computed, and a run that was ended goes on where the file ends,
//! if `vectors.key` says that they are of this collection, this model
//! and this prefix of a document: otherwise every passage is embedded
//! again. Vectors beyond `COUNT` are cut off.
//! `DOCUMENT_PREFIX` and `QUERY_PREFIX` are put before a text, and
//! `AILDB_DEVICE` names the device of the model.
//!
//! `eval_text search INDEX DIRECTORY` searches the index for each of
//! the queries, exactly, without the integers of 8 bits and with
//! `recall`, and prints the times, the places of the answers and the
//! share of the ten nearest records that `recall` found.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use aildb::embed::{Kind, Options, open};
use aildb::error::{Error, Result};
use aildb::format::bytes::f32s;
use aildb::search::{Hit, Query, search_counted};
use aildb::store::Index;

/// How many texts the engine is given at once.
const TEXTS: usize = 512;
/// The most bytes of a text that are embedded: what is beyond them is
/// left out, as a chunk of an index is no longer than its limit.
const BYTES: usize = 1500;
/// The shares that a search with `recall` is asked for.
const SHARES: [f32; 2] = [0.95, 0.99];

fn lines(path: &Path) -> Result<impl Iterator<Item = std::io::Result<String>>> {
    std::fs::File::open(path)
        .map(|f| BufReader::with_capacity(1 << 20, f).lines())
        .map_err(|e| Error::io(format!("cannot open {}", path.display()), e))
}

/// The start of `text` that is at most `BYTES` bytes and whole
/// characters.
fn start(text: &str) -> &str {
    let mut end = text.len().min(BYTES);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn embed(dir: &Path, model: &str, count: usize) -> Result<()> {
    let failed = |e| Error::io(format!("cannot write into {}", dir.display()), e);
    let read = |e| Error::io(format!("cannot read a file of {}", dir.display()), e);
    let prefix = |name: &str| std::env::var(name).unwrap_or_default();
    let (of_document, of_query) = (prefix("DOCUMENT_PREFIX"), prefix("QUERY_PREFIX"));
    let options = Options {
        device: std::env::var("AILDB_DEVICE").ok(),
        ..Options::default()
    };
    let mut engine = open(model, &options)?;
    let dimension = engine.dimension();
    let width = dimension * 4;
    // what the vectors of a run are of: the collection by its length,
    // the model by the SHA-256 of its file, or by its name if it is no
    // file, and what is put before a passage and how much of it is taken
    let collection = std::fs::metadata(dir.join("collection.tsv"))
        .map_err(read)?
        .len();
    let identity =
        aildb::embed::file_sha256(Path::new(model)).unwrap_or_else(|_| model.to_string());
    let key = format!(
        "collection {collection}\nmodel {identity}\ndimension {dimension}\nbytes {BYTES}\nprefix {of_document:?}\n"
    );
    let keyed = dir.join("vectors.key");
    let same = std::fs::read_to_string(&keyed).is_ok_and(|k| k == key);
    // the vectors that an earlier run of that key left, whole ones
    // alone and no more than are asked for
    let path = dir.join("vectors.f32");
    let had = std::fs::metadata(&path).map_or(0, |m| m.len());
    let done = if same {
        ((had / width as u64) as usize).min(count)
    } else {
        0
    };
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(failed)?;
    file.set_len((done * width) as u64).map_err(failed)?;
    // the key is written once no vector of another one is left
    std::fs::write(&keyed, &key).map_err(failed)?;
    let mut vectors = BufWriter::with_capacity(1 << 20, file);
    let mut bytes = Vec::with_capacity(TEXTS * width);
    let mut embed_all = |texts: &[String], kind: Kind, out: &mut dyn Write| -> Result<()> {
        let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
        let got = engine.embed(&refs, kind)?;
        if got.len() != refs.len() || got.iter().any(|v| v.len() != dimension) {
            return Err(Error::Embedding(
                "the engine gave other vectors than it was asked for".into(),
            ));
        }
        bytes.clear();
        for v in &got {
            for x in v {
                bytes.extend_from_slice(&x.to_le_bytes());
            }
        }
        out.write_all(&bytes).map_err(failed)
    };
    let started = Instant::now();
    let mut some: Vec<String> = Vec::with_capacity(TEXTS);
    let mut kept = 0usize;
    for (i, line) in lines(&dir.join("collection.tsv"))?.enumerate().take(count) {
        let line = line.map_err(read)?;
        let Some((number, text)) = line.split_once('\t') else {
            return Err(Error::invalid(format!(
                "line {} of the collection is not a number and a text",
                i + 1
            )));
        };
        if number.parse::<usize>().ok() != Some(i) {
            return Err(Error::invalid(format!(
                "line {} of the collection has not the number {i}",
                i + 1
            )));
        }
        kept = i + 1;
        if i < done {
            continue;
        }
        some.push(format!("{of_document}{}", start(text)));
        if some.len() == TEXTS {
            embed_all(&some, Kind::Document, &mut vectors)?;
            some.clear();
            if (i + 1 - done) % (TEXTS * 16) == 0 {
                vectors.flush().map_err(failed)?;
                let rate = (i + 1 - done) as f64 / started.elapsed().as_secs_f64();
                eprintln!("{} of {count} passages, {rate:.0} a second", i + 1);
            }
        }
    }
    if !some.is_empty() {
        embed_all(&some, Kind::Document, &mut vectors)?;
    }
    vectors.flush().map_err(failed)?;
    drop(vectors);
    let seconds = started.elapsed().as_secs_f64();
    let mut records =
        BufWriter::new(std::fs::File::create(dir.join("records.jsonl")).map_err(failed)?);
    for i in 0..kept {
        writeln!(records, "{{\"name\":\"{i}\"}}").map_err(failed)?;
    }
    records.flush().map_err(failed)?;
    std::fs::write(dir.join("dimension"), format!("{dimension}\n")).map_err(failed)?;

    // the queries that a passage among those answers
    let mut answers: HashMap<String, Vec<usize>> = HashMap::new();
    for line in lines(&dir.join("qrels.dev.small.tsv"))? {
        let line = line.map_err(read)?;
        let parts: Vec<&str> = line.split_whitespace().collect();
        if let [query, _, passage, _] = parts[..]
            && let Ok(passage) = passage.parse::<usize>()
            && passage < kept
        {
            answers.entry(query.to_string()).or_default().push(passage);
        }
    }
    let mut queries =
        BufWriter::new(std::fs::File::create(dir.join("queries.f32")).map_err(failed)?);
    let mut listed =
        BufWriter::new(std::fs::File::create(dir.join("answers.tsv")).map_err(failed)?);
    let mut asked = 0usize;
    let mut some: Vec<String> = Vec::with_capacity(TEXTS);
    for line in lines(&dir.join("queries.dev.small.tsv"))? {
        let line = line.map_err(read)?;
        let Some((number, words)) = line.split_once('\t') else {
            continue;
        };
        let Some(of) = answers.get(number) else {
            continue;
        };
        let of: Vec<String> = of.iter().map(|p| p.to_string()).collect();
        writeln!(listed, "{}", of.join("\t")).map_err(failed)?;
        some.push(format!("{of_query}{}", start(words)));
        asked += 1;
        if some.len() == TEXTS {
            embed_all(&some, Kind::Query, &mut queries)?;
            some.clear();
        }
    }
    if !some.is_empty() {
        embed_all(&some, Kind::Query, &mut queries)?;
    }
    queries.flush().map_err(failed)?;
    listed.flush().map_err(failed)?;
    println!(
        "{kept} passages and {asked} queries of {dimension} dimensions; {} passages embedded in {seconds:.0} s",
        kept - done.min(kept)
    );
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

/// The place of the first hit that is an answer, from 1.
fn place(index: &Index, hits: &[Hit], answers: &[usize]) -> Result<Option<usize>> {
    for (i, h) in hits.iter().enumerate() {
        let records = index.records(&index.segments()[h.segment])?;
        let name = records.get(h.record as usize)?.name;
        if name.parse().is_ok_and(|n: usize| answers.contains(&n)) {
            return Ok(Some(i + 1));
        }
    }
    Ok(None)
}

/// How many queries have an answer among their ten nearest, and the
/// mean of one over the place of the first.
fn places(places: &[Option<usize>]) -> String {
    let found = places.iter().flatten().count();
    let mean = places
        .iter()
        .flatten()
        .map(|p| 1.0 / *p as f64)
        .sum::<f64>();
    format!(
        "an answer among the ten nearest of {found} queries, the mean of 1/place {:.4}",
        mean / places.len().max(1) as f64
    )
}

fn search(index: &Path, dir: &Path) -> Result<()> {
    let index = Index::open(index)?;
    let dimension = index.header().dimension as usize;
    let read = |name: &str| {
        let path = dir.join(name);
        std::fs::read(&path).map_err(|e| Error::io(format!("cannot read {}", path.display()), e))
    };
    let queries: Vec<Vec<f32>> = read("queries.f32")?
        .chunks_exact(dimension * 4)
        .map(|q| f32s(q).collect())
        .collect();
    let answers: Vec<Vec<usize>> = String::from_utf8_lossy(&read("answers.tsv")?)
        .lines()
        .map(|l| l.split('\t').filter_map(|p| p.parse().ok()).collect())
        .collect();
    if queries.is_empty() || queries.len() != answers.len() {
        return Err(Error::invalid(
            "the queries and their answers are not as many, or none",
        ));
    }
    let query = |vector, integers, recall| Query {
        vector,
        limit: 10,
        filters: &[],
        threads: 0,
        integers,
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
        search_counted(&index, &query(q, false, None))?;
    }
    let mut exact = Vec::with_capacity(queries.len());
    for (name, integers) in [("exact", true), ("exact, without the integers", false)] {
        let mut times = Vec::with_capacity(queries.len());
        let mut found = Vec::with_capacity(queries.len());
        exact.clear();
        for (q, answers) in queries.iter().zip(&answers) {
            let started = Instant::now();
            let (hits, _) = search_counted(&index, &query(q, integers, None))?;
            times.push(started.elapsed().as_secs_f64() * 1000.0);
            found.push(place(&index, &hits, answers)?);
            exact.push(hits);
        }
        let (p50, p99) = milliseconds(times);
        println!(
            "{name}: p50 {p50:.2} ms, p99 {p99:.2} ms; {}",
            places(&found)
        );
    }
    for share in SHARES {
        let (mut same, mut wanted, mut passed) = (0usize, 0usize, 0u64);
        let mut times = Vec::with_capacity(queries.len());
        let mut found = Vec::with_capacity(queries.len());
        for ((q, exact), answers) in queries.iter().zip(&exact).zip(&answers) {
            let started = Instant::now();
            let (hits, counts) = search_counted(&index, &query(q, true, Some(share)))?;
            times.push(started.elapsed().as_secs_f64() * 1000.0);
            same += shared(exact, &hits);
            wanted += exact.len();
            passed += counts.passed;
            found.push(place(&index, &hits, answers)?);
        }
        let (p50, p99) = milliseconds(times);
        println!(
            "recall {share}: found {:.4} of the ten nearest, p50 {p50:.2} ms, p99 {p99:.2} ms, read {:.4} of the records; {}",
            same as f64 / wanted.max(1) as f64,
            passed as f64 / (queries.len() as u64 * index.root().live().max(1)) as f64,
            places(&found)
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args[..] {
        ["embed", dir, model, count] => match count.parse() {
            Ok(count) => embed(Path::new(dir), model, count),
            Err(_) => Err(Error::Usage(format!("{count} is no number of passages"))),
        },
        ["search", index, dir] => search(Path::new(index), Path::new(dir)),
        _ => {
            eprintln!(
                "usage: eval_text embed DIRECTORY MODEL COUNT | eval_text search INDEX DIRECTORY"
            );
            return ExitCode::from(2);
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("eval_text: {e}");
            ExitCode::from(e.status() as u8)
        }
    }
}
