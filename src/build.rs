//! `build`: records and their vectors, given as files, written as a
//! new index (`docs/usage.md`).

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use serde_json::Value as Json;

use crate::error::{Error, Result};
use crate::format::bytes::{f32s, put_f32s};
use crate::format::record::{Record, Value};
use crate::format::rows::Rows;
use crate::format::{Header, MAX_DIMENSION, Measure};
use crate::search::groups::{arrange, default_count, reorder};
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

/// The vectors of a build, four bytes an element.
enum Held {
    /// Read from the records.
    Owned(Vec<u8>),
    /// A file mapped so that a change is of this process alone: what
    /// is not changed is read from the file.
    Changed(memmap2::MmapMut),
    /// A file mapped to be read, which takes no memory of the process.
    Read(memmap2::Mmap),
}

impl Held {
    fn bytes(&self) -> &[u8] {
        match self {
            Held::Owned(v) => v,
            Held::Changed(m) => m,
            Held::Read(m) => m,
        }
    }

    /// The bytes to change; none of a file that is mapped to be read.
    fn bytes_mut(&mut self) -> &mut [u8] {
        match self {
            Held::Owned(v) => v,
            Held::Changed(m) => m,
            Held::Read(_) => &mut [],
        }
    }
}

/// The vectors of the file `path`, mapped; `changed` says whether they
/// are to be changed.
fn raw_vectors(path: &Path, changed: bool) -> Result<Held> {
    let name = path.display();
    let file = File::open(path).map_err(|e| Error::io(format!("cannot open {name}"), e))?;
    let len = file
        .metadata()
        .map_err(|e| Error::io(format!("cannot read {name}"), e))?
        .len();
    if len % 4 != 0 {
        return Err(Error::invalid(format!(
            "the {len} bytes of the vectors are no multiple of 4"
        )));
    }
    if len == 0 {
        return Ok(Held::Owned(Vec::new()));
    }
    // SAFETY: the mapping is read, or private, so nothing written here
    // reaches the file. A program that changes the file while it is
    // read can make the vectors of the index other than the ones that
    // were checked, which `check` then says of the index.
    let map = unsafe {
        match changed {
            true => memmap2::MmapOptions::new()
                .map_copy(&file)
                .map(Held::Changed),
            false => memmap2::Mmap::map(&file).map(Held::Read),
        }
    };
    map.map_err(|e| Error::io(format!("cannot map {name}"), e))
}

/// The index `out` written from `input`, in the place of what was
/// there.
pub fn build(out: &Path, input: &Input) -> Result<Built> {
    let name = input.records.display();
    let file =
        File::open(input.records).map_err(|e| Error::io(format!("cannot open {name}"), e))?;
    let mut records = Vec::new();
    let mut data: Vec<Option<String>> = Vec::new();
    let mut given: Vec<u8> = Vec::new();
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
                put_f32s(&mut given, &v);
            }
            (None, Some(_)) => {}
        }
        records.push(record);
        data.push(text);
    }
    let mut vectors = Held::Owned(given);
    if let Some(path) = input.vectors {
        let d = dimension.ok_or_else(|| {
            Error::Usage("vectors that are given as a file need the dimension".into())
        })?;
        vectors = raw_vectors(path, input.measure == Measure::Cosine)?;
        let elements = vectors.bytes().len() / 4;
        if d == 0 || elements != records.len() * d {
            return Err(Error::invalid(format!(
                "{elements} elements of vectors are not {} vectors of the dimension {d}",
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
    let refuse = |i: usize, e: Error| Error::invalid(format!("record {}: {e}", i + 1));
    match input.measure {
        Measure::Cosine => {
            let mut one = Vec::with_capacity(d);
            let mut bytes = Vec::with_capacity(d * 4);
            for (i, row) in vectors.bytes_mut().chunks_exact_mut(d * 4).enumerate() {
                one.clear();
                one.extend(f32s(row));
                normalize(&mut one).map_err(|e| refuse(i, e))?;
                bytes.clear();
                put_f32s(&mut bytes, &one);
                // a vector that has the length 1 already is left where
                // it is, which for a file is on the disk
                if row != &bytes[..] {
                    row.copy_from_slice(&bytes);
                }
            }
        }
        Measure::L2 | Measure::Dot => {
            for (i, row) in vectors.bytes().chunks_exact(d * 4).enumerate() {
                if f32s(row).any(|x| !x.is_finite()) {
                    let e = Error::invalid("a vector has an element that is not finite");
                    return Err(refuse(i, e));
                }
            }
        }
    }
    let vectors: &[u8] = vectors.bytes();
    let mut runs: Vec<&[u8]> = vec![vectors];
    let mut groups = None;
    if let (Some(want), false) = (input.groups, records.is_empty()) {
        let want = match want {
            0 => default_count(records.len()),
            n => n,
        };
        // the vectors stay where they are, and the segment is written
        // from them in the order of the groups
        let rows = Rows::whole(d * 4, vectors);
        let arranged = arrange(&rows, d, want, input.measure)?;
        runs = arranged
            .order
            .iter()
            .map(|&i| rows.row(i as usize))
            .collect();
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
            vectors: &runs,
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
