//! `tools/eval-pt.sh`, whose report is copied into
//! `docs/evaluation.md`: a run of which a step fails ends with the
//! status of that step and leaves the report of the run before it as
//! it is, and no run takes away or writes over what it did not make,
//! the model that it is given among it; and two runs of one model at
//! a time each write a report of their own. A script is started, so
//! the file is of Unix.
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

/// A directory of commands in the place of those of the engine, for
/// `BIN`: an `aildb` and an `examples/eval` that print the name of
/// their run, `RUN`. The index waits for as long as the file `HOLD`
/// is there, after it made the file `STARTED`, and fails with 3 if
/// `FAIL` is set.
fn stubs(top: &Path) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let bin = top.join("bin");
    std::fs::create_dir_all(bin.join("examples")).unwrap();
    let program = |path: &Path, text: &str| {
        std::fs::write(path, text).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    program(
        &bin.join("aildb"),
        "#!/bin/sh\n\
         [ \"$1\" = index ] || exit 0\n\
         echo \"index $RUN\"\n\
         [ -z \"${STARTED-}\" ] || : > \"$STARTED\"\n\
         while [ -n \"${HOLD-}\" ] && [ -e \"$HOLD\" ]; do sleep 0.02; done\n\
         [ -z \"${FAIL-}\" ] || { echo \"aildb: $RUN fails\" >&2; exit 3; }\n",
    );
    program(
        &bin.join("examples/eval"),
        "#!/bin/sh\necho \"evaluated $RUN\"\n",
    );
    bin
}

#[test]
fn two_runs_of_eval_pt_at_a_time_write_a_report_each() {
    let top = tempfile::tempdir().unwrap();
    let bin = stubs(top.path());
    let out = top.path().join("out");
    std::fs::create_dir(&out).unwrap();
    let model = top.path().join("m.gguf");
    std::fs::write(&model, b"a model, as far as the commands of a test go").unwrap();
    let report = out.join("m.gguf.txt");
    // a file by the name that a report had while it was written, of
    // someone else: no run writes it or takes it away
    let part = out.join("m.gguf.txt.part");
    std::fs::write(&part, b"of someone else").unwrap();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/eval-pt.sh");
    let run = |name: &str| {
        let mut command = Command::new("sh");
        command
            .arg(&script)
            .arg(&model)
            .env("OUT", &out)
            .env("BIN", &bin)
            .env("RUN", name);
        command
    };
    // a run that is held within its index, once it has begun it
    let held = |name: &str| {
        let hold = top.path().join(format!("{name}.hold"));
        let started = top.path().join(format!("{name}.started"));
        std::fs::write(&hold, b"").unwrap();
        let child = run(name)
            .env("HOLD", &hold)
            .env("STARTED", &started)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let began = std::time::Instant::now();
        while !started.exists() {
            assert!(began.elapsed().as_secs() < 30, "{name} did not begin");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        (child, hold)
    };
    let whole = |name: &str| {
        let text = std::fs::read_to_string(&report).unwrap();
        assert!(text.contains(&format!("index {name}\n")), "{name}: {text}");
        assert!(
            text.contains(&format!("evaluated {name}\n")),
            "{name}: {text}"
        );
        assert_eq!(text.matches("index ").count(), 1, "{text}");
        assert_eq!(text.matches("evaluated ").count(), 1, "{text}");
        assert!(text.contains("at the median"), "{text}");
    };

    // one run is held, and another is made from its start to its end:
    // the report is the one of the second, all of it
    let (first, hold) = held("run-a");
    let done = run("run-b").output().unwrap();
    assert_eq!(done.status.code(), Some(0), "{}", text(&done.stderr));
    whole("run-b");
    // the first goes on: it writes its own report, and nothing into
    // the one that was there meanwhile
    std::fs::remove_file(&hold).unwrap();
    let done = first.wait_with_output().unwrap();
    assert_eq!(done.status.code(), Some(0), "{}", text(&done.stderr));
    whole("run-a");

    // one run is held, and another fails: the first still writes its
    // report, and until then the one before it is as it was
    let (first, hold) = held("run-c");
    let done = run("run-d").env("FAIL", "1").output().unwrap();
    assert_eq!(done.status.code(), Some(3), "{}", text(&done.stderr));
    assert!(text(&done.stderr).contains("index run-d"));
    whole("run-a");
    std::fs::remove_file(&hold).unwrap();
    let done = first.wait_with_output().unwrap();
    assert_eq!(done.status.code(), Some(0), "{}", text(&done.stderr));
    whole("run-c");

    // and what the directory has is the model's report, the file of
    // someone else, and no directory of a run
    assert_eq!(std::fs::read(&part).unwrap(), b"of someone else");
    let mut left: Vec<String> = std::fs::read_dir(&out)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    left.sort();
    assert_eq!(left, ["m.gguf.txt", "m.gguf.txt.part"]);
}

#[test]
fn a_link_where_the_report_of_eval_pt_would_be_is_left() {
    // a link to a file that is there, and one to nothing: neither is
    // followed and neither is replaced, though the run would be whole
    let top = tempfile::tempdir().unwrap();
    let bin = stubs(top.path());
    let out = top.path().join("out");
    std::fs::create_dir(&out).unwrap();
    let model = top.path().join("m.gguf");
    std::fs::write(&model, b"a model, as far as the commands of a test go").unwrap();
    let report = out.join("m.gguf.txt");
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/eval-pt.sh");
    std::fs::write(top.path().join("there"), b"of someone else").unwrap();
    for to in ["../there", "../absent"] {
        std::os::unix::fs::symlink(to, &report).unwrap();
        let done = Command::new("sh")
            .arg(&script)
            .arg(&model)
            .env("OUT", &out)
            .env("BIN", &bin)
            .env("RUN", "run")
            .output()
            .unwrap();
        assert_eq!(done.status.code(), Some(2), "{to}: {}", text(&done.stderr));
        assert!(text(&done.stderr).contains("is no file of a report"));
        assert_eq!(std::fs::read_link(&report).unwrap(), Path::new(to));
        assert_eq!(std::fs::read_dir(&out).unwrap().count(), 1, "{to}");
        std::fs::remove_file(&report).unwrap();
    }
    assert_eq!(
        std::fs::read(top.path().join("there")).unwrap(),
        b"of someone else"
    );
    assert!(!top.path().join("absent").exists());
}
