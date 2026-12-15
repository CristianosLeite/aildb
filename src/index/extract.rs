//! The readers of the files of a directory: each format has one, and
//! a run asks the one that is chosen for a file what it gives
//! (`docs/index.md`, "Which files").

use std::collections::BTreeMap;
use std::path::Path;

use super::chunk::{self, Chunk, Limits};
use super::docx;
use super::xlsx;

/// Where a chunk is in its file, for a format whose chunks are not
/// lines of a text or a page: what a record of the chunk says of it
/// beside `start` and `end`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// Rows of a sheet of a workbook: the name of the sheet and the
    /// range of the cells as Excel writes it, `A2:F40`. `start` and
    /// `end` of the chunk are its first and its last row.
    Cells { sheet: String, cells: String },
    /// Blocks of a document of Word, which are numbered from 1 in
    /// their order, a heading, a paragraph and a table each one:
    /// `start` and `end` of the chunk are its first and its last
    /// block. `heading` is the heading the blocks are under, empty
    /// where they are under none, and `table` says of a chunk that
    /// is rows of a table the number of the table among those of
    /// the document, from 1, and its first and its last row, from 1.
    Blocks {
        heading: String,
        table: Option<(u64, u32, u32)>,
    },
}

/// What a reader gives of a file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Extracted {
    /// The format of the reader that gave it, as `pdf`; `text` for a
    /// file that was read as a text.
    pub format: &'static str,
    /// The chunks of the file, in its order.
    pub chunks: Vec<Chunk>,
    /// The place of each chunk, as many as the chunks, for a format
    /// that has places; none for a text and a PDF file, whose chunks
    /// say their lines and their page.
    pub places: Vec<Place>,
    /// The numbers of the parts of the file that the reader could not
    /// read, from 1 and in their order, where the format has parts
    /// that are read one by one: the pages of a PDF file.
    pub unread: Vec<u64>,
}

/// The reader of a format.
pub trait FileExtractor: Sync {
    /// The name of the format, as `pdf`.
    fn format(&self) -> &'static str;

    /// The number of what the reader gives: a reader that gives other
    /// chunks of the same bytes than it did has a greater one, and a
    /// run then reads again the files that the format names, once
    /// (`docs/index.md`, "An index of another version").
    fn version(&self) -> u64 {
        1
    }

    /// Whether the path names a file of the format, by its end.
    fn names(&self, path: &str) -> bool;

    /// Whether a file that begins with these bytes, its first `FIRST`
    /// or all it has, is one of the format.
    fn begins(&self, first: &[u8]) -> bool;

    /// Whether these bytes, the whole of a file that is named and
    /// begins as the format, are of it, where the first bytes say too
    /// little: a ZIP package is asked for the part that makes it a
    /// workbook or a document.
    fn holds(&self, _bytes: &[u8]) -> bool {
        true
    }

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
            format: self.format(),
            chunks: chunk::cut(text, limits),
            ..Extracted::default()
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
        ends(path, &[".pdf"])
    }

    fn begins(&self, first: &[u8]) -> bool {
        first.starts_with(chunk::PDF)
    }

    fn whole(&self) -> bool {
        true
    }

    fn extract(&self, bytes: &[u8], limits: Limits) -> Option<Extracted> {
        chunk::pdf(bytes, limits).map(|read| Extracted {
            format: self.format(),
            chunks: read.chunks,
            unread: read.unread,
            ..Extracted::default()
        })
    }
}

/// Whether the path ends with one of these, in either case.
fn ends(path: &str, ends: &[&str]) -> bool {
    let path = path.as_bytes();
    ends.iter().any(|end| {
        path.len() >= end.len()
            && path[path.len() - end.len()..].eq_ignore_ascii_case(end.as_bytes())
    })
}

/// The bytes a PNG file begins with.
pub const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
/// The bytes a JPEG file begins with.
pub const JPEG: &[u8] = b"\xff\xd8\xff";
/// The bytes a ZIP package begins with, as those of Word and Excel.
pub const ZIP: &[u8] = b"PK\x03\x04";

/// A picture of PNG. Its reader gives nothing yet: the picture is to
/// be given to a model that embeds one (`docs/TODO.md`, step 6).
pub struct Png;

impl FileExtractor for Png {
    fn format(&self) -> &'static str {
        "png"
    }

    fn names(&self, path: &str) -> bool {
        ends(path, &[".png"])
    }

    fn begins(&self, first: &[u8]) -> bool {
        first.starts_with(PNG)
    }

    fn whole(&self) -> bool {
        true
    }

    fn extract(&self, _: &[u8], _: Limits) -> Option<Extracted> {
        Some(Extracted {
            format: self.format(),
            ..Extracted::default()
        })
    }
}

/// A picture of JPEG, as one of PNG is.
pub struct Jpeg;

