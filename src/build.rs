//! `build`: records and their vectors, given as files, written as a
//! new index (`docs/usage.md`).

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use serde_json::Value as Json;

use crate::error::{Error, Result};
use crate::format::bytes::put_f32s;
use crate::format::record::{Record, Value};
use crate::format::rows::Rows;
use crate::format::{Header, MAX_DIMENSION, Measure};
use crate::search::groups::{arrange, default_count, permute, reorder};
use crate::search::score::normalize;
use crate::store::{NewSegment, Writer};

pub struct Input<'a> {
    /// The records, one object of JSON a line.
    pub records: &'a Path,
    /// The vectors as binary32, if the records do not have them.
    pub vectors: Option<&'a Path>,
    /// The dimension, if it is not that of the first record.
    pub dimension: Option<u32>,
    pub measure: Measure,
    /// Whether the vectors are written as integers of 8 bits too.
    pub integers: bool,
    /// Whether the records are put in groups, and in how many; 0 is
    /// the square root of their number.
    pub groups: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Built {
    pub records: u64,
    pub dimension: u32,
    pub bytes: u64,
}

fn at_line(n: usize, text: impl std::fmt::Display) -> Error {
    Error::invalid(format!("line {n} of the records: {text}"))
}

/// A record, its vector if the line has one, and its data.
type Line = (Record, Option<Vec<f32>>, Option<String>);

fn parse(n: usize, line: &str) -> Result<Line> {
    let json: Json =
        serde_json::from_str(line).map_err(|e| at_line(n, format!("not JSON, {e}")))?;
    let Json::Object(mut object) = json else {
        return Err(at_line(n, "not an object"));
    };
    let name = match object.remove("name") {
        Some(Json::String(s)) => s,
        Some(_) => return Err(at_line(n, "\"name\" is not a string")),
        None => return Err(at_line(n, "no \"name\"")),
    };
    let mut record = Record::new(name);
    match object.remove("fields") {
        None => {}
        Some(Json::Object(fields)) => {
            for (key, v) in fields {
                let value = match v {
                    Json::String(s) => Value::Text(s),
                    Json::Number(x) => match (x.as_i64(), x.as_f64()) {
                        (Some(i), _) => Value::Integer(i),
                        (None, Some(f)) if f.is_finite() && !x.is_u64() => Value::Real(f),
                        _ => {
                            return Err(at_line(
                                n,
                                format!("the number of the field {key:?} is too large"),
                            ));
                        }
                    },
                    _ => {
                        return Err(at_line(
                            n,
                            format!("the field {key:?} is neither a string nor a number"),
                        ));
                    }
                };
                record.fields.insert(key, value);
            }
        }
        Some(_) => return Err(at_line(n, "\"fields\" is not an object")),
    }
    let vector = match object.remove("vector") {
        None => None,
        Some(Json::Array(a)) => {
            let mut v = Vec::with_capacity(a.len());
            for x in a {
                // a number that binary32 cannot hold becomes an
                // infinity, which is refused where vectors are checked
                let x = x
                    .as_f64()
                    .ok_or_else(|| at_line(n, "an element of \"vector\" is not a number"))?;
                v.push(x as f32);
            }
            Some(v)
        }
        Some(_) => return Err(at_line(n, "\"vector\" is not an array")),
    };
    let data = match object.remove("data") {
        None => None,
        Some(Json::String(s)) => Some(s),
        Some(_) => return Err(at_line(n, "\"data\" is not a string")),
    };
    if let Some(key) = object.keys().next() {
        return Err(at_line(n, format!("{key:?} is no member of a record")));
    }
    record.validate().map_err(|e| at_line(n, e))?;
    Ok((record, vector, data))
}

fn raw_vectors(path: &Path) -> Result<Vec<f32>> {
    let bytes =
        std::fs::read(path).map_err(|e| Error::io(format!("cannot read {}", path.display()), e))?;
    let (chunks, rest) = bytes.as_chunks::<4>();
    if !rest.is_empty() {
        return Err(Error::invalid(format!(
            "the {} bytes of the vectors are no multiple of 4",
            bytes.len()
        )));
    }
    Ok(chunks.iter().map(|c| f32::from_le_bytes(*c)).collect())
}

