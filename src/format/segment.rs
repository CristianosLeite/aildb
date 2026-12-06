//! The head of a segment: how many records it has and where its parts
//! are.

use super::bytes::{Rd, crc, pad8, put_pad8, put_u32, put_u64};
use super::{BLOCK_HEADER_LEN, BlockHeader, BlockKind, MAX_RECORDS};
use crate::error::{Error, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PartKind {
    Vectors = 1,
    Records = 2,
    Data = 3,
    Integers = 4,
    Groups = 5,
}

impl PartKind {
    fn from_code(code: u32) -> Option<PartKind> {
        match code {
            1 => Some(PartKind::Vectors),
            2 => Some(PartKind::Records),
            3 => Some(PartKind::Data),
            4 => Some(PartKind::Integers),
            5 => Some(PartKind::Groups),
            _ => None,
        }
    }
}

/// A part as the head says it: where it is in the body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    pub kind: PartKind,
    pub crc: u32,
    pub offset: u64,
    pub len: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegmentHead {
    pub records: u64,
    pub parts: Vec<Part>,
}

fn head_len(parts: usize) -> usize {
    16 + 24 * parts
}

impl SegmentHead {
    /// The block header and the head of a segment whose parts have the
    /// given lengths and sums, in the order of their kinds. The parts
    /// are then written one after another, each followed by zeros to
    /// the next multiple of 8.
    pub fn layout(records: u64, parts: &[(PartKind, u64, u32)]) -> (BlockHeader, Vec<u8>) {
        let mut at = head_len(parts.len()) as u64;
        let mut head = Vec::with_capacity(at as usize);
        put_u64(&mut head, records);
        put_u32(&mut head, parts.len() as u32);
        put_u32(&mut head, 0);
        for &(kind, len, sum) in parts {
            put_u32(&mut head, kind as u32);
            put_u32(&mut head, sum);
            put_u64(&mut head, at);
            put_u64(&mut head, len);
            at = (at + len).div_ceil(8) * 8;
        }
        let header = BlockHeader {
            kind: BlockKind::Segment,
            body_len: at,
            head_len: head.len() as u64,
            head_crc: crc(&head),
        };
        (header, head)
    }

    /// A whole segment block, for parts that are in memory.
    pub fn block(records: u64, parts: &[(PartKind, &[u8])]) -> Vec<u8> {
        let sums: Vec<(PartKind, u64, u32)> = parts
            .iter()
            .map(|(k, b)| (*k, b.len() as u64, crc(b)))
            .collect();
        let (header, head) = SegmentHead::layout(records, &sums);
        let mut out = Vec::with_capacity(BLOCK_HEADER_LEN + header.body_len as usize);
        out.extend_from_slice(&header.encode());
        out.extend_from_slice(&head);
        for (_, b) in parts {
            out.extend_from_slice(b);
            put_pad8(&mut out);
        }
        out
    }

    /// The head in `head`, the first bytes of a body of `body_len`
    /// bytes, in a file of the dimension `dimension`.
    pub fn decode(head: &[u8], body_len: u64, dimension: u32) -> Result<SegmentHead> {
        let mut rd = Rd::new(head, "the head of a segment");
        let records = rd.u64()?;
        if records == 0 || records > MAX_RECORDS {
            return Err(Error::invalid(
                "a segment has a number of records that is not 1 to 2^40",
            ));
        }
        let n = rd.u32()? as usize;
        if rd.u32()? != 0 {
            return Err(Error::invalid(
                "the head of a segment has bytes that are not zeros where zeros are",
            ));
        }
        if head.len() != head_len(n) {
            return Err(Error::invalid(
                "the head of a segment has another length than its parts need",
            ));
        }
        let mut parts: Vec<Part> = Vec::with_capacity(n);
        let mut at = head.len() as u64;
        for _ in 0..n {
            let kind = PartKind::from_code(rd.u32()?).ok_or_else(|| {
                Error::invalid("a segment has a part of a kind that is not known")
            })?;
            let sum = rd.u32()?;
            let offset = rd.u64()?;
            let len = rd.u64()?;
            if parts.last().is_some_and(|p| p.kind >= kind) {
                return Err(Error::invalid(
                    "the parts of a segment are not in the order of their kinds",
                ));
            }
            let end = offset.checked_add(len).filter(|&e| e <= body_len);
            let (true, Some(end)) = (offset == at, end) else {
                return Err(Error::invalid(
                    "a part of a segment is not where the one before it ends",
                ));
            };
            at = end.div_ceil(8) * 8;
            parts.push(Part {
                kind,
                crc: sum,
                offset,
                len,
            });
        }
        if at != body_len {
            return Err(Error::invalid(
                "a segment does not end where its last part ends",
            ));
        }
        let head = SegmentHead { records, parts };
        let want = records
            .checked_mul(dimension as u64 * 4)
            .ok_or_else(|| Error::invalid("the vectors of a segment are too large"))?;
        match head.part(PartKind::Vectors) {
            Some(p) if p.len == want => {}
            Some(_) => {
                return Err(Error::invalid(
                    "the vectors of a segment have another length than its records need",
                ));
            }
            None => return Err(Error::invalid("a segment has no vectors")),
        }
        if head.part(PartKind::Records).is_none() {
            return Err(Error::invalid("a segment has no records part"));
        }
        if head
            .part(PartKind::Integers)
            .is_some_and(|p| p.len != 8 + want / 4)
        {
            return Err(Error::invalid(
                "the integers of a segment have another length than its records need",
            ));
        }
        Ok(head)
    }

    /// Whether the segment keeps the data of its records.
    pub fn part_is_there_data(&self) -> bool {
        self.part(PartKind::Data).is_some()
    }

    pub fn part(&self, kind: PartKind) -> Option<Part> {
        self.parts.iter().copied().find(|p| p.kind == kind)
    }
}

/// Whether the bytes after a part of `len` bytes, up to the next
/// multiple of 8, are zeros; `body` starts where the part does.
pub fn padding_is_zero(body: &[u8], len: usize) -> bool {
    body.get(len..pad8(len))
        .is_some_and(|z| z.iter().all(|&b| b == 0))
}
