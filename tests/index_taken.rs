//! The line of a run whose index another run writes as soon as the
//! first has let go of it: `bytes` is of the index the line counts,
//! and not of the file that has its name by then, and a run that
//! compacts lets no other writer in before it has. The other run is
//! made at a point of the feature `failpoints`, which is of the whole
//! process: the file has one test. The engine is the one of the
//! tests.
#![cfg(all(feature = "failpoints", feature = "fake-embedder"))]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use aildb::error::Error;
use aildb::index::{BATCH, Options, run};
use aildb::store::{Index, Writer};

fn options() -> Options {
    Options {
        model: Some("fake:8".into()),
        ..Default::default()
    }
}

/// At `point`, once: the length of the index of `dir` is kept, three
/// files more are written and another run takes them. What is given
/// back is the length that was kept.
fn another_run_at(point: &str, dir: &Path) -> Arc<AtomicU64> {
    let seen = Arc::new(AtomicU64::new(0));
    let (dir, kept): (PathBuf, _) = (dir.to_path_buf(), seen.clone());
    aildb::hook::then(point, move || {
        let len = std::fs::metadata(dir.join(".aildb")).unwrap().len();
        kept.store(len, Ordering::Relaxed);
        for name in ["x.txt", "y.txt", "z.txt"] {
            std::fs::write(dir.join(name), format!("{name} is of another run\n")).unwrap();
        }
        run(&dir, &options(), &mut |_| {}).unwrap();
    });
    seen
}

#[test]
fn the_bytes_of_a_run_are_of_the_index_it_counts() {
    let top = tempfile::tempdir().unwrap();

    // a run that is told to end, after it published one file
    let dir = top.path().join("ended");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("a.txt"), b"a zebra has stripes\n").unwrap();
    let mut long = String::new();
    while long.len() < 2 << 20 {
        long.push_str(&format!("{}\n\n", "word ".repeat(100)));
    }
    std::fs::write(dir.join("long.txt"), &long).unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let stopping = Options {
        stop: Some(stop.clone()),
        ..options()
    };
    let seen = another_run_at("run-ended", &dir);
    let done = run(&dir, &stopping, &mut |p| {
        if p.embedded > BATCH as u64 + 1 {
            stop.store(true, Ordering::Relaxed);
        }
    })
    .unwrap();
    assert!(done.stopped);
    assert_eq!((done.files, done.records), (1, 1));
    let now = std::fs::metadata(dir.join(".aildb")).unwrap().len();
    assert_ne!(seen.load(Ordering::Relaxed), 0);
    assert_ne!(seen.load(Ordering::Relaxed), now);
    assert_eq!(done.bytes, seen.load(Ordering::Relaxed));

    // a run that writes the file again as one segment, since most of
    // its records were taken out
    let dir = top.path().join("compacted");
    std::fs::create_dir(&dir).unwrap();
    for name in ["a.txt", "b.txt", "c.txt"] {
        std::fs::write(dir.join(name), format!("{name} has one line\n")).unwrap();
    }
    run(&dir, &options(), &mut |_| {}).unwrap();
    std::fs::remove_file(dir.join("b.txt")).unwrap();
    std::fs::remove_file(dir.join("c.txt")).unwrap();
    let seen = another_run_at("run-compacted", &dir);
    let done = run(&dir, &options(), &mut |_| {}).unwrap();
    assert!(done.compacted);
    assert_eq!((done.files, done.records), (1, 1));
    let now = std::fs::metadata(dir.join(".aildb")).unwrap().len();
    assert_ne!(seen.load(Ordering::Relaxed), 0);
    assert_ne!(seen.load(Ordering::Relaxed), now);
    assert_eq!(done.bytes, seen.load(Ordering::Relaxed));

    // a run that has its index compacted keeps the lock from what it
    // published to the file that is written again: a run that would
    // append and a writer that would put another file in its place
    // are both refused, and what is compacted is what the run counted
    let dir = top.path().join("held");
    std::fs::create_dir(&dir).unwrap();
    for name in ["a.txt", "b.txt", "c.txt"] {
        std::fs::write(dir.join(name), format!("{name} has one line\n")).unwrap();
    }
    run(&dir, &options(), &mut |_| {}).unwrap();
    std::fs::remove_file(dir.join("b.txt")).unwrap();
    std::fs::remove_file(dir.join("c.txt")).unwrap();
    let refused = Arc::new(AtomicU64::new(0));
    let (at, count) = (dir.clone(), refused.clone());
    aildb::hook::then("compaction-begins", move || {
        std::fs::write(at.join("x.txt"), b"x is of another run\n").unwrap();
        if let Err(Error::Busy(_)) = run(&at, &options(), &mut |_| {}) {
            count.fetch_add(1, Ordering::Relaxed);
        }
        let header = Index::open(&at.join(".aildb")).unwrap().header();
        if let Err(Error::Busy(_)) = Writer::create(&at.join(".aildb"), header) {
            count.fetch_add(1, Ordering::Relaxed);
        }
        std::fs::remove_file(at.join("x.txt")).unwrap();
    });
    let done = run(&dir, &options(), &mut |_| {}).unwrap();
    assert_eq!(refused.load(Ordering::Relaxed), 2);
    assert!(done.compacted);
    assert_eq!((done.files, done.records), (1, 1));
    let now = std::fs::metadata(dir.join(".aildb")).unwrap().len();
    assert_eq!(done.bytes, now);
    let index = Index::open(&dir.join(".aildb")).unwrap();
    assert_eq!(index.verify().unwrap().records, 1);
    assert_eq!(index.root().segments.len(), 1);
}