/// The index `out` written from `input`, in the place of what was
/// there.
pub fn build(out: &Path, input: &Input) -> Result<Built> {
    let name = input.records.display();
    let file =
        File::open(input.records).map_err(|e| Error::io(format!("cannot open {name}"), e))?;
    let mut records = Vec::new();
    let mut data: Vec<Option<String>> = Vec::new();
    let mut vectors: Vec<f32> = Vec::new();
    let mut dimension = input.dimension.map(|d| d as usize);
    for (i, line) in BufReader::new(file).lines().enumerate() {
        let n = i + 1;
        let line = line.map_err(|e| match e.kind() {
            std::io::ErrorKind::InvalidData => at_line(n, "not UTF-8"),
            _ => Error::io(format!("cannot read {name}"), e),
        })?;
        let (record, vector, text) = parse(n, &line)?;
        match (vector, input.vectors) {
            (Some(_), Some(_)) => {
                return Err(at_line(
                    n,
                    "a \"vector\", when the vectors are given as a file",
                ));
            }
            (None, None) => return Err(at_line(n, "no \"vector\"")),
            (Some(v), None) => {
                let d = *dimension.get_or_insert(v.len());
                if v.len() != d {
                    return Err(at_line(
                        n,
                        format!("a vector of {} elements, not {d}", v.len()),
                    ));
                }
                vectors.extend_from_slice(&v);
            }
            (None, Some(_)) => {}
        }
        records.push(record);
        data.push(text);
    }
    if let Some(path) = input.vectors {
        let d = dimension.ok_or_else(|| {
            Error::Usage("vectors that are given as a file need the dimension".into())
        })?;
        vectors = raw_vectors(path)?;
        if d == 0 || vectors.len() != records.len() * d {
            return Err(Error::invalid(format!(
                "{} elements of vectors are not {} vectors of the dimension {d}",
                vectors.len(),
                records.len()
            )));
        }
    }
    let Some(d) = dimension else {
        return Err(Error::invalid(
            "an index of no records needs the dimension to be given",
        ));
    };
    let header = Header::new(u32::try_from(d).unwrap_or(MAX_DIMENSION + 1), input.measure)?;
    for (i, v) in vectors.chunks_exact_mut(d).enumerate() {
        let checked = match input.measure {
            Measure::Cosine => normalize(v),
            Measure::L2 | Measure::Dot => match v.iter().all(|x| x.is_finite()) {
                true => Ok(()),
                false => Err(Error::invalid("a vector has an element that is not finite")),
            },
        };
        checked.map_err(|e| Error::invalid(format!("record {}: {e}", i + 1)))?;
    }
    let mut bytes = Vec::new();
    put_f32s(&mut bytes, &vectors);
    drop(vectors);
    let mut groups = None;
    if let (Some(want), false) = (input.groups, records.is_empty()) {
        let want = match want {
            0 => default_count(records.len()),
            n => n,
        };
        let arranged = arrange(&Rows::whole(d * 4, &bytes), d, want, input.measure)?;
        permute(&mut bytes, d * 4, &arranged.order);
        records = reorder(records, &arranged.order);
        data = reorder(data, &arranged.order);
        groups = Some(arranged.part);
    }
    let keeps = data.iter().any(Option::is_some);
    let blobs: Vec<&[u8]> = data
        .iter()
        .map(|d| d.as_deref().unwrap_or("").as_bytes())
        .collect();
    let mut writer = Writer::create(out, header)?;
    if !records.is_empty() {
        writer.add(&NewSegment {
            vectors: &[&bytes],
            records: &records,
            data: keeps.then_some(&blobs),
            integers: input.integers,
            groups: groups.as_deref(),
        })?;
    }
    let len = writer.publish()?;
    Ok(Built {
        records: records.len() as u64,
        dimension: header.dimension,
        bytes: len,
    })
}
