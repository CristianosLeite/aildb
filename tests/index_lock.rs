//! The lock of a run of `aildb index`: it is held from before the
//! index is read to the publication, also by a run that makes the
//! index anew, so that no other run publishes between the two. The
//! engine is the one of the tests, so the file is compiled with the
//! feature `fake-embedder`.
#![cfg(feature = "fake-embedder")]

use std::path::{Path, PathBuf};

use aildb::embed::{self, Embedder, Kind};
use aildb::error::{Error, Result};
use aildb::index::{Loaded, Options, index_path, run, run_with};
use aildb::store::writer::lock;

/// An engine that asks for the lock of the index whenever the run
/// asks it for something, and counts the times it was given it.
struct Probe {
    engine: Box<dyn Embedder>,
    index: PathBuf,
    asked: usize,
    free: usize,
}

impl Probe {
    fn look(&mut self) {
        self.asked += 1;
        match lock(&self.index) {
            Err(Error::Busy(_)) => {}
            _ => self.free += 1,
        }
    }
}

impl Embedder for Probe {
    fn dimension(&self) -> usize {
        self.engine.dimension()
    }

    fn embed(&mut self, texts: &[&str], kind: Kind) -> Result<Vec<Vec<f32>>> {
        self.look();
        self.engine.embed(texts, kind)
    }
}

/// An engine whose dimension is asked for with the lock looked at:
/// `dimension` takes `&self`, so the look is counted in a cell.
struct Asked<'a> {
    engine: Box<dyn Embedder>,
    index: &'a Path,
    free: std::sync::atomic::AtomicUsize,
    asked: std::sync::atomic::AtomicUsize,
}

impl Embedder for Asked<'_> {
    fn dimension(&self) -> usize {
        use std::sync::atomic::Ordering::Relaxed;
        self.asked.fetch_add(1, Relaxed);
        if !matches!(lock(self.index), Err(Error::Busy(_))) {
            self.free.fetch_add(1, Relaxed);
        }
        self.engine.dimension()
    }

    fn embed(&mut self, texts: &[&str], kind: Kind) -> Result<Vec<Vec<f32>>> {
        self.engine.embed(texts, kind)
    }
}

/// One test at a time. A run starts git, and a process that was just
/// started has the files of this one until it becomes git: a lock that
/// one test dropped would be held a moment longer by the git of
/// another, and its next run would find it taken.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn alone() -> std::sync::MutexGuard<'static, ()> {
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

fn directory() -> (tempfile::TempDir, PathBuf) {
    let top = tempfile::tempdir().unwrap();
    let dir = top.path().join("d");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("a.txt"), b"a zebra has stripes\n").unwrap();
    std::fs::write(dir.join("b.txt"), b"a hammer drives a nail\n").unwrap();
    (top, dir)
}

fn options(lines: Option<usize>) -> Options {
    Options {
        model: Some("fake:8".into()),
        lines,
        ..Default::default()
    }
}

#[test]
fn a_run_that_appends_holds_the_lock_while_it_embeds() {
    let _alone = alone();
    let (_top, dir) = directory();
    run(&dir, &options(None), &mut |_| {}).unwrap();
    std::fs::write(dir.join("c.txt"), b"a comet has a tail\n").unwrap();
    let mut probe = Probe {
        engine: embed::open("fake:8", &Default::default()).unwrap(),
        index: index_path(&dir),
        asked: 0,
        free: 0,
    };
    let loaded = Loaded {
        model_sha256: "fake:8",
        engine: &mut probe,
    };
    let done = run_with(&dir, &options(None), Some(loaded), &mut |_| {}).unwrap();
    assert_eq!((done.added, done.rebuilt), (1, false));
    assert!(probe.asked > 0);
    assert_eq!(probe.free, 0);
}

#[test]
fn a_run_that_makes_the_index_anew_holds_the_lock_all_along() {
    let _alone = alone();
    let (_top, dir) = directory();
    run(&dir, &options(None), &mut |_| {}).unwrap();
    // another cut: every record is made again, in a new file. Before
    // that file is begun the engine is asked for its dimension, and
    // then for the vectors
    let index = index_path(&dir);
    let mut asked = Asked {
        engine: embed::open("fake:8", &Default::default()).unwrap(),
        index: &index,
        free: 0.into(),
        asked: 0.into(),
    };
    let loaded = Loaded {
        model_sha256: "fake:8",
        engine: &mut asked,
    };
    let done = run_with(&dir, &options(Some(7)), Some(loaded), &mut |_| {}).unwrap();
    assert!(done.rebuilt);
    assert!(asked.asked.into_inner() > 0);
    assert_eq!(asked.free.into_inner(), 0);
    let mut probe = Probe {
        engine: embed::open("fake:8", &Default::default()).unwrap(),
        index: index.clone(),
        asked: 0,
        free: 0,
    };
    let loaded = Loaded {
        model_sha256: "fake:8",
        engine: &mut probe,
    };
    let done = run_with(&dir, &options(Some(9)), Some(loaded), &mut |_| {}).unwrap();
    assert!(done.rebuilt);
    assert!(probe.asked > 0);
    assert_eq!(probe.free, 0);
    // and it is free once the run has ended
    lock(&index).unwrap();
}

#[test]
fn a_directory_without_an_index_is_locked_before_it_is_listed() {
    let _alone = alone();
    let (_top, dir) = directory();
    let held = lock(&index_path(&dir)).unwrap();
    let r = run(&dir, &options(None), &mut |_| {});
    assert!(matches!(r, Err(Error::Busy(_))));
    drop(held);
    assert_eq!(run(&dir, &options(None), &mut |_| {}).unwrap().added, 2);
}
