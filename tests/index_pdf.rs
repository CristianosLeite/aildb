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
    let read = pdf(&bytes, Limits::default()).unwrap();
    let chunks = &read.chunks;
    let places: Vec<(usize, usize)> = chunks.iter().map(|c| (c.start, c.end)).collect();
    assert_eq!(places, [(1, 1), (3, 3)]);
    // the second page has no text, which is no page that was not read
    assert!(read.unread.is_empty());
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
    let chunks = pdf(&bytes, limits).unwrap().chunks;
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

#[test]
fn a_page_that_cannot_be_read_loses_only_itself() {
    let bytes = file(&[
        &["The zebra has stripes."],
        &["The giraffe is tall."],
        &["A hammer drives a nail."],
    ]);
    let bytes = common::pdf_without_page(bytes, 2);
    let read = pdf(&bytes, Limits::default()).unwrap();
    let chunks = &read.chunks;
    let places: Vec<(usize, usize)> = chunks.iter().map(|c| (c.start, c.end)).collect();
    assert_eq!(places, [(1, 1), (3, 3)]);
    assert_eq!(read.unread, [2]);
    assert!(chunks[0].text.contains("zebra") && chunks[1].text.contains("hammer"));
}

/// A PDF file of the objects given, numbered from 1, of which the
/// first is the catalog.
fn assemble(objects: &[String]) -> Vec<u8> {
    let mut out = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (i, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n{object}\nendobj\n", i + 1).as_bytes());
    }
    let xref = out.len();
    out.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
    );
    for o in offsets {
        out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    out
}

fn stream(dict: &str, content: &str) -> String {
    format!(
        "<< {dict} /Length {} >>\nstream\n{content}\nendstream",
        content.len()
    )
}

#[test]
fn a_page_of_a_form_drawn_within_itself_is_not_read() {
    // the reader would draw the form of the first page until the
    // stack of its thread ended, and the process with it
    let page = |resources: &str, contents: usize| {
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> {resources} >> /Contents {contents} 0 R >>"
        )
    };
    let bytes = assemble(&[
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [4 0 R 6 0 R 9 0 R] /Count 3 >>".into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
        page("/XObject << /Fm1 8 0 R >>", 5),
        stream(
            "",
            "BT /F1 12 Tf 72 720 Td (The zebra has stripes.) Tj ET /Fm1 Do",
        ),
        page("", 7),
        stream("", "BT /F1 12 Tf 72 720 Td (A hammer drives a nail.) Tj ET"),
        stream(
            "/Type /XObject /Subtype /Form /BBox [0 0 612 792] /Resources << /XObject << /Fm1 8 0 R >> >>",
            "/Fm1 Do",
        ),
        // a form that ends is drawn
        page("/XObject << /Fm2 11 0 R >>", 10),
        stream("", "/Fm2 Do"),
        stream(
            "/Type /XObject /Subtype /Form /BBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> >>",
            "BT /F1 12 Tf 72 720 Td (The giraffe is tall.) Tj ET",
        ),
    ]);
    let read = pdf(&bytes, Limits::default()).unwrap();
    let chunks = &read.chunks;
    let places: Vec<(usize, usize)> = chunks.iter().map(|c| (c.start, c.end)).collect();
    assert_eq!(places, [(2, 2), (3, 3)]);
    assert_eq!(read.unread, [1]);
    assert!(chunks[0].text.contains("hammer") && chunks[1].text.contains("giraffe"));
}

#[test]
fn a_page_that_is_its_own_parent_is_not_read() {
    // the reader would look for the box of the first page in its
    // parent, and in the parent of that, with no end
    let bytes = assemble(&[
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [4 0 R 6 0 R] /Count 2 >>".into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
        "<< /Type /Page /Parent 4 0 R /Resources << /Font << /F1 3 0 R >> >> /Contents 5 0 R >>"
            .into(),
        stream("", "BT /F1 12 Tf 72 720 Td (The zebra has stripes.) Tj ET"),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> >> /Contents 7 0 R >>"
            .into(),
        stream("", "BT /F1 12 Tf 72 720 Td (A hammer drives a nail.) Tj ET"),
    ]);
    let read = pdf(&bytes, Limits::default()).unwrap();
    let chunks = &read.chunks;
    let places: Vec<(usize, usize)> = chunks.iter().map(|c| (c.start, c.end)).collect();
    assert_eq!(places, [(2, 2)]);
    assert_eq!(read.unread, [1]);
}

#[test]
fn a_form_that_is_named_within_itself_and_not_drawn_there_is_read() {
    // the page and its form have the same resources, which name the
    // form: it draws a rectangle and not itself. The third object of
    // the resources is a form that would not end, which nothing draws
    let bytes = assemble(&[
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [4 0 R] /Count 1 >>".into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources 6 0 R /Contents 5 0 R >>"
            .into(),
        stream(
            "",
            "/Deco Do BT /F1 12 Tf 72 720 Td (The zebra has stripes.) Tj ET",
        ),
        "<< /Font << /F1 3 0 R >> /XObject << /Deco 7 0 R /Loop 8 0 R >> >>".into(),
        stream(
            "/Type /XObject /Subtype /Form /BBox [0 0 612 792] /Resources 6 0 R",
            "0 0 10 10 re f",
        ),
        stream(
            "/Type /XObject /Subtype /Form /BBox [0 0 612 792] /Resources 6 0 R",
            "/Loop Do",
        ),
    ]);
    let read = pdf(&bytes, Limits::default()).unwrap();
    let chunks = &read.chunks;
    assert_eq!(chunks.len(), 1);
    assert!(read.unread.is_empty());
    assert!(chunks[0].text.contains("The zebra has stripes."));
}

#[test]
fn a_form_that_has_the_resources_of_what_draws_it() {
    // a form without resources of its own draws a name of the page's:
    // itself, on the first page, and another form on the second
    let page = |resources: usize, contents: usize| {
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources {resources} 0 R /Contents {contents} 0 R >>"
        )
    };
    let form = "/Type /XObject /Subtype /Form /BBox [0 0 612 792]";
    let bytes = assemble(&[
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [4 0 R 5 0 R] /Count 2 >>".into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
        page(6, 8),
        page(7, 8),
        "<< /Font << /F1 3 0 R >> /XObject << /A 9 0 R /B 9 0 R >> >>".into(),
        "<< /Font << /F1 3 0 R >> /XObject << /A 9 0 R /B 10 0 R >> >>".into(),
        stream("", "/A Do"),
        stream(form, "/B Do"),
        stream(
            form,
            "BT /F1 12 Tf 72 720 Td (A hammer drives a nail.) Tj ET",
        ),
    ]);
    let read = pdf(&bytes, Limits::default()).unwrap();
    let chunks = &read.chunks;
    let places: Vec<(usize, usize)> = chunks.iter().map(|c| (c.start, c.end)).collect();
    assert_eq!(places, [(2, 2)]);
    assert!(chunks[0].text.contains("hammer"));
    assert_eq!(read.unread, [1]);
}
