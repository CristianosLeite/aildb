//! `aildb compact` under a limit of the memory of its data that is
//! below the bytes of the vectors: it reads them where the old file
//! is mapped. Linux, where a shell sets that limit.
#![cfg(target_os = "linux")]

mod common;

use std::io::Write;
use std::process::Command;

use aildb::store::Index;
use common::aildb;

const RECORDS: usize = 40_000;
const DIMENSION: usize = 256;
/// The limit, in units of 1024 bytes: less than half of the vectors.
const LIMIT: usize = 16_000;
const _: () = assert!(RECORDS * DIMENSION * 4 > 2 * LIMIT * 1024);

#[test]
fn the_vectors_are_not_held_in_memory() {
    let dir = tempfile::tempdir().unwrap();
    let (records, vectors, path) = (
        dir.path().join("r"),
        dir.path().join("v"),
        dir.path().join("i"),
    );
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
    drop((r, v));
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

    let out = Command::new("sh")
        .arg("-c")
        .arg(format!("ulimit -d {LIMIT} && exec \"$0\" compact \"$1\""))
        .arg(env!("CARGO_BIN_EXE_aildb"))
        .arg(&path)
        .env("RAYON_NUM_THREADS", "2")
        .output()
        .unwrap();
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
