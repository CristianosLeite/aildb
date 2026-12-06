//! A root: the segments an index is made of, the records of them that
//! were taken out, and the sections.

use std::collections::BTreeMap;

use super::bytes::{Rd, crc, put_pad8, put_u16, put_u32, put_u64};
use super::{
    BLOCK_HEADER_LEN, BlockHeader, BlockKind, HEADER_LEN, MAX_RECORDS, MAX_SECTION_NAME_LEN,
    MAX_SECTIONS, MAX_SEGMENTS,
};
use crate::error::{Error, Result};

/// A segment as a root names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegmentRef {
    /// Where its block header starts in the file.
    pub offset: u64,
    pub records: u64,
    /// The records taken out: the first of a range and how many.
    pub removed: Vec<(u64, u64)>,
}

impl SegmentRef {
    pub fn live(&self) -> u64 {
        self.records - self.removed.iter().map(|r| r.1).sum::<u64>()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Root {
    pub sequence: u64,
    pub segments: Vec<SegmentRef>,
    pub sections: BTreeMap<String, Vec<u8>>,
}

fn section_name_is_valid(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_SECTION_NAME_LEN
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

impl Root {
    pub fn live(&self) -> u64 {
        self.segments.iter().map(SegmentRef::live).sum()
    }

    /// Whether the format can hold the root, but for where its segments
    /// are in the file, which `decode` is given.
    pub fn validate(&self) -> Result<()> {
        if self.sequence == 0 {
            return Err(Error::invalid("a root has the sequence 0"));
        }
        if self.segments.len() > MAX_SEGMENTS as usize {
            return Err(Error::invalid(format!(
                "an index has more than {MAX_SEGMENTS} segments; aildb compact makes them one"
            )));
        }
        if self.sections.len() > MAX_SECTIONS as usize {
            return Err(Error::invalid("a root has too many sections"));
        }
        let mut total: u64 = 0;
        let mut after: u64 = HEADER_LEN as u64;
        for s in &self.segments {
            if s.offset < after || !s.offset.is_multiple_of(8) {
                return Err(Error::invalid(
                    "the segments of a root are not in the order they are in the file",
                ));
            }
            after = s.offset.saturating_add(BLOCK_HEADER_LEN as u64);
            if s.records == 0 || s.records > MAX_RECORDS {
                return Err(Error::invalid(
                    "a root names a segment with a number of records that is not 1 to 2^40",
                ));
            }
            let mut end: Option<u64> = None;
            let mut removed: u64 = 0;
            for &(first, count) in &s.removed {
                let last = first.checked_add(count).filter(|&e| e <= s.records);
                let (Some(last), true) = (last, count > 0) else {
                    return Err(Error::invalid(
                        "a root takes out records that its segment has not",
                    ));
                };
                if end.is_some_and(|e| first <= e) {
                    return Err(Error::invalid(
                        "the ranges a root takes out of a segment are not apart and in order",
                    ));
                }
                end = Some(last);
                removed += count;
            }
            if removed == s.records {
                return Err(Error::invalid(
                    "a root names a segment of which it takes out every record",
                ));
            }
            total = total.saturating_add(s.records - removed);
        }
        if total > MAX_RECORDS {
            return Err(Error::invalid("an index has more than 2^40 records"));
        }
        for name in self.sections.keys() {
            if !section_name_is_valid(name) {
                return Err(Error::invalid(format!("{name:?} is no name of a section")));
            }
        }
        Ok(())
    }

    /// The root as a whole block.
    pub fn block(&self) -> Vec<u8> {
        let mut body = Vec::new();
        put_u64(&mut body, self.sequence);
        put_u64(&mut body, self.live());
        put_u32(&mut body, self.segments.len() as u32);
        put_u32(&mut body, self.sections.len() as u32);
        for s in &self.segments {
            put_u64(&mut body, s.offset);
            put_u64(&mut body, s.records);
            put_u64(&mut body, s.removed.len() as u64);
            for &(first, count) in &s.removed {
                put_u64(&mut body, first);
                put_u64(&mut body, count);
            }
        }
        for (name, bytes) in &self.sections {
            put_u16(&mut body, name.len() as u16);
            body.extend_from_slice(name.as_bytes());
            put_pad8(&mut body);
            put_u64(&mut body, bytes.len() as u64);
            body.extend_from_slice(bytes);
            put_pad8(&mut body);
        }
        let header = BlockHeader {
            kind: BlockKind::Root,
            body_len: body.len() as u64,
            head_len: body.len() as u64,
            head_crc: crc(&body),
        };
        let mut out = header.encode().to_vec();
        out.extend_from_slice(&body);
        out
    }

    /// The root in `body`, whose block header starts at `at` in the
    /// file. That each segment it names is a whole block of a segment
    /// is for the reader of the file to check.
    pub fn decode(body: &[u8], at: u64) -> Result<Root> {
        let mut rd = Rd::new(body, "a root");
        let sequence = rd.u64()?;
        let live = rd.u64()?;
        let nseg = rd.u32()?;
        let nsec = rd.u32()?;
        if nseg > MAX_SEGMENTS || nsec > MAX_SECTIONS {
            return Err(Error::invalid("a root has too many segments or sections"));
        }
        let mut segments = Vec::with_capacity((nseg as usize).min(rd.left() / 24));
        for _ in 0..nseg {
            let offset = rd.u64()?;
            let records = rd.u64()?;
            let n = rd.size()?;
            if n > rd.left() / 16 {
                return Err(Error::invalid("a root ends too early"));
            }
            let mut removed = Vec::with_capacity(n);
            for _ in 0..n {
                removed.push((rd.u64()?, rd.u64()?));
            }
            if offset >= at {
                return Err(Error::invalid("a root names a segment that is after it"));
            }
            segments.push(SegmentRef {
                offset,
                records,
                removed,
            });
        }
        let mut sections = BTreeMap::new();
        let mut last: Option<String> = None;
        for _ in 0..nsec {
            let len = rd.u16()? as usize;
            let name = std::str::from_utf8(rd.take(len)?)
                .map_err(|_| Error::invalid("the name of a section is not UTF-8"))?
                .to_string();
            rd.pad8()?;
            let len = rd.size()?;
            let bytes = rd.take(len)?.to_vec();
            rd.pad8()?;
            if last.as_ref().is_some_and(|l| *l >= name) {
                return Err(Error::invalid(
                    "the sections of a root are not distinct and in order",
                ));
            }
            last = Some(name.clone());
            sections.insert(name, bytes);
        }
        if rd.left() != 0 {
            return Err(Error::invalid("a root has bytes after its last section"));
        }
        let root = Root {
            sequence,
            segments,
            sections,
        };
        root.validate()?;
        if root.live() != live {
            return Err(Error::invalid(
                "a root says another number of records than its segments have",
            ));
        }
        Ok(root)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Root {
        let mut sections = BTreeMap::new();
        sections.insert("config".to_string(), b"model x".to_vec());
        sections.insert("manifest".to_string(), Vec::new());
        Root {
            sequence: 3,
            segments: vec![
                SegmentRef {
                    offset: 32,
                    records: 10,
                    removed: vec![(0, 2), (5, 1)],
                },
                SegmentRef {
                    offset: 4096,
                    records: 4,
                    removed: vec![],
                },
            ],
            sections,
        }
    }

    fn body(block: &[u8]) -> &[u8] {
        let h = BlockHeader::decode(block).unwrap();
        assert_eq!(h.kind, BlockKind::Root);
        assert_eq!(h.head_len, h.body_len);
        assert_eq!(h.head_crc, crc(&block[32..]));
        &block[32..]
    }

    #[test]
    fn round_trip() {
        let root = sample();
        assert_eq!(root.live(), 11);
        let block = root.block();
        assert_eq!(Root::decode(body(&block), 8192).unwrap(), root);
        let empty = Root {
            sequence: 1,
            ..Root::default()
        };
        let block = empty.block();
        assert_eq!(block.len(), 32 + 24);
        assert_eq!(Root::decode(body(&block), 32).unwrap(), empty);
    }

    #[test]
    fn refusals() {
        let msg = |r: &Root| r.validate().unwrap_err().to_string();
        let mut r = sample();
        r.sequence = 0;
        assert_eq!(msg(&r), "a root has the sequence 0");
        let mut r = sample();
        r.segments.swap(0, 1);
        assert_eq!(
            msg(&r),
            "the segments of a root are not in the order they are in the file"
        );
        let mut r = sample();
        r.segments[0].removed = vec![(0, 2), (2, 1)];
        assert_eq!(
            msg(&r),
            "the ranges a root takes out of a segment are not apart and in order"
        );
        let mut r = sample();
        r.segments[0].removed = vec![(9, 2)];
        assert_eq!(msg(&r), "a root takes out records that its segment has not");
        let mut r = sample();
        r.segments[0].removed = vec![(3, 0)];
        assert_eq!(msg(&r), "a root takes out records that its segment has not");
        let mut r = sample();
        r.segments[1].removed = vec![(0, 4)];
        assert_eq!(
            msg(&r),
            "a root names a segment of which it takes out every record"
        );
        let mut r = sample();
        r.sections.insert("Config".to_string(), vec![]);
        assert_eq!(msg(&r), "\"Config\" is no name of a section");

        let root = sample();
        let block = root.block();
        let good = body(&block).to_vec();
        let dec = |b: &[u8], at: u64| Root::decode(b, at).unwrap_err().to_string();
        assert_eq!(dec(&good, 4096), "a root names a segment that is after it");
        let mut b = good.clone();
        b[8] = 12;
        assert_eq!(
            dec(&b, 8192),
            "a root says another number of records than its segments have"
        );
        let mut b = good.clone();
        b.extend_from_slice(&[0; 8]);
        assert_eq!(dec(&b, 8192), "a root has bytes after its last section");
        assert_eq!(dec(&good[..good.len() - 8], 8192), "a root ends too early");
        // a change of any byte is an error or another root, never a panic
        for i in 0..good.len() {
            let mut b = good.clone();
            b[i] ^= 0x41;
            let _ = Root::decode(&b, 8192);
        }
    }
}
