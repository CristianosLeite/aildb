//! From a search to an answer, of `docs/evaluation.md`:
//! `cargo run --release --example answer -- DIRECTORY QUESTIONS SYSTEM
//! LLAMA GENERATOR [PASSAGES]`.
//!
//! aildb finds passages and writes no answer: a model that generates
//! text does, a program of its own. `DIRECTORY` was indexed by `aildb
//! index` with the text of its chunks kept. For each line of
//! `QUESTIONS`, which is a kind, a question, a path, a line of that
//! path and words, with tabs between them, the directory is searched
//! for the question, and
//! the `PASSAGES` nearest records, 4 if it is not given, are written
//! after one another, each under its name in brackets,
//! `[path:start-end]`, which is its file and its lines, or its page
//! for a PDF file. They and the question are given to `LLAMA`, the
//! program `llama-completion` of llama.cpp, with the model file
//! `GENERATOR` and the text of the file `SYSTEM`, which tells the
//! model to answer from the passages alone, to name the passage of
//! each statement, and to say `NÃO SEI` where they have no answer.
//!
//! A question of the kind `answered` has an answer at that line of
//! that path. If the passage that has the line is among those the
//! model was given, the question is as expected when what the model
//! wrote names that passage, has the words, and does not say `NÃO
//! SEI`. If the search did not find that passage, the model has no
//! evidence, and the question is as expected when it says `NÃO SEI`:
//! that is said in its line. A question of the kind `none`, whose
//! path and words are `-`, is as expected when the model says `NÃO
//! SEI`. A thought that the model wrote before its answer, between
//! `<think>` and `</think>`, is no part of the answer. The time of
//! the search, with the embedding of the question, and the time of
//! the generation, with the load of its model, are printed apart.
//! The status is 1 if a question was not as expected.

use std::path::Path;
use std::process::{Command, ExitCode, Stdio};
use std::time::Instant;

use aildb::embed::Options;
use aildb::error::{Error, Result};
use aildb::format::record::ValueRef;
use aildb::index::{Texts, index_path};
use aildb::search::{Query, search};
use aildb::store::Index;

/// What the model says where the passages have no answer.
const UNKNOWN: &str = "NÃO SEI";

/// Whether an answer is those words and nothing else, as the
/// instructions ask: its case and the points and spaces around it are
/// not looked at. An answer that says them and then answers all the
/// same was given no evidence for what it says after them.
fn only_unknown(answer: &str) -> bool {
    answer
        .trim_matches(|c: char| c.is_whitespace() || c.is_ascii_punctuation())
        .to_uppercase()
        == UNKNOWN
}

/// A passage that was found: its name, its path and its lines, its
/// score, its text.
struct Passage {
    name: String,
    path: String,
    lines: (i64, i64),
    score: f32,
    text: String,
}

/// The `limit` nearest passages of the question, with their text.
fn passages(index: &Index, vector: &[f32], limit: usize) -> Result<Vec<Passage>> {
    let hits = search(
        index,
        &Query {
            vector,
            limit,
            filters: &[],
            threads: 0,
            integers: true,
            probes: None,
            recall: None,
        },
    )?;
    let mut found = Vec::with_capacity(hits.len());
    for hit in hits {
        let s = &index.segments()[hit.segment];
        let record = index.records(s)?.get(hit.record as usize)?;
        let path = match record.field("path") {
            Some(ValueRef::Text(p)) => p.to_string(),
            _ => String::new(),
        };
        let data = index.data(s)?.ok_or_else(|| {
            Error::invalid("the index keeps no text: it was made with --no-store")
        })?;
        let line = |key: &str| match record.field(key) {
            Some(ValueRef::Integer(n)) => n,
            _ => 0,
        };
        found.push(Passage {
            name: record.name.to_string(),
            lines: (line("start"), line("end")),
            path,
            score: hit.score,
            text: String::from_utf8_lossy(data.get(hit.record as usize)?).into_owned(),
        });
    }
    Ok(found)
}

/// What the generator is asked: the passages, each under its name,
/// and the question.
fn prompt(found: &[Passage], question: &str) -> String {
    let mut text = String::from("Trechos:\n\n");
    for p in found {
        text.push_str(&format!("[{}]\n{}\n\n", p.name, p.text.trim_end()));
    }
    text.push_str(&format!("Pergunta: {question}\n"));
    text
}

