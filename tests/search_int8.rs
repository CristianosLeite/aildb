//! A search of a segment that has integers of 8 bits: the result is
//! the one a search of the vectors gives, bit for bit, and fewer
//! records are scored from their vectors.

use aildb::format::bytes::put_f32s;
use aildb::format::record::{Record, Value};
use aildb::format::{Header, Measure};
use aildb::search::filter::Filter;
use aildb::search::{Query, search_counted};
use aildb::store::{Index, NewSegment, Writer, compact};

struct Numbers(u64);

impl Numbers {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 11
    }

    fn unit(&mut self) -> f32 {
        (self.next() % 2_000_001) as f32 / 1_000_000.0 - 1.0
    }
}

/// Vectors about `centres` centres, as embeddings lie: each is a
/// centre and a little of something else.
fn vectors(numbers: &mut Numbers, count: usize, dimension: usize, spread: f32) -> Vec<Vec<f32>> {
    let centres: Vec<Vec<f32>> = (0..20)
        .map(|_| (0..dimension).map(|_| numbers.unit()).collect())
        .collect();
    (0..count)
        .map(|i| {
            centres[i % 20]
                .iter()
                .map(|c| c + spread * numbers.unit())
                .collect()
        })
        .collect()
}

fn normalize(v: &mut [f32]) {
    let len = v
        .iter()
        .map(|x| f64::from(*x) * f64::from(*x))
        .sum::<f64>()
        .sqrt();
    for x in v {
        *x = (f64::from(*x) / len) as f32;
    }
}

fn index(dir: &std::path::Path, measure: Measure, sets: &[(&[Vec<f32>], bool)]) -> Index {
    let path = dir.join(format!("{}-{}", measure.name(), sets.len()));
    let dimension = sets[0].0[0].len() as u32;
    let mut w = Writer::create(&path, Header::new(dimension, measure).unwrap()).unwrap();
    for (set, integers) in sets {
        let mut bytes = Vec::new();
        let mut records = Vec::new();
        for (i, v) in set.iter().enumerate() {
            let mut v = v.clone();
            if measure == Measure::Cosine {
                normalize(&mut v);
            }
            put_f32s(&mut bytes, &v);
            records.push(Record::new("r").with("n", Value::Integer(i as i64 % 4)));
        }
        w.add(&NewSegment {
            vectors: &[&bytes],
            records: &records,
            data: None,
            integers: *integers,
            groups: None,
        })
        .unwrap();
    }
    w.publish().unwrap();
    drop(w);
    let index = Index::open(&path).unwrap();
    index.verify().unwrap();
    index
}

#[test]
fn the_result_is_that_of_the_vectors() {
    let dir = tempfile::tempdir().unwrap();
    let mut numbers = Numbers(5);
    let filter = [Filter::parse("n>0").unwrap()];
    for (dimension, spread) in [(3usize, 0.5f32), (40, 0.2), (384, 0.3)] {
        let a = vectors(&mut numbers, 6000, dimension, spread);
        let b = vectors(&mut numbers, 3000, dimension, spread);
        for measure in [Measure::Cosine, Measure::L2, Measure::Dot] {
            // a segment with integers and one without, in one index
            let index = index(
                dir.path(),
                measure,
                &[(&a, true), (&b, false), (&a[..1000], true)],
            );
            for round in 0..8 {
                let q: Vec<f32> = match round {
                    0 => a[17].clone(),
                    1 => vec![0.001; dimension],
                    _ => (0..dimension)
                        .map(|_| numbers.unit() * (round as f32))
                        .collect(),
                };
                let filters: &[Filter] = if round % 3 == 0 { &filter } else { &[] };
                for limit in [1, 10, 200] {
                    let run = |integers: bool| {
                        search_counted(
                            &index,
                            &Query {
                                vector: &q,
                                limit,
                                filters,
                                integers,
                                threads: 0,
                                probes: None,
                                recall: None,
                            },
                        )
                        .unwrap()
                    };
                    let (exact, all) = run(false);
                    let (found, read) = run(true);
                    assert_eq!(
                        found,
                        exact,
                        "{}, dimension {dimension}, round {round}, {limit}",
                        measure.name()
                    );
                    assert_eq!(all.passed, all.scored);
                    assert_eq!(read.passed, all.passed);
                    assert!(read.scored <= all.scored);
                }
            }
        }
    }
}

