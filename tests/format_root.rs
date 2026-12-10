//! A root, `docs/format.md`.

use std::collections::BTreeMap;

use aildb::format::bytes::crc;
use aildb::format::root::{Root, SegmentRef};
use aildb::format::{BlockHeader, BlockKind};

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