impl FileExtractor for Jpeg {
    fn format(&self) -> &'static str {
        "jpeg"
    }

    fn names(&self, path: &str) -> bool {
        ends(path, &[".jpg", ".jpeg"])
    }

    fn begins(&self, first: &[u8]) -> bool {
        first.starts_with(JPEG)
    }

    fn whole(&self) -> bool {
        true
    }

    fn extract(&self, _: &[u8], _: Limits) -> Option<Extracted> {
        Some(Extracted {
            format: self.format(),
            ..Extracted::default()
        })
    }
}

/// What a ZIP package of Word or of Excel is, by the part it has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Package {
    /// It has `xl/workbook.xml`: a workbook of Excel.
    Workbook,
    /// It has `word/document.xml`: a document of Word.
    Document,
    /// It has neither.
    Other,
}

/// What the ZIP package of these bytes is, or nothing for bytes that
/// are no ZIP package that can be opened. Only the list of its parts
/// is read. A package that has both parts is a workbook.
pub fn package(bytes: &[u8]) -> Option<Package> {
    let archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).ok()?;
    let has = |name: &str| archive.index_for_name(name).is_some();
    Some(if has("xl/workbook.xml") {
        Package::Workbook
    } else if has("word/document.xml") {
        Package::Document
    } else {
        Package::Other
    })
}

/// The ends of the names of the two packages: which of the two a
/// file is, is what its parts say, and not which of these it has.
const PACKAGES: &[&str] = &[".xlsx", ".docx"];

/// A workbook of Excel, read for the rows of its sheets
/// (`xlsx::sheets`, `xlsx::cut`).
pub struct Xlsx;

impl FileExtractor for Xlsx {
    fn format(&self) -> &'static str {
        "xlsx"
    }

    fn names(&self, path: &str) -> bool {
        ends(path, PACKAGES)
    }

    fn begins(&self, first: &[u8]) -> bool {
        first.starts_with(ZIP)
    }

    fn holds(&self, bytes: &[u8]) -> bool {
        package(bytes) == Some(Package::Workbook)
    }

    fn whole(&self) -> bool {
        true
    }

    fn extract(&self, bytes: &[u8], limits: Limits) -> Option<Extracted> {
        let (chunks, places) = xlsx::cut(&xlsx::sheets(bytes)?, limits);
        Some(Extracted {
            format: self.format(),
            chunks,
            places,
            ..Extracted::default()
        })
    }
}

/// A document of Word, read for its headings, its paragraphs and its
/// tables (`docx::blocks`, `docx::cut`).
pub struct Docx;

impl FileExtractor for Docx {
    fn format(&self) -> &'static str {
        "docx"
    }

    fn names(&self, path: &str) -> bool {
        ends(path, PACKAGES)
    }

    fn begins(&self, first: &[u8]) -> bool {
        first.starts_with(ZIP)
    }

    fn holds(&self, bytes: &[u8]) -> bool {
        package(bytes) == Some(Package::Document)
    }

    fn whole(&self) -> bool {
        true
    }

    fn extract(&self, bytes: &[u8], limits: Limits) -> Option<Extracted> {
        let (chunks, places) = docx::cut(&docx::blocks(bytes)?, limits);
        Some(Extracted {
            format: self.format(),
            chunks,
            places,
            ..Extracted::default()
        })
    }
}

/// The readers of the formats that are no text, in the order they are
/// asked.
pub static READERS: [&dyn FileExtractor; 5] = [&Pdf, &Png, &Jpeg, &Xlsx, &Docx];

/// The readers of this aildb, each by the name of its format with its
/// number, as a manifest keeps them.
pub fn versions() -> BTreeMap<String, u64> {
    READERS
        .iter()
        .map(|r| (r.format().to_string(), r.version()))
        .collect()
}

/// The reader that the name and the first bytes of a file choose: the
/// first whose format the path names and the bytes begin, and the one
/// of a text for every other file, also for one that is named as a
/// format and does not begin as it. It is the reader of the file but
/// where the whole of the bytes says another (`of`), and says whether
/// the file is read whole.
pub fn reader(path: &str, first: &[u8]) -> &'static dyn FileExtractor {
    READERS
        .iter()
        .copied()
        .find(|r| r.names(path) && r.begins(first))
        .unwrap_or(&Text)
}

/// The reader of a file whose bytes are these: the first whose format
/// the path names, the bytes begin and the whole of them holds, and
/// the one of a text for every other file.
pub fn of(path: &str, bytes: &[u8]) -> &'static dyn FileExtractor {
    let first = &bytes[..bytes.len().min(FIRST)];
    READERS
        .iter()
        .copied()
        .find(|r| r.names(path) && r.begins(first) && r.holds(bytes))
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
    let chosen = of(path, bytes);
    chosen
        .extract(bytes, limits)
        .or_else(|| match chosen.format() == Text.format() {
            true => None,
            false => Text.extract(bytes, limits),
        })
}
