//! The engine that a run of `aildb index` is given by its caller: it
//! is used only if its model is the one of the index, as the run
//! finds it. The engine is the one of the tests, so the file is
//! compiled with the feature `fake-embedder`.
#![cfg(feature = "fake-embedder")]

use std::path::PathBuf;

use aildb::embed::{self, Embedder, Kind};
use aildb::error::Result;
use aildb::index::{Loaded, Options, run, run_with};

/// An engine that counts the times it was asked for vectors.
struct Counted {
    engine: Box<dyn Embedder>,
    asked: usize,
}

impl Embedder for Counted {
    fn dimension(&self) -> usize {
        self.engine.dimension()
    }

    fn embed(&mut self, texts: &[&str], kind: Kind) -> Result<Vec<Vec<f32>>> {
        self.asked += 1;
        self.engine.embed(texts, kind)
    }
}

/// One test at a time. A run starts git, and a process that was just
/// started has the files of this one until it becomes git: the lock
/// that the first run of a test dropped would be held a moment longer
/// by the git of the other test, and its next run would find it taken.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn directory() -> (tempfile::TempDir, PathBuf) {
    let top = tempfile::tempdir().unwrap();
    let dir = top.path().join("d");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("a.txt"), b"a zebra has stripes\n").unwrap();
    std::fs::write(dir.join("b.txt"), b"a hammer drives a nail\n").unwrap();
    (top, dir)
}

fn counted(model: &str) -> Counted {
    Counted {
        engine: embed::open(model, &Default::default()).unwrap(),
        asked: 0,
    }
}

#[test]
fn an_engine_of_the_model_of_the_index_is_used() {
    let _alone = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let (_top, dir) = directory();
    let first = Options {
        model: Some("fake:8".into()),
        ..Default::default()
    };
    run(&dir, &first, &mut |_| {}).unwrap();
    std::fs::write(dir.join("c.txt"), b"a comet has a tail\n").unwrap();
    let mut engine = counted("fake:8");
    let loaded = Loaded {
        model_sha256: "fake:8",
        engine: &mut engine,
    };
    let done = run_with(&dir, &Options::default(), Some(loaded), &mut |_| {}).unwrap();
    assert_eq!((done.added, done.embedded, done.records), (1, 1, 3));
    assert_eq!(engine.asked, 1);
}

#[test]
fn an_engine_of_another_model_than_the_index_is_not_used() {
    let _alone = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let (_top, dir) = directory();
    let first = Options {
        model: Some("fake:8".into()),
        ..Default::default()
    };
    run(&dir, &first, &mut |_| {}).unwrap();
    std::fs::write(dir.join("c.txt"), b"a comet has a tail\n").unwrap();
    // the caller has the engine of a model the index is no longer of
    let mut engine = counted("fake:16");
    let loaded = Loaded {
        model_sha256: "fake:16",
        engine: &mut engine,
    };
    let done = run_with(&dir, &Options::default(), Some(loaded), &mut |_| {}).unwrap();
    assert_eq!((done.added, done.embedded, done.records), (1, 1, 3));
    assert_eq!(engine.asked, 0);
}
