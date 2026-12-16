//! `aildb original FILE PATH -o OUTPUT`.

use std::io::Write;
use std::path::{Path, PathBuf};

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
    let same = is_index(&file, output).map_err(|e| {
        Error::io(
            format!("cannot tell whether {} is the index", output.display()),
            e,
        )
    })?;
    if same {
        return Err(Error::Usage(format!(
            "{} is the index, and no file to write an original to",
            output.display()
        )));
    }
    write(output, bytes).map_err(|e| Error::io(format!("cannot write {}", output.display()), e))?;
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
///
/// A path that names no file is not the index. Of a file that is
/// there the answer is the system's or an error, and never a guess:
/// the crate opens the two to ask, and a system that refuses to
/// open one, as a process that has every file open it may have,
/// has not said that they are two.
fn is_index(index: &Path, output: &Path) -> std::io::Result<bool> {
    match std::fs::metadata(output) {
        Ok(m) if m.is_file() => same_file::is_same_file(index, output),
        Ok(_) => Ok(false),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

/// `bytes` as the file `output`, whole or not at all: they are
/// written to a new file beside it, which takes its name when every
/// byte is written and synced, and is removed if one is not. So a
/// write that fails leaves the file that was there as it was, and
/// none where none was.
///
/// What is there and is no regular file, a pipe or a device, is
/// written where it is: it keeps nothing that a write could spoil,
/// and a file is not to take its place. A symbolic link is followed,
/// as a write to its path would follow it: the new file is beside
/// the file it names, and the link stays.
fn write(output: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let there = std::fs::metadata(output).ok();
    let link = std::fs::symlink_metadata(output).is_ok_and(|m| m.file_type().is_symlink());
    let place = match (&there, link) {
        (Some(m), _) if !m.is_file() => return std::fs::write(output, bytes),
        (Some(_), true) => output.canonicalize()?,
        // a link that names no file is written through, for the
        // file it names to be made
        (None, true) => return std::fs::write(output, bytes),
        (_, false) => output.to_path_buf(),
    };
    let dir = match place.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    };
    let (temporary, mut file) = temporary(dir)?;
    let written = file
        .write_all(bytes)
        .and_then(|()| {
            // the file that was there gives its mode to the one that
            // takes its place, where the system has one to give: a
            // system that refuses has the mode of a new file
            if let Some(m) = &there {
                let _ = file.set_permissions(m.permissions());
            }
            file.sync_all()
        })
        .and_then(|()| {
            drop(file);
            std::fs::rename(&temporary, &place)
        });
    if written.is_err() {
        // nothing more can be done for a file that is not removed
        let _ = std::fs::remove_file(&temporary);
    }
    written
}

/// A new file of `dir` under a name that no file of it has, open to
/// be written: the name has the number of the process, and a number
/// that is counted up while a file of the name is there.
fn temporary(dir: &Path) -> std::io::Result<(PathBuf, std::fs::File)> {
    let mut n = 0u32;
    loop {
        let path = dir.join(format!(".aildb-original.{}.{n}.tmp", std::process::id()));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => return Ok((path, file)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && n < u32::MAX => n += 1,
            Err(e) => return Err(e),
        }
    }
}
