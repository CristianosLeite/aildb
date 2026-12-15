//! The reader that is chosen for a file, and what the readers of a
//! text and of a PDF file give: what `chunk::cut` and `chunk::pdf`
//! give of the same bytes.

mod common;

use aildb::index::chunk::{self, Limits};
use aildb::index::extract::{self, FIRST, FileExtractor, Pdf, READERS, Text};
use common::pdf_file;

#[test]
fn the_reader_of_a_file_is_chosen_by_its_name_and_its_first_bytes() {
    let pdf = pdf_file(&[&["The zebra has stripes."]]);
    let first = &pdf[..FIRST];
    assert_eq!(extract::reader("a/report.pdf", first).format(), "pdf");
    assert_eq!(extract::reader("a/REPORT.PDF", first).format(), "pdf");
    // a name alone, and the bytes alone, choose no reader but that of
    // a text
    assert_eq!(extract::reader("a/report.pdf", b"a text").format(), "text");
    assert_eq!(extract::reader("a/report.txt", first).format(), "text");
    // a file of fewer bytes than are looked at, and one of none
    assert_eq!(extract::reader("a.pdf", b"%PDF-").format(), "pdf");
    assert_eq!(extract::reader("a.pdf", b"%PDF").format(), "text");
    assert_eq!(extract::reader("a.pdf", b"").format(), "text");

    assert!(extract::named("a.pdf") && !extract::named("a.txt"));
    assert!(Pdf.whole() && !Text.whole());
    // every reader has a name of its own, and none that of a text
    let mut names: Vec<&str> = READERS.iter().map(|r| r.format()).collect();
    names.push(Text.format());
    let all = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), all);
}

#[test]
fn the_first_bytes_of_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let at = dir.path().join("a");
    std::fs::write(&at, b"0123456789").unwrap();
    assert_eq!(extract::first(&at), b"01234567");
    std::fs::write(&at, b"012").unwrap();
    assert_eq!(extract::first(&at), b"012");
    assert_eq!(extract::first(&dir.path().join("none")), b"");
}

#[test]
fn a_text_and_a_pdf_file_give_what_they_gave() {
    let limits = Limits {
        lines: 3,
        bytes: 200,
    };
    let text = "one\ntwo\n\nthree\nfour\nfive\nsix\n";
    let read = extract::extract("a.txt", text.as_bytes(), limits).unwrap();
    assert_eq!(read.chunks, chunk::cut(text, limits));
    assert!(read.chunks.len() > 1 && read.unread.is_empty());
    // what is no text gives nothing
    assert_eq!(extract::extract("a.txt", b"a\0b", limits), None);

    let bytes = pdf_file(&[&["The zebra has stripes."], &["A hammer drives a nail."]]);
    let read = extract::extract("a.pdf", &bytes, limits).unwrap();
    let pdf = chunk::pdf(&bytes, limits).unwrap();
    assert_eq!((read.chunks, read.unread), (pdf.chunks, pdf.unread));
    // one page of it cannot be read: its number is kept
    let bytes = common::pdf_without_page(bytes, 2);
    let read = extract::extract("a.pdf", &bytes, limits).unwrap();
    assert_eq!(read.unread, [2]);
    assert_eq!(read.chunks.len(), 1);

    // a file of that name that is a text is cut as one, and one that
    // begins as a PDF file and is none gives what a text of its bytes
    // gives
    let read = extract::extract("a.pdf", text.as_bytes(), limits).unwrap();
    assert_eq!(read.chunks, chunk::cut(text, limits));
    let none = b"%PDF-1.4\nnothing of a PDF file\n";
    let read = extract::extract("a.pdf", none, limits).unwrap();
    assert_eq!(
        read.chunks,
        chunk::cut(std::str::from_utf8(none).unwrap(), limits)
    );
    assert_eq!(extract::extract("a.pdf", b"%PDF-1.4\n\0\0", limits), None);
}
