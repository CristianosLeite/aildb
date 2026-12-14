//! A writer on a file that cannot be cut, as Windows does not cut one
//! that a reader has mapped: the bytes after its end are zeros, and a
//! publication returns where its root ends, which is then less than
//! the length of the file. That the file is not cut is said by a
//! point of the feature `failpoints`, which is of the whole process:
//! the file has one test.
#![cfg(feature = "failpoints")]

use aildb::format::bytes::put_f32s;
use aildb::format::record::Record;
use aildb::format::{Header, Measure};
use aildb::store::{Index, NewSegment, Writer};

fn add(w: &mut Writer, tag: &str, n: usize) {
    let mut vectors = Vec::new();
    let mut records = Vec::new();
    for i in 0..n {
        put_f32s(&mut vectors, &[i as f32, 1.0, -1.0]);
        records.push(Record::new(format!("{tag}{i}")));
    }
    w.add(&NewSegment {
        vectors: &[&vectors],
        records: &records,
        data: None,
        integers: false,
        groups: None,
    })
    .unwrap();
}

#[test]
fn a_publication_returns_where_its_root_ends() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("i.aildb");
    let mut w = Writer::create(&path, Header::new(3, Measure::Dot).unwrap()).unwrap();
    add(&mut w, "a", 1);
    let first = w.publish().unwrap();
    assert_eq!(std::fs::metadata(&path).unwrap().len(), first);

    // a large segment is taken back and the file is not cut: a small
    // one and a root are written where it was
    let mark = w.mark();
    add(&mut w, "b", 500);
    let long = std::fs::metadata(&path).unwrap().len();
    aildb::hook::fail(Some("cut"));
    w.back_to(&mark).unwrap();
    aildb::hook::fail(None);
    assert_eq!(std::fs::metadata(&path).unwrap().len(), long);
    add(&mut w, "c", 1);
    let second = w.publish().unwrap();
    assert!(second < long);
    assert_eq!(std::fs::metadata(&path).unwrap().len(), long);

    // a reader takes the root, and counts the zeros as the tail
    let index = Index::open(&path).unwrap();
    let report = index.verify().unwrap();
    assert_eq!((report.records, index.root().sequence), (2, 2));
    assert_eq!(index.end(), second);
    assert_eq!(index.tail(), long - second);
    drop(index);
    let bytes = std::fs::read(&path).unwrap();
    assert!(bytes[second as usize..].iter().all(|b| *b == 0));

    // the writer goes on after its root, over the zeros
    add(&mut w, "d", 1);
    let third = w.publish().unwrap();
    assert!(third > second && third < long);
    drop(w);
    // and the next writer, which can cut the file, does
    let mut again = Writer::append(&path).unwrap();
    assert_eq!(std::fs::metadata(&path).unwrap().len(), third);
    add(&mut again, "e", 1);
    let fourth = again.publish().unwrap();
    assert_eq!(std::fs::metadata(&path).unwrap().len(), fourth);
    assert_eq!(Index::open(&path).unwrap().verify().unwrap().records, 4);
}
