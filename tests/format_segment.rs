//! The head of a segment and the layout of its parts, `docs/format.md`.

use aildb::error::Result;
use aildb::format::bytes::{crc, u64_at};
use aildb::format::segment::{PartKind, SegmentHead, padding_is_zero};
use aildb::format::{BLOCK_HEADER_LEN, BlockHeader, BlockKind};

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
