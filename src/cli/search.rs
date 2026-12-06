//! `aildb search FILE`.

use std::io::{Read, Write};
use std::path::Path;

use serde_json::{Map, Value as Json, json};

use aildb::error::{Error, Result};
use aildb::format::record::ValueRef;
use aildb::search::filter::Filter;
use aildb::search::{Query, search};
use aildb::store::Index;

pub struct Args<'a> {
    pub file: &'a Path,
    pub query: Option<&'a Path>,
    pub values: Option<&'a str>,
    pub limit: usize,
    pub filters: &'a [String],
    pub threads: usize,
    pub integers: bool,
    pub probes: Option<usize>,
    pub recall: Option<f32>,
    pub data: bool,
}

/// The vector of the query, from the file or from the numbers.
fn vector(args: &Args) -> Result<Vec<f32>> {
    match (args.query, args.values) {
        (Some(path), _) => {
            let mut bytes = Vec::new();
            if path.as_os_str() == "-" {
                std::io::stdin()
                    .lock()
                    .read_to_end(&mut bytes)
                    .map_err(|e| Error::io("cannot read the query from the standard input", e))?;
            } else {
                bytes = std::fs::read(path)
                    .map_err(|e| Error::io(format!("cannot read {}", path.display()), e))?;
            }
            let (chunks, rest) = bytes.as_chunks::<4>();
            if !rest.is_empty() {
                return Err(Error::invalid(format!(
                    "the {} bytes of the query are no multiple of 4",
                    bytes.len()
                )));
            }
            Ok(chunks.iter().map(|c| f32::from_le_bytes(*c)).collect())
        }
        (None, Some(text)) => text
            .split(',')
            .map(|t| {
                t.trim()
                    .parse::<f32>()
                    .map_err(|_| Error::Usage(format!("{t:?} in the query is not a number")))
            })
            .collect(),
        (None, None) => Err(Error::Usage(
            "a search needs a query: -q FILE or -x NUMBERS".into(),
        )),
    }
}

pub fn run(args: &Args, out: &mut dyn Write) -> Result<()> {
    let vector = vector(args)?;
    let filters = args
        .filters
        .iter()
        .map(|f| Filter::parse(f))
        .collect::<Result<Vec<Filter>>>()?;
    let index = Index::open(args.file)?;
    let hits = search(
        &index,
        &Query {
            vector: &vector,
            limit: args.limit,
            filters: &filters,
            threads: args.threads,
            integers: args.integers,
            probes: args.probes,
            recall: args.recall,
        },
    )?;
    // every line is made before the first is printed: a record that
    // cannot be read leaves no part of a result on the output
    let mut lines = Vec::with_capacity(hits.len());
    for (rank, hit) in hits.iter().enumerate() {
        let s = &index.segments()[hit.segment];
        let record = index.records(s)?.get(hit.record as usize)?;
        let mut fields = Map::new();
        for (key, value) in &record.fields {
            let v = match *value {
                ValueRef::Text(t) => json!(t),
                ValueRef::Integer(n) => json!(n),
                ValueRef::Real(x) => json!(x),
            };
            fields.insert(key.to_string(), v);
        }
        // the score is written as the shortest decimal that reads back
        // as the same binary32, which a number of JSON made from a
        // binary64 would not be
        let mut line = format!(
            "{{\"rank\":{},\"score\":{},\"name\":{},\"fields\":{}",
            rank + 1,
            hit.score,
            Json::from(record.name),
            Json::Object(fields)
        );
        if args.data {
            let text = match index.data(s)? {
                Some(d) => std::str::from_utf8(d.get(hit.record as usize)?)
                    .ok()
                    .map(Json::from),
                None => None,
            };
            line.push_str(&format!(",\"data\":{}", text.unwrap_or(Json::Null)));
        }
        line.push('}');
        lines.push(line);
    }
    for line in lines {
        writeln!(out, "{line}").map_err(|e| Error::io("cannot write the output", e))?;
    }
    Ok(())
}
