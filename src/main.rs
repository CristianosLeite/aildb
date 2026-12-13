//! The entry point of the executable: it gives the arguments to the
//! command and ends the process with the status the command returned.

mod cli;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<std::ffi::OsString> = std::env::args_os().collect();
    let code = cli::run(args, &mut std::io::stdout().lock(), &mut std::io::stderr());
    ExitCode::from(code as u8)
}
