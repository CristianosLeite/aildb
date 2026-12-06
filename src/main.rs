//! The entry point of the executable: it gives the arguments to the
//! command and ends the process with the status the command returned.
//! Without a command the executable opens its window, if it was built
//! with one.

mod cli;

use std::process::ExitCode;

fn main() -> ExitCode {
    #[allow(unused_mut)]
    let mut args: Vec<std::ffi::OsString> = std::env::args_os().collect();
    // started without a command, aildb opens its window
    #[cfg(feature = "gui")]
    if args.len() == 1 {
        args.push("gui".into());
    }
    let code = cli::run(args, &mut std::io::stdout().lock(), &mut std::io::stderr());
    ExitCode::from(code as u8)
}
