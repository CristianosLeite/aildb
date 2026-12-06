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
}

impl PartKind {
    fn from_code(code: u32) -> Option<PartKind> {
        match code {
            1 => Some(PartKind::Vectors),
            2 => Some(PartKind::Records),
            3 => Some(PartKind::Data),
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
        Ok(head)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::bytes::u64_at;

    fn sample() -> Vec<u8> {
        let vectors = [0u8; 2 * 3 * 4];
        let records = [7u8; 13];
        let data = [9u8; 5];
        SegmentHead::block(
            2,
            &[
                (PartKind::Vectors, &vectors),
                (PartKind::Records, &records),
                (PartKind::Data, &data),
            ],
        )
    }

    fn decode(block: &[u8]) -> Result<SegmentHead> {
        let h = BlockHeader::decode(block).unwrap();
        let body = &block[BLOCK_HEADER_LEN..];
        SegmentHead::decode(&body[..h.head_len as usize], h.body_len, 3)
    }

    #[test]
    fn layout() {
        let block = sample();
        let h = BlockHeader::decode(&block).unwrap();
        assert_eq!(h.kind, BlockKind::Segment);
        assert_eq!(h.head_len, 16 + 3 * 24);
        // 88 of head, 24 of vectors, 13 and 3 zeros, 5 and 3 zeros
        assert_eq!(h.body_len, 88 + 24 + 16 + 8);
        assert_eq!(block.len() as u64, 32 + h.body_len);
        let body = &block[32..];
        assert_eq!(crc(&body[..88]), h.head_crc);
        let head = decode(&block).unwrap();
        assert_eq!(head.records, 2);
        let r = head.part(PartKind::Records).unwrap();
        assert_eq!((r.offset, r.len, r.crc), (112, 13, crc(&[7u8; 13])));
        assert!(padding_is_zero(&body[112..], 13));
        let d = head.part(PartKind::Data).unwrap();
        assert_eq!((d.offset, d.len), (128, 5));
        assert_eq!(u64_at(body, 0), 2);
    }

    #[test]
    fn refusals() {
        let block = sample();
        let h = BlockHeader::decode(&block).unwrap();
        let head = block[32..32 + h.head_len as usize].to_vec();
        let msg = |head: &[u8], body_len: u64, dim: u32| {
            SegmentHead::decode(head, body_len, dim)
                .unwrap_err()
                .to_string()
        };
        assert_eq!(
            msg(&head, h.body_len, 4),
            "the vectors of a segment have another length than its records need"
        );
        assert_eq!(
            msg(&head, h.body_len + 8, 3),
            "a segment does not end where its last part ends"
        );
        let mut b = head.clone();
        b[0] = 0;
        assert_eq!(
            msg(&b, h.body_len, 3),
            "a segment has a number of records that is not 1 to 2^40"
        );
        let mut b = head.clone();
        b[12] = 1;
        assert_eq!(
            msg(&b, h.body_len, 3),
            "the head of a segment has bytes that are not zeros where zeros are"
        );
        let mut b = head.clone();
        b[8] = 2;
        assert_eq!(
            msg(&b, h.body_len, 3),
            "the head of a segment has another length than its parts need"
        );
        let mut b = head.clone();
        b[16] = 4;
        assert_eq!(
            msg(&b, h.body_len, 3),
            "a segment has a part of a kind that is not known"
        );
        let mut b = head.clone();
        b[16 + 24] = 1; // vectors twice
        assert_eq!(
            msg(&b, h.body_len, 3),
            "the parts of a segment are not in the order of their kinds"
        );
        let mut b = head.clone();
        b[16 + 8] = 96; // the vectors start 8 bytes late
        assert_eq!(
            msg(&b, h.body_len, 3),
            "a part of a segment is not where the one before it ends"
        );
        // without its records part
        let only = SegmentHead::block(2, &[(PartKind::Vectors, &[0u8; 24])]);
        assert_eq!(
            decode(&only).unwrap_err().to_string(),
            "a segment has no records part"
        );
        let none = SegmentHead::block(2, &[(PartKind::Records, &[0u8; 24])]);
        assert_eq!(
            decode(&none).unwrap_err().to_string(),
            "a segment has no vectors"
        );
    }
}
