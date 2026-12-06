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
pub fn aildb_env(args: &[&std::ffi::OsStr], env: &[(&str, &str)]) -> Ran {
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_aildb"))
        .args(args)
        .envs(env.iter().copied())
        .output()
        .unwrap();
    Ran {
        code: o.status.code(),
        out: String::from_utf8(o.stdout).unwrap(),
        err: String::from_utf8(o.stderr).unwrap(),
    }
}

pub fn aildb(args: &[&std::ffi::OsStr]) -> Ran {
    aildb_env(args, &[])
}

/// `aildb COMMAND FILE`.
pub fn on(command: &str, file: &Path) -> Ran {
    aildb(&[command.as_ref(), file.as_os_str()])
}
