//! The records part of a segment: a name and fields for each record.

use std::collections::BTreeMap;

use super::bytes::{Rd, put_pad8, put_u16, put_u32, put_u64, u64_at};
use super::{MAX_FIELDS, MAX_KEY_LEN, MAX_KEYS, MAX_NAME_LEN, MAX_TEXT_LEN};
use crate::error::{Error, Result};

/// The value of a field.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Text(String),
    Integer(i64),
    Real(f64),
}

/// A record as it is given to a writer and given back by a reader. The
/// fields are in the order of their keys.
#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    pub name: String,
    pub fields: BTreeMap<String, Value>,
}

impl Record {
    pub fn new(name: impl Into<String>) -> Record {
        Record {
            name: name.into(),
            fields: BTreeMap::new(),
        }
    }

    pub fn with(mut self, key: &str, value: Value) -> Record {
        self.fields.insert(key.to_string(), value);
        self
    }

    /// Whether the format can hold the record, and why not.
    pub fn validate(&self) -> Result<()> {
        if self.name.is_empty() || self.name.len() > MAX_NAME_LEN {
            return Err(Error::invalid(format!(
                "a name of {} bytes is not 1 to {MAX_NAME_LEN}",
                self.name.len()
            )));
        }
        if self.fields.len() > MAX_FIELDS {
            return Err(Error::invalid(format!(
                "the record {:?} has more than {MAX_FIELDS} fields",
                self.name
            )));
        }
        for (k, v) in &self.fields {
            if k.is_empty() || k.len() > MAX_KEY_LEN {
                return Err(Error::invalid(format!(
                    "a key of {} bytes is not 1 to {MAX_KEY_LEN}",
                    k.len()
                )));
            }
            match v {
                Value::Text(t) if t.len() > MAX_TEXT_LEN => {
                    return Err(Error::invalid(format!(
                        "the text of the field {k:?} is longer than {MAX_TEXT_LEN} bytes"
                    )));
                }
                Value::Real(r) if !r.is_finite() => {
                    return Err(Error::invalid(format!(
                        "the number of the field {k:?} is not finite"
                    )));
                }
                _ => {}
            }
        }
        Ok(())
    }
}

/// The records part for `records`, each of which `validate` accepted.
pub fn encode(records: &[Record]) -> Result<Vec<u8>> {
    let mut keys: Vec<&str> = records
        .iter()
        .flat_map(|r| r.fields.keys().map(String::as_str))
        .collect();
    keys.sort_unstable();
    keys.dedup();
    let mut out = encode_keys(&keys)?;
    let mut blob = Vec::new();
    put_u64(&mut out, 0);
    for r in records {
        // every key of a record was put among the keys above
        let place = |k: &String| keys.binary_search(&k.as_str()).unwrap_or(0) as u16;
        put_record(&mut blob, r, &place);
        put_u64(&mut out, blob.len() as u64);
    }
    out.extend_from_slice(&blob);
    Ok(out)
}

/// The first thing of a records part: the keys of the segment, which
/// are distinct and in the order of their bytes, and the zeros after
/// them.
pub fn encode_keys(keys: &[&str]) -> Result<Vec<u8>> {
    if keys.len() > MAX_KEYS {
        return Err(Error::invalid(format!(
            "the records have more than {MAX_KEYS} keys"
        )));
    }
    let mut out = Vec::new();
    put_u32(&mut out, keys.len() as u32);
    for k in keys {
        put_u16(&mut out, k.len() as u16);
        out.extend_from_slice(k.as_bytes());
    }
    put_pad8(&mut out);
    Ok(out)
}

/// The record `r`, which `validate` accepted, put after `out` as a
/// records part has one; `place` gives the number that is written for
/// a key.
pub fn put_record(out: &mut Vec<u8>, r: &Record, place: &dyn Fn(&String) -> u16) {
    put_u16(out, r.name.len() as u16);
    out.extend_from_slice(r.name.as_bytes());
    put_u16(out, r.fields.len() as u16);
    for (k, v) in &r.fields {
        put_u16(out, place(k));
        match v {
            Value::Text(t) => {
                out.push(1);
                put_u32(out, t.len() as u32);
                out.extend_from_slice(t.as_bytes());
            }
            Value::Integer(n) => {
                out.push(2);
                out.extend_from_slice(&n.to_le_bytes());
            }
            Value::Real(x) => {
                out.push(3);
                out.extend_from_slice(&x.to_le_bytes());
            }
        }
    }
}

