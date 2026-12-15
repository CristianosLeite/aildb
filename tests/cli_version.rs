//! The executable as it is started: its version, its help and what is
//! no command.

mod common;

use common::aildb;

#[test]
fn version() {
    for flag in ["--version", "-V"] {
        let r = aildb(&[flag.as_ref()]);
        assert_eq!(r.code, Some(0));
        assert_eq!(r.out, format!("aildb {}\n", env!("CARGO_PKG_VERSION")));
        assert_eq!(r.err, "");
        // the library says the same version to a program that has it
        assert_eq!(r.out, format!("aildb {}\n", ::aildb::VERSION));
    }
}

#[test]
fn help_names_the_commands() {
    let r = aildb(&["--help".as_ref()]);
    assert_eq!(r.code, Some(0));
    assert_eq!(r.err, "");
    for command in ["check", "compact"] {
        assert!(
            r.out.lines().any(|l| l.trim_start().starts_with(command)),
            "{command} is not in the help"
        );
    }
}

#[test]
fn what_is_no_command_is_a_usage_error() {
    // the window is another program, aildb-desktop: nothing is opened
    // by `gui` or by no command at all
    let cases: [&[&str]; 5] = [
        &[],
        &["gui"],
        &["nothing"],
        &["check"],
        &["check", "a", "b"],
    ];
    for args in cases {
        let args: Vec<&std::ffi::OsStr> = args.iter().map(|a| a.as_ref()).collect();
        let r = aildb(&args);
        assert_eq!(r.code, Some(2), "{args:?}");
        assert_eq!(r.out, "");
        assert!(r.err.contains("Usage: aildb"), "{}", r.err);
    }
}
