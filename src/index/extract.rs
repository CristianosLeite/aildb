//! The readers of the files of a directory: each format has one, and
//! a run asks the one that is chosen for a file what it gives
//! (`docs/index.md`, "Which files").

use std::path::Path;

use super::chunk::{self, Chunk, Limits};

/// What a reader gives of a file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Extracted {
    /// The chunks of the file, in its order.
    pub chunks: Vec<Chunk>,
    /// The numbers of the parts of the file that the reader could not
    /// read, from 1 and in their order, where the format has parts
    /// that are read one by one: the pages of a PDF file.
    pub unread: Vec<u64>,
}

/// The reader of a format.
pub trait FileExtractor: Sync {
    /// The name of the format, as `pdf`.
    fn format(&self) -> &'static str;

    /// Whether the path names a file of the format, by its end.
    fn names(&self, path: &str) -> bool;

    /// Whether a file that begins with these bytes, its first `FIRST`
    /// or all it has, is one of the format.
    fn begins(&self, first: &[u8]) -> bool;

    /// Whether a file of the format is read whole into memory,
    /// whatever its length. One that is not is read in parts when it
    /// is long (`chunk::stream`).
    fn whole(&self) -> bool;

    /// What the bytes of a file give, or nothing for bytes that
    /// cannot be read as the format at all.
    fn extract(&self, bytes: &[u8], limits: Limits) -> Option<Extracted>;
}

/// The bytes of the beginning of a file that a reader is chosen by.
pub const FIRST: usize = 8;

/// A text: every file that no other reader is chosen for is read as
/// one, and gives nothing if it is none (`chunk::text`).
pub struct Text;

impl FileExtractor for Text {
    fn format(&self) -> &'static str {
        "text"
    }

    fn names(&self, _: &str) -> bool {
        true
    }

    fn begins(&self, _: &[u8]) -> bool {
        true
    }

    fn whole(&self) -> bool {
        false
    }

    fn extract(&self, bytes: &[u8], limits: Limits) -> Option<Extracted> {
        chunk::text(bytes).map(|text| Extracted {
            chunks: chunk::cut(text, limits),
            unread: Vec::new(),
        })
    }
}

/// A PDF file, read for the text of its pages (`chunk::pdf`).
pub struct Pdf;

impl FileExtractor for Pdf {
    fn format(&self) -> &'static str {
        "pdf"
    }

    fn names(&self, path: &str) -> bool {
        chunk::names_pdf(path)
    }

    fn begins(&self, first: &[u8]) -> bool {
        first.starts_with(chunk::PDF)
    }

    fn whole(&self) -> bool {
        true
    }

    fn extract(&self, bytes: &[u8], limits: Limits) -> Option<Extracted> {
        chunk::pdf(bytes, limits).map(|read| Extracted {
            chunks: read.chunks,
            unread: read.unread,
        })
    }
}

/// The readers of the formats that are no text, in the order they are
/// asked.
pub static READERS: [&dyn FileExtractor; 1] = [&Pdf];

/// The reader of a file: the one of the format that its path names
/// and its first bytes begin, and the one of a text for every other
/// file, also for one that is named as a format and does not begin as
/// it.
pub fn reader(path: &str, first: &[u8]) -> &'static dyn FileExtractor {
    READERS
        .iter()
        .copied()
        .find(|r| r.names(path) && r.begins(first))
        .unwrap_or(&Text)
}

/// Whether the path names a file of a format that is no text, by its
/// end: only such a file is opened for its first bytes before it is
/// read.
pub fn named(path: &str) -> bool {
    READERS.iter().any(|r| r.names(path))
}

/// The first bytes of a file, as many as `FIRST` or all it has. One
/// that cannot be read has none: whoever reads it next finds why.
pub fn first(file: &Path) -> Vec<u8> {
    use std::io::Read;
    let mut bytes = Vec::with_capacity(FIRST);
    match std::fs::File::open(file) {
        Ok(f) => match f.take(FIRST as u64).read_to_end(&mut bytes) {
            Ok(_) => bytes,
            Err(_) => Vec::new(),
        },
        Err(_) => Vec::new(),
    }
}

/// What a file gives: what the reader that is chosen for it gives,
/// and what the reader of a text gives of a file that the chosen one
/// cannot read as its format at all.
pub fn extract(path: &str, bytes: &[u8], limits: Limits) -> Option<Extracted> {
    let chosen = reader(path, &bytes[..bytes.len().min(FIRST)]);
    chosen
        .extract(bytes, limits)
        .or_else(|| match chosen.format() == Text.format() {
            true => None,
            false => Text.extract(bytes, limits),
        })
}