/// The fields of the record `bytes`, as a records part has one: `f` is
/// given, for each, where in `bytes` the two bytes of its key are, and
/// the number they write.
pub fn keys_of(bytes: &[u8], f: &mut dyn FnMut(usize, u16)) -> Result<()> {
    let mut rd = Rd::new(bytes, "a record");
    let len = rd.u16()? as usize;
    rd.take(len)?;
    for _ in 0..rd.u16()? {
        let at = rd.at();
        let key = rd.u16()?;
        match rd.u8()? {
            1 => {
                let len = rd.u32()? as usize;
                rd.take(len)?;
            }
            2 | 3 => {
                rd.take(8)?;
            }
            _ => {
                return Err(Error::invalid(
                    "a field of a record has a type that is not known",
                ));
            }
        }
        f(at, key);
    }
    Ok(())
}

/// The record `bytes` put after `out` with another number for the key
/// of each field: the key `k` is written as `keys[k]`. A writer that
/// puts records of several segments, or records whose keys it did not
/// know when it kept them, into one segment gives each key its place
/// among the keys of that segment so.
pub fn rekey(bytes: &[u8], keys: &[u16], out: &mut Vec<u8>) -> Result<()> {
    let start = out.len();
    out.extend_from_slice(bytes);
    let mut unknown = false;
    keys_of(bytes, &mut |at, key| match keys.get(key as usize) {
        Some(k) => out[start + at..start + at + 2].copy_from_slice(&k.to_le_bytes()),
        None => unknown = true,
    })?;
    match unknown {
        true => Err(Error::invalid("a record has a key its segment has not")),
        false => Ok(()),
    }
}

/// A records part that is read in place.
pub struct Records<'a> {
    keys: Vec<&'a str>,
    offsets: &'a [u8],
    blob: &'a [u8],
    count: usize,
}

impl<'a> Records<'a> {
    /// The part `bytes` of a segment of `count` records: its keys and
    /// the bounds of its offsets. The records themselves are checked as
    /// each is read, or all of them by `validate`.
    pub fn open(bytes: &'a [u8], count: usize) -> Result<Records<'a>> {
        let mut rd = Rd::new(bytes, "the records part");
        let n = rd.u32()? as usize;
        if n > MAX_KEYS {
            return Err(Error::invalid("the records part has too many keys"));
        }
        let mut keys: Vec<&str> = Vec::with_capacity(n.min(rd.left() / 3));
        for _ in 0..n {
            let len = rd.u16()? as usize;
            if len == 0 || len > MAX_KEY_LEN {
                return Err(Error::invalid("a key has a length that is not 1 to 255"));
            }
            let k = std::str::from_utf8(rd.take(len)?)
                .map_err(|_| Error::invalid("a key is not UTF-8"))?;
            if keys
                .last()
                .is_some_and(|last| last.as_bytes() >= k.as_bytes())
            {
                return Err(Error::invalid("the keys are not distinct and in order"));
            }
            keys.push(k);
        }
        rd.pad8()?;
        let table = count
            .checked_add(1)
            .and_then(|c| c.checked_mul(8))
            .ok_or_else(|| Error::invalid("the records part is too large"))?;
        let offsets = rd.take(table)?;
        let blob = rd.take(rd.left())?;
        if u64_at(offsets, 0) != 0 {
            return Err(Error::invalid("the first offset of the records is not 0"));
        }
        if u64_at(offsets, count * 8) != blob.len() as u64 {
            return Err(Error::invalid(
                "the last offset of the records is not their length",
            ));
        }
        Ok(Records {
            keys,
            offsets,
            blob,
            count,
        })
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn keys(&self) -> &[&'a str] {
        &self.keys
    }

    /// The bytes of the record `i`, as the part has them.
    pub fn bytes(&self, i: usize) -> Result<&'a [u8]> {
        self.slice(i)
    }

    fn slice(&self, i: usize) -> Result<&'a [u8]> {
        if i >= self.count {
            return Err(Error::invalid("a record beyond the last was asked for"));
        }
        let a = u64_at(self.offsets, i * 8);
        let b = u64_at(self.offsets, i * 8 + 8);
        if a > b || b > self.blob.len() as u64 {
            return Err(Error::invalid(format!(
                "the offsets of the record {i} are not in order"
            )));
        }
        Ok(&self.blob[a as usize..b as usize])
    }

