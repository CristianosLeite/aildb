---
title: Measurements and evaluation
last-verified: 2026-12-06
sources: benches/search.rs, examples/eval.rs, tools/eval.sh, docs/performance.md, docs/evaluation.md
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
- **Half of the queries are near a centre and half anywhere.** The
  first are like the records, and `recall` gives them what it names.
  The second are unlike every record, and show that the share
  `recall` names does not hold for them: 0.548 at a million records.
  One number for both would hide it.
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
