//! The exit statuses of the command, `docs/usage.md`.

/// The command did what it was asked.
pub const OK: i32 = 0;
/// The arguments are not those of a command.
pub const USAGE: i32 = 2;
/// A file of aildb or an input is not valid.
pub const INVALID: i32 = 3;
/// The system refused a read, a write or another call.
pub const IO: i32 = 4;
/// Another process is writing the same file.
pub const BUSY: i32 = 5;
/// The file was written and its durability could not be confirmed.
pub const UNCONFIRMED: i32 = 6;
/// The embedding engine failed.
pub const EMBEDDING: i32 = 7;
