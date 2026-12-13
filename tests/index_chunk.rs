//! How a file is cut into the chunks of an index.

use aildb::index::chunk::{Chunk, Limits, cut, language, text};

fn limits(lines: usize, bytes: usize) -> Limits {
    Limits { lines, bytes }
}

#[test]
fn what_is_text() {
    assert_eq!(text(b"a\tb\r\nc\x0c"), Some("a\tb\r\nc\x0c"));
    assert_eq!(text("ação\n".as_bytes()), Some("ação\n"));
    assert_eq!(text(b""), Some(""));
    assert_eq!(text(b"a\x00b"), None);
    assert_eq!(text(b"a\x1bb"), None);
    assert_eq!(text(b"a\x7fb"), None);
    assert_eq!(text(b"a\xffb"), None);
    // a sequence of UTF-8 that is cut
    assert_eq!(text(&"ação".as_bytes()[..2]), None);
}

#[test]
fn whole_lines_up_to_the_limits() {
    let file = "1\n2\n3\n4\n5\n";
    let chunks = cut(file, limits(2, 1500));
    let places: Vec<(usize, usize, &str)> = chunks
        .iter()
        .map(|c| (c.start, c.end, c.text.as_str()))
        .collect();
    assert_eq!(places, [(1, 2, "1\n2\n"), (3, 4, "3\n4\n"), (5, 5, "5\n")]);
    // the limit of bytes ends a chunk before the line that passes it
    let file = format!(
        "{}\n{}\n{}\n",
        "a".repeat(30),
        "b".repeat(30),
        "c".repeat(30)
    );
    let chunks = cut(&file, limits(40, 64));
    assert_eq!(chunks.len(), 2);
    assert_eq!((chunks[0].start, chunks[0].end), (1, 2));
    assert_eq!((chunks[1].start, chunks[1].end), (3, 3));
    // every byte of the file is in one chunk, in order
    let all: String = chunks.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(all, file);
}

#[test]
fn a_blank_line_ends_a_chunk_that_is_half_full() {
    let file = "a\n\nb\nc\n\nd\ne\nf\n";
    let chunks = cut(file, limits(8, 1500));
    // the first blank line comes too early; the second ends a chunk
    assert_eq!(
        chunks,
        [
            Chunk {
                start: 1,
                end: 5,
                text: "a\n\nb\nc\n\n".into()
            },
            Chunk {
                start: 6,
                end: 8,
                text: "d\ne\nf\n".into()
            }
        ]
    );
}

#[test]
fn a_long_line_is_cut_at_characters() {
    // 100 characters of two bytes each, and a limit that is odd
    let line = "é".repeat(100);
    let file = format!("short\n{line}\nlast");
    let chunks = cut(&file, limits(40, 65));
    assert_eq!(chunks[0].text, "short\n");
    let pieces = &chunks[1..chunks.len() - 1];
    assert!(pieces.len() >= 4);
    for p in pieces {
        assert_eq!((p.start, p.end), (2, 2));
        assert!(p.text.len() <= 65);
    }
    let joined: String = pieces.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(joined, format!("{line}\n"));
    let last = chunks.last().unwrap();
    assert_eq!((last.start, last.end, last.text.as_str()), (3, 3, "last"));
}

#[test]
fn blank_chunks_are_not_kept() {
    assert_eq!(cut("", Limits::default()), []);
    assert_eq!(cut("\n \n\t\r\n", Limits::default()), []);
    let chunks = cut("\n\n\n\nx\n", limits(2, 1500));
    assert_eq!(chunks.len(), 1);
    assert_eq!((chunks[0].start, chunks[0].end), (5, 5));
}

#[test]
fn the_language_of_a_path() {
    assert_eq!(language("src/main.rs"), "rust");
    assert_eq!(language("a/b/README.MD"), "markdown");
    assert_eq!(language("Makefile"), "make");
    assert_eq!(language("docs/Containerfile"), "dockerfile");
    assert_eq!(language("x.aiw"), "ail");
    assert_eq!(language("notes"), "text");
    assert_eq!(language("a.dir/notes"), "text");
    assert_eq!(language("x.unknown"), "text");
}
