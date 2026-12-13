//! `aildb mcp`.

use std::io::Write;

use aildb::embed::Options;
use aildb::error::Result;
use aildb::mcp::{Server, Target};

pub fn run(target: Target, engine: Options, out: &mut dyn Write) -> Result<()> {
    let mut server = Server::new(target, engine)?;
    server.serve(&mut std::io::stdin().lock(), out)
}
