//! An index that aildb 0.3.0 made, refreshed: the files it passed
//! over for their length are read, and a PDF file is read again by
//! its pages, whatever the length, the time and the sum of its entry
//! say. The manifest of that version is written by the test. The
//! engine is the one of the tests, so the file is compiled with the
//! feature `fake-embedder`.
#![cfg(feature = "fake-embedder")]

mod common;

use std::path::Path;

use aildb::index::chunk::{Limits, cut};
use aildb::index::state::{MANIFEST, Manifest};
use aildb::index::{Options, run, tree};
use aildb::store::{Index, Writer};
use serde_json::{Value as Json, json};

fn names(dir: &Path) -> Vec<String> {
    let index = Index::open(&dir.join(".aildb")).unwrap();
    index.verify().unwrap();
    let mut out = Vec::new();
    for s in index.segments() {
        let records = index.records(s).unwrap();
        for i in 0..records.len() {
            if !s.is_removed(i as u64) {
                out.push(records.get(i).unwrap().name.to_string());
            }
        }
    }
    out.sort();
    out
}

/// The manifest of the index of `dir` written again as `change` makes
/// it, without the keys that aildb 0.3.0 did not write.
fn as_of_0_3_0(dir: &Path, change: impl FnOnce(&mut Json)) {
    let path = dir.join(".aildb");
    let mut w = Writer::append(&path).unwrap();
    let mut v: Json = serde_json::from_slice(&w.sections()[MANIFEST]).unwrap();
    let o = v.as_object_mut().unwrap();
    o.remove("rules");
    o.remove("stale");
    change(&mut v);
    w.sections()
        .insert(MANIFEST.to_string(), v.to_string().into_bytes());
    w.publish().unwrap();
}

#[test]
fn what_another_version_passed_over_or_read_otherwise_is_read_again() {
    let top = tempfile::tempdir().unwrap();
    let dir = top.path().join("d");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("a.txt"), b"a zebra has stripes\n").unwrap();
    let pdf = common::pdf_file(&[&["The giraffe is tall."], &["A hammer drives a nail."]]);
    std::fs::write(dir.join("doc.pdf"), &pdf).unwrap();
    let options = Options {
        model: Some("fake:8".into()),
        ..Default::default()
    };
    run(&dir, &options, &mut |_| {}).unwrap();
    assert_eq!(names(&dir), ["a.txt:1-1", "doc.pdf:1-1", "doc.pdf:2-2"]);

    // a text of more than 1 MiB, which that version listed with its
    // length and its time, no sum and no chunk
    let mut long = String::new();
    while long.len() < 1_380_000 {
        long.push_str(&format!("{}\n\n", "word ".repeat(100)));
    }
    std::fs::write(dir.join("long.txt"), &long).unwrap();
    let meta = std::fs::metadata(dir.join("long.txt")).unwrap();
    let modified = tree::modified(&meta);
    as_of_0_3_0(&dir, |v| {
        v["files"].as_array_mut().unwrap().push(json!([
            "long.txt",
            meta.len(),
            modified.to_string(),
            "",
            0
        ]));
        // a run that began after the file was written
        v["run"] = json!((modified + 1_000_000_000).to_string());
    });
    let before = {
        let index = Index::open(&dir.join(".aildb")).unwrap();
        Manifest::decode(&index.root().sections[MANIFEST]).unwrap()
    };
    assert_eq!((before.rules, before.files.len()), (0, 3));

    let chunks = cut(&long, Limits::default()).len() as u64;
    let done = run(&dir, &Options::default(), &mut |_| {}).unwrap();
    // the PDF file is read again though its bytes are the same, since
    // its pages are read otherwise, and its records are not twice
    assert_eq!((done.changed, done.unchanged, done.passed_over), (2, 1, 0));
    assert_eq!(done.records, 3 + chunks);
    assert_eq!(done.embedded, 2 + chunks);
    let got = names(&dir);
    assert_eq!(got.len() as u64, 3 + chunks);
    assert_eq!(got.iter().filter(|n| n.starts_with("doc.pdf")).count(), 2);
    let after = {
        let index = Index::open(&dir.join(".aildb")).unwrap();
        Manifest::decode(&index.root().sections[MANIFEST]).unwrap()
    };
    assert_eq!((after.rules, after.stale.len()), (1, 0));
    assert_eq!(after.files["long.txt"].chunks, chunks);

    // and then every file is as the index has it
    let bytes = std::fs::read(dir.join(".aildb")).unwrap();
    let done = run(&dir, &Options::default(), &mut |_| {}).unwrap();
    assert_eq!((done.unchanged, done.embedded), (3, 0));
    assert_eq!(std::fs::read(dir.join(".aildb")).unwrap(), bytes);
}

#[test]
fn a_run_that_is_ended_leaves_the_rest_to_be_read_again() {
    let top = tempfile::tempdir().unwrap();
    let dir = top.path().join("d");
    std::fs::create_dir(&dir).unwrap();
    for name in ["a.pdf", "b.pdf"] {
        let pdf = common::pdf_file(&[&[name]]);
        std::fs::write(dir.join(name), &pdf).unwrap();
    }
    let options = Options {
        model: Some("fake:8".into()),
        ..Default::default()
    };
    run(&dir, &options, &mut |_| {}).unwrap();
    let mut long = String::new();
    while long.len() < 1_380_000 {
        long.push_str(&format!("{}\n\n", "word ".repeat(100)));
    }
    std::fs::write(dir.join("long.txt"), &long).unwrap();
    let meta = std::fs::metadata(dir.join("long.txt")).unwrap();
    let modified = tree::modified(&meta);
    as_of_0_3_0(&dir, |v| {
        v["files"].as_array_mut().unwrap().push(json!([
            "long.txt",
            meta.len(),
            modified.to_string(),
            "",
            0
        ]));
        v["run"] = json!((modified + 1_000_000_000).to_string());
    });

    // ended when the two PDF files are published and the text is not:
    // the manifest says that it is still to be read
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stopping = Options {
        stop: Some(stop.clone()),
        ..Default::default()
    };
    let done = run(&dir, &stopping, &mut |p| {
        if p.files_done == 2 {
            stop.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    })
    .unwrap();
    assert!(done.stopped);
    assert_eq!(done.records, 2);
    let left = {
        let index = Index::open(&dir.join(".aildb")).unwrap();
        Manifest::decode(&index.root().sections[MANIFEST]).unwrap()
    };
    assert_eq!(left.rules, 1);
    assert_eq!(left.stale.iter().collect::<Vec<_>>(), ["long.txt"]);

    let chunks = cut(&long, Limits::default()).len() as u64;
    let done = run(&dir, &Options::default(), &mut |_| {}).unwrap();
    assert_eq!((done.changed, done.unchanged), (1, 2));
    assert_eq!((done.embedded, done.records), (chunks, 2 + chunks));
    let done = run(&dir, &Options::default(), &mut |_| {}).unwrap();
    assert_eq!((done.unchanged, done.embedded), (3, 0));
}
