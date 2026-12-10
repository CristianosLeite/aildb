//! A file cut into the chunks of an index (`docs/index.md`, "How a
//! file is cut").

/// A file of more bytes than this is passed over.
pub const MAX_FILE: u64 = 1 << 20;

/// A PDF file of more bytes than this is passed over: such a file
/// has pictures where another has text.
pub const MAX_PDF: u64 = 64 << 20;

/// The limits of a chunk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub lines: usize,
    pub bytes: usize,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            lines: 40,
            bytes: 1500,
        }
    }
}

/// A chunk: its text and the first and the last of its lines, from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chunk {
    pub start: usize,
    pub end: usize,
    pub text: String,
}

/// The text of a file, if it is one: UTF-8, with no byte below 0x20
/// but a tab, a line feed, a form feed and a carriage return, and no
/// 0x7F.
pub fn text(bytes: &[u8]) -> Option<&str> {
    let ok = |b: &u8| *b >= 0x20 && *b != 0x7F || matches!(*b, b'\t' | b'\n' | 0x0C | b'\r');
    match bytes.iter().all(ok) {
        true => std::str::from_utf8(bytes).ok(),
        false => None,
    }
}

fn blank(line: &str) -> bool {
    line.trim().is_empty()
}

/// The chunks of a text. A chunk is whole lines, as many as the limits
/// allow; once it has half of either limit it ends at a line that is
/// blank, so that a paragraph or a function is seldom cut. A line of
/// more bytes than the limit is cut into pieces, each a chunk of that
/// one line. A chunk of nothing but blank lines is not kept.
pub fn cut(text: &str, limits: Limits) -> Vec<Chunk> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut first = 0;
    let mut count = 0;
    let mut push = |text: &mut String, first: usize, count: usize| {
        if !blank(text) {
            out.push(Chunk {
                start: first,
                end: first + count - 1,
                text: std::mem::take(text),
            });
        }
        text.clear();
    };
    for (i, line) in text.split_inclusive('\n').enumerate() {
        let number = i + 1;
        if line.len() > limits.bytes {
            if count > 0 {
                push(&mut current, first, count);
                count = 0;
            }
            let mut rest = line;
            while !rest.is_empty() {
                let mut len = rest.len().min(limits.bytes);
                while !rest.is_char_boundary(len) {
                    len -= 1;
                }
                let mut piece = rest[..len].to_string();
                push(&mut piece, number, 1);
                rest = &rest[len..];
            }
            continue;
        }
        if count > 0 && (count == limits.lines || current.len() + line.len() > limits.bytes) {
            push(&mut current, first, count);
            count = 0;
        }
        if count == 0 {
            first = number;
        }
        current.push_str(line);
        count += 1;
        let half = count * 2 >= limits.lines || current.len() * 2 >= limits.bytes;
        if half && blank(line) {
            push(&mut current, first, count);
            count = 0;
        }
    }
    if count > 0 {
        push(&mut current, first, count);
    }
    out
}

/// Whether the path names a PDF file, by its end.
pub fn names_pdf(path: &str) -> bool {
    path.len() >= 4 && path.as_bytes()[path.len() - 4..].eq_ignore_ascii_case(b".pdf")
}

/// The chunks of a PDF file, or nothing for bytes that are no PDF
/// file or that cannot be read as one. A chunk is the text of a page,
/// and its two lines are the number of that page, from 1; a page of
/// more text than the limits allow is cut as a text is, into chunks of
/// that one page. A page without text, as a page that is a picture
/// is, gives no chunk.
pub fn pdf(bytes: &[u8], limits: Limits) -> Option<Vec<Chunk>> {
    if !bytes.starts_with(b"%PDF-") {
        return None;
    }
    // the reader ends the thread for some files it cannot read: such
    // a file is one that cannot be read, and not the end of a run
    let pages = quietly(|| pdf_extract::extract_text_from_mem_by_pages(bytes))?.ok()?;
    let mut out = Vec::new();
    for (i, page) in pages.iter().enumerate() {
        // what is no text in a string of a file is left out
        let clean: String = page
            .chars()
            .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
            .collect();
        for piece in cut(&clean, limits) {
            out.push(Chunk {
                start: i + 1,
                end: i + 1,
                text: piece.text,
            });
        }
    }
    Some(out)
}

/// What `read` returns, or nothing if it ended its thread. While it
/// runs, a thread that ends so writes no line on the standard error:
/// a file that cannot be read is no failure of the program.
fn quietly<T>(read: impl FnOnce() -> T + std::panic::UnwindSafe) -> Option<T> {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let done = std::panic::catch_unwind(read);
    std::panic::set_hook(hook);
    done.ok()
}

/// The language that the end of a path names, `text` for one that
/// names none.
pub fn language(path: &str) -> &'static str {
    let name = path.rsplit('/').next().unwrap_or(path);
    let end = match name.rsplit_once('.') {
        Some((_, end)) => end.to_ascii_lowercase(),
        None => match name {
            "Makefile" | "makefile" | "GNUmakefile" => return "make",
            "Dockerfile" | "Containerfile" => return "dockerfile",
            _ => return "text",
        },
    };
    match end.as_str() {
        "aiw" => "ail",
        "rs" => "rust",
        "py" => "python",
        "js" | "mjs" | "cjs" | "jsx" => "javascript",
        "ts" | "tsx" => "typescript",
        "c" | "h" => "c",
        "cc" | "cpp" | "cxx" | "hpp" | "hh" => "cpp",
        "cs" => "csharp",
        "go" => "go",
        "java" => "java",
        "kt" | "kts" => "kotlin",
        "rb" => "ruby",
        "php" => "php",
        "swift" => "swift",
        "sh" | "bash" | "zsh" => "shell",
        "ps1" => "powershell",
        "sql" => "sql",
        "md" | "markdown" => "markdown",
        "html" | "htm" => "html",
        "css" | "scss" => "css",
        "json" => "json",
        "yaml" | "yml" => "yaml",
        "toml" => "toml",
        "xml" => "xml",
        "lua" => "lua",
        "zig" => "zig",
        "mk" => "make",
        "tex" => "tex",
        "pdf" => "pdf",
        "txt" => "text",
        _ => "text",
    }
}
