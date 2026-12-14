//! The configuration and the manifest that an index of a directory
//! keeps in its root.

use aildb::index::chunk::Limits;
use aildb::index::state::{Config, Filed, Manifest};

fn config() -> Config {
    Config {
        model: "models/é.gguf".into(),
        model_sha256: "ab".repeat(32),
        model_bytes: 1 << 33,
        model_modified: 1_800_000_000_123_456_789,
        document_prefix: "search_document: ".into(),
        query_prefix: "search_query: ".into(),
        limits: Limits {
            lines: 40,
            bytes: 1500,
        },
        store: true,
        groups: true,
        integers: false,
    }
}

#[test]
fn a_configuration_reads_back() {
    let c = config();
    assert_eq!(Config::decode(&c.encode()).unwrap(), c);
    assert_eq!(Config::decode(b"{}").unwrap_err().status(), 3);
    assert_eq!(Config::decode(b"not json").unwrap_err().status(), 3);
    let other = String::from_utf8(c.encode())
        .unwrap()
        .replace("\"version\":1", "\"version\":2");
    assert_eq!(Config::decode(other.as_bytes()).unwrap_err().status(), 3);
}

#[test]
fn what_makes_the_records_of_an_index_others() {
    let c = config();
    let same = |change: fn(&mut Config)| {
        let mut other = config();
        change(&mut other);
        c.same_records(&other)
    };
    // where the model file is, and what a search or a new segment uses
    assert!(same(|c| c.model = "elsewhere.gguf".into()));
    assert!(same(|c| c.model_modified += 1));
    assert!(same(|c| c.query_prefix = "q: ".into()));
    assert!(same(|c| c.groups = false));
    assert!(same(|c| c.integers = true));
    // what the vectors and the records are made of
    assert!(!same(|c| c.model_sha256 = "cd".repeat(32)));
    assert!(!same(|c| c.document_prefix = "d: ".into()));
    assert!(!same(|c| c.limits.lines = 10));
    assert!(!same(|c| c.limits.bytes = 500));
    assert!(!same(|c| c.store = false));
}

#[test]
fn a_manifest_reads_back() {
    let mut m = Manifest {
        run: 1_800_000_000_000_000_001,
        ..Default::default()
    };
    m.files.insert(
        "src/ação \"x\".rs".into(),
        Filed {
            bytes: 12,
            modified: -5,
            sha256: "00".repeat(32),
            chunks: 3,
        },
    );
    m.files.insert(
        "big.bin".into(),
        Filed {
            bytes: 1 << 40,
            modified: 7,
            sha256: String::new(),
            chunks: 0,
        },
    );
    assert_eq!(Manifest::decode(&m.encode()).unwrap(), m);
    assert_eq!(Manifest::decode(b"[]").unwrap_err().status(), 3);
    assert_eq!(
        Manifest::decode(br#"{"version":1,"run":"1","files":[["a",1]]}"#)
            .unwrap_err()
            .status(),
        3
    );
}

#[test]
fn the_rules_of_a_manifest() {
    // a manifest of aildb 0.3.0 names none, and is of the rules 0
    let old = br#"{"version":1,"run":"5","files":[["a.pdf",1,"2","",0]]}"#;
    let m = Manifest::decode(old).unwrap();
    assert_eq!((m.rules, m.stale.len(), m.files.len()), (0, 0, 1));
    let mut m = Manifest {
        run: 5,
        rules: 1,
        ..Default::default()
    };
    let written = String::from_utf8(m.encode()).unwrap();
    assert!(written.contains("\"rules\":1") && !written.contains("stale"));
    assert_eq!(Manifest::decode(written.as_bytes()).unwrap(), m);
    m.stale.insert("b/ç.pdf".into());
    m.stale.insert("long.txt".into());
    assert_eq!(Manifest::decode(&m.encode()).unwrap(), m);
    for bad in [
        &br#"{"version":1,"run":"5","rules":"1","files":[]}"#[..],
        br#"{"version":1,"run":"5","rules":1,"stale":"a","files":[]}"#,
        br#"{"version":1,"run":"5","rules":1,"stale":[1],"files":[]}"#,
    ] {
        assert_eq!(Manifest::decode(bad).unwrap_err().status(), 3);
    }
}
