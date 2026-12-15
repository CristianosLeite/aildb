---
title: Measurements and evaluation
last-verified: 2026-12-15
sources: benches/search.rs, examples/eval.rs, examples/answer.rs, tools/eval.sh, tools/eval-pt.sh, tools/answer.sh, docs/performance.md, docs/evaluation.md
status: current
---

# Measurements and evaluation

What was chosen for step 9 on 2026-12-06. It waits for review.

- **A bench of its own and no crate for it.** `benches/search.rs`
  has `harness = false` and prints a table. What is wanted is a
  median and a 99th percentile of a few hundred searches of a large
  file, not the statistics of a microbenchmark.
- **The time is of the library**, from a query vector to the hits
  with their names read. The start of a process and its output are
  the command's and are not in it.
- **A second table is of the executable** (2026-12-07), which the
  bench starts as a test does: a build and a compaction, searches
  that are each a process, and those after `dd` with `iflag=nocache`
  took the file out of the memory of the system, which asks for no
  right that a user has not. The memory of a build is the most
  `RssAnon` of `/proc/PID/status` that was seen every 2 ms: the
  pages of the files it maps are not its own to count.
- **A system that is a virtual machine does not tell near times
  apart** (2026-12-07). Under WSL 2 an exact search on 16 threads
  took 35 ms where 4 threads took 14 ms and the machine of the first
  tables 4 ms. What was measured there for the segments, the threads
  and the command is in the document with that said, and the rows
  wait for a run on a machine that is none.
- **The inversion of the threads was of WSL 2, not of every virtual
  machine** (2026-12-09). The Windows that has that WSL 2 is a guest
  of QEMU, and on it the same runs took 31 ms on one thread and 7 ms
  on sixteen, with no step from one segment to four. Its rows are in
  the document beside the others and correct what was read from
  them: an index of the records of one language alone is searched in
  half the time of the filter, which under WSL 2 was not told apart.
  Run to run the same row differs by up to a quarter there, so it
  closes no item: a machine that is no guest is still wanted. On
  Windows the bench is `cargo bench --bench search
  --no-default-features` with the variables of `make bench`, and
  has no memory of a build and no cold search, which it asks of
  Linux.
- **Half of the queries are near a centre and half anywhere.** The
  first are like the records, and `recall` gives them what it names.
  The second are unlike every record, and show that the share
  `recall` names does not hold for them: 0.548 at a million records
  for the search that read the groups of its table alone, 0.910 for
  the one that reads on. One number for both would hide it.
- **A change of the search is measured before and after on one
  system** (2026-12-06). The tables of `docs/performance.md` are of a
  system that was not at hand when `recall` was changed, so the rows
  of that change are of two runs on another, named there, and its
  times are compared with each other alone. The shares that are
  found do not depend on the system: the run before the change gave
  those of the tables.
- **A run is made on a machine that does nothing else.** A first run
  at a million records was made while a compilation ran, and its
  99th percentile of the plain exact search was 126 ms; alone it was
  74 ms. Only the second is in the document.
- **The corpora and the queries are those of aildb in AIL, not
  changed**, so that the two engines can be compared. The chunks are
  not the same: this engine cuts by lines alone.
- **The evaluation is an example of the package**,
  `examples/eval.rs`, which calls the library and loads the model
  once; the script only clones and indexes.
- **`build/` is where the corpora are cloned**, and is ignored by
  git.
- **The large collection is vectors that were published, not text
  that is embedded** (2026-12-07): the word vectors of fastText, a
  million of 300 dimensions, named by an address and a SHA-256 and
  fetched. A million chunks embedded here are hours of a machine,
  and what was to be known first is whether `recall` holds for
  vectors that a model made and no generator: it found 0.9806 for
  0.95. Every thousandth word is a query and no record, so no query
  finds itself. Rejected: queries that are records, which a search
  finds in their own group. The run with text that is embedded here
  stays in `docs/TODO.md`. Waits for review.
- **A report is of a run that was made to its end** (2026-12-15).
  `tools/eval-pt.sh` and `tools/answer.sh` wrote their lines within a
  group of commands that was tested as one, where the shell does not
  end at a command that fails: a run with a file that is no model
  printed a median of 68 searches that had all failed, with status
  0, in the place of the report before it. A step that fails now
  ends the run, and the lines of that run are shown and not kept.
  `BIN` and `OUT` let `tests/tools_eval_pt.rs` run the script with
  what `cargo test` built, in a directory of its own.
- **What an example prints is checked as it is printed**
  (2026-12-15). The least score of `examples/eval.rs` was printed
  with three decimals and could be above the score it was taken
  from, so `--min-score` with it left out the record the line
  counted; it is printed with every digit now. `examples/answer.rs`
  took an answer for "I do not know" when it had those words
  anywhere; it is the whole answer now, since the instructions ask
  for those words alone and what follows them has no passage behind
  it. A generator that says the words and then why is counted as
  not as expected: the figures of `docs/evaluation.md` say how
  often. `tests/example_eval.rs` and `tests/example_answer.rs` run
  the examples that `cargo test` builds.
- **A run of an evaluation takes away only what it made**
  (2026-12-15). `tools/eval-pt.sh` copied its texts into a directory
  by the name of the model in the directory of the reports, which it
  took away first: with `OUT` the directory of the model itself,
  that name was the model, and the file was gone before it was read.
  The texts are in a directory that `mktemp` makes for the run, and
  that alone is taken away; a path of the report that is no file
  ends the run before anything is written.
- **Two runs at a time share only the name of the report**
  (2026-12-15). The lines of a report were written to
  `<report>.part`, which two runs of one model shared: a run that
  was still indexing wrote on into the file that another had
  already renamed to the report, and a run that failed took the
  file of another away. They are written in the directory of the
  run and renamed when they are whole, in `tools/eval-pt.sh` and in
  `tools/answer.sh`, which has such a directory since. The test
  holds one run within its index by commands of its own in `BIN`
  while another ends or fails.
