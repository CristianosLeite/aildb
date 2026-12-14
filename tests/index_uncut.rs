//! The line of `aildb index` on a file that cannot be cut, as Windows
//! does not cut one that a reader has mapped: `bytes` is the length
//! of the file, with the zeros after its root, for a run that
//! publishes and for one that writes nothing. That the file is not
//! cut is said by a point of the feature `failpoints`, which is of
//! the whole process: the file has one test. The engine is the one of
//! the tests.
#![cfg(all(feature = "failpoints", feature = "fake-embedder"))]

use std::io::{Seek, SeekFrom, Write};

use aildb::index::{BATCH, Options, run};
use aildb::store::Index;

#[test]
fn the_bytes_of_a_run_are_the_length_of_the_file() {
    let top = tempfile::tempdir().unwrap();
    let dir = top.path().join("d");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("a.txt"), b"a zebra has stripes\n").unwrap();
    let mut text = String::new();
    for i in 0..9000 {
        text.push_str(&format!("line {i} {}\n\n", "word ".repeat(100)));
    }
    std::fs::write(dir.join("long.txt"), &text).unwrap();
    let options = Options {
        model: Some("fake:8".into()),
        ..Default::default()
    };
    let path = dir.join(".aildb");
    let length = || std::fs::metadata(&path).unwrap().len();
    let tail = || Index::open(&path).unwrap().tail();
    let first = run(&dir, &options, &mut |_| {}).unwrap();
    assert_eq!((first.bytes, tail()), (length(), 0));

    // both files have other bytes; the short one is published, and
    // the segments of the long one are taken back, since it is no
    // text when it is embedded, from a file that is not cut
    aildb::hook::fail(Some("cut"));
    std::fs::write(dir.join("a.txt"), b"a hammer drives a nail\n").unwrap();
    std::fs::write(dir.join("long.txt"), format!("{text}one line more\n")).unwrap();
    let mut spoiled = false;
    let second = run(&dir, &options, &mut |p| {
        if p.embedded > BATCH as u64 + 1 && !spoiled {
            let mut f = std::fs::OpenOptions::new()
                .write(true)
                .open(dir.join("long.txt"))
                .unwrap();
            f.seek(SeekFrom::End(-10)).unwrap();
            f.write_all(&[0]).unwrap();
            spoiled = true;
        }
    })
    .unwrap();
    assert!(spoiled);
    assert!(tail() > 0);
    assert_eq!(second.bytes, length());
    assert_eq!(second.records, first.records);

    // the next run takes the records of what is no text out, and the
    // one after it writes nothing: each has the length of the file,
    // which still has zeros after its root
    let third = run(&dir, &options, &mut |_| {}).unwrap();
    assert_eq!((third.changed, third.records), (1, 1));
    assert!(tail() > 0);
    assert_eq!(third.bytes, length());
    let before = std::fs::read(&path).unwrap();
    let fourth = run(&dir, &options, &mut |_| {}).unwrap();
    assert_eq!((fourth.unchanged, fourth.embedded), (2, 0));
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert!(tail() > 0);
    assert_eq!(fourth.bytes, length());
    assert_eq!(fourth.bytes, third.bytes);
    aildb::hook::fail(None);
    Index::open(&path).unwrap().verify().unwrap();
}
