//! `aildb index` of a text of more bytes than the memory its process
//! may have for its data: the file is read in parts, whatever its
//! name is. The limit is the one of `ulimit -d`, so the tests are of
//! Linux, and the engine is the one of the tests, so the file is
//! compiled with the feature `fake-embedder`.
#![cfg(all(target_os = "linux", feature = "fake-embedder"))]

use std::path::Path;
use std::process::{Command, Output};

/// The limit, in units of 1024 bytes, and the bytes of the text.
const LIMIT: usize = 24_000;
const TEXT: usize = 48 << 20;
const _: () = assert!(TEXT > LIMIT * 1024);

/// `aildb index DIR -m fake:8` with `LIMIT` for the memory of its
/// data, where git finds no work tree above the directory.
fn limited(dir: &Path) -> Output {
    Command::new("sh")
        .arg("-c")
        .arg(format!("ulimit -d {LIMIT} && exec \"$0\" \"$@\""))
        .arg(env!("CARGO_BIN_EXE_aildb"))
        .arg("index")
        .arg(dir)
        .args(["-m", "fake:8"])
        .env("RAYON_NUM_THREADS", "2")
        .env("GIT_CEILING_DIRECTORIES", dir.parent().unwrap())
        .output()
        .unwrap()
}

fn text() -> String {
    let mut text = String::with_capacity(TEXT + 100);
    let mut i = 0;
    while text.len() < TEXT {
        i += 1;
        text.push_str(&format!("line {i} {}\n", "word ".repeat(12)));
    }
    text
}

fn records(out: &Output) -> u64 {
    assert_eq!(String::from_utf8_lossy(&out.stderr), "");
    assert_eq!(out.status.code(), Some(0));
    let line: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(line["passed_over"], 0);
    line["records"].as_u64().unwrap()
}

#[test]
fn a_text_of_more_bytes_than_the_limit() {
    let top = tempfile::tempdir().unwrap();
    let dir = top.path().join("d");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("long.txt"), text()).unwrap();
    assert!(records(&limited(&dir)) > 10_000);
}

#[test]
fn a_text_that_is_named_as_a_pdf_file() {
    // it does not begin as a PDF file, and is not read whole for its
    // name
    let top = tempfile::tempdir().unwrap();
    let dir = top.path().join("d");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("long.pdf"), text()).unwrap();
    assert!(records(&limited(&dir)) > 10_000);
}
