//! `aildb original FILE PATH -o OUTPUT`.

use std::io::Write;
use std::path::Path;

use serde_json::json;
use sha2::{Digest, Sha256};

use aildb::error::{Error, Result};
use aildb::index::{Original, index_path, original};
use aildb::store::Index;

pub fn run(file: &Path, path: &str, output: &Path, out: &mut dyn Write) -> Result<()> {
    let file = match file.is_dir() {
        true => index_path(file),
        false => file.to_path_buf(),
    };
    let index = Index::open(&file)?;
    let bytes = match original(&index, path)? {
        Original::Kept(bytes) => bytes,
        Original::NotKept(why) => {
            return Err(Error::invalid(format!(
                "{} keeps no original of {path}: {why}",
                file.display()
            )));
        }
    };
    // the index is mapped, and a file that is written over it would
    // be read as it is written
    if is_index(&file, output) {
        return Err(Error::Usage(format!(
            "{} is the index, and no file to write an original to",
            output.display()
        )));
    }
    std::fs::write(output, bytes)
        .map_err(|e| Error::io(format!("cannot write {}", output.display()), e))?;
    let sum: String = Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    super::line(
        out,
        &json!({
            "path": path,
            "bytes": bytes.len(),
            "sha256": sum,
        }),
    )
}

/// Whether `output` is the file `index`, under whatever name: the
/// same file of the same volume, as the system says it, and not the
/// same path, since a file has as many paths as it has hard links.
/// How a system says it is the crate `same-file`'s to know. Only a
/// regular file is asked, which is all an index is, so that nothing
/// else is opened to be looked at.
fn is_index(index: &Path, output: &Path) -> bool {
    std::fs::metadata(output).is_ok_and(|m| m.is_file())
        && same_file::is_same_file(index, output).unwrap_or(false)
}
