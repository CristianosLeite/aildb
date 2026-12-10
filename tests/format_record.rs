//! The records part and the data part of a segment, `docs/format.md`.

use aildb::format::record::{Blobs, Record, Records, Value, ValueRef, encode, encode_blobs};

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
    // the keys are 4 bytes and 26 for the four of them, 32 with their
    // zeros, and the offsets of three records 32 more
    let keys_and_offsets = 64;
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
