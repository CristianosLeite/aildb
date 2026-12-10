//! A search on one thread and on several gives the same records with
//! the same scores in the same order, also where many scores are equal.

use aildb::format::bytes::put_f32s;
use aildb::format::record::{Record, Value};
use aildb::format::{Header, Measure};
use aildb::search::filter::Filter;
use aildb::search::{Hit, Query, search};
use aildb::store::{Index, NewSegment, Writer};

/// Numbers that are the same on every run: a linear congruential
/// generator.
struct Numbers(u64);

impl Numbers {
    fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) as u32
    }
}

const DIMENSION: usize = 19;

/// An index of three segments, 30,000 records in all, whose vectors
/// have elements of -2 to 2 in whole numbers: many records have the
/// same score for a query. The first segment has integers of 8 bits,
/// so a search of it has two passes.
fn index(dir: &std::path::Path, measure: Measure) -> Index {
    let path = dir.join(measure.name());
    let header = Header::new(DIMENSION as u32, measure).unwrap();
    let mut w = Writer::create(&path, header).unwrap();
    let mut numbers = Numbers(7);
    for count in [17000, 9000, 4000] {
        let mut vectors = Vec::new();
        let mut records = Vec::new();
        for i in 0..count {
            let v: Vec<f32> = (0..DIMENSION)
                .map(|_| (numbers.next() % 5) as f32 - 2.0)
                .collect();
            put_f32s(&mut vectors, &v);
            records.push(Record::new("r").with("n", Value::Integer(i % 7)));
        }
        w.add(&NewSegment {
            vectors: &[&vectors],
            records: &records,
            data: None,
            integers: count == 17000,
            groups: None,
        })
        .unwrap();
    }
    w.remove(0, 100, 5000).unwrap();
    w.remove(1, 0, 1).unwrap();
    w.publish().unwrap();
    drop(w);
    Index::open(&path).unwrap()
}

#[test]
fn the_same_result_on_any_number_of_threads() {
    let dir = tempfile::tempdir().unwrap();
    let filter = [Filter::parse("n<3").unwrap()];
    // a file of the cosine needs vectors of the length 1, which these
    // are not: the two measures that store a vector as it is given
    for measure in [Measure::L2, Measure::Dot] {
        let index = index(dir.path(), measure);
        let mut numbers = Numbers(99);
        for round in 0..6 {
            let q: Vec<f32> = (0..DIMENSION)
                .map(|_| (numbers.next() % 3) as f32 - 1.0)
                .collect();
            let filters: &[Filter] = if round % 2 == 0 { &[] } else { &filter };
            let run = |threads: usize| -> Vec<Hit> {
                search(
                    &index,
                    &Query {
                        vector: &q,
                        limit: 500,
                        filters,
                        integers: true,
                        threads,
                        probes: None,
                        recall: None,
                    },
                )
                .unwrap()
            };
            let one = run(1);
            assert_eq!(one.len(), 500);
            // the result is in order, and equal scores in that of the index
            for pair in one.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let nearer = match measure {
                    Measure::L2 => a.score < b.score,
                    _ => a.score > b.score,
                };
                assert!(
                    nearer || (a.score == b.score && (a.segment, a.record) < (b.segment, b.record)),
                    "{a:?} before {b:?}"
                );
            }
            // many of the scores are equal, or the test shows little
            let distinct: std::collections::BTreeSet<u32> =
                one.iter().map(|h| h.score.to_bits()).collect();
            assert!(distinct.len() < 100, "{} scores", distinct.len());
            for threads in [0, 2, 3, 8] {
                assert_eq!(run(threads), one, "{} threads, {}", threads, measure.name());
            }
        }
    }
}
