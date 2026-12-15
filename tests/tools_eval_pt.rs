//! `tools/eval-pt.sh`, whose report is copied into
//! `docs/evaluation.md`: a run of which a step fails ends with the
//! status of that step and leaves the report of the run before it as
//! it is. A script is started, so the file is of Unix.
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
