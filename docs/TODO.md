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

## 5. Embeddings in the process

- [ ] The feature `metal` is declared and was not built: it needs a
  machine of Apple. `cuda` and `vulkan` were built and run
  (`docs/embedding.md`); no archive of a release nor the image is
  built with either: the executable for CUDA is 729 MB, and the one
  for Vulkan does not start where there is no `libvulkan.so.1`.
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
- [ ] The numbers at which a run compacts, 16 segments and more
  records taken out than kept: `make bench` has an exact search of
  16 segments within a tenth of that of one, and no other number of
  segments; what a compaction of a large index costs a run is not
  measured.
- [ ] The records of one language together in a segment, if a
  measurement shows that a filter by language reads less.

## 7. The MCP server

- [ ] Codex with a server that is started through `wsl.exe`, which
  gave its model no tool, and with a search in words: it was tried
  with an executable for Windows that has no embedding engine
  (`docs/mcp.md`).

## 8. The desktop interface

The window is the program `aildb-desktop`, in a repository of its
own since 2026-12-06; what is left of it is in its `docs/TODO.md`.

## 9. Measurements and evaluation

- [ ] The latency target waits for review: a warm search of
  1,000,000 records of 768 dimensions at the 99th percentile within
  50 ms with 0.95 of the ten best records. The exact search with
  the integers of 8 bits met it on the machine of
  `docs/performance.md`.
- [ ] What `make bench` does not measure: a cold search, a search
  through the command, `l2` and `dot`, numbers of threads between
  one and all, the memory of a build.
- [ ] `make eval-large`: a collection of 1,000,000 records of real
  text. It needs a public corpus and hours of embedding, and is run
  when a machine is given to it.

## 10. Distribution

- [ ] The archives for Windows and for macOS: `tools/dist.sh` builds
  the one of the system it is run on, and was run on Linux alone.
  The workflow `release.yml` runs it on the three systems for a tag
  and was not run: its first run is that of the tag of 0.3.0, and
  what fails there is fixed then.
- [ ] The archive for Linux on a system older than Debian 12, and
  for a processor that is not x86-64.
- [ ] The image on a host with SELinux, and with a graphics card
  given to the container: no machine with either was at hand.
- [ ] The release of 0.3.0: the branch `rust-engine` merged into
  `main`, the tag, and the archives of the three systems.
