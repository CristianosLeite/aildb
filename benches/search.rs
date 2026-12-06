//! The measurements of `docs/performance.md`: `make bench`.
//!
//! Vectors that lie about centres are generated, an index of them is
//! built three ways (plain, with integers of 8 bits, with those and
//! groups), each is checked, and searches of it are timed warm: exact,
//! with `recall`, and with a filter. For the searches that may miss
//! records the share of the ten nearest that they found is counted.
//!
//! The environment says how much: `N` records (100000), `D` dimensions
//! (768), `CENTRES` (256), `QUERIES` (200), half of them near a centre
//! and half anywhere, `MEASURE` (cosine), `RECALL` (0.95).

use std::io::Write;
use std::path::Path;
use std::time::Instant;

use aildb::build::{Input, build};
use aildb::format::Measure;
use aildb::search::filter::Filter;
use aildb::search::{Query, search_counted};
use aildb::store::Index;

/// Numbers that are the same on every run and every machine.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }

    /// About a normal number: four uniform ones added.
    fn noise(&mut self) -> f32 {
        let mut sum = 0.0;
        for _ in 0..4 {
            sum += (self.next() as f32 / (1u64 << 31) as f32) * 2.0 - 1.0;
        }
        sum * 0.5
    }
}

fn env<T: std::str::FromStr>(name: &str, default: T) -> T {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn milliseconds(mut times: Vec<f64>) -> (f64, f64) {
    times.sort_by(f64::total_cmp);
    let at = |share: f64| times[((times.len() - 1) as f64 * share).round() as usize];
    (at(0.5), at(0.99))
}

/// The names of the records of a result.
fn names(index: &Index, query: &Query) -> (Vec<String>, u64, u64) {
    let (hits, counts) = search_counted(index, query).unwrap();
    let names = hits
        .iter()
        .map(|h| {
            let s = &index.segments()[h.segment];
            index
                .records(s)
                .unwrap()
                .get(h.record as usize)
                .unwrap()
                .name
                .to_string()
        })
        .collect();
    (names, counts.passed, counts.scored)
}

struct Timed {
    p50: f64,
    p99: f64,
    /// Of the ten nearest records, the share that was found, for the
    /// queries near a centre and for those anywhere.
    found: [f64; 2],
    /// Of the records that passed the filters, the share that was
    /// scored from its vector.
    scored: f64,
}

fn timed(
    index: &Index,
    queries: &[Vec<f32>],
    filters: &[Filter],
    recall: Option<f32>,
    integers: bool,
) -> Timed {
    fn query<'a>(
        vector: &'a [f32],
        filters: &'a [Filter],
        recall: Option<f32>,
        integers: bool,
    ) -> Query<'a> {
        Query {
            vector,
            limit: 10,
            filters,
            threads: 0,
            integers,
            probes: None,
            recall,
        }
    }
    let mut times = Vec::with_capacity(queries.len());
    let (mut found, mut wanted) = ([0u64; 2], [0u64; 2]);
    let (mut scored, mut passed) = (0u64, 0u64);
    // every page of the file is read once before a time is taken
    for q in queries.iter().take(8) {
        let _ = search_counted(index, &query(q, filters, recall, integers)).unwrap();
    }
    for (i, q) in queries.iter().enumerate() {
        let started = Instant::now();
        let (got, p, s) = names(index, &query(q, filters, recall, integers));
        times.push(started.elapsed().as_secs_f64() * 1000.0);
        passed += p;
        scored += s;
        if recall.is_some() {
            let (exact, _, _) = names(index, &query(q, filters, None, integers));
            wanted[i % 2] += exact.len() as u64;
            found[i % 2] += exact.iter().filter(|n| got.contains(n)).count() as u64;
        }
    }
    let (p50, p99) = milliseconds(times);
    Timed {
        p50,
        p99,
        found: [0, 1].map(|k| match wanted[k] {
            0 => 1.0,
            w => found[k] as f64 / w as f64,
        }),
        scored: if passed == 0 {
            0.0
        } else {
            scored as f64 / passed as f64
        },
    }
}

