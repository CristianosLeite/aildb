//! What the tests of files share: a file put together from
//! `docs/format.md` with the codec and no code of the store.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

use aildb::format::bytes::put_f32s;
use aildb::format::record::{Record, Value, encode, encode_blobs};
use aildb::format::root::{Root, SegmentRef};
use aildb::format::segment::{PartKind, SegmentHead};
use aildb::format::{Header, Measure};

/// A segment block of `n` records of the dimension 2: the record `i`
/// of the segment has the name `<tag><i>`, the vector `(i, 1)`, the
/// field `n` equal to `i` and, with `data`, the data `data of <name>`.
pub fn segment(tag: &str, n: usize, data: bool) -> Vec<u8> {
    let mut vectors = Vec::new();
    let mut records = Vec::new();
    let mut texts = Vec::new();
    for i in 0..n {
        put_f32s(&mut vectors, &[i as f32, 1.0]);
        let name = format!("{tag}{i}");
        texts.push(format!("data of {name}"));
        records.push(Record::new(name).with("n", Value::Integer(i as i64)));
    }
    let records = encode(&records).unwrap();
    let blobs = encode_blobs(texts.iter().map(|t| t.as_bytes()));
    let mut parts: Vec<(PartKind, &[u8])> =
        vec![(PartKind::Vectors, &vectors), (PartKind::Records, &records)];
    if data {
        parts.push((PartKind::Data, &blobs));
    }
    SegmentHead::block(n as u64, &parts)
}

/// A file of the dimension 2 and the measure `l2` that is being put
/// together block by block.
pub struct Maker {
    pub bytes: Vec<u8>,
    pub segments: Vec<SegmentRef>,
    pub sequence: u64,
}

impl Maker {
    pub fn new() -> Maker {
        Maker {
            bytes: Header::new(2, Measure::L2).unwrap().encode().to_vec(),
            segments: Vec::new(),
            sequence: 0,
        }
    }

    /// A segment appended; the next root names it.
    pub fn segment(&mut self, tag: &str, n: usize, data: bool) -> &mut Maker {
        self.segments.push(SegmentRef {
            offset: self.bytes.len() as u64,
            records: n as u64,
            removed: Vec::new(),
        });
        self.bytes.extend_from_slice(&segment(tag, n, data));
        self
    }

    /// A root appended that names the segments so far.
    pub fn root(&mut self) -> &mut Maker {
        self.sequence += 1;
        let root = Root {
            sequence: self.sequence,
            segments: self.segments.clone(),
            sections: Default::default(),
        };
        self.bytes.extend_from_slice(&root.block());
        self
    }

    pub fn write(&self, dir: &Path, name: &str) -> PathBuf {
        write(dir, name, &self.bytes)
    }
}

pub fn write(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

/// What a run of the executable printed and how it ended.
pub struct Ran {
    pub code: Option<i32>,
    pub out: String,
    pub err: String,
}

/// `aildb` started with `args` and, if there are any, the variables
/// `env` in its environment.
///
/// A run that ends with 5, another writer, is started again for two
/// seconds. A test that let go of a lock may find it held for an
/// instant more: another test of the same process that starts a child
/// at that moment has a copy of the open lock from its fork to its
/// exec. A command that ends with 5 has done nothing, so the last run
/// is the only one that counts, and a test that expects 5 gets it
/// after those two seconds.
pub fn aildb_env(args: &[&std::ffi::OsStr], env: &[(&str, &str)]) -> Ran {
    let started = std::time::Instant::now();
    loop {
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_aildb"))
            .args(args)
            // what the machine of the test names is not the test's
            .env_remove("AILDB_DEVICE")
            .envs(env.iter().copied())
            .output()
            .unwrap();
        if o.status.code() == Some(5) && started.elapsed().as_secs() < 2 {
            std::thread::sleep(std::time::Duration::from_millis(10));
            continue;
        }
        return Ran {
            code: o.status.code(),
            out: String::from_utf8(o.stdout).unwrap(),
            err: String::from_utf8(o.stderr).unwrap(),
        };
    }
}

pub fn aildb(args: &[&std::ffi::OsStr]) -> Ran {
    aildb_env(args, &[])
}

/// `aildb COMMAND FILE`.
pub fn on(command: &str, file: &Path) -> Ran {
    aildb(&[command.as_ref(), file.as_os_str()])
}

/// A PDF file whose pages have the given lines of text, in the font
/// Helvetica, with nothing compressed.
pub fn pdf_file(pages: &[&[&str]]) -> Vec<u8> {
    let mut objects: Vec<String> = Vec::new();
    let kids: Vec<String> = (0..pages.len())
        .map(|i| format!("{} 0 R", 4 + 2 * i))
        .collect();
    objects.push("<< /Type /Catalog /Pages 2 0 R >>".into());
    objects.push(format!(
        "<< /Type /Pages /Kids [{}] /Count {} >>",
        kids.join(" "),
        pages.len()
    ));
    objects.push(
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
    );
    for (i, lines) in pages.iter().enumerate() {
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
            5 + 2 * i
        ));
        let mut content = String::from("BT /F1 12 Tf 72 720 Td 14 TL\n");
        for line in lines.iter() {
            content.push_str(&format!("({line}) Tj T*\n"));
        }
        content.push_str("ET");
        objects.push(format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ));
    }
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

/// A file of `pdf_file` with its page `number`, from 1, made one that
/// the reader cannot read: the page has no MediaBox, at which the
/// reader ends its thread. The bytes are as many, so that every
/// object is where the table says.
#[allow(dead_code)]
pub fn pdf_without_page(mut bytes: Vec<u8>, number: usize) -> Vec<u8> {
    let mark: &[u8] = b"/MediaBox [0 0 612 792]";
    let at = (0..bytes.len() - mark.len())
        .filter(|i| bytes[*i..].starts_with(mark))
        .nth(number - 1)
        .expect("the file has no such page");
    bytes[at..at + mark.len()].fill(b' ');
    bytes
}

/// A ZIP package of these parts, each a name and its bytes, as the
/// files of Word and of Excel are.
#[allow(dead_code)]
pub fn zip_file(parts: &[(&str, &[u8])]) -> Vec<u8> {
    use std::io::Write;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, bytes) in parts {
        zip.start_file(*name, zip::write::SimpleFileOptions::default())
            .expect("a part is started");
        zip.write_all(bytes).expect("a part is written");
    }
    zip.finish().expect("the package is ended").into_inner()
}
