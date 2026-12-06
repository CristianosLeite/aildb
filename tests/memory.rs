//! `aildb compact` and `aildb build` under a limit of the memory of
//! their data that is below the bytes of the vectors: they read them
//! where a file is mapped. Linux, where a shell sets that limit.
#![cfg(target_os = "linux")]

mod common;

use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use aildb::store::Index;
use common::aildb;

const RECORDS: usize = 40_000;
const DIMENSION: usize = 256;
/// The limit, in units of 1024 bytes: less than half of the vectors.
const LIMIT: usize = 16_000;
const _: () = assert!(RECORDS * DIMENSION * 4 > 2 * LIMIT * 1024);
/// The limit where groups are made, which hold numbers for each
/// record: well below the vectors still.
const LIMIT_GROUPS: usize = 24_000;

/// The records and the vectors of an input of `build`, in files of
/// `dir`: the paths of the two.
fn input(dir: &Path) -> (PathBuf, PathBuf) {
    let (records, vectors) = (dir.join("r"), dir.join("v"));
    let mut r = std::io::BufWriter::new(std::fs::File::create(&records).unwrap());
    let mut v = std::io::BufWriter::new(std::fs::File::create(&vectors).unwrap());
    let mut x = 1u32;
    for i in 0..RECORDS {
        writeln!(r, "{{\"name\":\"r{i}\",\"data\":\"the text of {i}\"}}").unwrap();
        for _ in 0..DIMENSION {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            let e = (x >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
            v.write_all(&e.to_le_bytes()).unwrap();
        }
    }
    (records, vectors)
}

/// `aildb` with `args`, with `limit` for the memory of its data.
fn limited(limit: usize, args: &[&OsStr]) -> Output {
    Command::new("sh")
        .arg("-c")
        .arg(format!("ulimit -d {limit} && exec \"$0\" \"$@\""))
        .arg(env!("CARGO_BIN_EXE_aildb"))
        .args(args)
        .env("RAYON_NUM_THREADS", "2")
        .output()
        .unwrap()
}

#[test]
fn a_compaction_does_not_hold_the_vectors() {
    let dir = tempfile::tempdir().unwrap();
    let (records, vectors) = input(dir.path());
    let path = dir.path().join("i");
    let dimension = DIMENSION.to_string();
    let built = aildb(&[
        "build".as_ref(),
        path.as_os_str(),
        "-r".as_ref(),
        records.as_os_str(),
        "-v".as_ref(),
        vectors.as_os_str(),
        "-d".as_ref(),
        dimension.as_ref(),
        "--int8".as_ref(),
    ]);
    assert_eq!((built.code, built.err.as_str()), (Some(0), ""));
    let before = std::fs::read(&path).unwrap();

    let out = limited(LIMIT, &["compact".as_ref(), path.as_os_str()]);
    assert_eq!(String::from_utf8_lossy(&out.stderr), "");
    assert_eq!(out.status.code(), Some(0));
    let len = before.len();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("{{\"records\":{RECORDS},\"bytes_before\":{len},\"bytes_after\":{len}}}\n")
    );
    // one segment of every record written again is the file it was
    assert!(std::fs::read(&path).unwrap() == before);
    Index::open(&path).unwrap().verify().unwrap();
}

#[test]
fn a_build_does_not_hold_vectors_that_are_stored_as_they_are_given() {
    let dir = tempfile::tempdir().unwrap();
    let (records, vectors) = input(dir.path());
    let dimension = DIMENSION.to_string();
    for (name, limit, more) in [
        ("plain", LIMIT, &["--int8"][..]),
        ("groups", LIMIT_GROUPS, &["--int8", "-g", "4"]),
    ] {
        let (free, tight) = (
            dir.path().join(format!("{name}.free")),
            dir.path().join(format!("{name}.tight")),
        );
        let args = |path: &Path| -> Vec<OsString> {
            let mut all: Vec<OsString> = vec![
                "build".into(),
                path.into(),
                "-r".into(),
                (&records).into(),
                "-v".into(),
                (&vectors).into(),
                "-d".into(),
                (&dimension).into(),
                "-m".into(),
                "dot".into(),
            ];
            all.extend(more.iter().map(OsString::from));
            all
        };
        let all = args(&free);
        let all: Vec<&OsStr> = all.iter().map(OsString::as_os_str).collect();
        let built = aildb(&all);
        assert_eq!((built.code, built.err.as_str()), (Some(0), ""), "{name}");
        let all = args(&tight);
        let all: Vec<&OsStr> = all.iter().map(OsString::as_os_str).collect();
        let out = limited(limit, &all);
        assert_eq!(String::from_utf8_lossy(&out.stderr), "", "{name}");
        assert_eq!(out.status.code(), Some(0), "{name}");
        assert_eq!(String::from_utf8_lossy(&out.stdout), built.out, "{name}");
        // the same file as a build without the limit
        assert!(std::fs::read(&tight).unwrap() == std::fs::read(&free).unwrap());
        Index::open(&tight).unwrap().verify().unwrap();
    }
}
