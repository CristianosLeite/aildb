//! `aildb embed`, with the engine of the tests: a line for each text,
//! and the failures of an engine as status 7. The tests that need the
//! engine of the tests are compiled with the feature `fake-embedder`.

mod common;

use common::aildb;

fn embed(args: &[&str]) -> common::Ran {
    let mut all: Vec<&std::ffi::OsStr> = vec!["embed".as_ref()];
    all.extend(args.iter().map(std::ffi::OsStr::new));
    aildb(&all)
}

#[cfg(feature = "fake-embedder")]
#[test]
fn a_line_for_each_text() {
    let r = embed(&["-m", "fake:4", "one two", "two one", ""]);
    assert_eq!(r.err, "");
    assert_eq!(r.code, Some(0));
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(lines.len(), 3);
    // the same words are the same vector, whatever their order
    assert_eq!(lines[0], lines[1]);
    assert_eq!(lines[2], "{\"vector\":[1,0,0,0]}");
    for line in &lines {
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        assert_eq!(v["vector"].as_array().unwrap().len(), 4);
    }
    // a prefix is a part of the text
    let with = embed(&["-m", "fake:4", "-p", "zebra ", "one two"]);
    let plain = embed(&["-m", "fake:4", "zebra one two"]);
    assert_eq!(with.out, plain.out);
    assert_ne!(with.out.lines().next().unwrap(), lines[0]);
}

#[cfg(feature = "fake-embedder")]
#[test]
fn the_texts_of_the_standard_input() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new(env!("CARGO_BIN_EXE_aildb"))
        .args(["embed", "-m", "fake:3"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"alpha\n\nalpha beta\n")
        .unwrap();
    let o = child.wait_with_output().unwrap();
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(String::from_utf8(o.stdout).unwrap().lines().count(), 3);
}

#[cfg(feature = "fake-embedder")]
#[test]
fn an_engine_that_fails_is_status_7() {
    let r = embed(&["-m", "fake:4", "good", "fail-embedding"]);
    assert_eq!(r.code, Some(7));
    assert_eq!(r.err, "aildb: the fake engine was asked to fail\n");
    let r = embed(&["-m", "fake:0", "x"]);
    assert_eq!(r.code, Some(7));
    assert_eq!(
        r.err,
        "aildb: fake:0 is no model of the fake engine: the dimension is 1 to 4096\n"
    );
}

/// The executable that is distributed has no engine of the tests: the
/// name is taken for a file.
#[cfg(not(feature = "fake-embedder"))]
#[test]
fn no_fake_engine_without_the_feature() {
    let r = embed(&["-m", "fake:4", "x"]);
    assert_eq!(r.code, Some(7));
    assert_eq!(r.out, "");
    assert!(
        r.err.starts_with("aildb: cannot read the model fake:4: "),
        "{}",
        r.err
    );
}

#[cfg(feature = "llama")]
#[test]
fn files_that_are_no_model() {
    let dir = tempfile::tempdir().unwrap();
    let text = common::write(dir.path(), "m.gguf", b"this is no model at all");
    let r = embed(&["-m", text.to_str().unwrap(), "x"]);
    assert_eq!(r.code, Some(7));
    assert_eq!(
        r.err,
        format!("aildb: the model {} is no file of GGUF\n", text.display())
    );
    // the magic of GGUF and nothing that follows it
    let cut = common::write(dir.path(), "cut.gguf", b"GGUF\x03\x00\x00\x00");
    let r = embed(&["-m", cut.to_str().unwrap(), "x"]);
    assert_eq!(r.code, Some(7));
    assert!(
        r.err
            .starts_with(&format!("aildb: cannot load the model {}: ", cut.display())),
        "{}",
        r.err
    );
    let r = embed(&["x"]);
    assert_eq!(r.code, Some(2));
}

/// With a model file: `AILDB_TEST_MODEL=FILE cargo test -- --ignored`.
/// Texts that mean the same are nearer each other than texts that do
/// not, and the same text is the same vector on every run.
#[cfg(feature = "llama")]
#[test]
#[ignore = "needs a model file, named by AILDB_TEST_MODEL"]
fn a_model_file() {
    let model = std::env::var("AILDB_TEST_MODEL").expect("AILDB_TEST_MODEL names no model file");
    let texts = [
        "search_document: The cat sleeps on the warm windowsill.",
        "search_document: A kitten is napping in the sun by the window.",
        "search_document: The central bank raised interest rates by half a point.",
    ];
    let mut args = vec!["-m", model.as_str()];
    args.extend_from_slice(&texts);
    let r = embed(&args);
    assert_eq!(r.code, Some(0), "{}", r.err);
    let vectors: Vec<Vec<f64>> = r
        .out
        .lines()
        .map(|l| {
            let v: serde_json::Value = serde_json::from_str(l).unwrap();
            v["vector"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_f64().unwrap())
                .collect()
        })
        .collect();
    assert_eq!(vectors.len(), 3);
    let cosine = |a: &[f64], b: &[f64]| {
        let dot: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
        let len = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
        dot / (len(a) * len(b))
    };
    let (near, far) = (
        cosine(&vectors[0], &vectors[1]),
        cosine(&vectors[0], &vectors[2]),
    );
    assert!(
        near > far + 0.1,
        "the cats {near}, the cat and the bank {far}"
    );
    let again = embed(&args);
    assert_eq!(again.out, r.out);
    // a text embedded alone is, nearly, what it is among others
    for (i, text) in texts.iter().enumerate() {
        let alone = embed(&["-m", model.as_str(), text]);
        let v: serde_json::Value = serde_json::from_str(alone.out.trim()).unwrap();
        let v: Vec<f64> = v["vector"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_f64().unwrap())
            .collect();
        let same = cosine(&v, &vectors[i]);
        assert!(same > 0.9999, "the text {i} alone and among others {same}");
    }
    println!(
        "dimension {}, cats {near:.4}, cat and bank {far:.4}",
        vectors[0].len()
    );
}
