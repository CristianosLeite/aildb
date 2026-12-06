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
    if keys.len() > MAX_KEYS {
        return Err(Error::invalid(format!(
            "the records have more than {MAX_KEYS} keys"
        )));
    }
    let mut out = Vec::new();
    put_u32(&mut out, keys.len() as u32);
    for k in &keys {
        put_u16(&mut out, k.len() as u16);
        out.extend_from_slice(k.as_bytes());
    }
    put_pad8(&mut out);
    let mut blob = Vec::new();
    put_u64(&mut out, 0);
    for r in records {
        put_u16(&mut blob, r.name.len() as u16);
        blob.extend_from_slice(r.name.as_bytes());
        put_u16(&mut blob, r.fields.len() as u16);
        for (k, v) in &r.fields {
            // every key of a record was put among the keys above
            let i = keys.binary_search(&k.as_str()).unwrap_or(0);
            put_u16(&mut blob, i as u16);
            match v {
                Value::Text(t) => {
                    blob.push(1);
                    put_u32(&mut blob, t.len() as u32);
                    blob.extend_from_slice(t.as_bytes());
                }
                Value::Integer(n) => {
                    blob.push(2);
                    blob.extend_from_slice(&n.to_le_bytes());
                }
                Value::Real(x) => {
                    blob.push(3);
                    blob.extend_from_slice(&x.to_le_bytes());
                }
            }
        }
        put_u64(&mut out, blob.len() as u64);
    }
    out.extend_from_slice(&blob);
    Ok(out)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Record> {
        vec![
            Record::new("src/a.rs")
                .with("lang", Value::Text("rust".into()))
                .with("start", Value::Integer(1))
                .with("end", Value::Integer(40)),
            Record::new("çé"),
            Record::new("x")
                .with("weight", Value::Real(-2.5))
                .with("end", Value::Integer(-7)),
        ]
    }

    #[test]
    fn round_trip() {
        let recs = sample();
        let bytes = encode(&recs).unwrap();
        let part = Records::open(&bytes, recs.len()).unwrap();
        assert_eq!(part.keys(), &["end", "lang", "start", "weight"]);
        for (i, r) in recs.iter().enumerate() {
            assert_eq!(&part.get(i).unwrap().to_owned(), r);
        }
        part.validate().unwrap();
        let r = part.get(0).unwrap();
        assert_eq!(r.field("lang"), Some(ValueRef::Text("rust")));
        assert_eq!(r.field("weight"), None);
        assert!(part.get(3).is_err());
    }

    #[test]
    fn bytes_are_those_of_the_document() {
        let bytes = encode(&[Record::new("n").with("k", Value::Integer(5))]).unwrap();
        let mut want = vec![1, 0, 0, 0, 1, 0, b'k', 0]; // one key and a zero
        want.extend_from_slice(&0u64.to_le_bytes());
        want.extend_from_slice(&16u64.to_le_bytes());
        want.extend_from_slice(&[1, 0, b'n', 1, 0, 0, 0, 2]);
        want.extend_from_slice(&5i64.to_le_bytes());
        assert_eq!(bytes, want);
    }

    #[test]
    fn records_that_cannot_be_written() {
        let msg = |r: Record| r.validate().unwrap_err().to_string();
        assert_eq!(msg(Record::new("")), "a name of 0 bytes is not 1 to 65535");
        assert_eq!(
            msg(Record::new("a".repeat(65536))),
            "a name of 65536 bytes is not 1 to 65535"
        );
        assert_eq!(
            msg(Record::new("a").with("", Value::Integer(0))),
            "a key of 0 bytes is not 1 to 255"
        );
        assert_eq!(
            msg(Record::new("a").with("k", Value::Real(f64::NAN))),
            "the number of the field \"k\" is not finite"
        );
    }

    #[test]
    fn damaged_parts_are_refused() {
        let recs = sample();
        let good = encode(&recs).unwrap();
        let open = |b: &[u8]| Records::open(b, 3).map(|p| p.validate());
        let msg = |b: &[u8]| match open(b) {
            Err(e) | Ok(Err(e)) => e.to_string(),
            Ok(Ok(())) => String::new(),
        };
        assert_eq!(msg(&good), "");
        assert_eq!(
            msg(&good[..good.len() - 1]),
            "the last offset of the records is not their length"
        );
        assert_eq!(msg(&good[..10]), "the records part ends too early");
        // keys out of order: "end" made "zzz"
        let mut b = good.clone();
        b[6..9].copy_from_slice(b"zzz");
        assert_eq!(msg(&b), "the keys are not distinct and in order");
        // every byte of the keys, the offsets and the records: a change
        // is an error or another record, and never a panic
        for i in 0..good.len() {
            for bit in [1u8, 0x80] {
                let mut b = good.clone();
                b[i] ^= bit;
                let _ = msg(&b);
            }
        }
        // a name that is not UTF-8
        let keys_and_offsets = good.len() - {
            let p = Records::open(&good, 3).unwrap();
            p.blob.len()
        };
        let mut b = good.clone();
        b[keys_and_offsets + 2] = 0xFF;
        assert_eq!(msg(&b), "the name of the record 0 is not UTF-8");
        // a type that is not known: the first field of the first record
        let mut b = good.clone();
        let type_at = keys_and_offsets + 2 + "src/a.rs".len() + 2 + 2;
        assert_eq!(b[type_at], 2);
        b[type_at] = 9;
        assert_eq!(
            msg(&b),
            "a field of the record 0 has a type that is not known"
        );
    }

    #[test]
    fn blobs_round_trip() {
        let items: [&[u8]; 3] = [b"one", b"", b"three"];
        let bytes = encode_blobs(items.iter().copied());
        let part = Blobs::open(&bytes, 3).unwrap();
        for (i, it) in items.iter().enumerate() {
            assert_eq!(part.get(i).unwrap(), *it);
        }
        part.validate().unwrap();
        assert!(Blobs::open(&bytes[..bytes.len() - 1], 3).is_err());
        assert!(Blobs::open(&bytes, 4).is_err());
        let mut b = bytes.clone();
        b[8] = 9; // the offset of the second beyond the third
        assert!(Blobs::open(&b, 3).unwrap().validate().is_err());
    }
}
