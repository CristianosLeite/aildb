//! A file cut into the chunks of an index (`docs/index.md`, "How a
//! file is cut").

/// A file of more bytes than this is passed over.
pub const MAX_FILE: u64 = 1 << 20;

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
        "txt" => "text",
        _ => "text",
    }
}
