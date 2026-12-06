# TODO

The work that is left, step by step, in the order it is taken. An item
is a checkbox under the section of its step. One item is one commit,
with its tests and its documents. When it is completed it is moved to
`BACKLOG.md`, under the same section; a step of which nothing is left
has no section here. The decisions behind the steps are in
`.agents/knowledge/architecture/`, and the questions still to be
decided in `.agents/knowledge/status/open-items.md`.

## 2. The file and its store

- [ ] On Windows, a reader that has the file mapped while `compact`
  replaces it: a test with two processes, run on Windows.
- [ ] A writer that appends killed at each stop point, with `check`
  accepting what is left: it comes with `aildb index`, the first
  command that appends (step 6).
- [ ] `compact` in memory that does not grow with the index: it holds
  every record it keeps while it writes.

## 3. The exact search

## 4. The approximate search

- [ ] `build` in memory that does not grow with its input: it reads
  the records and the vectors whole, and `-g` holds a number for
  each record beside them. The means are found on a sample and the
  vectors are put in their new order in place, so the vectors are in
  memory once.
- [ ] The groups of an index that is appended to: each segment has
  its own, so an index of many small segments has many small
  groups until `compact` makes them again.

## 5. Embeddings in the process

- [ ] The features `cuda`, `vulkan` and `metal` are declared and were
  not built: each needs its toolkit, and a machine with a card to
  run it.
- [ ] Several texts in one batch of the engine: each text is a run
  of the model of its own.
- [ ] The executable needs the C++ library of the system beside it
  (`libstdc++`); the crate has a feature to link it in, not tried.
- [ ] An image as the data of a record, embedded by a model whose
  texts and images share one space. It begins with an experiment: if
  llama.cpp gives no such embedding that can be used, the item stays
  here with what was found.

## 6. The index of a directory

- [ ] A PDF file cut page by page, the number of a page as the lines
  of its record.
- [ ] An image file as one record; it waits for the image embedding
  of step 5.
- [ ] The data part compressed, if a measurement of an indexed
  directory shows what it saves.
- [ ] The tests of step 6 run on Windows and on macOS: the workflow
  runs them there, and no run of it was made. Names beyond ASCII and
  a path of more than 260 bytes have a test that passed on Linux.
- [ ] Many small segments after many runs: a search of them, and
  when a run should compact by itself.
- [ ] The records of one language together in a segment, if a
  measurement shows that a filter by language reads less.

## 7. The MCP server

- [ ] The server added to Claude Code and to Codex and called from
  each: the lines of `docs/mcp.md` for them were not tried.
- [ ] The tests of `tests/mcp.rs` on Windows, where a file that is
  replaced has no number that tells it from the one before.

## 8. The desktop interface

- [ ] The window used by a person, on Linux, on Windows and on macOS:
  the dialogs of the system, the console that Windows makes for an
  executable started from the desktop, the clipboard.
- [ ] `tests/gui_window.rs` on the machines of the workflow, which
  may have no adapter for the renderer that draws without a display.
- [ ] A run of the index that can be stopped from the window.
- [ ] The records of the browser beyond the first 200.

## 9. Measurements and evaluation

- [ ] `benches/`: a generator of vectors that lie about centres, with
  queries near them and far from them; `build`, `check` and `search`,
  warm and cold, exact, through the 8-bit integers with how many records are then
  scored from their vectors, with `--recall`, with a
  filter of a language and of a prefix of the path, at 10,000,
  100,000 and 1,000,000 records.
- [ ] A latency target. Proposed and waiting for review: a warm
  search of 1,000,000 records of 768 dimensions at the 99th
  percentile within 50 ms with 0.95 of the ten best records.
  `docs/performance.md` says whether the figures meet it.
- [ ] `make eval`: the corpora and queries of aildb in AIL
  (`example/eval/`), the hit rate and the mean reciprocal rank, and
  how many of the exact result the 8-bit scan and `--recall` keep.
- [ ] `make eval-large`: a collection of 1,000,000 records of real
  text. It needs a public corpus and hours of embedding, and is run
  when a machine is given to it.

## 10. Distribution

- [ ] `make dist`: an archive for each platform, with `LICENSE`,
  `NOTICE` and the revision it was built from.
- [ ] `make dist-check`: the archive run in a container without Rust,
  git and network.
- [ ] `Containerfile` and `docs/container.md`: an image of the
  executable built without the interface. SELinux and a graphics card
  given by podman are said to be unverified until a machine with them
  runs the check.
- [ ] `docs/install.md`: from the archive and a model file to a
  directory searched in words.
