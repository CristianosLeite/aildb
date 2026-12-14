//! A file that is read in parts and is written, as no text, while a
//! run embeds it: what the run added of it is taken back, and the
//! index keeps what it had. The engine is the one of the tests, so
//! the file is compiled with the feature `fake-embedder`.
#![cfg(feature = "fake-embedder")]

use std::io::{Seek, SeekFrom, Write};
use std::path::Path;

use aildb::index::chunk::{Limits, cut};
use aildb::index::{BATCH, Options, Summary, run};
use aildb::store::Index;

fn long(lines: usize) -> String {
    let mut text = String::new();
    for i in 0..lines {
        text.push_str(&format!("line {i} {}\n\n", "word ".repeat(100)));
    }
    assert!(text.len() > 4 << 20);
    text
}

/// A run that writes a byte no text has near the end of `file` when a
/// segment of the file is written and the next is being embedded.
fn run_and_spoil(dir: &Path, file: &Path) -> Summary {
    let options = Options {
        model: Some("fake:8".into()),
        ..Default::default()
    };
    let mut spoiled = false;
    let done = run(dir, &options, &mut |p| {
        if p.embedded > BATCH as u64 + 1 && !spoiled {
            let mut f = std::fs::OpenOptions::new().write(true).open(file).unwrap();
            f.seek(SeekFrom::End(-10)).unwrap();
            f.write_all(&[0]).unwrap();
            spoiled = true;
        }
    })
    .unwrap();
    assert!(spoiled);
    done
}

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

#[test]
fn a_new_file_gives_no_record() {
    let top = tempfile::tempdir().unwrap();
    let dir = top.path().join("d");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("a.txt"), b"a zebra has stripes\n").unwrap();
    let text = long(9000);
    std::fs::write(dir.join("long.txt"), &text).unwrap();
    let done = run_and_spoil(&dir, &dir.join("long.txt"));
    assert!(!done.stopped);
    assert_eq!((done.files, done.records), (1, 1));
    assert_eq!((done.added, done.passed_over), (1, 1));
    assert_eq!(names(&dir), ["a.txt:1-1"]);
    // and the next run finds a file that is no text
    let options = Options::default();
    let again = run(&dir, &options, &mut |_| {}).unwrap();
    assert_eq!((again.files, again.records), (2, 1));
    assert_eq!(again.passed_over, 1);

    // a text again: all of its records
    std::fs::write(dir.join("long.txt"), &text).unwrap();
    let chunks = cut(&text, Limits::default()).len() as u64;
    let done = run(&dir, &options, &mut |_| {}).unwrap();
    assert_eq!((done.files, done.records), (2, 1 + chunks));
    assert_eq!(names(&dir).len() as u64, 1 + chunks);
}

#[test]
fn a_file_the_index_has_keeps_its_records() {
    let top = tempfile::tempdir().unwrap();
    let dir = top.path().join("d");
    std::fs::create_dir(&dir).unwrap();
    let text = long(9000);
    std::fs::write(dir.join("long.txt"), &text).unwrap();
    let options = Options {
        model: Some("fake:8".into()),
        ..Default::default()
    };
    let first = run(&dir, &options, &mut |_| {}).unwrap();
    let before = names(&dir);
    assert_eq!(first.records, before.len() as u64);

    // other bytes, and then no text while they are embedded
    let other = format!("{text}one line more\n");
    std::fs::write(dir.join("long.txt"), &other).unwrap();
    let done = run_and_spoil(&dir, &dir.join("long.txt"));
    assert!(!done.stopped);
    assert_eq!((done.changed, done.unchanged), (0, 0));
    assert_eq!((done.files, done.records), (1, first.records));
    assert_eq!(names(&dir), before);

    // the next run finds what is no text, and the records leave
    let done = run(&dir, &options, &mut |_| {}).unwrap();
    assert_eq!((done.changed, done.records, done.passed_over), (1, 0, 1));
    assert!(names(&dir).is_empty());
}

#[test]
fn a_file_that_cannot_be_read_at_its_turn_ends_the_run() {
    let top = tempfile::tempdir().unwrap();
    let dir = top.path().join("d");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("a.txt"), b"a zebra has stripes\n").unwrap();
    let text = long(9000);
    std::fs::write(dir.join("long.txt"), &text).unwrap();
    let options = Options {
        model: Some("fake:8".into()),
        ..Default::default()
    };
    let first = run(&dir, &options, &mut |_| {}).unwrap();
    let before = names(&dir);

    // both have other bytes; when the short one is published, a
    // directory is where the long one was
    std::fs::write(dir.join("a.txt"), b"a hammer drives a nail\n\nand more\n").unwrap();
    std::fs::write(dir.join("long.txt"), format!("{text}one line more\n")).unwrap();
    let mut moved = false;
    let failed = run(&dir, &options, &mut |p| {
        if p.files_done == 1 && !moved {
            std::fs::rename(dir.join("long.txt"), top.path().join("away")).unwrap();
            std::fs::create_dir(dir.join("long.txt")).unwrap();
            moved = true;
        }
    })
    .unwrap_err();
    assert!(moved);
    assert_eq!(failed.status(), 4);
    assert!(failed.to_string().contains("long.txt"), "{failed}");

    // the index is what the run published: the short file as it is
    // now, and the long one as the index had it
    let got = names(&dir);
    assert_eq!(got.len() as u64, first.records);
    assert!(got.contains(&"a.txt:1-3".to_string()));
    let kept: Vec<&String> = got.iter().filter(|n| n.starts_with("long.txt")).collect();
    let had: Vec<&String> = before
        .iter()
        .filter(|n| n.starts_with("long.txt"))
        .collect();
    assert_eq!(kept, had);

    // the file where it was again: the next run does what is left
    std::fs::remove_dir(dir.join("long.txt")).unwrap();
    std::fs::rename(top.path().join("away"), dir.join("long.txt")).unwrap();
    let done = run(&dir, &options, &mut |_| {}).unwrap();
    assert_eq!((done.changed, done.unchanged), (1, 1));
    let chunks = cut(&format!("{text}one line more\n"), Limits::default()).len() as u64;
    assert_eq!(done.records, 1 + chunks);
    assert_eq!(names(&dir).len() as u64, 1 + chunks);
}
