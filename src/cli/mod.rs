//! The commands. With `src/main.rs` this is all that prints and that
//! decides the exit status; `docs/usage.md` is what it follows.

mod check;
mod compact;

use std::io::Write;
use std::path::PathBuf;

use clap::{Parser, Subcommand};

use aildb::error::{Error, Result};
use aildb::status;

#[derive(Parser)]
#[command(name = "aildb", version, about = "A local vector database in one file")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check every byte of an index and say what it has
    Check {
        /// The file of the index
        file: PathBuf,
    },
    /// Write an index again without what was taken out of it
    Compact {
        /// The file of the index
        file: PathBuf,
    },
}

/// The command that `args` are, run: what it prints goes to `out`, and
/// the line of an error to `err`. The exit status is returned.
pub fn run(args: Vec<std::ffi::OsString>, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(e) => {
            // the help and the version are no errors, and clap says
            // which stream each text is for
            let code = if e.use_stderr() {
                let _ = write!(err, "{}", e.render());
                status::USAGE
            } else {
                match write!(out, "{}", e.render()) {
                    Ok(()) => status::OK,
                    Err(_) => status::IO,
                }
            };
            return code;
        }
    };
    let done = match cli.command {
        Command::Check { file } => check::run(&file, out),
        Command::Compact { file } => compact::run(&file, out),
    };
    match done.and_then(|()| flush(out)) {
        Ok(()) => status::OK,
        Err(e) => {
            let _ = writeln!(err, "aildb: {e}");
            e.status()
        }
    }
}

fn flush(out: &mut dyn Write) -> Result<()> {
    out.flush()
        .map_err(|e| Error::io("cannot write the output", e))
}

/// One line of JSON written to the output.
fn line(out: &mut dyn Write, value: &serde_json::Value) -> Result<()> {
    writeln!(out, "{value}").map_err(|e| Error::io("cannot write the output", e))
}
