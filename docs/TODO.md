# TODO

The work that is left, step by step, in the order it is taken. An item
is a checkbox under the section of its step. One item is one commit,
with its tests and its documents. When it is completed it is moved to
`BACKLOG.md`, under the same section; a step of which nothing is left
has no section here. The decisions behind the steps are in
`.agents/knowledge/architecture/`, and the questions still to be
decided in `.agents/knowledge/status/open-items.md`.

## 2. The file and its store

- [ ] `docs/format.md`: the file of an index. A header (the dimension,
  the measure, the identity of the model, the fields of a record),
  segments that nothing changes (vectors of binary32, a column of
  8-bit integers for the scan, records of a name and typed fields,
  the data of a record if it is kept, the groups of the segment) and
  a root appended at each publication (the segments that are alive,
  the records taken out, the manifest and the configuration of an
  indexed directory), each part with a CRC-32. What a reader
  validates, and the limits.
- [ ] `docs/durability.md`: what an append that was interrupted
  leaves, which root a reader takes, what is synced and when, the
  lock of a writer, and what is assumed for a loss of power.
- [ ] The writer and the reader of the header, a segment and a root.
- [ ] The reader of a file: mapped, the last valid root found from
  the end, every part validated.
- [ ] The lock of a writer, and status 5 for a second one.
- [ ] `aildb check`, and the statuses 3 and 4 for a file that is not
  valid or cannot be read; a test of each way a file is malformed.
- [ ] `aildb compact`: the file written again without what was taken
  out and replaced by a rename; on Windows a reader that has the file
  mapped while it is replaced, a test with two processes.
- [ ] Stop points behind a feature that the distributed executable
  has not, and a test that kills a writer at each and has `check`
  accept what is left.

## 3. The exact search

- [ ] `aildb build`: vectors of binary32 and records as JSON Lines
  into a file, with the measure `cosine`, `l2` or `dot`.
- [ ] `aildb search` by a vector: every record scored, the best kept,
  ties decided by the place of a record, JSON Lines out.
- [ ] Filters: a field equal to a value, a number compared or in a
  range, a prefix of a text.
- [ ] The scan on several threads, with the result of one thread.
- [ ] The scan on the column of 8-bit integers, the best scored again
  from binary32; how many of the exact result it keeps is measured.
- [ ] A test against an implementation of the three measures that
  shares no code with the engine.

## 4. The approximate search

- [ ] The groups of a segment: records near each other, cut by
  k-means on batches over the mapping, with no copy of every vector
  in memory.
- [ ] `search --probes N`: the groups nearest the query scored, and
  no other.
- [ ] `search --recall R`: `build` measures with queries drawn from
  its own records how many groups each value of `R` needs and writes
  that table in the segment.
- [ ] For `l2`, the bound of a group by which a search without
  `--probes` leaves groups out and prints what a scan prints.

## 5. Embeddings in the process

- [ ] `embed`: llama.cpp linked into the executable, a model file of
  GGUF named by a path, texts in and vectors out; a fake of it for
  the tests, which is no part of the distributed executable.
- [ ] The identity of a model: the SHA-256 of its file and the
  prefixes of a document and of a query.
- [ ] The features `cuda`, `vulkan` and `metal`.
- [ ] An image as the data of a record, embedded by a model whose
  texts and images share one space. It begins with an experiment: if
  llama.cpp gives no such embedding that can be used, the item stays
  here with what was found.

## 6. The index of a directory

- [ ] The files of a directory: those git lists in a work tree, every
  file outside one, no links.
- [ ] The chunker: a text file cut at its lines, a PDF file page by
  page, an image file whole.
- [ ] `aildb index`: the first run, with the model named once and
  kept in the file.
- [ ] A second run appends a segment of what changed and a root, and
  embeds nothing else.
- [ ] Runs that fail, overlap or are killed.
- [ ] `aildb search --text`: a query in words, embedded by the model
  of the index; the text of a record given back with it.
- [ ] Names of files beyond ASCII and a path of 260 bytes or more on
  Windows, a test each.

## 7. The MCP server

- [ ] `aildb mcp -d DIRECTORY` and `aildb mcp -s FILE`: the tool
  `search` with a query, a limit, filters and `recall`; a result is a
  name, its fields and its text.
- [ ] The model and the mapping kept between two calls, and the file
  read again after an append and after a compaction, a test of each.

## 8. The desktop interface

- [ ] `aildb` with no argument opens a window of iced; on Windows it
  lets the console go.
- [ ] The views: search by text and by a vector with a preview of a
  result, index and configuration, the browser of a file, build, the
  export for an MCP client; the recent and pinned targets and the
  theme kept in `gui.json`.
- [ ] A test of the flow that opens no window.

## 9. Measurements and evaluation

- [ ] `benches/`: a generator of vectors that lie about centres, with
  queries near them and far from them; `build`, `check` and `search`,
  warm and cold, exact, on 8-bit integers, with `--recall`, with a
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
