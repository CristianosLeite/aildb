//! The example `answer`, whose verdicts are copied into
//! `docs/evaluation.md`: where the generator has no evidence, only an
//! answer that says that it does not know, and nothing else, is as
//! expected. The generator is a script that says the same to every
//! question, so the file is of Unix, and the engine is the one of the
//! tests, so it is compiled with the feature `fake-embedder`.
#![cfg(all(unix, feature = "fake-embedder"))]

mod common;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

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

/// `answer` with a generator that says `says` to every question.
fn answered(top: &Path, dir: &Path, questions: &str, says: &str) -> Output {
    let file = top.join("questions.tsv");
    std::fs::write(&file, questions).unwrap();
    let system = top.join("system.txt");
    std::fs::write(&system, "answer from the passages\n").unwrap();
    let said = top.join("said.txt");
    std::fs::write(&said, says).unwrap();
    let llama = top.join("llama");
    std::fs::write(&llama, format!("#!/bin/sh\ncat '{}'\n", said.display())).unwrap();
    std::fs::set_permissions(&llama, std::fs::Permissions::from_mode(0o755)).unwrap();
    Command::new(example("answer"))
        .arg(dir)
        .arg(&file)
        .arg(&system)
        .arg(&llama)
        .arg(top.join("no-generator.gguf"))
        .arg("1")
        .output()
        .unwrap()
}

#[test]
fn an_answer_that_says_more_than_that_it_does_not_know_is_none() {
    let top = tempfile::tempdir().unwrap();
    let dir = indexed(top.path());
    // a question that nothing answers, and one whose passage the
    // search cannot find: the generator has no evidence for either
    let questions = "none\twhat is the flow\t-\t0\t-\n\
                     answered\twhat is the term\tother.txt\t1\t90 days\n";

    for alone in ["NÃO SEI", "Não sei.\n", "  \"não sei\"  \n"] {
        let done = answered(top.path(), &dir, questions, alone);
        let printed = text(&done.stdout);
        assert_eq!(done.status.code(), Some(0), "{alone:?}: {printed}");
        assert!(printed.contains("questions 2, as expected 2;"), "{printed}");
    }
    for more in [
        "NÃO SEI, mas o prazo é 90 dias.",
        "NÃO SEI. O prazo é de 90 dias [doc.txt:1-1].",
        "O prazo é de 90 dias.",
    ] {
        let done = answered(top.path(), &dir, questions, more);
        let printed = text(&done.stdout);
        assert_eq!(done.status.code(), Some(1), "{more:?}: {printed}");
        assert!(printed.contains("questions 2, as expected 0;"), "{printed}");
        assert!(!printed.contains("  as expected"), "{printed}");
    }
}
