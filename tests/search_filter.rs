//! The filters of a search: how one is written and which records pass.

use aildb::error::Error;
use aildb::format::record::{Record, Records, Value, encode};
use aildb::search::filter::Filter;

/// The names of the records that pass every filter.
fn pass(filters: &[&str]) -> Vec<String> {
    let records = [
        Record::new("a")
            .with("lang", Value::Text("rust".into()))
            .with("path", Value::Text("src/store/reader.rs".into()))
            .with("start", Value::Integer(10))
            .with("weight", Value::Real(0.5)),
        Record::new("b")
            .with("lang", Value::Text("markdown".into()))
            .with("path", Value::Text("docs/format.md".into()))
            .with("start", Value::Integer(-3))
            .with("weight", Value::Real(2.0)),
        Record::new("c")
            .with("lang", Value::Text("10".into()))
            .with("start", Value::Integer(9007199254740993))
            .with("weight", Value::Real(-1e300)),
        Record::new("d"),
    ];
    let bytes = encode(&records).unwrap();
    let part = Records::open(&bytes, records.len()).unwrap();
    let filters: Vec<Filter> = filters.iter().map(|f| Filter::parse(f).unwrap()).collect();
    (0..records.len())
        .map(|i| part.get(i).unwrap())
        .filter(|r| filters.iter().all(|f| f.matches(r)))
        .map(|r| r.name.to_string())
        .collect()
}

#[test]
fn equality() {
    assert_eq!(pass(&["lang=rust"]), ["a"]);
    assert_eq!(pass(&["lang=Rust"]), [] as [&str; 0]);
    assert_eq!(pass(&["start=10"]), ["a"]);
    // a text is compared as a text and a number as a number
    assert_eq!(pass(&["lang=10"]), ["c"]);
    assert_eq!(pass(&["start=10.0"]), ["a"]);
    assert_eq!(pass(&["start=1e1"]), ["a"]);
    assert_eq!(pass(&["weight=2"]), ["b"]);
    assert_eq!(pass(&["weight=0.5"]), ["a"]);
    assert_eq!(pass(&["start=ten"]), [] as [&str; 0]);
    // a value with the signs of a filter in it, and an empty one
    assert_eq!(pass(&["path=docs/format.md"]), ["b"]);
    assert_eq!(pass(&["lang="]), [] as [&str; 0]);
    assert_eq!(pass(&["none=1"]), [] as [&str; 0]);
}

#[test]
fn a_prefix() {
    assert_eq!(pass(&["path^=src/"]), ["a"]);
    assert_eq!(pass(&["path^="]), ["a", "b"]);
    assert_eq!(pass(&["path^=src/store/reader.rs.x"]), [] as [&str; 0]);
    // a number has no prefix
    assert_eq!(pass(&["start^=1"]), [] as [&str; 0]);
}

#[test]
fn comparisons() {
    assert_eq!(pass(&["start>0"]), ["a", "c"]);
    assert_eq!(pass(&["start>=10"]), ["a", "c"]);
    assert_eq!(pass(&["start>10"]), ["c"]);
    assert_eq!(pass(&["start<10"]), ["b"]);
    assert_eq!(pass(&["start<=10"]), ["a", "b"]);
    assert_eq!(pass(&["start<-2.5"]), ["b"]);
    assert_eq!(pass(&["start>-3.5"]), ["a", "b", "c"]);
    assert_eq!(pass(&["weight<1"]), ["a", "c"]);
    assert_eq!(pass(&["weight>=0.5"]), ["a", "b"]);
    // a text is not compared
    assert_eq!(pass(&["lang>5"]), [] as [&str; 0]);
    // an integer that binary64 cannot hold is not rounded: 2^53 + 1
    assert_eq!(pass(&["start>9007199254740992"]), ["c"]);
    assert_eq!(pass(&["start>9007199254740992.0"]), ["c"]);
    assert_eq!(pass(&["start=9007199254740992.0"]), [] as [&str; 0]);
    assert_eq!(pass(&["start<1e30"]), ["a", "b", "c"]);
    assert_eq!(pass(&["start>-1e30"]), ["a", "b", "c"]);
}

/// The names of the records `most` and `least`, whose field `n` is
/// the greatest and the least integer of 64 bits, that pass.
fn ends(filter: &str) -> Vec<String> {
    let records = [
        Record::new("most").with("n", Value::Integer(i64::MAX)),
        Record::new("least").with("n", Value::Integer(i64::MIN)),
    ];
    let bytes = encode(&records).unwrap();
    let part = Records::open(&bytes, records.len()).unwrap();
    let filter = Filter::parse(filter).unwrap();
    (0..records.len())
        .map(|i| part.get(i).unwrap())
        .filter(|r| filter.matches(r))
        .map(|r| r.name.to_string())
        .collect()
}

#[test]
fn a_number_at_the_ends_of_the_integers() {
    let none = [] as [&str; 0];
    // 2^63 is one more than the greatest integer, and is written as a
    // real number since no integer holds it
    assert_eq!(ends("n=9223372036854775807"), ["most"]);
    assert_eq!(ends("n=9223372036854775808"), none);
    assert_eq!(ends("n<9223372036854775808"), ["most", "least"]);
    assert_eq!(ends("n>=9223372036854775808"), none);
    assert_eq!(ends("n<=9223372036854775808"), ["most", "least"]);
    assert_eq!(ends("n>9.22e18"), ["most"]);
    assert_eq!(ends("n<9.3e18"), ["most", "least"]);
    // -2^63 is the least integer, and what is below it is below it
    assert_eq!(ends("n=-9223372036854775808"), ["least"]);
    assert_eq!(ends("n=-9223372036854775808.0"), ["least"]);
    assert_eq!(ends("n>=-9223372036854775808.0"), ["most", "least"]);
    assert_eq!(ends("n>-9223372036854775808.0"), ["most"]);
    assert_eq!(ends("n=-9.25e18"), none);
    assert_eq!(ends("n>-9.25e18"), ["most", "least"]);
    assert_eq!(ends("n<=-9.25e18"), none);
    assert_eq!(ends("n<-9.22e18"), ["least"]);
}

#[test]
fn every_filter_must_pass() {
    assert_eq!(pass(&["start>=-3", "start<=10"]), ["a", "b"]);
    assert_eq!(pass(&["start>=-3", "start<=10", "lang=rust"]), ["a"]);
    assert_eq!(pass(&[]), ["a", "b", "c", "d"]);
}

#[test]
fn filters_that_are_not_written_right() {
    for (text, why) in [
        ("lang", "has none of =, <, <=, >, >= and ^="),
        ("lang^rust", "has none of =, <, <=, >, >= and ^="),
        ("=rust", "has no key"),
        ("start>ten", "compares with what is not a number"),
        ("start<=", "compares with what is not a number"),
        ("start>inf", "compares with what is not a number"),
    ] {
        match Filter::parse(text) {
            Err(e @ Error::Usage(_)) => {
                assert_eq!(e.to_string(), format!("the filter {text:?} {why}"));
                assert_eq!(e.status(), 2);
            }
            _ => panic!("{text} was taken"),
        }
    }
}