#[test]
fn fewer_records_are_scored_from_their_vectors() {
    let dir = tempfile::tempdir().unwrap();
    let mut numbers = Numbers(8);
    let set = vectors(&mut numbers, 20000, 256, 0.3);
    for measure in [Measure::Cosine, Measure::L2, Measure::Dot] {
        let index = index(dir.path(), measure, &[(&set, true)]);
        let q: Vec<f32> = set[3].iter().map(|x| x + 0.05 * numbers.unit()).collect();
        let query = Query {
            vector: &q,
            limit: 10,
            filters: &[],
            integers: true,
            probes: None,
            recall: None,
            threads: 0,
        };
        let (hits, counts) = search_counted(&index, &query).unwrap();
        assert_eq!(hits.len(), 10);
        assert_eq!(counts.passed, 20000);
        // the query lies at one of twenty centres: the records of the
        // others are not read again
        assert!(
            counts.scored < 5000,
            "{}: {} scored",
            measure.name(),
            counts.scored
        );
    }
}

#[test]
fn vectors_that_the_integers_cannot_tell_apart() {
    // elements a thousand times smaller than the largest are all the
    // integer 0: every record must be scored from its vector
    let dir = tempfile::tempdir().unwrap();
    let mut set: Vec<Vec<f32>> = (0..500)
        .map(|i| vec![0.001 * (i as f32 / 500.0), 0.0005])
        .collect();
    set.push(vec![1.0, 1.0]);
    for measure in [Measure::L2, Measure::Dot] {
        let index = index(dir.path(), measure, &[(&set, true)]);
        let q = [0.0005f32, 0.0002];
        let run = |integers: bool| {
            search_counted(
                &index,
                &Query {
                    vector: &q,
                    limit: 5,
                    filters: &[],
                    integers,
                    threads: 1,
                    probes: None,
                    recall: None,
                },
            )
            .unwrap()
        };
        assert_eq!(run(true).0, run(false).0);
    }
    // vectors that are all zeros have the scale 1
    let zeros = vec![vec![0.0f32; 4]; 10];
    let index = index(dir.path(), Measure::L2, &[(&zeros, true)]);
    let (hits, _) = search_counted(
        &index,
        &Query {
            vector: &[1.0, 0.0, 0.0, 0.0],
            limit: 3,
            filters: &[],
            integers: true,
            threads: 1,
            probes: None,
            recall: None,
        },
    )
    .unwrap();
    assert_eq!(hits.iter().map(|h| h.record).collect::<Vec<_>>(), [0, 1, 2]);
}

#[test]
fn a_compaction_keeps_the_integers_and_check_compares_them() {
    let dir = tempfile::tempdir().unwrap();
    let mut numbers = Numbers(2);
    let set = vectors(&mut numbers, 100, 8, 0.3);
    let index = index(dir.path(), Measure::L2, &[(&set, true), (&set, false)]);
    drop(index);
    let path = dir.path().join("l2-2");
    compact(&path).unwrap();
    let index = Index::open(&path).unwrap();
    index.verify().unwrap();
    let s = &index.segments()[0];
    let (scale, steps) = index.integers(s).unwrap().unwrap();
    assert_eq!(steps.len(), 200 * 8);
    let largest = set.iter().flatten().fold(0f32, |m, x| m.max(x.abs()));
    assert_eq!(scale, largest);
    drop(index);
    // an integer changed, with every sum made right again, is found by
    // check: the body of the only segment starts at 64, its head is
    // 16 and 24 for each of three parts, and the integers are last
    let mut b = std::fs::read(&path).unwrap();
    let u64_at =
        |b: &[u8], at: usize| u64::from_le_bytes(b[at..at + 8].try_into().unwrap()) as usize;
    let entry = 64 + 16 + 2 * 24;
    let (at, len) = (64 + u64_at(&b, entry + 8), u64_at(&b, entry + 16));
    b[at + 8] ^= 1;
    let crc = aildb::format::bytes::crc;
    let sum = crc(&b[at..at + len]);
    b[entry + 4..entry + 8].copy_from_slice(&sum.to_le_bytes());
    let head = crc(&b[64..64 + 16 + 3 * 24]);
    b[32 + 24..32 + 28].copy_from_slice(&head.to_le_bytes());
    let block = crc(&b[32..32 + 28]);
    b[32 + 28..64].copy_from_slice(&block.to_le_bytes());
    std::fs::write(&path, &b).unwrap();
    let e = Index::open(&path).unwrap().verify().unwrap_err();
    assert_eq!(
        e.to_string(),
        "the integers of the segment 0 are not those of its vectors"
    );
}
