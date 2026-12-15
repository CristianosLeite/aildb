//! The example `eval`, whose lines are copied into
//! `docs/evaluation.md`: the least score it names is one that a
//! search can be given as it is printed, and that search has the
//! record the line says it keeps. The example is the one `cargo test`
//! builds beside the executable, with the engine of the tests, so the
//! file is compiled with the feature `fake-embedder`.
#![cfg(feature = "fake-embedder")]

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

/// The example `name`, which `cargo test` builds when it is given no
/// one test to build.
fn example(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_BIN_EXE_aildb"))
        .parent()
        .unwrap()
        .join("examples")
        .join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    assert!(
        path.is_file(),
        "{} is not built: `cargo test` builds it when no one test is named",
        path.display()
    );
    path
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// A directory with one text, indexed with the engine of the tests.
fn indexed(top: &Path) -> PathBuf {
    let dir = top.join("d");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("doc.txt"), "alpha beta gamma delta epsilon\n").unwrap();
    let ran = common::aildb_env(
        &[
            "index".as_ref(),
            dir.as_os_str(),
            "-m".as_ref(),
            "fake:128".as_ref(),
        ],
        &[("GIT_CEILING_DIRECTORIES", top.to_str().unwrap())],
    );
    assert_eq!(ran.code, Some(0), "{}", ran.err);
    dir
}

#[test]
fn the_least_score_that_eval_names_keeps_what_it_says() {
    let top = tempfile::tempdir().unwrap();
    let dir = indexed(top.path());
    let queries = top.path().join("queries.tsv");
    std::fs::write(
        &queries,
        "direct\talpha beta gamma\tdoc.txt\t1\nnone\tfoobar\t-\t0\n",
    )
    .unwrap();
    let done = Command::new(example("eval"))
        .arg(&dir)
        .arg(&queries)
        .output()
        .unwrap();
    assert!(done.status.success(), "{}", text(&done.stderr));
    let printed = text(&done.stdout);
    let line = printed
        .lines()
        .find(|l| l.starts_with("a least score of "))
        .unwrap_or_else(|| panic!("no least score in {printed}"));
    assert!(line.contains(" keeps 1 of those 1 "), "{line}");
    let least = line.split(' ').nth(4).unwrap();

    // the score is given back to a search as it was printed, and the
    // record that it was said to keep is there
    let ran = common::aildb(&[
        "search".as_ref(),
        dir.as_os_str(),
        "--stale".as_ref(),
        "--text".as_ref(),
        "alpha beta gamma".as_ref(),
        "--min-score".as_ref(),
        least.as_ref(),
    ]);
    assert_eq!(ran.code, Some(0), "{}", ran.err);
    assert!(ran.out.contains("doc.txt"), "{least}: {}", ran.out);
}
