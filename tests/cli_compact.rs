//! `aildb compact`: the file written again without what was taken out.

mod common;

use aildb::format::record::ValueRef;
use aildb::store::{Index, Writer};
use common::{Maker, on};

#[test]
fn what_was_taken_out_is_gone() {
    let dir = tempfile::tempdir().unwrap();
    let mut m = Maker::new();
    m.segment("a", 4, true).segment("b", 3, false).root();
    m.segments[0].removed = vec![(1, 2)];
    m.segments.remove(1);
    m.root();
    m.segment("c", 2, true).root();
    m.segment("lost", 5, true); // what an interrupted writer left
    let path = m.write(dir.path(), "i");
    {
        let mut w = Writer::append(&path).unwrap();
        w.sections().insert("config".into(), b"kept".to_vec());
        w.publish().unwrap();
        drop(w);
    }
    let before = std::fs::metadata(&path).unwrap().len();

    let r = on("compact", &path);
    assert_eq!(r.err, "");
    assert_eq!(r.code, Some(0));
    let after = std::fs::metadata(&path).unwrap().len();
    assert_eq!(
        r.out,
        format!("{{\"records\":4,\"bytes_before\":{before},\"bytes_after\":{after}}}\n")
    );
    assert!(after < before);

    let index = Index::open(&path).unwrap();
    let report = index.verify().unwrap();
    assert_eq!(
        (
            report.records,
            report.removed,
            report.segments,
            report.sequence,
            report.tail
        ),
        (4, 0, 1, 1, 0)
    );
    assert_eq!(index.root().sections["config"], b"kept");
    let s = &index.segments()[0];
    let records = index.records(s).unwrap();
    let data = index.data(s).unwrap().unwrap();
    let vectors: Vec<f32> = aildb::format::bytes::f32s(index.vectors(s)).collect();
    // the order they had, each with its own vector, field and data
    for (i, (name, n)) in [("a0", 0), ("a3", 3), ("c0", 0), ("c1", 1)]
        .iter()
        .enumerate()
    {
        let r = records.get(i).unwrap();
        assert_eq!(r.name, *name);
        assert_eq!(r.field("n"), Some(ValueRef::Integer(*n)));
        assert_eq!(&vectors[i * 2..i * 2 + 2], &[*n as f32, 1.0]);
        assert_eq!(data.get(i).unwrap(), format!("data of {name}").as_bytes());
    }
    assert!(!dir.path().join("i.tmp").exists());
}

#[test]
fn an_index_left_with_no_records() {
    let dir = tempfile::tempdir().unwrap();
    let mut m = Maker::new();
    m.segment("a", 2, false).root();
    m.segments.clear();
    m.root();
    let path = m.write(dir.path(), "i");
    let r = on("compact", &path);
    assert_eq!(r.code, Some(0));
    assert_eq!(
        r.out,
        format!(
            "{{\"records\":0,\"bytes_before\":{},\"bytes_after\":88}}\n",
            m.bytes.len()
        )
    );
    assert_eq!(on("check", &path).code, Some(0));
}

#[test]
fn a_file_that_is_not_valid_is_left_as_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let mut m = Maker::new();
    m.segment("a", 3, false).root();
    m.bytes[64 + 16 + 2 * 24 + 3] ^= 1; // a byte of a vector
    let path = m.write(dir.path(), "i");
    let r = on("compact", &path);
    assert_eq!(r.code, Some(3));
    assert_eq!(r.out, "");
    assert_eq!(
        r.err,
        "aildb: a part of the segment 0 has another CRC-32 than its head says\n"
    );
    assert_eq!(std::fs::read(&path).unwrap(), m.bytes);
}

#[test]
fn a_second_writer_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let mut m = Maker::new();
    m.segment("a", 3, false).root();
    let path = m.write(dir.path(), "i");
    let held = Writer::append(&path).unwrap();
    let r = on("compact", &path);
    assert_eq!(r.code, Some(5));
    assert_eq!(
        r.err,
        format!("aildb: another process is writing {}\n", path.display())
    );
    drop(held);
    assert_eq!(on("compact", &path).code, Some(0));
}

/// The executable that is distributed has no stop point: the variable
/// that names one changes nothing.
#[cfg(not(feature = "failpoints"))]
#[test]
fn no_stop_point_without_the_feature() {
    let dir = tempfile::tempdir().unwrap();
    let mut m = Maker::new();
    m.segment("a", 2, false).root();
    let path = m.write(dir.path(), "i");
    for point in ["segments-synced", "root-written", "file-synced", "renamed"] {
        let r = common::aildb_env(
            &["compact".as_ref(), path.as_os_str()],
            &[("AILDB_STOP", point)],
        );
        assert_eq!(r.code, Some(0), "{point}");
    }
}
