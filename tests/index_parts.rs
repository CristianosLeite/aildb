//! The segments that a file read in parts is written as: how many
//! chunks each has, and a file whose segments the root of the index
//! has no room for. The engine is the one of the tests, so the file
//! is compiled with the feature `fake-embedder`.
#![cfg(feature = "fake-embedder")]

use aildb::error::Error;
use aildb::format::MAX_SEGMENTS;
use aildb::format::bytes::put_f32s;
use aildb::format::record::Record;
use aildb::index::{BATCH, FILE_SEGMENTS, Options, part_chunks, run};
use aildb::store::{Index, NewSegment, Writer};

#[test]
fn the_chunks_of_a_segment() {
    assert_eq!(part_chunks(1), BATCH);
    let most = FILE_SEGMENTS * BATCH as u64;
    assert_eq!(part_chunks(most), BATCH);
    assert_eq!(part_chunks(most + 1), BATCH + 1);
    // no file is more segments than a root has room for, with others
    for chunks in [most + 1, 1 << 30, 1 << 40, u64::MAX] {
        let size = part_chunks(chunks) as u64;
        assert!(chunks.div_ceil(size) <= FILE_SEGMENTS, "{chunks}");
    }
    assert!(FILE_SEGMENTS < u64::from(MAX_SEGMENTS));
}

#[test]
fn a_file_the_root_has_no_room_for_is_said_before_it_is_embedded() {
    let top = tempfile::tempdir().unwrap();
    let dir = top.path().join("d");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("a.txt"), b"a zebra has stripes\n").unwrap();
    let options = Options {
        model: Some("fake:8".into()),
        lines: Some(1),
        ..Default::default()
    };
    run(&dir, &options, &mut |_| {}).unwrap();
    // an index of nearly as many segments as a root has
    let path = dir.join(".aildb");
    let mut w = Writer::append(&path).unwrap();
    let mut vector = Vec::new();
    put_f32s(&mut vector, &[1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let has = w.root().segments.len();
    for i in has..MAX_SEGMENTS as usize - 2 {
        w.add(&NewSegment {
            vectors: &[&vector],
            records: &[Record::new(format!("other{i}"))],
            data: Some(&[b"x"]),
            integers: false,
            groups: None,
        })
        .unwrap();
    }
    w.publish().unwrap();
    drop(w);
    let before = std::fs::read(&path).unwrap();

    // a file of three segments of chunks
    let mut long = String::new();
    while long.len() <= 1 << 20 {
        long.push_str(&format!("{}\n", "word ".repeat(80)));
    }
    assert!(long.lines().count() > 2 * BATCH);
    std::fs::write(dir.join("long.txt"), &long).unwrap();
    let mut embedded = 0;
    let failed = run(&dir, &Options::default(), &mut |p| embedded = p.embedded).unwrap_err();
    let Error::Invalid(said) = failed else {
        panic!("{failed:?}");
    };
    assert!(
        said.contains("long.txt") && said.contains("aildb compact"),
        "{said}"
    );
    assert_eq!(embedded, 0);
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(
        Index::open(&path).unwrap().root().segments.len(),
        MAX_SEGMENTS as usize - 2
    );
}
