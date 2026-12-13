//! What the reader of an index takes of the PDF files of a directory,
//! beside what another reader takes of them:
//! `cargo run --release --example pdfs -- DIRECTORY`.
//!
//! Every file under `DIRECTORY` whose name ends with `.pdf` is cut as
//! `aildb index` cuts it and counted by what came of it: chunks, no
//! chunk though it was read, not read, no PDF file by its first
//! bytes, or more bytes than a run takes. Each is then given to
//! `pdftotext` of poppler, and the files of which that reader has a
//! text are counted beside, with the characters that are no white
//! space which each of the two gave; a file it takes more than 30
//! seconds for has none. A file that was not read is given to the
//! crate of the reader once more, and the files are counted by how it
//! ended, an error or the message of a panic. No name of a file is
//! printed.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{Duration, Instant};

use aildb::index::chunk::{Limits, MAX_PDF, names_pdf, pdf};

/// The files under `dir` that are named as PDF files; a link is not
/// followed.
fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if kind.is_dir() {
            walk(&path, out);
        } else if kind.is_file() && path.to_str().is_some_and(names_pdf) {
            out.push(path);
        }
    }
}

fn marks(text: &str) -> u64 {
    text.chars().filter(|c| !c.is_whitespace()).count() as u64
}

/// The characters that are no white space of what `pdftotext` gives
/// for the file, or nothing if it gave no text, failed, or took more
/// than `SECONDS`: it is ended then.
fn other(path: &Path) -> Option<u64> {
    let out = std::env::temp_dir().join(format!("aildb-pdfs-{}.txt", std::process::id()));
    let mut child = Command::new("pdftotext")
        .arg("-q")
        .arg(path)
        .arg(&out)
        .spawn()
        .ok()?;
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if started.elapsed().as_secs() < SECONDS => {
                std::thread::sleep(Duration::from_millis(5));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let text = std::fs::read(&out);
    let _ = std::fs::remove_file(&out);
    match status {
        Some(s) if s.success() => {
            Some(marks(&String::from_utf8_lossy(&text.ok()?))).filter(|n| *n >= TEXT)
        }
        _ => None,
    }
}

/// How long the other reader is given for a file.
const SECONDS: u64 = 30;

/// A file has a text when a reader gave this many characters of it
/// that are no white space.
const TEXT: u64 = 16;

/// How the crate of the reader ends on a file that was not read: its
/// error, or the message of its panic, cut at 48 characters.
fn why(bytes: &[u8]) -> String {
    let read = || pdf_extract::extract_text_from_mem_by_pages(bytes).map(|_| ());
    let said = match std::panic::catch_unwind(read) {
        Ok(Ok(())) => "read".to_string(),
        Ok(Err(error)) => format!("error: {error}"),
        Err(panic) => {
            let message = panic
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| panic.downcast_ref::<&str>().copied())
                .unwrap_or("no message");
            format!("panic: {message}")
        }
    };
    said.chars()
        .take(48)
        .map(|c| if c == '|' || c.is_control() { ' ' } else { c })
        .collect()
}

#[derive(Default)]
struct Class {
    files: u64,
    /// Of them, those of which the other reader has a text.
    other: u64,
    /// The characters this reader gave, and the other.
    marks: u64,
    other_marks: u64,
}

fn main() -> ExitCode {
    let Some(dir) = std::env::args_os().nth(1) else {
        eprintln!("usage: pdfs DIRECTORY");
        return ExitCode::from(2);
    };
    let mut files = Vec::new();
    walk(Path::new(&dir), &mut files);
    files.sort();
    let names = [
        "chunks",
        "read, no chunk",
        "not read",
        "no PDF file",
        "too large",
    ];
    let mut classes: [Class; 5] = Default::default();
    let (mut pages, mut chunks) = (0u64, 0u64);
    let mut ends: BTreeMap<String, Class> = BTreeMap::new();
    // a panic of the reader is counted, not printed
    std::panic::set_hook(Box::new(|_| {}));
    for (i, path) in files.iter().enumerate() {
        eprint!("\r{} of {}", i + 1, files.len());
        let Ok(meta) = std::fs::metadata(path) else {
            continue;
        };
        let mut end = None;
        let (class, mine) = if meta.len() > MAX_PDF {
            (4, 0)
        } else {
            let Ok(bytes) = std::fs::read(path) else {
                continue;
            };
            if !bytes.starts_with(b"%PDF-") {
                (3, 0)
            } else {
                match pdf(&bytes, Limits::default()) {
                    None => {
                        end = Some(why(&bytes));
                        (2, 0)
                    }
                    Some(cut) if cut.is_empty() => (1, 0),
                    Some(cut) => {
                        chunks += cut.len() as u64;
                        let mut of: Vec<usize> = cut.iter().map(|c| c.start).collect();
                        of.dedup();
                        pages += of.len() as u64;
                        (0, cut.iter().map(|c| marks(&c.text)).sum())
                    }
                }
            }
        };
        let theirs = other(path);
        let c = &mut classes[class];
        c.files += 1;
        c.other += u64::from(theirs.is_some());
        c.marks += mine;
        c.other_marks += theirs.unwrap_or(0);
        if let Some(end) = end {
            let c = ends.entry(end).or_default();
            c.files += 1;
            c.other += u64::from(theirs.is_some());
            c.other_marks += theirs.unwrap_or(0);
        }
    }
    eprintln!();
    println!("{} files named as PDF files", files.len());
    println!();
    println!("| what came of a file | files | pdftotext has a text | characters | of pdftotext |");
    println!("|---|---|---|---|---|");
    for (name, c) in names.iter().zip(&classes) {
        println!(
            "| {name} | {} | {} | {} | {} |",
            c.files, c.other, c.marks, c.other_marks
        );
    }
    println!();
    println!("{chunks} chunks of {pages} pages");
    println!();
    println!(
        "| how the reader ended on a file not read | files | pdftotext has a text | of pdftotext |"
    );
    println!("|---|---|---|---|");
    for (end, c) in &ends {
        println!("| {end} | {} | {} | {} |", c.files, c.other, c.other_marks);
    }
    ExitCode::SUCCESS
}