/// What the generator wrote for a prompt: one turn of a conversation
/// by the template of its model, of 1024 tokens at the most, with the
/// most probable token taken each time.
fn generate(llama: &Path, generator: &Path, system: &Path, prompt: &str) -> Result<String> {
    let asked = std::env::temp_dir().join(format!("aildb-answer-{}.txt", std::process::id()));
    std::fs::write(&asked, prompt)
        .map_err(|e| Error::io(format!("cannot write {}", asked.display()), e))?;
    let done = Command::new(llama)
        .arg("-m")
        .arg(generator)
        .arg("-sysf")
        .arg(system)
        .arg("-f")
        .arg(&asked)
        .args(["-cnv", "-st", "--jinja", "--reasoning-budget", "0"])
        .args([
            "--no-display-prompt",
            "--temp",
            "0",
            "--seed",
            "1",
            "-n",
            "1024",
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    let _ = std::fs::remove_file(&asked);
    let done = done.map_err(|e| Error::io(format!("cannot start {}", llama.display()), e))?;
    if !done.status.success() {
        return Err(Error::invalid(format!(
            "{} ended with {}",
            llama.display(),
            done.status
        )));
    }
    Ok(said(&String::from_utf8_lossy(&done.stdout)))
}

/// The answer in what the generator printed: without a thought
/// before it and without the mark of the end of its text. A thought
/// that does not end, for the tokens it is given, has no answer
/// after it.
fn said(printed: &str) -> String {
    let answer = match printed.rsplit_once("</think>") {
        Some((_, after)) => after,
        None if printed.contains("<think>") => "",
        None => printed,
    };
    answer.replace("[end of text]", "").trim().to_string()
}

fn median(times: &mut [f64]) -> f64 {
    times.sort_by(f64::total_cmp);
    times.get(times.len() / 2).copied().unwrap_or(0.0)
}

fn run(args: &[String]) -> Result<bool> {
    let [dir, questions, system, llama, generator, rest @ ..] = args else {
        return Err(Error::Usage(
            "answer DIRECTORY QUESTIONS SYSTEM LLAMA GENERATOR [PASSAGES]".into(),
        ));
    };
    let limit = match rest {
        [] => 4,
        [n] => n
            .parse()
            .map_err(|_| Error::Usage(format!("{n:?} is no number of passages")))?,
        _ => return Err(Error::Usage("too many arguments".into())),
    };
    let dir = Path::new(dir);
    let lines = std::fs::read_to_string(questions)
        .map_err(|e| Error::io(format!("cannot read {questions}"), e))?;
    let mut texts = Texts::open(dir, &Options::default())?;
    let index = Index::open(&index_path(dir))?;
    let (mut searching, mut generating) = (Vec::new(), Vec::new());
    let (mut asked, mut expected, mut missed) = (0, 0, 0);
    for (n, line) in lines.lines().enumerate() {
        let parts: Vec<&str> = line.split('\t').collect();
        let [kind, question, path, at, words] = parts[..] else {
            return Err(Error::invalid(format!(
                "line {} of the questions is not a kind, a question, a path, a line and words",
                n + 1
            )));
        };
        let at: i64 = at.parse().map_err(|_| {
            Error::invalid(format!(
                "line {} of the questions: {at:?} is no line",
                n + 1
            ))
        })?;
        let began = Instant::now();
        let vector = texts.query(question)?;
        let found = passages(&index, &vector, limit)?;
        let searched = began.elapsed().as_secs_f64() * 1000.0;
        let began = Instant::now();
        let answer = generate(
            Path::new(llama),
            Path::new(generator),
            Path::new(system),
            &prompt(&found, question),
        )?;
        let generated = began.elapsed().as_secs_f64();
        // the passage that has the answer, if the search found it
        let evidence = found
            .iter()
            .find(|p| p.path == path && p.lines.0 <= at && at <= p.lines.1);
        let unknown = answer.to_uppercase().contains(UNKNOWN);
        let only = only_unknown(&answer);
        let as_expected = match (kind, evidence) {
            ("answered", Some(p)) => {
                !unknown
                    && answer.contains(&format!("[{}]", p.name))
                    && answer.to_lowercase().contains(&words.to_lowercase())
            }
            ("answered", None) | ("none", _) => only,
            _ => {
                return Err(Error::invalid(format!(
                    "line {} of the questions has the kind {kind:?}",
                    n + 1
                )));
            }
        };
        println!("{kind}: {question}");
        for p in &found {
            println!("  {:.3}  {}", p.score, p.name);
        }
        for line in answer.lines() {
            println!("  > {line}");
        }
        if answer.is_empty() {
            println!("  > (no answer: the generator ended before one)");
        }
        println!(
            "  {}{}; searched in {searched:.1} ms, generated in {generated:.1} s",
            if as_expected {
                "as expected"
            } else {
                "NOT as expected"
            },
            match (kind, evidence) {
                ("answered", None) => ": the search did not find the passage that answers",
                _ => "",
            },
        );
        if unknown && !only && evidence.is_none() {
            println!("  the answer says {UNKNOWN} and more than it");
        }
        println!();
        asked += 1;
        expected += usize::from(as_expected);
        missed += usize::from(kind == "answered" && evidence.is_none());
        searching.push(searched);
        generating.push(generated);
    }
    println!(
        "questions {asked}, as expected {expected}; the search did not find the passage of {missed}"
    );
    println!(
        "at the median: a search, with the embedding of its question, {:.1} ms; a generation, \
         with the load of its model, {:.1} s",
        median(&mut searching),
        median(&mut generating)
    );
    Ok(asked == expected)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("answer: {e}");
            ExitCode::from(e.status() as u8)
        }
    }
}