fn main() {
    // cargo gives a bench its own arguments, which are not read
    let n: usize = env("N", 100_000);
    let d: usize = env("D", 768);
    let centres: usize = env("CENTRES", 256);
    let asked: usize = env("QUERIES", 200);
    let recall: f32 = env("RECALL", 0.95);
    let measure = Measure::from_name(&env("MEASURE", "cosine".to_string())).expect("MEASURE");
    let dir = tempfile::tempdir().unwrap();
    let mut rng = Lcg(0x5eed);

    let started = Instant::now();
    let middle: Vec<Vec<f32>> = (0..centres)
        .map(|_| (0..d).map(|_| rng.noise()).collect())
        .collect();
    let records = dir.path().join("records.jsonl");
    let vectors = dir.path().join("vectors.f32");
    {
        let mut r = std::io::BufWriter::new(std::fs::File::create(&records).unwrap());
        let mut v = std::io::BufWriter::new(std::fs::File::create(&vectors).unwrap());
        for i in 0..n {
            let c = &middle[rng.next() as usize % centres];
            for x in c {
                v.write_all(&(x + rng.noise() * 0.35).to_le_bytes())
                    .unwrap();
            }
            writeln!(
                r,
                "{{\"name\":\"r{i}\",\"fields\":{{\"language\":\"l{}\",\"path\":\"dir{}/f{i}\",\"n\":{i}}}}}",
                i % 8,
                i % 16
            )
            .unwrap();
        }
    }
    let queries: Vec<Vec<f32>> = (0..asked)
        .map(|i| match i % 2 {
            0 => {
                let c = &middle[rng.next() as usize % centres];
                c.iter().map(|x| x + rng.noise() * 0.35).collect()
            }
            _ => (0..d).map(|_| rng.noise()).collect(),
        })
        .collect();
    println!(
        "{n} records of {d} dimensions about {centres} centres, measure {}, {asked} queries, {} threads; generated in {:.1} s",
        measure.name(),
        std::thread::available_parallelism().map_or(1, |t| t.get()),
        started.elapsed().as_secs_f64()
    );
    println!();
    println!("| index | build s | bytes | check s | search | p50 ms | p99 ms | found | scored |");
    println!("|---|---|---|---|---|---|---|---|---|");

    let variants: [(&str, bool, bool); 3] = [
        ("plain", false, false),
        ("int8", true, false),
        ("int8, groups", true, true),
    ];
    for (name, integers, groups) in variants {
        let file = dir.path().join("index.aildb");
        let started = Instant::now();
        let built = build(
            &file,
            &Input {
                records: &records,
                vectors: Some(&vectors),
                dimension: Some(d as u32),
                measure,
                integers,
                groups: groups.then_some(0),
            },
        )
        .unwrap();
        let build_s = started.elapsed().as_secs_f64();
        let index = Index::open(&file).unwrap();
        let started = Instant::now();
        index.verify().unwrap();
        let check_s = started.elapsed().as_secs_f64();
        let row = |search: &str, t: &Timed, with_found: bool| {
            let found = match with_found {
                true => format!("{:.3} near, {:.3} anywhere", t.found[0], t.found[1]),
                false => "all".to_string(),
            };
            println!(
                "| {name} | {build_s:.1} | {} | {check_s:.2} | {search} | {:.2} | {:.2} | {found} | {:.4} |",
                built.bytes, t.p50, t.p99, t.scored
            );
        };
        row(
            "exact",
            &timed(&index, &queries, &[], None, integers),
            false,
        );
        if groups {
            let text = format!("recall {recall}");
            row(
                &text,
                &timed(&index, &queries, &[], Some(recall), integers),
                true,
            );
        }
        if name == "plain" || groups {
            let language = [Filter::parse("language=l3").unwrap()];
            row(
                "exact, language=l3",
                &timed(&index, &queries, &language, None, integers),
                false,
            );
            let prefix = [Filter::parse("path^=dir5/").unwrap()];
            row(
                "exact, path^=dir5/",
                &timed(&index, &queries, &prefix, None, integers),
                false,
            );
        }
        drop(index);
        let _ = std::fs::remove_file(Path::new(&file));
    }
}
