//! A PDF file cut page by page. The file of the tests is written byte
//! by byte by `common::pdf_file`.

mod common;

use aildb::index::chunk::{Limits, names_pdf, pdf};
use common::pdf_file as file;

#[test]
fn a_chunk_for_each_page_that_has_text() {
    let bytes = file(&[
        &["The zebra has stripes.", "The giraffe is tall."],
        &[],
        &["A hammer drives a nail."],
    ]);
    let chunks = pdf(&bytes, Limits::default()).unwrap();
    let places: Vec<(usize, usize)> = chunks.iter().map(|c| (c.start, c.end)).collect();
    assert_eq!(places, [(1, 1), (3, 3)]);
    assert!(
        chunks[0].text.contains("The zebra has stripes."),
        "{:?}",
        chunks[0].text
    );
    assert!(
        chunks[0].text.contains("The giraffe is tall."),
        "{:?}",
        chunks[0].text
    );
    assert!(
        chunks[1].text.contains("A hammer drives a nail."),
        "{:?}",
        chunks[1].text
    );
    assert!(chunks.iter().all(|c| !c.text.chars().any(|ch| ch == '\0')));
}

#[test]
fn a_page_of_much_text_is_several_chunks_of_that_page() {
    let lines: Vec<String> = (0..60)
        .map(|i| format!("line number {i} of the page"))
        .collect();
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let bytes = file(&[&refs]);
    let limits = Limits {
        lines: 40,
        bytes: 300,
    };
    let chunks = pdf(&bytes, limits).unwrap();
    assert!(chunks.len() > 3);
    assert!(chunks.iter().all(|c| (c.start, c.end) == (1, 1)));
    assert!(chunks.iter().all(|c| c.text.len() <= 300));
    let all: String = chunks.iter().map(|c| c.text.as_str()).collect();
    assert!(all.contains("line number 0 of") && all.contains("line number 59 of"));
}

#[test]
fn what_is_no_pdf_file() {
    assert!(pdf(b"plain text", Limits::default()).is_none());
    assert!(pdf(b"", Limits::default()).is_none());
    // the first bytes of one and nothing that can be read
    assert!(pdf(b"%PDF-1.4\nnothing of a file follows", Limits::default()).is_none());
    let mut cut = file(&[&["text"]]);
    cut.truncate(cut.len() / 2);
    assert!(pdf(&cut, Limits::default()).is_none());
    assert!(names_pdf("a/b.pdf") && names_pdf("X.PDF"));
    assert!(!names_pdf("pdf") && !names_pdf("a.pdf.txt") && !names_pdf("é"));
}
