//! What the bytes of an index are, by the kind of their part:
//! `cargo run --release --example parts -- INDEX [DATA]`.
//!
//! `INDEX` is the file of an index, or a directory that was indexed.
//! For each kind of part the bytes that the segments of the root in
//! use have of it are printed, and the bytes of the file. With `DATA`
//! the data of every record that was not taken out are written to
//! that file one after another, as `tools/parts.sh` compresses them.

use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use aildb::error::{Error, Result};
use aildb::format::segment::PartKind;
use aildb::index::index_path;
use aildb::store::Index;

fn run(index: &Path, data: Option<&Path>) -> Result<()> {
    let path = match index.is_dir() {
        true => index_path(index),
        false => index.to_path_buf(),
    };
    let index = Index::open(&path)?;
    let kinds = [
        (PartKind::Vectors, "vectors"),
        (PartKind::Records, "records"),
        (PartKind::Data, "data"),
        (PartKind::Integers, "integers"),
        (PartKind::Groups, "groups"),
    ];
    let mut parts = 0u64;
    for (kind, name) in kinds {
        let bytes: u64 = index
            .segments()
            .iter()
            .filter_map(|s| s.head.part(kind))
            .map(|p| p.len)
            .sum();
        parts += bytes;
        println!("{name} {bytes}");
    }
    let file = index.end() + index.tail();
    println!("other {}", file - parts);
    println!("file {file}");
    println!(
        "records {}, segments {}",
        index.root().live(),
        index.segments().len()
    );
    let Some(out) = data else {
        return Ok(());
    };
    let failed = |e| Error::io(format!("cannot write {}", out.display()), e);
    let mut to = std::io::BufWriter::new(std::fs::File::create(out).map_err(failed)?);
    let mut texts = 0u64;
    for s in index.segments() {
        let Some(blobs) = index.data(s)? else {
            continue;
        };
        for (first, count) in s.live_ranges() {
            for i in first..first + count {
                let text = blobs.get(i as usize)?;
                texts += text.len() as u64;
                to.write_all(text).map_err(failed)?;
            }
        }
    }
    to.flush().map_err(failed)?;
    println!("data of the records {texts}");
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (index, data) = match &args[..] {
        [index] => (index, None),
        [index, data] => (index, Some(Path::new(data))),
        _ => {
            eprintln!("usage: parts INDEX [DATA]");
            return ExitCode::from(2);
        }
    };
    match run(Path::new(index), data) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("parts: {e}");
            ExitCode::from(e.status() as u8)
        }
    }
}
