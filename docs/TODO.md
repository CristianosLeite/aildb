# TODO

The work that is left, step by step, in the order it is taken. An item
is a checkbox under the section of its step. One item is one commit,
with its tests and its documents. When it is completed it is moved to
`BACKLOG.md`, under the same section; a step of which nothing is left
has no section here. The decisions behind the steps are in
`.agents/knowledge/architecture/`, and the questions still to be
decided in `.agents/knowledge/status/open-items.md`.

## 4. The approximate search

- [ ] The groups of an index that is appended to: each segment has
  its own or none until a run of `index` compacts, which it does
  after 16 segments. Until then a search by `recall` of queries
  unlike the records finds less than of one segment. The search
  reads on over the groups of every segment by one bound since
  2026-12-06, and found 0.332 against 0.910 of the ten nearest at
  1,000,000 records, where it had found 0.069 against 0.548
  (`docs/performance.md`). What is left is of the groups themselves:
  a segment of few records has fewer groups than its records have
  clusters, and their means say little. Groups made for the index
  and not for each segment, by a run that appends, were not tried.
- [ ] How far apart the records of a group lie, as a number of the
  groups part: a search by `recall` with `l2` needs it and computes
  it from 2 records of each group at every search, which costs a
  query that is like the records half a millisecond at 100,000
  records and is not exact. It is a change of the format. With it
  `--probes` could take the groups in that order too, and the table
  be measured so. In 16 segments such a search is no faster than
  the exact one, and slower under WSL 2 (`docs/performance.md`,
  2026-12-07 and 2026-12-09).

## 5. Embeddings in the process

- [ ] Metal on a card of Apple that is no virtual one: the feature
  was built and its test passed on a runner of GitHub, whose virtual
  card took three times what its processor took
  (`docs/embedding.md`).
- [ ] The work of the processor that is not the model, on a card: a
  scan of 100,000 vectors of 768 dimensions as a kernel of cubecl on
  wgpu, in a program that was not kept, took 12.1 ms at the median
  on the card of the processor and 8.0 ms on the other, after 0.39
  seconds to give the card the vectors, where `make bench` has 7.75
  ms on the processor and 4.27 ms with the integers of 8 bits
  (2026-12-06). Not taken up; the means of `build -g` were not
  tried.
- [ ] An image as the data of a record, embedded by a model whose
  texts and images share one space. It begins with an experiment: if
  llama.cpp gives no such embedding that can be used, the item stays
  here with what was found.
  Found on 2026-12-06, before any experiment: the crate of llama.cpp
  has the interface for it (`mtmd`, a feature that is not built
  here), and the development machine has no model file of that kind,
  so nothing was run. It waits for such a model, a GGUF file and its
  projector.

## 6. The index of a directory

- [ ] A PDF file whose pages are pictures of text gives no record,
  and so does one the reader cannot read: which files those are in
  practice, and whether another reader takes more of them.
- [ ] An image file as one record; it waits for the image embedding
  of step 5.

## 8. The desktop interface

The window is the program `aildb-desktop`, in a repository of its
own since 2026-12-06; what is left of it is in its `docs/TODO.md`.

## 9. Measurements and evaluation

- [ ] The latency target waits for review: a warm search of
  1,000,000 records of 768 dimensions at the 99th percentile within
  50 ms with 0.95 of the ten best records. The exact search with
  the integers of 8 bits met it on the machine of
  `docs/performance.md`.
- [ ] The rows of `make bench` that are of the threads, of the
  command and of the segments, on a machine that is no virtual one:
  they were run under WSL 2, where every thread is slower than four,
  and on 2026-12-09 on the Windows that has it, where the threads
  are as expected and which is itself a guest of QEMU
  (`docs/performance.md`). The memory of a build and the cold
  searches are measured on Linux alone.
- [ ] A collection of 1,000,000 chunks of text that this engine
  embeds, at 768 dimensions and with queries in words: `make
  eval-large` is of a million word vectors that were published, of
  300 dimensions. It needs a public corpus and hours of embedding,
  and is run when a machine is given to it.

## 10. Distribution

- [ ] An archive for macOS run on another machine than the one that
  built it, and with a model file: the workflow has each build and
  search an index of three records where it was built.
- [ ] The image on a host with SELinux, and with a graphics card
  given to the container: no machine with either was at hand.
- [ ] The release of 0.3.0: the branch `rust-engine` merged into
  `main`, the tag, and the five archives of the workflow.
