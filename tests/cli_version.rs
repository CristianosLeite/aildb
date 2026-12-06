//! The executable as it is started: its version and its usage error.

use std::process::Command;

#[test]
fn version() {
    let o = Command::new(env!("CARGO_BIN_EXE_aildb"))
        .arg("--version")
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(o.stdout).unwrap(),
        format!("aildb {}\n", env!("CARGO_PKG_VERSION"))
    );
    assert!(o.stderr.is_empty());
}

#[test]
fn unknown_command() {
    let o = Command::new(env!("CARGO_BIN_EXE_aildb"))
        .arg("nothing")
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2));
    assert!(o.stdout.is_empty());
    assert!(String::from_utf8(o.stderr).unwrap().starts_with("usage: "));
}

#[test]
fn no_argument_and_one_too_many() {
    for args in [&[][..], &["--version", "more"]] {
        let o = Command::new(env!("CARGO_BIN_EXE_aildb"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(2));
        assert!(o.stdout.is_empty());
        assert_eq!(
            String::from_utf8(o.stderr).unwrap(),
            "usage: aildb --version\n"
        );
    }
}
