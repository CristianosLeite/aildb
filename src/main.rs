//! The entry point of the executable: it reads the arguments, prints and
//! ends the process with a status of `aildb::status`.

use std::io::Write;
use std::process::ExitCode;

use aildb::status;

const USAGE: &str = "usage: aildb --version\n";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.as_slice() {
        [a] if a == "--version" => {
            match writeln!(std::io::stdout(), "aildb {}", env!("CARGO_PKG_VERSION")) {
                Ok(()) => status::OK,
                Err(_) => status::IO,
            }
        }
        _ => {
            let _ = std::io::stderr().write_all(USAGE.as_bytes());
            status::USAGE
        }
    };
    ExitCode::from(code as u8)
}
