//! aildb, a local vector database in one file.
//!
//! The library is what the executable is made of and what a program that
//! names aildb as a dependency calls. Nothing here prints or ends the
//! process: an error is returned, and only `src/main.rs` and `src/cli`
//! turn one into a line and an exit status.

pub mod build;
pub mod embed;
pub mod error;
pub mod format;
#[cfg(feature = "gui")]
pub mod gui;
pub mod hook;
pub mod index;
pub mod mcp;
pub mod search;
pub mod status;
pub mod store;
