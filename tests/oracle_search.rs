//! The results of `aildb search` against scores computed here from
//! `docs/format.md`, "Scores", with no code of the engine: the test
//! gives the command records and a query, and works out by itself what
//! is to be printed.

mod common;

use std::ffi::OsStr;

use common::{aildb, write};

/// Numbers that are the same on every run.
struct Numbers(u64);

impl Numbers {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 11
    }

    /// A binary32 between -1 and 1.
    fn unit(&mut self) -> f32 {
        (self.next() % 2_000_001) as f32 / 1_000_000.0 - 1.0
    }
}

/// The vector divided by its length, as the page says: the length in
/// binary64 in the order of the elements, each quotient rounded.
fn normalized(v: &[f32]) -> Vec<f32> {
    let mut sum = 0f64;
    for x in v {
        sum += f64::from(*x) * f64::from(*x);
    }
    let len = sum.sqrt();
    v.iter().map(|x| (f64::from(*x) / len) as f32).collect()
}

/// A sum of terms in 16 partial sums, added in the pairs of the page.
fn sum16(terms: impl Iterator<Item = f32>) -> f32 {
    let mut p = [0f32; 16];
    for (i, t) in terms.enumerate() {
        p[i % 16] += t;
    }
    let a: Vec<f32> = (0..8).map(|j| p[j] + p[j + 8]).collect();
    let b: Vec<f32> = (0..4).map(|j| a[j] + a[j + 4]).collect();
    (b[0] + b[2]) + (b[1] + b[3])
}

/// What the command is to print for the query, by the page alone.
fn expected(measure: &str, vectors: &[Vec<f32>], query: &[f32], limit: usize) -> String {
    let (stored, q): (Vec<Vec<f32>>, Vec<f32>) = match measure {
        "cosine" => (
            vectors.iter().map(|v| normalized(v)).collect(),
            normalized(query),
        ),
        _ => (vectors.to_vec(), query.to_vec()),
    };
    // the sum of each record, and whether a lower one is nearer
    let mut sums: Vec<(f32, usize)> = stored
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let s = match measure {
                "l2" => sum16(q.iter().zip(v).map(|(a, b)| (a - b) * (a - b))),
                _ => sum16(q.iter().zip(v).map(|(a, b)| a * b)),
            };
            (s, i)
        })
        .collect();
    sums.sort_by(|x, y| {
        let by_sum = match measure {
            "l2" => x.0.partial_cmp(&y.0).unwrap(),
            _ => y.0.partial_cmp(&x.0).unwrap(),
        };
        by_sum.then(x.1.cmp(&y.1))
    });
    let mut out = String::new();
    for (rank, (s, i)) in sums.iter().take(limit).enumerate() {
        let score = if measure == "l2" { s.sqrt() } else { *s };
        // a zero is printed without its sign
        let score = if score == 0.0 { 0.0 } else { score };
        out.push_str(&format!(
            "{{\"rank\":{},\"score\":{},\"name\":\"r{}\",\"fields\":{{\"i\":{}}}}}\n",
            rank + 1,
            score,
            i,
            i
        ));
    }
    out
}

fn case(dimension: usize, count: usize, seed: u64, raw_file: bool) {
    let dir = tempfile::tempdir().unwrap();
    let mut numbers = Numbers(seed);
    let vectors: Vec<Vec<f32>> = (0..count)
        .map(|_| (0..dimension).map(|_| numbers.unit()).collect())
        .collect();
    let mut records = String::new();
    let mut raw = Vec::new();
    for (i, v) in vectors.iter().enumerate() {
        if raw_file {
            for x in v {
                raw.extend_from_slice(&x.to_le_bytes());
            }
            records.push_str(&format!("{{\"name\":\"r{i}\",\"fields\":{{\"i\":{i}}}}}\n"));
        } else {
            // the shortest decimal of a binary32 reads back as itself
            let list: Vec<String> = v.iter().map(|x| x.to_string()).collect();
            records.push_str(&format!(
                "{{\"name\":\"r{i}\",\"fields\":{{\"i\":{i}}},\"vector\":[{}]}}\n",
                list.join(",")
            ));
        }
    }
    let records = write(dir.path(), "r.jsonl", records.as_bytes());
    let raw = write(dir.path(), "v.bin", &raw);
    for measure in ["cosine", "l2", "dot"] {
        let file = dir.path().join(measure);
        let d = dimension.to_string();
        let mut args: Vec<&OsStr> = vec![
            "build".as_ref(),
            file.as_os_str(),
            "-r".as_ref(),
            records.as_os_str(),
            "-m".as_ref(),
            measure.as_ref(),
        ];
        if raw_file {
            args.extend_from_slice(&["-v".as_ref(), raw.as_os_str(), "-d".as_ref(), d.as_ref()]);
        }
        let r = aildb(&args);
        assert_eq!(r.code, Some(0), "{}", r.err);
        for (n, limit) in [(0, 10), (1, 1), (2, count + 5)] {
            // a query drawn like the vectors, and one that is a record
            let query: Vec<f32> = match n {
                1 => vectors[count / 2].clone(),
                _ => (0..dimension).map(|_| numbers.unit()).collect(),
            };
            let mut q = Vec::new();
            for x in &query {
                q.extend_from_slice(&x.to_le_bytes());
            }
            let q = write(dir.path(), "q.bin", &q);
            let k = limit.to_string();
            let r = aildb(&[
                "search".as_ref(),
                file.as_os_str(),
                "-q".as_ref(),
                q.as_os_str(),
                "-k".as_ref(),
                k.as_ref(),
            ]);
            assert_eq!(r.code, Some(0), "{}", r.err);
            let want = expected(measure, &vectors, &query, limit);
            assert!(
                r.out == want,
                "{measure}, dimension {dimension}, {count} records, query {n}:\n{}\nwanted:\n{}",
                r.out.lines().take(3).collect::<Vec<_>>().join("\n"),
                want.lines().take(3).collect::<Vec<_>>().join("\n"),
            );
        }
    }
}

#[test]
fn dimensions_about_the_sixteen_partial_sums() {
    for (dimension, seed) in [
        (1, 1),
        (2, 2),
        (15, 3),
        (16, 4),
        (17, 5),
        (31, 6),
        (32, 7),
        (33, 8),
        (100, 9),
    ] {
        case(dimension, 200, seed, dimension % 2 == 0);
    }
}

#[test]
fn the_dimension_of_an_embedding() {
    case(768, 3000, 11, true);
    case(1024, 500, 12, false);
}

#[test]
fn more_records_than_one_task_of_a_thread() {
    case(8, 20000, 13, true);
}
