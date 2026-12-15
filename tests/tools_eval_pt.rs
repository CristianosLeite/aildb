//! `tools/eval-pt.sh`, whose report is copied into
//! `docs/evaluation.md`: a run of which a step fails ends with the
//! status of that step and leaves the report of the run before it as
//! it is, and no run takes away or writes over what it did not make,
//! the model that it is given among it. A script is started, so the
//! file is of Unix.
#![cfg(unix)]

use std::path::Path;
use std::process::Command;

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn a_run_of_eval_pt_that_fails_leaves_the_report_before_it() {
    let top = tempfile::tempdir().unwrap();
    let out = top.path().join("out");
    std::fs::create_dir(&out).unwrap();
    // a file that is no model
    let model = top.path().join("bad.gguf");
    std::fs::write(&model, b"").unwrap();
    let report = out.join("bad.gguf.txt");
    std::fs::write(&report, "the report of a run before\n").unwrap();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/eval-pt.sh");
    let done = Command::new("sh")
        .arg(&script)
        .arg(&model)
        .env("OUT", &out)
        .env(
            "BIN",
            Path::new(env!("CARGO_BIN_EXE_aildb")).parent().unwrap(),
        )
        .output()
        .unwrap();
    let said = text(&done.stderr);
    // the status is that of the step that failed, the index
    assert!(
        matches!(done.status.code(), Some(3 | 7)),
        "{:?}: {said}",
        done.status
    );
    assert!(said.contains("aildb:"), "{said}");
    assert!(!said.contains("at the median"), "{said}");
    assert_eq!(
        std::fs::read_to_string(&report).unwrap(),
        "the report of a run before\n"
    );
    assert!(!out.join("bad.gguf.txt.part").exists());
}

/// What a directory has: each path below it, and the bytes of a file.
fn tree(top: &Path) -> Vec<(String, Option<Vec<u8>>)> {
    let mut all = Vec::new();
    let mut left = vec![top.to_path_buf()];
    while let Some(dir) = left.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.strip_prefix(top).unwrap().display().to_string();
            if path.is_dir() {
                all.push((name, None));
                left.push(path);
            } else {
                all.push((name, Some(std::fs::read(&path).unwrap())));
            }
        }
    }
    all.sort();
    all
}

#[test]
fn a_run_of_eval_pt_leaves_the_model_and_what_has_its_name() {
    // the model is in the directory of the reports, where the run
    // once made a directory by the name of the model: the file is
    // read and stays, with its bytes, also when the index fails
    let top = tempfile::tempdir().unwrap();
    let out = top.path().join("out");
    std::fs::create_dir(&out).unwrap();
    let model = out.join("sample.gguf");
    std::fs::write(&model, b"no model, and not to be lost").unwrap();
    let before = tree(&out);
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/eval-pt.sh");
    let run = |model: &Path| {
        Command::new("sh")
            .arg(&script)
            .arg(model)
            .env("OUT", &out)
            .env(
                "BIN",
                Path::new(env!("CARGO_BIN_EXE_aildb")).parent().unwrap(),
            )
            .output()
            .unwrap()
    };
    let done = run(&model);
    assert!(
        matches!(done.status.code(), Some(3 | 7)),
        "{:?}: {}",
        done.status,
        text(&done.stderr)
    );
    assert_eq!(tree(&out), before);

    // a directory of someone else by the name of a model that is
    // elsewhere stays as it is too
    let elsewhere = top.path().join("other.gguf");
    std::fs::write(&elsewhere, b"").unwrap();
    std::fs::create_dir(out.join("other.gguf")).unwrap();
    std::fs::write(out.join("other.gguf/kept.txt"), b"kept").unwrap();
    let before = tree(&out);
    let done = run(&elsewhere);
    assert!(
        matches!(done.status.code(), Some(3 | 7)),
        "{:?}",
        done.status
    );
    assert_eq!(tree(&out), before);

    // and where the report would be is a directory, nothing is done
    std::fs::create_dir(out.join("other.gguf.txt")).unwrap();
    let before = tree(&out);
    let done = run(&elsewhere);
    assert_eq!(done.status.code(), Some(2), "{}", text(&done.stderr));
    assert!(text(&done.stderr).contains("is no file of a report"));
    assert_eq!(tree(&out), before);
}
