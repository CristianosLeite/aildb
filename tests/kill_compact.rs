//! A compaction that is ended at each stop point of its publication:
//! the name has the old index or the new one, whole, and the next
//! command works. The stop points are in the executable only with the
//! feature `failpoints`: `cargo test --features failpoints`.
#![cfg(feature = "failpoints")]

mod common;

use aildb::store::Index;
use common::{Maker, aildb_env, on};

#[test]
fn killed_at_each_point() {
    for (point, published) in [
        ("segments-synced", false),
        ("root-written", false),
        ("file-synced", false),
        ("renamed", true),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut m = Maker::new();
        m.segment("a", 4, true);
        m.segments[0].removed = vec![(0, 1)];
        m.root();
        let path = m.write(dir.path(), "i");
        let r = aildb_env(
            &["compact".as_ref(), path.as_os_str()],
            &[("AILDB_STOP", point)],
        );
        assert_ne!(r.code, Some(0), "{point}: the command was not ended");
        assert_eq!(r.out, "", "{point}");

        let check = on("check", &path);
        assert_eq!(check.code, Some(0), "{point}: {}", check.err);
        let index = Index::open(&path).unwrap();
        assert_eq!(index.root().live(), 3, "{point}");
        let removed = index.verify().unwrap().removed;
        assert_eq!(removed, if published { 0 } else { 1 }, "{point}");
        if !published {
            assert_eq!(std::fs::read(&path).unwrap(), m.bytes, "{point}");
        }
        drop(index);
        // the lock went with the process, and what it left is no
        // hindrance
        let again = on("compact", &path);
        assert_eq!(again.code, Some(0), "{point}: {}", again.err);
        assert_eq!(Index::open(&path).unwrap().verify().unwrap().removed, 0);
        assert!(!dir.path().join("i.tmp").exists(), "{point}");
    }
}

#[test]
fn a_point_that_is_not_named_stops_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let mut m = Maker::new();
    m.segment("a", 2, false).root();
    let path = m.write(dir.path(), "i");
    let r = aildb_env(
        &["compact".as_ref(), path.as_os_str()],
        &[("AILDB_STOP", "no-such-point")],
    );
    assert_eq!(r.code, Some(0));
}
