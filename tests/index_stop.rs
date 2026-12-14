//! A run of `aildb index` that is told to end while it embeds a file
//! that is read in parts: the index is what the run published, with
//! no record of that file, and the next run has all of them. The
//! engine is the one of the tests, so the file is compiled with the
//! feature `fake-embedder`.
#![cfg(feature = "fake-embedder")]

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use aildb::index::chunk::{Limits, cut};
use aildb::index::{BATCH, Options, run};
use aildb::store::Index;

#[test]
fn a_run_ended_within_a_long_file_keeps_none_of_it() {
    let top = tempfile::tempdir().unwrap();
    let dir = top.path().join("d");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("a.txt"), b"a zebra has stripes\n").unwrap();
    let mut long = String::new();
    while long.len() < 2 << 20 {
        long.push_str(&format!("{}\n\n", "word ".repeat(100)));
    }
    std::fs::write(dir.join("long.txt"), &long).unwrap();
    let chunks = cut(&long, Limits::default()).len() as u64;
    assert!(chunks > 2 * BATCH as u64);

    let stop = Arc::new(AtomicBool::new(false));
    let options = Options {
        model: Some("fake:8".into()),
        stop: Some(stop.clone()),
        ..Default::default()
    };
    // told to end when a segment of the long file is written and the
    // next is being embedded
    let done = run(&dir, &options, &mut |p| {
        if p.embedded > BATCH as u64 + 1 {
            stop.store(true, Ordering::Relaxed);
        }
    })
    .unwrap();
    assert!(done.stopped);
    assert_eq!((done.files, done.records), (1, 1));
    let index = Index::open(&dir.join(".aildb")).unwrap();
    assert_eq!(index.verify().unwrap().records, 1);
    drop(index);

    stop.store(false, Ordering::Relaxed);
    let done = run(&dir, &options, &mut |_| {}).unwrap();
    assert!(!done.stopped);
    assert_eq!((done.files, done.records), (2, 1 + chunks));
    assert_eq!((done.added, done.unchanged), (1, 1));
    assert_eq!(done.embedded, chunks);
    let index = Index::open(&dir.join(".aildb")).unwrap();
    assert_eq!(index.verify().unwrap().records, 1 + chunks);
}
