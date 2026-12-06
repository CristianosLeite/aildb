//! The entry point of the executable: it reads the arguments, prints and
//! ends the process with a status of `aildb::status`.

use std::io::Write;
use std::process::ExitCode;

use aildb::status;

const USAGE: &str = "usage: aildb --version\n";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = run(&args, &mut std::io::stdout(), &mut std::io::stderr());
    ExitCode::from(code as u8)
}

fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    match args {
        [a] if a == "--version" => {
            if writeln!(out, "aildb {}", env!("CARGO_PKG_VERSION")).is_err() {
                return status::IO;
            }
            status::OK
        }
        _ => {
            let _ = err.write_all(USAGE.as_bytes());
            status::USAGE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(args: &[&str]) -> (i32, String, String) {
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(&args, &mut out, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    #[test]
    fn version_is_that_of_the_package() {
        let (code, out, err) = call(&["--version"]);
        assert_eq!(code, status::OK);
        assert_eq!(out, format!("aildb {}\n", env!("CARGO_PKG_VERSION")));
        assert_eq!(err, "");
    }

    #[test]
    fn anything_else_is_a_usage_error() {
        for args in [&[][..], &["nothing"], &["--version", "more"]] {
            let (code, out, err) = call(args);
            assert_eq!(code, status::USAGE);
            assert_eq!(out, "");
            assert_eq!(err, USAGE);
        }
    }
}
