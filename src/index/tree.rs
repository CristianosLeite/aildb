//! The files of a directory that an index is made of (`docs/index.md`,
//! "Which files").

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::error::{Error, Result};

/// The file of the index of a directory, and the two that a writer
/// makes beside it.
pub const INDEX: &str = ".aildb";
const BESIDE: [&str; 3] = [".aildb", ".aildb.lock", ".aildb.tmp"];

/// A file of the directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Its path from the directory, with `/` between its names.
    pub path: String,
    pub bytes: u64,
    /// When it was last changed, in nanoseconds since 1970.
    pub modified: i128,
}

/// The files of `dir` and how many names were passed over because they
/// are no file of an index: a link, a name that is not UTF-8, a file
/// that went away.
pub struct Listed {
    pub entries: Vec<Entry>,
    pub passed_over: u64,
    /// Whether git listed them.
    pub git: bool,
}

/// The files of the directory, in the order of the bytes of their
/// paths: those that git lists if the directory is in a work tree of
/// git, tracked or not and not ignored, and otherwise every file below
/// it. A link is never followed and never taken.
pub fn list(dir: &Path) -> Result<Listed> {
    let (paths, git) = match git_paths(dir) {
        Some(paths) => (paths, true),
        None => {
            let mut paths = Vec::new();
            walk(dir, "", &mut paths)?;
            (paths, false)
        }
    };
    let mut passed_over = 0;
    let mut entries = Vec::with_capacity(paths.len());
    for path in paths {
        let Some(path) = path else {
            passed_over += 1;
            continue;
        };
        if BESIDE.contains(&path.as_str()) {
            continue;
        }
        // the file itself and every directory on the way to it: none
        // is a link
        match plain_file(dir, &path) {
            Some((bytes, modified)) => entries.push(Entry {
                path,
                bytes,
                modified,
            }),
            None => passed_over += 1,
        }
    }
    entries.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
    entries.dedup_by(|a, b| a.path == b.path);
    Ok(Listed {
        entries,
        passed_over,
        git,
    })
}

/// The length and the time of the file at `path` below `dir`, if it is
/// a regular file that no link leads to.
fn plain_file(dir: &Path, path: &str) -> Option<(u64, i128)> {
    let mut at = dir.to_path_buf();
    let names: Vec<&str> = path.split('/').collect();
    for (i, name) in names.iter().enumerate() {
        if name.is_empty() || *name == "." || *name == ".." {
            return None;
        }
        at.push(name);
        let meta = std::fs::symlink_metadata(&at).ok()?;
        let last = i + 1 == names.len();
        if last && meta.is_file() {
            return Some((meta.len(), modified(&meta)));
        }
        if last || !meta.is_dir() {
            return None;
        }
    }
    None
}

pub fn modified(meta: &std::fs::Metadata) -> i128 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos() as i128)
}

/// The paths that git lists for the directory, `None` for one that is
/// not UTF-8; nothing if git is not there or the directory is in no
/// work tree.
fn git_paths(dir: &Path) -> Option<Vec<Option<String>>> {
    let git = |args: &[&str]| {
        Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()
            .filter(|o| o.status.success())
    };
    let inside = git(&["rev-parse", "--is-inside-work-tree"])?;
    if inside.stdout.trim_ascii() != b"true" {
        return None;
    }
    let listed = git(&[
        "ls-files",
        "-z",
        "--cached",
        "--others",
        "--exclude-standard",
    ])?;
    Some(
        listed
            .stdout
            .split(|b| *b == 0)
            .filter(|p| !p.is_empty())
            .map(|p| String::from_utf8(p.to_vec()).ok())
            .collect(),
    )
}

/// Every file below `dir`, by its own walk: no link, and nothing of a
/// directory named `.git`.
fn walk(dir: &Path, prefix: &str, out: &mut Vec<Option<String>>) -> Result<()> {
    let at: PathBuf = match prefix.is_empty() {
        true => dir.to_path_buf(),
        false => dir.join(prefix),
    };
    let listing = std::fs::read_dir(&at)
        .map_err(|e| Error::io(format!("cannot list {}", at.display()), e))?;
    for item in listing {
        let item = item.map_err(|e| Error::io(format!("cannot list {}", at.display()), e))?;
        let Some(name) = item.file_name().to_str().map(str::to_string) else {
            out.push(None);
            continue;
        };
        let Ok(kind) = item.file_type() else {
            out.push(None);
            continue;
        };
        let path = match prefix.is_empty() {
            true => name.clone(),
            false => format!("{prefix}/{name}"),
        };
        if kind.is_dir() {
            if name != ".git" {
                walk(dir, &path, out)?;
            }
        } else if kind.is_file() {
            out.push(Some(path));
        } else {
            out.push(None);
        }
    }
    Ok(())
}