    /// The record `i`, checked as it is read.
    pub fn get(&self, i: usize) -> Result<RecordRef<'a>> {
        let mut rd = Rd::new(self.slice(i)?, "a record");
        let len = rd.u16()? as usize;
        if len == 0 {
            return Err(Error::invalid(format!("the record {i} has no name")));
        }
        let name = std::str::from_utf8(rd.take(len)?)
            .map_err(|_| Error::invalid(format!("the name of the record {i} is not UTF-8")))?;
        let n = rd.u16()? as usize;
        let mut fields = Vec::with_capacity(n.min(rd.left() / 11));
        let mut last: Option<usize> = None;
        for _ in 0..n {
            let k = rd.u16()? as usize;
            if k >= self.keys.len() {
                return Err(Error::invalid(format!(
                    "the record {i} has a key the segment has not"
                )));
            }
            if last.is_some_and(|l| l >= k) {
                return Err(Error::invalid(format!(
                    "the fields of the record {i} are not in the order of their keys"
                )));
            }
            last = Some(k);
            let value = match rd.u8()? {
                1 => {
                    let len = rd.u32()? as usize;
                    let t = std::str::from_utf8(rd.take(len)?).map_err(|_| {
                        Error::invalid(format!("a text of the record {i} is not UTF-8"))
                    })?;
                    ValueRef::Text(t)
                }
                2 => ValueRef::Integer(rd.u64()? as i64),
                3 => {
                    let x = f64::from_bits(rd.u64()?);
                    if !x.is_finite() {
                        return Err(Error::invalid(format!(
                            "a number of the record {i} is not finite"
                        )));
                    }
                    ValueRef::Real(x)
                }
                _ => {
                    return Err(Error::invalid(format!(
                        "a field of the record {i} has a type that is not known"
                    )));
                }
            };
            fields.push((self.keys[k], value));
        }
        if rd.left() != 0 {
            return Err(Error::invalid(format!(
                "the record {i} has bytes after its last field"
            )));
        }
        Ok(RecordRef { name, fields })
    }

    /// Every record read once, for `check`.
    pub fn validate(&self) -> Result<()> {
        for i in 0..self.count {
            self.get(i)?;
        }
        Ok(())
    }
}

/// The value of a field, in the file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ValueRef<'a> {
    Text(&'a str),
    Integer(i64),
    Real(f64),
}

/// A record, in the file.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordRef<'a> {
    pub name: &'a str,
    pub fields: Vec<(&'a str, ValueRef<'a>)>,
}

impl RecordRef<'_> {
    pub fn field(&self, key: &str) -> Option<ValueRef<'_>> {
        self.fields
            .binary_search_by(|(k, _)| k.as_bytes().cmp(key.as_bytes()))
            .ok()
            .map(|i| self.fields[i].1)
    }

    pub fn to_owned(&self) -> Record {
        let mut r = Record::new(self.name);
        for (k, v) in &self.fields {
            let v = match *v {
                ValueRef::Text(t) => Value::Text(t.to_string()),
                ValueRef::Integer(n) => Value::Integer(n),
                ValueRef::Real(x) => Value::Real(x),
            };
            r.fields.insert(k.to_string(), v);
        }
        r
    }
}

/// A part of offsets and bytes, one run of bytes for each record: the
/// data part.
pub fn encode_blobs<'b>(items: impl Iterator<Item = &'b [u8]>) -> Vec<u8> {
    let mut out = Vec::new();
    let mut blob = Vec::new();
    put_u64(&mut out, 0);
    for b in items {
        blob.extend_from_slice(b);
        put_u64(&mut out, blob.len() as u64);
    }
    out.extend_from_slice(&blob);
    out
}

/// A data part that is read in place.
pub struct Blobs<'a> {
    offsets: &'a [u8],
    blob: &'a [u8],
    count: usize,
}

impl<'a> Blobs<'a> {
    pub fn open(bytes: &'a [u8], count: usize) -> Result<Blobs<'a>> {
        let mut rd = Rd::new(bytes, "the data part");
        let table = count
            .checked_add(1)
            .and_then(|c| c.checked_mul(8))
            .ok_or_else(|| Error::invalid("the data part is too large"))?;
        let offsets = rd.take(table)?;
        let blob = rd.take(rd.left())?;
        if u64_at(offsets, 0) != 0 {
            return Err(Error::invalid("the first offset of the data is not 0"));
        }
        if u64_at(offsets, count * 8) != blob.len() as u64 {
            return Err(Error::invalid(
                "the last offset of the data is not their length",
            ));
        }
        Ok(Blobs {
            offsets,
            blob,
            count,
        })
    }

    pub fn get(&self, i: usize) -> Result<&'a [u8]> {
        if i >= self.count {
            return Err(Error::invalid(
                "the data of a record beyond the last was asked for",
            ));
        }
        let a = u64_at(self.offsets, i * 8);
        let b = u64_at(self.offsets, i * 8 + 8);
        if a > b || b > self.blob.len() as u64 {
            return Err(Error::invalid(format!(
                "the offsets of the data of the record {i} are not in order"
            )));
        }
        Ok(&self.blob[a as usize..b as usize])
    }

    pub fn validate(&self) -> Result<()> {
        for i in 0..self.count {
            self.get(i)?;
        }
        Ok(())
    }
}
