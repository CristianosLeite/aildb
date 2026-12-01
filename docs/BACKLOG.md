# Backlog

The work that is done: every item that was in [TODO.md](TODO.md) and has been
completed, under the section it had there.

## 0. Decisions before the first code

- [x] `REQUIREMENTS.md`: the amendment drafted on 2026-11-21 was accepted by
  the user the same day and applied, eleven passages: tests, harness and
  chunker in AIL; raw binary32 and tab-separated inputs; the AIL repository
  and a local open model for the example; JSON Lines with the score also as
  bits; `build` normalizes; a read-only mapping and the binary32 statements
  of AIL; two CRC-32; no stop point in the shipped executable; the oracle in
  AIL; the Python binding of LanceDB.
- [x] Stop points of the interruption tests: a second executable,
  built by the tests from the same sources, is what was meant (user,
  2026-11-21).
- [x] Tolerances: the same bits for a sum in the order of the engine, 1e-12
  for another order, about 1e-5 against LanceDB (user, 2026-11-21).
- [x] The licence: aildb is distributed under the Apache License 2.0
  (user, 2026-11-21); its text is the file `LICENSE`.
- [x] Overlapping builds: `flock` on `<destination>.lock` (user, 2026-11-21).
- [x] Semantics: path prefix by bytes, language by equality, the empty
  index valid, a filter that matches nothing gives no line and status 0;
  the statuses 0 success, 2 usage, 3 invalid file or input, 4 I/O, 5 build
  in progress, 6 published without confirmed durability (user,
  2026-11-21).
- [x] The limits of k, dimension and count: in `docs/format.md`, chosen by
  the agent when the format was written.
- [x] Git: the repository was initialized on 2026-11-21, with a
  `.gitignore`. Its remote is https://github.com/CristianosLeite/aildb,
  public, under the name `aildb`, made and pushed to on 2026-11-21
  (user).

## 1. binary32 in AIL (work in the AIL repository)

- [x] `f4to8 a as x` and `f8to4 a as x`: rows of `optab`, cases in
  `tests/insn.cases`, tests, `docs/language.md`.
- [x] `fdot4 a p q n as x`, with the loop `movss` / `cvtss2sd reg,reg` /
  `mulsd` / `addsd`; a test that its bits are those of `f4to8`, `fmul` and
  `fadd` in order.

Both are commits of the branch `binary32` of the AIL checkout (`d5f236b`
and `a5b4559`, 2026-11-21); `make test` passed there.
- [x] Move `ail.pin` to the revision that has the three statements:
  `a5b4559`, the head of the branch `binary32`, which was on the remote of
  the AIL repository on 2026-11-21. A clone of this repository on that day
  fetched it, built the compiler from the seed and passed `make test`.
  The branch was merged into `main` there afterwards (`e8acf57`) with
  its commits kept, so the pin stays.
- [x] Float literals in AIL (user's proposal of 2026-11-21, asked for on
  2026-11-24 with every open item): `1.5`, `-0.25`, `2.5e-3` are the
  64 bits of the nearest double wherever a number is read. Written in
  the AIL repository, its branch `float-literals` and its pull request
  32, at `f800bb2`: the compiler reads a literal with `numdouble` of
  `lib/std/num.aiw`, and its `make test` passes. They are in AIL since
  its version 0.1.2, which `Ailfile` asks for; aildb writes no float
  literal yet.

## 2. Skeleton

- [x] `ail.pin`, `tools/ail.sh` and the link `lib -> ail/lib`, as ail-bench
  has them.
- [x] `Makefile`: the compiler linked from `ail/`, one executable `aildb`
  from `src/aildb.aiw`, compiled into a temporary file and moved.
- [x] `tests/run.sh` in the manner of AIL (`name.aiw` with `name.out`,
  `name.code` or `name.err`), and the indentation check.
- [x] `aildb` with no command or an unknown one: usage on stderr and the
  usage status.

## 3. The documented format

- [x] `docs/format.md`: header (magic, version, flags, dimension, count,
  offsets and sizes of the sections), the model identifier and the source
  revision, records of fixed size, strings, the vectors aligned to 4096;
  the two CRC-32 and what each covers; how normalization is recorded;
  precision and tolerance of a score; limits.
- [x] `docs/usage.md`: the three commands, their options and statuses; the
  inputs (raw binary32, TSV columns) and the JSON Lines of the results,
  with the order of the fields.

## 4. Libraries (`src/lib/`, each with tests)

- [x] CRC-32 with eight tables, tested against known values of zlib.
- [x] A double as decimal and as 16 hexadecimal digits; a JSON string.
- [x] An unsigned number from text, lines and tab-separated fields, a
  prefix test.
- [x] Top-k of (score, ordinal) in a bounded workspace, ties by ordinal.
- [x] binary32 to binary64 with integer statements, kept for the oracle:
  `tests/lib/wide.aiw`, with the tests and not in `src/lib/`, since the
  oracle shares nothing with the engine.

## 5. Reading a snapshot, and `check`

- [x] Open, `fstat`, map read-only; validate lengths, offsets, counts and
  arithmetic before any access; verify the CRC-32 of header and metadata.
- [x] `check`: also the CRC-32 of the vectors; prints record count,
  dimension and model identifier.
- [x] Tests on files written by hand: unknown version, each field out of
  range, truncation, one vector byte changed with the length kept.

## 6. `build`

- [x] The part of the file before the vectors put together in memory as
  `docs/format.md` says (`src/lib/pack.aiw`): split from the item that
  wrote the file, whose rest went to the items of the inputs and of the
  publication.
- [x] Read the vectors, the TSV, the model identifier and the source
  revision when there is one; reject a wrong length, a value that is not
  finite, a zero vector, a path with a tab; normalize in binary64 and round
  with `f8to4`; write the file as `docs/format.md` says, through a
  temporary file and a rename.
- [x] Publication: lock, temporary file in the destination directory,
  `fsync`, validation with the reader of step 5, `rename`, `fsync` of the
  directory; write and sync
  failures reported, and the case of a rename that succeeded with a
  directory sync that failed.
- [x] `docs/durability.md`: the filesystem and storage assumptions for a
  loss of power.

## 7. `search`

- [x] Read the query (file or stdin), reject a wrong dimension, a value
  that is not finite, a zero vector, a limit that is not positive, a model
  identifier that differs; normalize.
- [x] Filters before scoring, the scan with `fdot4` over buffers allocated
  once, top-k, JSON Lines with the first line of source revision and model.

## 8. Acceptance checks 2 and 3

- [x] The oracle: an AIL program apart from the engine, with its own
  reader and loop; the same top-k and the same bits on generated files.
  Empty collection, a filter with no match, equal scores in record order,
  k above the eligible count. The difference to a cosine that divides by
  the norm of the stored vector is reported apart.
- [x] Malformed inputs of `build` and `search`, each with its diagnostic
  and status.
- [x] Interruption: the test executable with stop points before and after
  `rename`, and kills at varying moments of the shipped one; the
  destination is absent, or a complete old or new snapshot.
- [x] A failed rebuild keeps the previous file; an overlapping build is
  rejected; readers that opened before a rebuild finish on the old file.

## 9. The example, and acceptance check 1

Acceptance check 1: build a snapshot for a real repository, query it end
to end, and verify that results identify the expected source lines; copy
the file to another path and verify the same query results.

- [x] The chunker in AIL: `build/chunk`, from `example/chunk.aiw`, cuts
  the `.aiw` and `.md` files of a list into chunks of whole lines, a
  function or a section each, 40 lines and 1500 bytes at most, and writes
  the TSV and the text of each chunk; `docs/example.md` has the rules.
- [x] The embedding step outside the engine: nomic-embed-text (user,
  2026-11-21) run by Ollama, asked by `example/embed.py`, a Python
  program of the standard library that writes the raw binary32.
- [x] `make example`: chunk, embed, build, check, copy, and
  `build/example-check` with the queries of `example/queries.tsv`, whose
  expected lines are among the five results, and the same bytes from the
  copy. Passed on 2026-11-21; `docs/example.md` has the output and the
  four queries of ten that were taken out.

## 10. Measurement, and acceptance check 4

Acceptance check 4: measure top-10 at 10,000 and 100,000 vectors of 768
dimensions. Report median and p95 end-to-end latency for cold and warm
file-cache conditions, search time apart from startup, peak resident
memory, and file size. Compare exact search with the Python binding of
LanceDB on the same inputs and report the hardware, revisions, commands,
cache procedure, and rounds. Use the results to decide whether approximate
indexing or parallel scans are warranted, and measure again the choice of
a read-only mapping. Give both engines the same stored vector values,
query and result limit; define the timing boundaries for process startup,
snapshot or table opening, search and result materialization; document
how cold-cache conditions are verified for each engine's files and how
mapped pages contribute to reported peak resident memory.

- [x] The harness in AIL: `build/bench-run` runs a command for a number
  of rounds, warm or with the files put out of the cache by `fadvise64`
  and verified with `mincore`, and reports wall time, the parts of it
  that `build/aildb-times` says (startup, opening, search, output), the
  processor time and the peak resident memory; `bench-gen` makes the
  inputs and `bench-scan` reads the vectors in three ways.
- [x] The same stored values, query and limit in LanceDB through its
  Python binding: `bench/lance_make.py` copies the vectors of a snapshot
  into a table, `bench/lance_query.py` searches it and says its moments,
  `bench/lance_same.py` compares the answers, and `make bench` runs all
  of it. `docs/performance.md` has the boundaries of each time, how the
  cold cache is verified for the files of each engine, and how mapped
  pages count in the peak resident memory.
- [x] `docs/performance.md` with the figures at 10,000 and 100,000 vectors
  of `make bench` on 2026-11-21, and the decisions: the read-only mapping
  stays, and version 1 has no approximate index and no parallel scan.

## 11. Release

- [x] `README.md`: how to build, the three commands on an index of
  three vectors with the output they print, the example, and the times of
  a query from `docs/performance.md`.
- [x] The MIT notice of AIL for an executable that is passed on, since
  the code of its library is compiled into `build/aildb`: the file
  `NOTICE`, which goes with an executable beside `LICENSE`.
- [x] `AGENTS.md` and the knowledge base brought up to date for the
  release: the section "State" says that version 1 is written and not
  released, and the pages that spoke of work to come say what was done.
- [x] A mechanism of versions that AIL and everything derived from it
  share (user, 2026-11-22): the manifest `Ailfile` and the command `ail`
  of AIL, its pull requests 17 to 26.
- [x] The release: the tag `v0.1.0`, the version in `Ailfile`, at
  `467b91b` (2026-11-22, at the user's word), after the packages were in
  `main` of AIL and AIL had its own tag `v0.1.0`, at its `9b94a9b`. No
  executable is published.
- [x] The archive of a release: `make dist` (`tools/dist.sh`) takes the
  sources of a tag out of git, builds them with the command of AIL and
  packs `aildb`, `LICENSE`, `NOTICE` and `BUILD`, which names the
  revisions of aildb and of AIL, into
  `build/dist/aildb-<version>-x86_64-linux.tar.gz`, with its `.sha256`;
  `make dist-check` (`tools/dist-check.sh`) runs `build`, `check` and
  `search` of the unpacked executable in a Docker container without AIL.
  The archive is for `v0.1.0` (user, 2026-11-22). Attaching it to the
  release is left in `TODO.md`.
- [x] The archives attached to their releases (user, 2026-11-24: every
  open item). The release of `v0.1.1` had its two files already,
  `aildb-0.1.1-x86_64-linux.tar.gz` and its `.sha256`: downloaded on
  2026-11-24, the checksum holds, and `BUILD` names aildb `355920b` and
  AIL `cae2e92`. For `v0.1.0`, `make dist REV=v0.1.0` with the command
  of AIL built at its tag `v0.1.0` (`9b94a9b`) made
  `aildb-0.1.0-x86_64-linux.tar.gz` with the checksum
  `618f98babd39b9c4f8f884d0b01a471ddca0313ee58712a882ebafe264d8f49a`,
  the one of the archive made on 2026-11-22; `make dist-check` passed
  on it, and the archive and its `.sha256` were uploaded to the release
  of `v0.1.0`, which is still a draft.
- [x] The version 0.1.1 (user, 2026-11-22: every package of the family
  to 0.1.1, with AIL): `Ailfile`, `mcp/Ailfile` and
  `example/consumer/Ailfile` say it and ask for AIL 0.1.1, the server
  names ail-extensions 0.1.1, and the tag `v0.1.1` names the merge of
  the change. It is the first version with the fix of the named pipe,
  the evaluation, the archive of a release and the MCP server.
- [x] The version 0.1.2 (user, 2026-11-24: the pull requests 18 to 25
  merged and a new version published; the number is the agent's, the
  one of the AIL it asks for): `Ailfile` and `mcp/Ailfile` say it, and
  `aildb-mcp` names it to a client. It is the first version with step
  17, the index of a directory, the search by text, the two providers
  and `aildb-mcp -d`, with the fixes of its five reviews, and the first
  whose archive has four executables. `example/consumer` stays at
  0.1.1, the tag whose library it builds. `make test` passes with the
  command of the release of AIL 0.1.2: 49 tests, the one of the
  consumer and three of `mcp/`.
- [x] The version 0.2.1 of aildb (user, 2026-11-30, after the pull
  requests 36, 37 and 38 were merged at the user's word: "Pode fazer
  o merge dos PR e publicar a versão v0.2.1 do aildb"). `Ailfile` and
  `mcp/Ailfile` say 0.2.1, `aildb-mcp` names it to a client, and the
  README names its archive. It is the first version with
  `aildb-llama-server`, so its two archives have five programs, and
  the first whose tests run for Windows. `example/consumer` stays at
  0.1.1. The tag `v0.2.1` is to name the merge of the branch
  `version-0.2.1`, and the line `ail` stays 0.2.5.
- [x] The version 0.2.2 of aildb (user, 2026-11-30, after the pull
  request 42 was merged at the user's word: "Pode mesclar e publicar
  a v0.2.2 do aildb"). `Ailfile` and `mcp/Ailfile` say 0.2.2,
  `aildb-mcp` names it to a client, and the README names its
  archive. It is the first version built by AIL 0.2.7, which the
  line `ail` asks for, and the first with `Containerfile` and the
  checks of an image and of a pod. The programs do what those of
  0.2.1 do. `example/consumer` stays at 0.1.1. The tag `v0.2.2` is to
  name the merge of the branch `version-0.2.2`.
- [x] The version 0.2.3 of aildb (2026-11-30, after the pull request
  44 was merged). `Ailfile` and `mcp/Ailfile` say 0.2.3, `aildb-mcp`
  gives that name to a client, and `README.md` names its archive. It
  is the first version whose `aildb index` writes the records of a
  snapshot in the order of their languages (step 13 below); an index
  of an earlier version is written again by its first run. Its
  archives have the five programs, built by AIL 0.2.7. `example/consumer`
  stays at 0.1.1. The tag `v0.2.3` is to name the merge of the branch
  `version-0.2.3`.

## 12. aildb as a package

- [x] The search as a library, `src/lib/search.aiw`: `searchquery`,
  `searchrun`, `searchcount` and `searchhit`, taken out of `query`,
  `scan` and `results` of `src/main.aiw`, which now calls them; the files
  of `src/lib/` name what they need with `use`. `tests/lib_search.aiw`.
- [x] aildb as a package: `Ailfile` with its executables, built and
  tested by `ail`; `ail.pin`, `tools/ail.sh`, `tests/run.sh` and
  `tests/indent.sh` are gone, the Makefile is the command and the two
  targets it has no word for, and the corpus of the example has its own
  pin.
- [x] A project that imports aildb, `example/consumer`: made with
  `ail new` and `ail add --path`, it searches a snapshot through
  `use "aildb:src/lib/search.aiw"`, and its test shows the bits of the
  scores that the command prints. `docs/library.md`.
- [x] `example/consumer` names aildb by its address and the version
  0.1.0, in place of its directory: `ail add` with the address wrote the
  line `dep` and `Ailfile.lock`, with the revision of the tag `v0.1.0`.
- [x] `example/consumer` names aildb by the version 0.1.1: `ail add`
  wrote the line `dep` and the lock, with the revision of the tag
  `v0.1.1`.

## 13. The measurements in a repository of their own

- [x] A snapshot with groups, and a search that leaves groups out
  (2026-12-01). `build -g RECORDS` cuts the records into groups of at
  most that many, a group that is larger in two by the two means of
  its vectors, and writes the format's version 2: a tree of the
  groups, and for each node the mean of its vectors, a radius and the
  square of the length of the mean ([format.md](format.md#version-2-a-tree-of-groups),
  `src/lib/split.aiw`). `search` goes down the tree and leaves a node
  out when no record of it can score as high as the worst of its
  selection, so it prints what a search of every record prints, the
  bits of the scores too (`tests/cli_groups.aiw`); `search -a GROUPS`
  scores that many groups at most, the nearest first, and may miss
  records. `check` verifies the bounds (`tests/snap_tree.aiw`). A
  snapshot is of version 1 unless `-g` is given.

  What it gains depends on where a query lies. The figures are of a
  program in no repository that calls `src/lib/search.aiw` in one
  process, the mean of its queries, warm, on 2026-12-01 on an Intel
  Core i7-12700H with AIL at `b5d5df9`:

  | Vectors | Queries | Every record | With groups | With `-a` |
  |---|---|---|---|---|
  | 3,000,000 of 16 dimensions, groups of 64 | 200, each a stored vector moved a little, the best 5 | 30.0 ms | 0.043 ms, the same results | |
  | 100,000 of 768 dimensions drawn about 300 centres, groups of 256 | 50 drawn the same way, the best 10 | 34.9 ms | 35.5 ms, the same results | 16 groups of 777: 1.1 ms and 486 of the 500 records; 64 groups: 3.4 ms and 499 |
  | 3,266 of 768 dimensions, the corpus `ail` of `make eval`, groups of 64 | its 10 queries, the best 10 | 1.2 ms | 1.1 ms, the same results | 16 groups of 84: 0.25 ms and 86 of the 100 records; 32 groups: 0.47 ms and 99 |

  So a search without `-a` gains where the vectors have few
  dimensions and the query lies among them, and nothing at 768
  dimensions, where no group was left out; there the gain is that of
  `-a`, at the cost of records, which is to be measured on more than
  ten queries (`TODO.md`). `build -g 64` of the 3,000,000 vectors
  took 34 seconds and of the 100,000 took 17, where `build` takes
  under one, and `check` 2.3 and 2.6 seconds.

  Two bounds were tried before the one that is written. A box of the
  least and greatest elements of a node, with the greatest product
  the query can have in it, cost three times the bytes and left the
  99th percentile of the searches of the proof of concept at 52 ms.
  The score of the mean and the radius added to it is right but
  loose by the radius itself where the true bound is loose by its
  square, and was slower than the box. The one that is written takes
  the distance of the query from the mean, and the radius off it.

  The searches of the proof of concept of 2026-11-29, 3,000,000
  vectors with two dimensions more so that the cosine gives the
  Euclidean order, gain nothing from the groups: its queries lie far
  from every vector, and the service that answers them with aildb
  still ran out of time under the load of its test (`TODO.md`, the
  Euclidean distance).
- [x] How many records `search -a` finds on the corpora of the
  evaluation (2026-12-01): `make eval-groups`, with
  `build/example-recall` (`example/recall.aiw`), which counts how many
  of the ten best records of a search one with `-a` prints, for the
  queries of a corpus and for chunks as queries. For 0.95 of the
  records of a query in words it takes a sixth of the groups of 16
  records on `ail` and more than a third of those of 64 and of 256,
  so `-a` is recommended for nothing yet
  ([evaluation.md](evaluation.md#groups-and-search--a)).
- [x] The groups of `build -g` made better for `search -a`
  (2026-12-01). `search -a` takes the groups by the distance of the
  query from the mean of each, and no longer by the nearest node of
  the tree that waits; and `build -g` puts each record in the group
  whose mean is nearest, among sixteen groups near it, three times,
  and makes the tree of the means of those groups. On 69,495 chunks
  of CPython with a hundred queries in words, 196 of 2,028 groups
  give 0.957 of the ten best records; with the groups made by cuts
  alone 196 of 1,932 gave 0.913
  ([evaluation.md](evaluation.md#groups-and-search--a)). `build -g
  64` of those records took 23.5 seconds where it took 13.6 (one run
  each by hand, the same machine).
- [x] Groups in the index of a directory (2026-12-01): `aildb index
  -g RECORDS`, kept as the line `groups` of the configuration, writes
  a snapshot of version 2 whose groups are of one language each, so
  the records of a language are still one run of the file, and
  `search --text` takes `-a`. `splitbuild` takes a class for each
  record for it. `tests/cli_index_groups.aiw` has the searches of the
  same files with groups and without, which print the same
  ([index.md](index.md#which-files-are-taken)).
- [x] `build -g` in less time (2026-12-01). The two means of a node
  of 8192 records or more are found from 4096 to 8191 of them and
  every record then put with the nearer; the nodes of a level are
  done by tasks, some nodes each, and so are the halves a record
  goes to and the groups it is compared with when it is put again.
  The snapshot is the same bytes on one thread and on twenty. `build
  -g 64` of the 69,495 chunks of `cpython`, 768 dimensions, took 6.9
  seconds and 658,568 KiB at the most, where it took 21.3 seconds
  before; on one processor it took 20.3 (one run each by hand with
  `/usr/bin/time`, the machine of the evaluation, 20 processors).
  What is left is its memory (`TODO.md`).
- [x] `bench/`, `make bench` and the tests `bench_stat` and `bench_tools`
  moved to the repository aildb-bench (user, 2026-11-22), a package of
  AIL that names aildb as a dependency; `src/hook.aiw` and the moments of
  `search` stay. Its report names the revisions of the engine, of the
  harness and of the compiler and the command of each measurement.
  `docs/performance.md` keeps the figures of 2026-11-21, made here at
  `4a21a3e`.
- [x] In aildb-bench, the measurements extended: the two filters, a
  process that keeps the snapshot or the table open (`bench-stay`, on
  `src/lib/search.aiw`; `LANCE_STAY` for LanceDB), with the opening apart
  from a search, warm and cold for both, and 1,000,000 records. Run on
  2026-11-22 for aildb 0.1.0; no target and no decision (user,
  2026-11-22).
- [x] In aildb-bench, `bench_tools` takes a memory line of 0 as a
  measurement (its commit `119c533`): a line `=` is to be there with a
  number, and the reader of `/proc/self/status`, `hooknumber`, says no
  number for a line that is absent or has no digit, with a test of its
  own.
- [x] In aildb-bench, the run made again on a machine that is left
  alone (2026-11-30, its branch `measure-ail-0.2.6`): aildb 0.2.1
  built by AIL 0.2.6 (user, 2026-11-30: the current version), with
  which `make test` here passes too. Nothing else was compiled or
  tested on the machine during the run, and the 95th percentiles of
  aildb are near their medians. A process a query without a filter
  took a median of 4.0, 38.5 and 386.7 ms warm and 17.6, 183.2 and
  2218.8 ms cold at 10,000, 100,000 and 1,000,000 records, and a
  search in a process that stays 3.4, 36.0 and 357.5 ms; the report
  and every table are in `docs/performance.md` of aildb-bench. No
  target and no decision (user, 2026-11-29).
- [x] aildb-bench published (2026-11-22, at the user's word): https://github.com/CristianosLeite/aildb-bench,
  public, its `main` pushed as it was.
- [x] Why a cold search with the language filter was slower than one
  without a filter, looked into on 2026-11-30, after a proof of concept
  showed what an order of the records by what is discrete is worth,
  and the records of `aildb index` in
  the order of their languages for it (`src/lib/group.aiw`,
  `tests/lib_group.aiw`; [index.md](index.md)). The search skipped the
  score of a record of another language and still read every vector
  from the drive: with one record of four taken, each page it touched
  had the kernel read the pages around it, 4,166 faults that waited
  for the drive where the scan of everything has 1, and the whole
  file was in the cache afterwards. With the records of a language
  together it reads that part alone. On 100,000 records of 768
  dimensions, `build/bench-run 31 2` of aildb-bench with `aildb
  search -k 10 -l markdown` of aildb 0.2.1 built by AIL 0.2.6, on a
  Core i7-12700H with the files on ext4 of an NVMe drive, the medians
  were 255.035 ms cold and 16.829 warm for the snapshot of the
  measurements and 47.514 and 12.402 for the same records put in the
  order of their languages by a script, with a peak resident memory
  of 282,052 and 77,652 KiB cold. A snapshot of an earlier version is
  written again by the first run, with nothing asked of the provider:
  seen with the `aildb` of the archive of 0.2.2 and the one of this
  branch on one directory, each writing the snapshot of the other
  again with `"embedded":0`, and `tests/cli_index_upgrade.aiw` makes
  such a snapshot and its manifest of an index of this version.

## 14. Snapshot input handling

- [x] A named pipe given as a snapshot or as the vectors of `build` is
  refused at once. `snapopen` and `mapfile` opened the path before they
  asked for its kind, and the open of a named pipe waits for a writer;
  they open with `O_NONBLOCK` now, so the check of a regular file that
  was there is reached. `tests/cli_fifo.aiw` gives `check`, `search` and
  `build -v` a pipe that has no writer and two seconds each. The metadata
  and the query are read, not mapped, and may be a pipe as before.

## 15. Semantic retrieval evaluation

- [x] The queries of the evaluation, written before they were embedded:
  the ten of the first run of the example for AIL at `a5b4559`, and ten
  new ones for aildb at `v0.1.0` (user, 2026-11-22: these two corpora).
- [x] `make eval`: for each corpus the place of the first result that has
  the expected lines, among all records, how many queries have it in the
  first 1, 5 and 10, and the mean reciprocal rank (`example/eval.aiw`,
  `tools/eval.sh`, `tests/example_eval.aiw`); the report has the digest of
  the model and the limits of a chunk. `docs/evaluation.md` has the run
  of 2026-11-22. The example stays as it was.

- [x] Variants compared with the queries of `make eval` (2026-11-24):
  first a third corpus, hiredis at `v1.2.0`, C by other authors, with
  ten queries committed before they were embedded; then the limits of a
  chunk, lines in common and the path before the text as options of
  `build/chunk` (`chunkset` of `src/lib/chunk.aiw`), and the model, its
  dimension and its prefixes as options of `build/embed`; then `make
  eval-variants`, six variants on the three corpora, with the table in
  `docs/evaluation.md`: smaller chunks, larger ones, ten lines of
  overlap, the path, and mxbai-embed-large. No variant is better on all
  three; the path before the text gains most on `ail` and `aildb` and
  loses on `hiredis`. No default was changed.

## 16. MCP server for coding agents

- [x] `aildb-mcp`, in `mcp/`: a server of the Model Context Protocol
  over stdio with the tool `search` (a query in words, `k` up to 50, a
  path prefix and a language), written in AIL (user, 2026-11-22: no
  Python; JSON, the decimal to double and HTTP are libraries of AIL, and
  the MCP SDK a module of ail-extensions). It asks the model at an
  endpoint for the vector, checks its dimension, and starts `aildb
  search` with the vector on stdin; the result has the model, the
  revision and the hits as the command printed them. `mcp/tests/search.aiw`
  with an embedding service that answers from a table; `docs/mcp.md`.
- [x] A snapshot replaced by one of another dimension and the same
  model is searched from the next call on: the server compared the
  length of a vector with the dimension it had read when it started, and
  now leaves that to `aildb search`, which compares it with the snapshot
  it opens. `mcp/tests/search.aiw` replaces a snapshot of two dimensions
  by one of three in a session: the vector of three is taken and the one
  of two refused.
- [x] A search asked by an agent: from Claude Code on 2026-11-22, the
  lines of the first hit opened at the revision (`docs/mcp.md`), and from
  Codex, which the user validated the same day and reported as passed in
  full. A session of `codex exec` run by the agent had discovered the
  tool and been stopped at the approval of the call, which a session
  that is not interactive cannot give.
- [x] The server SDK named by its address and a version:
  ail-extensions is a package since 2026-11-22 and has the tag `v0.1.0`
  (user, 2026-11-22); `ail add` with the address wrote the line `dep`
  of `mcp/Ailfile` and `mcp/Ailfile.lock`, with the revision `4493f9d`.
- [x] aildb asks for AIL 0.1.1 (user, 2026-11-22), the first version
  with the libraries of the MCP server, in `Ailfile` and `mcp/Ailfile`;
  the test of `mcp/` is a part of `make test`.
- [x] The index of a repository in one command (user, 2026-11-23: the
  installation of the server asks for an index, and a clone has none):
  `make index REPO=<directory>`, which is `tools/index.sh REPO OUT
  [REVISION]`, the steps of the example for a repository of git at a
  revision, and `docs/mcp.md` with the installation from a clone, the
  index first. `tests/tools_index.aiw`, against the service of
  `tests/lib/embedfake.aiw`, and a run against Ollama on 2026-11-23,
  aildb itself at `39fcca3`, searched through the server (`docs/mcp.md`).
- [x] Every text file in the index of a repository (user, 2026-11-23:
  the chunker took `.aiw` and `.md` and no other file): without `-c`,
  `build/chunk` cuts every file that is well-formed UTF-8 without
  control bytes, by its lines and with the language its path names,
  passes over a file above 1048576 bytes, which `tools/index.sh` does
  not take out of git, and cuts a line above 1500 bytes where a
  character ends; `-c` is the chunker of before, for `make example` and
  `make eval`, whose three lists it cuts into the same bytes
  (`docs/example.md`). `textutf8` of `src/lib/text.aiw` is the check of
  UTF-8 that `textvalid` shares. A run against Ollama on 2026-11-23,
  aildb at `510bf11`, searched through the server (`docs/mcp.md`).
- [x] The text of a PDF file in the index of a repository (user,
  2026-11-23): a file named `.pdf` that starts with `%PDF-` is read by
  the module `pdf` of ail-extensions, which `Ailfile` names as a
  dependency, and each page is cut into chunks that have the number of
  the page as their lines and the language `pdf`. A page that cannot
  be read is passed over, a file that cannot be read or costs too much
  is passed over whole, with what was cut of it, and a PDF file may
  have 33554432 bytes, which `tools/index.sh` knows. Tests in
  `tests/example_chunk.aiw` and `tests/tools_index.aiw`; a run against
  Ollama on 2026-11-23, the manual of bzip2, searched by page through
  the server (`docs/mcp.md`).
- [x] Two findings of a review of the pull request 17 at `50c4fe2`
  (2026-11-23): the chunker reads a file into the room the file has,
  not into that of the longest, so a short PDF file is read under a
  limit of 32 MiB; and the chunks of one PDF file may be 16777216
  bytes of metadata and text, `pdfkept`, above which the file is
  passed over whole. Tests in `tests/example_chunk.aiw`.

## 17. On-demand indexing and text search

The user wants an index that the command `aildb` makes and refreshes
when it is run, with no daemon and no watcher, and an embedding provider
chosen apart from the LLM that asks (2026-11-24). The index of a
directory, its configuration, its manifest and its kept vectors are in
`DIRECTORY/.aildb/` (user, 2026-11-24).

- [x] Before the items: `cmdbegin`, `cmdadd` and `cmdshowv` of
  `tests/lib/cmd.aiw` run a command whose arguments have spaces; the
  chunker is the library `src/lib/chunk.aiw`, of which `build/chunk` is
  the command, with the same output; and `src/lib/sha.aiw` is SHA-256,
  checked against `hashlib` of Python.
- [x] SHA-256 is a library of AIL, not a file of aildb (user,
  2026-11-24): `src/lib/sha.aiw` and its test went to the AIL
  repository as `lib/std/sha.aiw` and `tests/lib_sha_sums` (its pull
  request 33), and `src/lib/config.aiw` and `src/index.aiw` name that
  file. AIL 0.1.2 is the first version that has it.
- [x] The embedding provider interface: two operations, `documents` for
  a batch of chunks and `query` for one query, in a request of JSON that
  carries the model, its revision, the dimension and the settings, so
  that a provider applies the prefix or the parameters of each
  (`provrequest` of `src/lib/provider.aiw`). The provider of an index is
  configured once, in `.aildb/config` (`src/lib/config.aiw`), and
  `confident` gives the configuration an identity, the SHA-256 of the
  provider, the model, its revision, the dimension and the settings,
  which tells apart embeddings of one dimension. `provparse` validates
  an answer where it enters: the count, the index of each vector, the
  dimension, finite binary32, and no vector of zeros, the last two with
  `normwide`, which `build` uses. Tests `lib_config` and `lib_provider`,
  with answers written in the test for both operations and for each
  malformed answer; the identities and the bits against Python.
  `docs/provider.md`.
- [x] The local command adapter: `provdocs` and `provquerytext` of
  `src/lib/provider.aiw` start the command of the configuration once
  for each request, directly, with the request of version 1 of the
  protocol as its stdin and its answer on stdout, both files in memory;
  32 texts a request and 120000 ms unless the configuration says
  others, after which the process is killed; a status that is not 0, a
  signal and a program that cannot be started are reasons, each with
  the first line of what the provider said. `aildb-llama`
  (`adapters/llama.aiw`) is the runner without a socket: it runs
  `llama-embedding` of llama.cpp on a model file, which is built from
  the sources of llama.cpp since its release archives have no such
  program. `aildb-ollama` (`adapters/ollama.aiw`) wraps the protocol of
  Ollama behind the same interface, with `adapters/lib/ollama.aiw`
  shared with `build/embed`. Tests `provider_command` (a subprocess,
  `build/provider-fake`, and no service of HTTP), `adapter_llama`
  (against `build/llama-fake`) and `adapter_ollama`; both adapters were
  run by hand on 2026-11-24 against llama.cpp `b12676` and Ollama
  0.40.17 (`docs/provider.md`). Indexing and a query through them are
  the tests of the items below.
- [x] `aildb index [DIRECTORY]`: the index of a directory, the current
  one if none is named, made in one run from the files as they are on
  disk, uncommitted edits too, and published as `.aildb/index` by the
  path of `build`, under its lock. The provider is named by options the
  first time and read from `.aildb/config` after that. In a work tree
  git lists the files, so its ignore rules hold; a directory without
  git gives every file. `.aildb` and `.git` are left out at any depth,
  a symbolic link is neither followed nor taken, and the chunker is the
  one of text and PDF files (`src/lib/chunk.aiw`). The revision of git
  is recorded only for a tree that is clean and has the line ends of
  git. `src/index.aiw`, `src/lib/tree.aiw`, `src/lib/run.aiw`; status 7
  for a provider that failed. Tests `cli_index` (new and edited files
  without commits, a removal, an ignored path, a link), `cli_index_plain`
  (a directory outside git) and `lib_tree`; `tools/index.sh` and
  `make index` are unchanged for an index of a revision
  (`tests/tools_index.out` is the same). Two runs against
  nomic-embed-text on 2026-11-24, one with each adapter
  (`docs/index.md`). This run makes the index anew each time; the item
  below makes it incremental.
- [x] Incremental refresh: `.aildb/manifest` has, for each file, its
  size, its times, the SHA-256 of its bytes and its chunks, and a file
  that it has unchanged is neither read nor cut; `.aildb/cache/` has
  the vectors, each under the SHA-256 of the identity of the provider
  and the exact text, so a new or edited file is cut again and asks
  only for the texts that have no vector, a moved file asks for none
  and gets its new path and lines, a removed file has no record, and
  another model or setting, being another identity, uses none of the
  old vectors. A whole snapshot is published by the path of `build`;
  the manifest is written after it and believed only for the snapshot
  it names, so a provider that fails and a run that is killed leave
  the snapshot that was there usable and the next run finds the
  manifest stale. Two runs of a directory: the second ends with status
  5. `src/lib/cache.aiw`, `src/lib/manifest.aiw`. Tests
  `cli_index_refresh` (unchanged input, one edit, a move, the removal
  of the last document, a change of the provider, a provider that
  fails) and `kill_index` (runs killed at four points, and two at
  once), `lib_cache`, `lib_manifest`. `docs/index.md`,
  `docs/durability.md`.
- [x] `aildb search [DIRECTORY] --text QUERY`: the text search of a
  directory. It reads the configuration of the index, makes or
  refreshes the snapshot if the files are not what the manifest has,
  asks the same provider for the vector of the query with the
  operation `query`, and prints the ranked paths with their lines, or
  the page of a PDF file, as `search` does. An index that is up to
  date, which is found from sizes and times alone, costs the one
  request for the query. `search INDEX`, `build` and `check` are as
  they were (`tests/cli_search*.out` changed in the line of the usage
  alone). Test `cli_search_text`: the first search, a second one with
  no request for documents, and a search right after an edit that is
  not committed; two runs against nomic-embed-text on 2026-11-24
  (`docs/index.md`).
- [x] MCP as an optional adapter of the text search: `aildb-mcp -d
  DIRECTORY`, started by the client with the directory in its
  configuration, forwards the query, the limit and the filters of each
  call to `aildb search DIRECTORY --text`, which owns the refresh of
  the index and the embedding of the query; the server knows no model,
  so the LLM that calls can change without the index being made again.
  `-s -i -e` stays for a snapshot. Test `mcp/tests/directory.aiw`: the
  first search and a search after an edit through the server, with the
  results and the failure of a provider those of the command; a run by
  hand against the model on 2026-11-24 (`docs/mcp.md`).
- [x] The workflow of a fresh installation, documented and verified:
  `docs/install.md` goes from the archive to a directory searched in
  words with the local adapter, with the provider set up once
  (`llama-embedding` built from llama.cpp, a model file), where the
  index and the kept vectors are, how the model is changed, and the MCP
  server as an option. The managed workflow is in the installed
  command: `tools/dist.sh` packs `aildb`, `aildb-llama`,
  `aildb-ollama` and `aildb-mcp`, and `tools/dist-check.sh` indexes a
  directory, searches it by text, writes a file and searches again,
  also through `aildb-mcp`, in a container without AIL, git and
  network, with a script as the provider. Both were run on 2026-11-24
  on the archive of `c144bb1`, whose executables then indexed and
  searched the directory `docs` of a clone with `aildb-llama` and
  llama.cpp `b12676` (`docs/install.md`). Not run: the steps with an
  archive of a release, which no release has yet.

### Fixes after the review of `5eeba0b`

A review of step 17 at `5eeba0b`, in a file `REVIEW.md` that is no part
of the repository (user, 2026-11-24), had eight findings; each fix is
one commit. `.agents/knowledge/architecture/review-5eeba0b.md` has what
each chose.

- [x] The arguments that `aildb-mcp -d` gives the command were written
  into 8192 bytes without a look at the room, and a directory, a query
  and two filters, each within its limit, are up to 9286: `arg` of
  `mcp/src/run.aiw` adds nothing that has no room, `run` then starts
  nothing, and the call is a failure that says so. Tests
  `mcp/tests/run.aiw` (8192 bytes run, 8193 not, thirteen arguments
  not, the command after them run) and `mcp/tests/directory.aiw` (such
  a call, and the next one served).
- [x] `aildb index` with options wrote `.aildb/config` before it asked
  the provider, so a change to a provider that failed left the old
  snapshot under the new configuration, and no search by text worked
  until the provider did. The configuration of the options is now
  written when its snapshot has its name (`ixcommit` of
  `src/index.aiw`), or when the snapshot is left as it is. Test
  `tests/cli_search_text.aiw`: a change whose provider fails, and one
  killed before it publishes, leave the bytes of `config` and `index`,
  and the search answers with the old model; the change given again
  asks for nothing that the killed run got. `build/provider-fake` reads
  faults from a file `provider.fault` too, since a test can no longer
  make a configuration by a run that fails and edit it.
- [x] A search by text read the configuration, found the index not up
  to date and waited for the lock; a run that held it and changed the
  provider meanwhile was followed by a refresh with the configuration
  read before, which published a snapshot of the old model under the
  new configuration. With the lock the search now reads the
  configuration again and looks again whether the index is up to date.
  Test `tests/cli_search_text.aiw`: a search started while a run with a
  slow provider changes the model answers with the new model and asks
  for its query alone (before the fix: the documents and the query of
  the old model).
- [x] The identity of a configuration left the command out whole, and
  `aildb-llama` takes its model file and the options of llama.cpp as
  arguments: a change of them kept the vectors of the old ones (the
  review reproduced it, a text as its own query at 0.809026). The
  arguments after the program are in the identity now, whose text
  starts `aildb-provider 2`; the program is not, so a provider that
  moved keeps the index. Tests `tests/lib_config.aiw` (the identities
  against `hashlib` of Python: the same with another program, another
  with an argument more and with one changed) and
  `tests/cli_index_refresh.aiw` (an argument more asks for every text
  and publishes; the same arguments under another path of the program
  ask for nothing).
- [x] `treestat` asked the kernel about a whole path without following
  its last part, which says nothing of the parts before it: a directory
  of a file git knows that became a symbolic link led the index out of
  the directory, and the file was then read by its name. A path below
  the indexed directory is now opened part by part with no link
  followed (`src/lib/below.aiw`), for the look at a file, for its sum
  and for the chunker, and what is read is a descriptor that the kernel
  says is a regular file. A part `..` is refused there, so a list
  given to `build/chunk` without `-c` with such a path has it passed
  over. Tests `tests/lib_below.aiw`, `tests/lib_tree.aiw` (a path
  through a link to a directory) and `tests/cli_index.aiw` (a tracked
  directory moved out and linked back: its file is not taken and the
  provider not asked).
- [x] `aildb-mcp` kills the command when the time of a call is over,
  and `procwait` of AIL kills that one process: the embedding provider
  the command had started went on running. `src/lib/run.aiw` starts the
  provider, and git, with `procheld`, written in AIL for this (its pull
  request 34): the kernel kills the child when its parent ends. Tests
  `tests/kill_index.aiw` (a run killed while its provider hangs: the
  provider is gone; with `procstart` in its place the test says that it
  still runs) and `mcp/tests/directory.aiw` (a call of 500 ms against a
  provider that hangs fails, the provider is gone, the next call is
  served).
- [x] `aildb search DIRECTORY --text` and `aildb index DIRECTORY` ran
  the command that `DIRECTORY/.aildb/config` names, and a checkout can
  bring that file with it: the first search, by a person or by a client
  of `aildb-mcp -d`, ran what the repository chose, with the rights of
  the user. A command is now run only if the user named it for the
  directory with the options of `aildb index`, which notes it in
  `aildb/trusted` under `XDG_CONFIG_HOME` or `~/.config`
  (`src/lib/trust.aiw`): a line of the SHA-256 of the directory, as the
  kernel names it, and of every argument. Without the line nothing of
  the configuration is run, the status is 2, and one line names the
  command and how to allow it. Tests `tests/lib_trust.aiw` (the key
  against `sha256sum`, the file), `tests/cli_index_trust.aiw` (a copy of
  an indexed directory, a command edited by hand, a directory moved, no
  `HOME`: nothing asked of the provider; the options allow it) and
  `mcp/tests/directory.aiw` (a call in a directory with a configuration
  that came with it: a failure, and its command was not run). The tests
  keep their file in the directory of the test.

### Fixes after the review of `6c707bc`

A second review, of the fixes above at `6c707bc` and of the pull
requests 33 and 34 of AIL (user, 2026-11-24, again a file `REVIEW.md`
that is no part of the repository), had six findings; each fix is one
commit. `.agents/knowledge/architecture/review-6c707bc.md` has what
each chose.

- [x] The line that allows a command was of its arguments as they were
  written, and a program named without a slash or from the current
  directory is found anew by each run: a search with another `PATH` or
  from another directory ran another program under the same line, and
  a program of the checkout could change at its path. `aildb index`
  now finds the program once (`trustprog` of `src/lib/trust.aiw`) and
  writes its path from the root into the configuration; the key,
  `aildb-trust 2`, is also of the file that path leads to and, for a
  program below the indexed directory, of its bytes. Tests
  `tests/lib_trust.aiw` (the two texts against `sha256sum`; a link
  turned to another file and a program of the directory changed give
  another key, a program outside changed the same) and
  `tests/cli_index_trust.aiw` (a name alone and a path from the
  current directory, searched from another directory with a `PATH`
  where the name is a program that leaves a file: the named one
  answers; a program of the directory replaced is refused, status 2).
- [x] The identity left the program of the command out, and the name
  of a provider that was given none was the last part of its path: two
  programs of one last name at two paths, with the same arguments,
  were one identity, and the vectors of the first were given out as
  those of the second (the review reproduced it: nothing embedded,
  nothing published, a text as its own query at 0.809026). The name of
  a provider that is given none is now the path of its program from
  the root, so another program is another identity; `-n NAME` is the
  word of the user that a provider is the same wherever its program
  lies. Test `tests/cli_index_refresh.aiw`: two copies of the provider
  under one last name, without a name the second asks for every text
  and publishes, under one name it asks for nothing.
- [x] The files of `.aildb` were written by their names, and a
  checkout can bring a symbolic link at `.aildb` or at a name in it:
  the first `aildb index`, with a provider the user named, wrote the
  configuration and the manifest into the file such a link led to.
  `.aildb` is now opened from the indexed directory with no link
  followed and kept open, every path of the index starts at that
  descriptor (`ixstate`, `ixin` of `src/index.aiw`), each name in it and
  in `cache` is looked at before anything is written, and what is no
  regular file ends the command with status 4; the files that take the
  place of another are made new (`O_EXCL`) and the others opened with
  no link followed. Test `tests/cli_index_links.aiw`: a link at each
  name, with the file outside as it was and the provider not asked.
- [x] The configuration of the options was written after its snapshot
  was published, so a write that failed there (the review: a directory
  at `config.new`) left the new snapshot under the old configuration,
  and the next search by text rebuilt the old one. The configuration
  is now written whole to `config.new`, and the command noted as
  allowed, before the snapshot is published (`ixstage`), and renamed
  after (`ixcommit`); a run that takes the lock and finds `config.new`
  ends the change or removes the file, by the manifest (`ixrecover`).
  Test `tests/cli_search_text.aiw`: with `.aildb` not writable the
  change ends with status 4 and `config` and `index` are the bytes
  they were; a change killed after its snapshot has its name is ended
  by the next search, which answers with the new model and asks for
  its query alone.
- [x] `procheld` of AIL started the program when the kernel refused to
  hold the child, and `aildb-llama` had a start of its own with the
  same gap and a check of the parent that only saw a parent that had
  ended. `procheld` now starts no program then (the second commit of
  the pull request 34 of AIL, with a test under a filter of system
  calls), and `adapters/llama.aiw` starts `llama-embedding` with it,
  without `/usr/bin/env` in between. `tests/adapter_llama.aiw` prints
  what it printed; that the program ends with the adapter was checked
  by hand, a script that sleeps gone after `kill -9` of the adapter.

### Fixes after the review of `cb9285a`

A third review, of the fixes above at `cb9285a` and of the pull
requests 33 and 34 of AIL (user, 2026-11-24, again a file `REVIEW.md`
that is no part of the repository), had four findings besides the
version of AIL; each fix is one commit.
`.agents/knowledge/architecture/review-cb9285a.md` has what each
chose.

- [x] The directory `.aildb/cache` was looked at and then closed, and
  the file of kept vectors was reached by a path through its name: a
  process that put a link at that name while a run went on led what
  the run wrote and removed to another directory. The directory is now
  opened once, from `.aildb` with no link followed, and kept open
  (`ixcachedir` of `src/index.aiw`); the file of kept vectors and the
  files that are removed at the end of a run are reached through that
  descriptor. Test `tests/cli_index_cache.aiw`: a provider that makes
  the change when it is asked; on the code before the fix the vectors
  were written into the directory outside and a file of it was
  removed.
- [x] A change of the configuration that was killed after its snapshot
  had its name was ended by the next run, but the manifest was still
  that of the older snapshot, so that run looked at every file and
  published the same snapshot again (the review: the inode of the
  snapshot changed), against what `docs/index.md` said. The manifest
  of a snapshot is now written to `manifest.new` when the snapshot is
  whole in its temporary file and before it has its name (`ixbefore`,
  which `publish` of `src/main.aiw` calls), and renamed after, before
  `config.new`. `ixrecover` gives a `manifest.new` that is of the
  snapshot which is there its name and removes another; `config.new`
  is taken only if the manifest is of the snapshot and names its
  identity, so a run that ended before its snapshot had its name is
  undone whole, and the case of no manifest is no longer a guess. An
  ordinary run that is killed after the rename is ended the same way.
  Tests `tests/cli_search_text.aiw` (after the kill at stop 5 the next
  search asks for its query alone and the snapshot has the inode it
  had; on the code before the fix it had another; a change killed at
  stop 2 leaves `config`, `index` and `manifest` the bytes they were)
  and `tests/kill_index.aiw` (the run after a kill at stop 5 and at
  stop 3 now prints `"published":false`).
- [x] The line that allows a command was of its program, but
  `aildb-llama` looked for `llama-embedding` in the `PATH` of each
  search, and a relative `-x` was taken from the directory of each
  search: the same line could run another program of llama.cpp for the
  command line and for an MCP server. A script given to an interpreter
  had the same gap, which `docs/provider.md` only named. `aildb index`
  now takes the files a command depends on from the user: `-f FILE`
  and `-x PROGRAM` are found once, written as lines `file` of the
  configuration by their paths from the root, and put in the place of
  the arguments that name them; the key, `aildb-trust 3`, has each of
  them as it has the program, the file its path leads to and, below
  the indexed directory, its bytes (`trustof`, read in blocks, not
  whole into memory). `aildb-llama` takes its program by a path from
  the root only, and `-x` is no longer optional. Tests
  `tests/lib_trust.aiw` (the text of a key with two files against
  `sha256sum`; a file of the directory changed is another key, a file
  that is gone no key), `tests/lib_config.aiw` (the lines `file`),
  `tests/cli_index_trust.aiw` (a script named with `-f` and given to
  `/bin/sh`, searched from another directory, refused once it changed;
  `aildb-llama` with `-x llama-embedding` found in one `PATH` and
  searched with another where that name leaves a file, which is not
  run) and `tests/adapter_llama.aiw` (a program that is no path from
  the root, and none).
- [x] A program of the indexed directory that changed is refused until
  the options are given again, and those options then left the
  identity what it was: the name of a provider without `-n` is the
  path of its program, and the bytes were looked at for the permission
  only. The vectors of the program as it was were given out for the
  one it had become (the review reproduced it: nothing embedded,
  nothing published, a text as its own query at 0.809026). A provider
  that is given no name now has a line `fingerprint` in its
  configuration, the SHA-256 of the bytes of its program and of the
  files named with `-f` and `-x` as they are when the options are
  given (`trustprint`), and the identity, `aildb-provider 3`, has it.
  With `-n NAME` there is none: the name is the user's word that the
  provider is the same. Tests `tests/cli_index_refresh.aiw` (a
  program with a byte more at its path, and a script named with `-f`
  with a line more: every text asked for and a snapshot published;
  under a name, nothing asked) and `tests/lib_config.aiw`.

### Fixes after the review of `b515e72`

A fourth review, of the fixes above at `b515e72` (user, 2026-11-24,
again a file `REVIEW.md` that is no part of the repository), had three
findings; each fix is one commit.
`.agents/knowledge/architecture/review-b515e72.md` has what each
chose.

- [x] A search by text read `.aildb/config` and checked that its
  command was allowed before it took the lock, and only a run with the
  lock ended what a killed run had left. A change of the provider that
  was killed after its snapshot had its name left the old `config`
  beside the snapshot of the new one, and when the old program was
  gone since, the search ended with status 2 and never got to the
  `config.new` that named the provider of the snapshot (the review: a
  plain `aildb index` then ended the change, and the next search
  answered). A search that finds `config.new` or `manifest.new` now
  takes the lock first, if no run holds it, ends what was begun
  (`ixrecover`), gives the lock back and then reads the configuration
  (`ixpending`, `ixlock`, `ixunlock` of `src/index.aiw`). Test
  `tests/cli_search_pending.aiw`: a change killed at stop 5, the
  program of the old provider removed, and the search asks the new one
  for its query alone, with the snapshot the file the killed run
  published; on the code before the fix it ended with status 2.
- [x] The line that allows a command was of its arguments and of the
  bytes its files have now, and the vectors of an index are of the
  fingerprint that `.aildb/config` kept. A run with options notes its
  line before it publishes, so a run that was to allow a changed
  program of the directory again, and was killed before its snapshot
  had its name, left a line that allowed the old configuration with
  the new bytes: the next search ran the new program against the old
  vectors (the review: a text as its own query at 0.809026). The key,
  `aildb-trust 4`, now starts with the identity of the configuration
  (`confident`), which has the fingerprint: a line allows the
  configuration it was noted for and no other with the same command.
  Tests `tests/cli_index_reapprove.aiw` (a script of the directory
  changed, refused; the run with options killed at stop 4; still
  refused, with `config` and `index` the bytes they were; on the code
  before the fix the search answered) and `tests/lib_trust.aiw` (the
  text of a key against `sha256sum`).
- [x] `aildb-llama` took any path from the root as its program. The
  documented command names the program twice, to `aildb index -x`,
  which has it looked at, and to the adapter, which runs it; a command
  that named it to the adapter alone was accepted, and a program of
  the indexed directory was then run with nothing of it in the allowed
  line but its path as a word, so its bytes could change. A request of
  the protocol now has a member `files`, the paths of the lines `file`
  of the configuration (`provrequest` of `src/lib/provider.aiw`), and
  the adapter runs its program only if it is one of them
  (`adapters/llama.aiw`); else it ends with status 1 and a line that
  says to name it to aildb too. Tests `tests/adapter_llama.aiw` (a
  request without `files`, and one with other paths: the program is
  not run), `tests/cli_index_trust.aiw` (a program of the directory
  given to the adapter alone: status 7, nothing run and the
  configuration as it was; named to both, run, and refused once its
  bytes changed) and `tests/lib_provider.aiw` (the member).

### Fix after the review of `acb1a70`

A fifth review, of the fixes above at `acb1a70` (user, 2026-11-24,
`REVIEW.md` again), had one finding.
`.agents/knowledge/architecture/review-acb1a70.md` has what was chosen.

- [x] The file of the allowed commands was taken wherever
  `XDG_CONFIG_HOME` or `HOME` put it, also in the directory that was
  indexed: the directory of the user's configuration indexed itself,
  or one above it, or a link, made the directory the keeper of the
  lines that allow its own provider (the review: the setup wrote the
  file there). `ixtrusted` now asks `trustwithin` of
  `src/lib/trust.aiw` where the path of the file and of its directory
  leads, links followed, as far as it is there, before anything is
  read or made, and a place in the indexed directory ends the command
  with status 2; a link to nothing allows nothing. Tests
  `tests/cli_index_trust.aiw` (the file in the directory, through a
  link, by `HOME`, as a link of the file itself, and a copy of an
  allowed line in the directory, which is not read; on the code before
  the fix the setup wrote the file there and ran the provider) and
  `tests/lib_trust.aiw` (`trustwithin` for paths that are and are not
  there, through links both ways).

### The version of AIL

- [x] The AIL that `Ailfile` asked for could not build the sources (all
  five reviews): they use `lib/std/sha.aiw` and `procheld` of
  `lib/std/proc.aiw`, which AIL 0.1.1 has not. AIL 0.1.2 has both (user,
  2026-11-24: its tag `v0.1.2` at `4c452d1`, with the pull requests 33
  and 34, `880195c` among them), and the lines `ail` of `Ailfile` and
  `mcp/Ailfile` and the version in `docs/install.md` and `README.md`
  name it. The archive of its release was checked against its
  `.sha256` and `make test` passes with the command of that archive.

## 19. The runtime of AIL, and Windows

- [x] aildb on AIL 0.2.1 (user, 2026-11-26): `Ailfile`, `mcp/Ailfile`
  and `example/consumer/Ailfile` ask for it, and what its runtime has
  is asked with `rt` in place of `sys`: a descriptor closed, the end of
  a command, a read and a write, a file renamed, a sleep, the number of
  the process, the directory of the process, and a write to a closed
  pipe as an error (`rt pipeerr` in place of a signal ignored). Of 259
  statements `sys` 74 are left, for what the runtime has not
  (`TODO.md`). A given path now goes to `rename` with its length, and
  the directory of the process comes without a NUL byte counted.
  Nothing a command prints changed: `make test` passes as it was, with
  the command of a checkout at `v0.2.1` (`074ca4d`) and with the one of
  the archive of that release, checked against its `.sha256`.

A review of the pull request 29 at `cd0ee0f` and of the pull request
40 of AIL at `ab402b5` (user, 2026-11-27, a file `REVIEW.md` that is
no part of the repository) had three findings here and one in AIL,
one commit each. `.agents/knowledge/architecture/review-cd0ee0f.md`
has what was chosen.

- [x] The step has a number of its own (P1): `main` had given 18 to
  the provider for searches, and `docs/TODO.md` and two files of the
  knowledge base met when the two were merged. `main` is merged into
  the branch with both entries kept, and this step is 19.
- [x] The build hooks open their files with the runtime (P3):
  `tests/lib/hook.aiw` has `rt open` for `aildb.hook` and
  `aildb.stopped`, each path once in `build/aildb-stops` as before,
  and 74 statements `sys` are left.
- [x] No buffer for a sleep that takes a number (P3): `ts` of `ixlock`
  and of `mcp/tests/directory.aiw` are gone.
- [x] In AIL, `fstat` of a pipe on Windows (P2): it was the kind 1, a
  plain file, and is 4 as on Linux, `2a65981` of the branch
  `file-services`. The program of its test, run on Windows 11 with a
  pipe at each end, ended with 31 before and with 127 after.

In the AIL repository, after its version 0.2.2 (2026-11-27):

- [x] Six services more, the pull request 41 of AIL (its branch
  `more-services`, `21f9b19`), each in both runtimes with a test:
  `time`, the time of day, for the start of a run of `index`;
  `random`, for the name a snapshot is written under; `platform`, 1
  for Linux and 2 for Windows; `trylock`, the lock that is not waited
  for, of a build and of an index, which takes a path where `flock`
  took a descriptor; and `map` and `unmap`, a file as memory to be
  read, for the reader of a snapshot. They are in no version of AIL
  until the user gives one.
- [x] Windows lets a snapshot be replaced while it is mapped: on
  Windows 11 Pro, build 26300, on NTFS, a process mapped a file with
  `rt map`, another gave a new file its name with `rt rename`, which
  answered 0, and the memory was still the old file while the name
  led to the new one (the test `rt_map_replace` of AIL, run on
  2026-11-27). A mapped file may be removed there too; to cut it is
  refused, -5. So a reader maps the snapshot on Windows as on Linux.
  Wine and an older Windows were not asked (`TODO.md`).
- [x] The tests of AIL for Windows run on Windows itself, with no
  Wine: `tests/win.sh all` of AIL, started from WSL 2 with the tree
  on NTFS, ended with 0 at its `1a6f5f4` on 2026-11-27, with 607
  tests (`.agents/knowledge/testing/windows-itself.md` of AIL). The
  tests of a target for Windows here can be run the same way.

A review of the pull request 30 at `f8c9c2a` and of the pull request
41 of AIL at `0723385` (user, 2026-11-27, `REVIEW.md` again) had
three findings in AIL and one here, one commit each.
`.agents/knowledge/architecture/review-f8c9c2a.md` has what was
chosen.

- [x] In AIL, no lock of a named pipe (P2): `trylock` of Linux waited
  in the open of one. The open does not wait, for `lock` too, and
  anything but a directory and a plain file is the error -22
  (`b89bcc9` of the branch `more-services`; the test `rt_lock_fifo`
  did not end before, status 124 after five seconds).
- [x] In AIL, `map` promises a write after it of Linux alone (P2):
  Windows does not say that a view has what `WriteFile` writes. The
  documents say so and the check has a test of its own that Windows
  does not run (`9400a97`). A snapshot is not written once it has its
  name, so a reader needs nothing of it.
- [x] In AIL, `time` gives the error of a clock that does not answer
  (P3), where it gave 0, the start of 1970 (`209c686`; the status of
  the test `rt_time_refused` was 3 before and is 7). `index` is to
  end a run that gets an error for the time its manifest records.
- [x] Where a mapped snapshot may be replaced is asked of the file
  system too (P3): the item of `TODO.md` names what is known, NTFS at
  build 26300 and the share of WSL, where the rename fails, and what
  was not asked.

A review of those fixes, the pull request 30 at `721ed45` and the
pull request 41 of AIL at `9400a97` (user, 2026-11-28, `REVIEW.md`
again), found the four answered and one thing more in AIL, and
suggested how three items of step 19 are to be done.
`.agents/knowledge/architecture/review-721ed45.md` has what was
chosen.

- [x] In AIL, no lock of a device on Windows (P2): the table gives
  -22 for what is neither a directory nor a plain file, and `lock`
  and `trylock` of `NUL` gave a descriptor there. The runtime of
  Windows asks what it opened its kind before the lock (`c286a5b` of
  the branch `more-services`; the test `rt_lock_device`, which both
  platforms run, ended with 24 before on Windows 11, build 26300,
  on NTFS, and with 31 after).
- [x] The items of step 19 say what the review suggested: the lock
  of an index stays `flock` of a descriptor opened with no link
  followed until the runtime locks an open descriptor, a service
  that `TODO.md` now names among those left; `ixbegin` looks at the
  time it gets before it is the time of a run; a reader on Windows
  chooses by the file system of the snapshot.
- [x] AIL 0.2.3 has the six services of its pull request 41 (user,
  2026-11-28: both pull requests merged, AIL to 0.2.3). Its tag
  `v0.2.3` names the merge, `b9d172c`, and its release has the
  archive for Linux; the notes say that `lock` refuses a named pipe
  and a device. `Ailfile` here asks for it with the first source
  that calls one of the six.
- [x] The services that step 19 still named are written, the pull
  request 42 of AIL (agent, 2026-11-28, at the user's word to go on
  with `TODO.md`): `anon`, `kill`, `openat`, `fdpath` and `lockfd`,
  the services 59 to 63, each in both runtimes with a test that both
  platforms run, and `rt sync` of a directory, which the runtime of
  Windows now asks Windows for. At its `63bec88`, on 2026-11-28:
  `make test` of AIL on Ubuntu under WSL 2 ended with 0 and 3156
  lines of ok; `tests/win.sh all` with the tree on NTFS, the
  programs started on Windows 11 (build 26300) itself, passed 614
  tests and thirteen named checks and failed one, whose program
  Microsoft Defender took for malware and Windows did not start.
  They are in no version of AIL yet.
- [x] AIL 0.2.4 has the five services of its pull request 42 (user,
  2026-11-28: the pull request may be merged, AIL to 0.2.4, the
  release published): `anon`, `kill`, `openat`, `fdpath` and `lockfd`,
  and `sync` of a directory that Windows is asked for. Its tag
  `v0.2.4` names the merge, `cb778af`, and its release has the
  archive for Linux. With it the runtime has every service that step
  19 named: `seek`, `pwrite`, `truncate`, `sync`, `stat` and `fstat`
  since 0.2.2, `time`, `random`, `platform`, `trylock`, `map` and
  `unmap` since 0.2.3. `Ailfile` and `mcp/Ailfile` ask for 0.2.4
  (agent, 2026-11-28): every item that is left of step 19 is written
  on that version, so the line moves once, before the first of them,
  and not with each service. `make test` passes with it as it did,
  no source changed.
- [x] What makes a published snapshot durable on Windows, decided
  before `publish` asked the runtime (agent, 2026-11-28, for the user
  to review; in the pull request 42 of AIL and so in AIL 0.2.4):
  `rt sync` of a directory gave 0 there and flushed nothing, and
  `rt rename` is `MoveFileExA` with `MOVEFILE_REPLACE_EXISTING` alone.
  `publish` takes a sync of the directory that succeeds after the
  rename as the confirmation and ends with 6 without it, so `rt sync`
  in the place of `hooksync` would have said 0 on Windows with nothing
  confirmed. `rt sync` of a directory now opens a handle that may
  write to it and asks Windows to flush it (`FlushFileBuffers`), 0
  only if Windows said yes and its error otherwise, so `publish` ends
  with 6 where Windows refuses, as on the share that the file system
  of WSL is. Windows 11 (build 26300) said yes on NTFS. Windows
  documents the call for a file and a volume and not for a directory,
  and no loss of power was tried: `docs/durability.md` is to say so,
  which is the item of the documents in `TODO.md`.
- [x] `src/lib/os.aiw`: what differs by platform, in one file (agent,
  2026-11-28; every choice in it is for the user to review). It asks
  the runtime once which platform the program was compiled for and
  answers by it: what parts the names of a path (`/`, and `\` too on
  Windows), which path is one from the root (on Windows a letter, a
  colon and a separator, or two separators at the start), the `\` of
  a path made `/` for a path that is kept, the directory of the
  user's configuration (`APPDATA` on Windows), the byte between the
  directories of `PATH`, the ending of a program's name (`.exe`),
  the device that is empty (`NUL`) and the flag for a named pipe that
  is not waited for, which only Linux has. Nothing calls it yet: the
  items after it do. `tests/lib_os.aiw` sets the platform (`osas`)
  and prints what each is given, the same lines on both; it passes
  on Linux, and compiled for Windows and started there.
- [x] The snapshot on the runtime (agent, 2026-11-28): `src/lib/snap.aiw`,
  `src/main.aiw`, `src/lib/cache.aiw` and `src/hook.aiw` have no `sys`.
  A snapshot is asked what it is by `rt fstat`, whose first number is
  the kind (1 a file, 2 a directory, the errors -21 and -19 as
  before), mapped by `rt map` and given back by `rt unmap`; `build`
  writes at a place with `rt pwrite`, names its temporary file with
  `rt random`, flushes with `rt sync`, and takes its lock with
  `rt lockfd` of the file it opened, which is not waited for, as the
  lock was; the vectors an index keeps are written with `rt pwrite`
  and cut with `rt truncate`. The lock of an index is `rt lockfd`
  too, on the descriptor it had (its open is the item of the links).
  The directory that `build` flushes is found by `osdir` of
  `src/lib/os.aiw`, new with this item, which keeps the separator of
  a root (`/`, `C:\`), and a named pipe is not waited for by the
  flag of `osnowait`. A reader maps the snapshot on every platform;
  where Windows refuses to replace a mapped file is the item of AIL
  above, which this one does not answer. `make test` passes as
  before, and `tests/snap_open.aiw`, `tests/lib_cache.aiw` and
  `tests/lib_os.aiw`, compiled for Windows, pass on Windows 11 in a
  directory of NTFS. The commands are not built for Windows yet:
  `src/index.aiw` and the files it uses still have `sys`.
- [x] A file below a directory is opened by `rt openat`, one name a
  part (agent, 2026-11-28; the first part of the item of the links,
  which is three files and is done one at a time): `belowopen` of
  `src/lib/below.aiw` has no `sys` and is the same on both platforms,
  a junction of Windows being a link that is not followed. A link on
  the way is the error -40, where the kernel said -20 of it; -20 is
  left for a part that is a file. The directory itself is opened to
  be read, where it was opened only to be passed through (`O_PATH`):
  one that may be entered and not read is not walked below, and no
  such directory is indexed, since its names are read. The size
  `chunkreadmax` asks for is that of `rt fstat`. `tests/lib_below.aiw`
  prints the kind of the runtime for what was looked at, and it and
  `tests/lib_tree.aiw` expect 40 for a path through a link. `make
  test` passes; `tests/lib_chunk.aiw`, which reads files below a
  directory, passes compiled for Windows on Windows 11 in a
  directory of NTFS.
- [x] A child reads and writes files that have no name (agent,
  2026-11-28): `src/lib/run.aiw`, `mcp/src/run.aiw` and
  `adapters/llama.aiw` make the input and the two outputs of a
  program with `rt anon` and go back to their start with `rt seek`,
  in the place of `memfd_create` and `lseek`, and have no `sys`. On
  Linux such a file is in memory as before; on Windows it is in the
  directory for temporary files while it is open, which
  `docs/provider.md` says. The two messages of `aildb-llama` for a
  file it cannot make or write speak of a file for the program.
  `make test` passes. On Windows 11, `runcmd` compiled for Windows
  ran `cmd.exe /c findstr std` with two lines as its input and gave
  back the status 0 and the line that has the word. How a program
  is found on Windows is left in `TODO.md`.
- [x] The files of an index looked at with the runtime, and the time
  a run starts (agent, 2026-11-28). `treestat` of `src/lib/tree.aiw`
  asks `rt fstat` of what `belowopen` opened, the walk as it was, and
  `rt stat` of the directory itself; the four numbers of the runtime
  are those it gave, kind, size and the two times, so nothing is
  put together from a `stat` of Linux. The time a run begins at is
  `rt time`, asked through a hook, `hooktime` of `src/hook.aiw`, and
  looked at first in `ixbegin`: a run that is not told the time ends
  with 4 and a line that says so, with nothing done. The hook of
  the tests gives the error when `aildb.hook` says `time 1`, and
  `tests/cli_index_notime.aiw` shows the run: the status and the
  line, the provider not asked, the snapshot and its manifest the
  bytes they were (`cksum`), and the next run taking the file that
  was written meanwhile. Its expected output is the run read against
  that. `tests/lib/hook.aiw` has no `sys` either: its sync is that of
  the runtime and its stop a sleep without end. For aildb-bench,
  whose hook is its own: it is to have `hooktime` before it names a
  version of aildb that has this. `make test` passes with 51 tests.
- [x] The directory of an index opened and asked by `rt openat` (agent,
  2026-11-28; the second file of the item of the links):
  `src/index.aiw` has no `sys`. `.aildb` and its `cache` are opened
  below the directory above them with no link followed, made by the
  same call where a run makes them, and held open; each name in them
  is opened below the descriptor to be asked what it is. A file that
  was opened with `O_NOFOLLOW` is opened below the descriptor of its
  directory by its name (`ixopen`, and `cacheunder` for the file of
  the kept vectors), which follows no link on either platform, where
  the flag was one of Linux alone. The file of the lock is opened so
  with 0x800000, the name kept while it is open (the review of
  `c5ed7fb` of AIL). The path that starts at the open directory, for
  what is read, removed and renamed by a path, is `ospin` of
  `src/lib/os.aiw`: the link of the descriptor in `/proc` on Linux,
  as it was, and on Windows the path Windows has for the directory,
  which it does not let be removed or renamed while it is open. The
  indexed directory itself is opened to be read. A `.aildb` that
  cannot be made or opened by a run that makes it is "cannot
  create". `make test` passes with 51 tests, those of an indexed
  directory unchanged; `tests/lib_os.aiw` reads a file by the path
  of `ospin`, on Linux and compiled for Windows on Windows 11.
- [x] A reader on Windows reads the snapshot into memory (user,
  2026-11-28: the mapping stays on Linux; on Windows the snapshot is
  read from the descriptor that was opened, which is closed when the
  copy is done, and the bytes go to the same validation). `snapopen`
  of `src/lib/snap.aiw` does so where the runtime says Windows, and
  `snapclose` gives the memory back. A reader there holds no file
  that a build would be kept from replacing, and costs memory of the
  size of the snapshot. `tests/snap_open.aiw` passes compiled for
  Windows on Windows 11, and on Linux unchanged. The mapping on the
  file systems where it is shown to be safe is in `TODO.md`.
- [x] The file of the allowed commands on the runtime, and a program
  found as each system finds it (user, 2026-11-28: a service of AIL
  for the right to run and to read, the search of Linux kept, that of
  Windows by the endings and the forms the runtime can start, the
  approval still of the path that was found, and a test with a file
  that may not be run before one that may). `src/lib/trust.aiw` has
  no `sys`, and with it no source of `src/`, `adapters/` and
  `mcp/src/` has one: `aildb` is compiled for Windows. The name the
  system has for a descriptor is `rt fdpath`; a file is opened to be
  read, its name asked of that descriptor and its bytes read through
  it, where it was opened with `O_PATH` and read by a path of
  `/proc`, so a program that may be run and not read cannot be
  allowed any more. Whether a file may be run or read is `rt access`
  of AIL 0.2.5, which `Ailfile` and `mcp/Ailfile` ask for. A name
  without a directory is looked for on Windows where Windows looks:
  the directory of the program that starts, this directory, three of
  the system, then those of `PATH`, parted by `;`, with `.exe` after
  a name that has no dot. `tests/cli_index_path.aiw` puts a file that
  may not be run before the provider in `PATH` and has the second
  chosen, asked and written into the configuration; `tests/lib_trust.aiw`
  and `tests/cli_index_trust.aiw` pass with the output they had. On
  Windows 11, `aildb.exe` indexed a directory with a provider that is
  a program of Windows, named without a directory and without `.exe`,
  indexed it again after a file was added, and searched it by text.
- [x] A file of a command with a path of Windows (a review of
  `16fcbcc`, user, 2026-11-28): `conffile` of `src/lib/config.aiw`
  and `aildb-llama` took a path for one from the root if it started
  with `/`, so on Windows `-f` and `-x` of `aildb index`, which write
  the path with its drive, ended with 2, and the adapter refused its
  program. Both ask `osabs` now: on Windows a drive, as
  `C:\models\m.gguf`, or a share. `tests/lib_config.aiw` asks as
  each platform: the three forms are taken, written and read again
  as Windows, a path with one slash or a drive alone is refused, and
  the same file read as Linux is refused at its first such line. On
  Windows 11, `aildb.exe index` with `-x` and `-f` of names of this
  directory wrote both with the drive, indexed again from that
  configuration and searched by text, with the test provider; with
  `aildb-llama.exe` the fake of `llama-embedding` was started by its
  path with the drive and the model by its own, and then found no
  `/dev/stdin`, which is an item of `TODO.md`.
- [x] A named pipe where a file of a provider is expected is not
  waited for (a review of `16fcbcc`, user, 2026-11-28): since the
  files of a command are opened to be read, where they were opened
  with `O_PATH`, `aildb index -f` of a named pipe that the process may
  read waited for a writer of it, and so did a run and a search of a
  configuration one of whose files had become one. `trustread` of
  `src/lib/trust.aiw` opens with `osnowait`, asks the descriptor
  what it is and gives -22 for what is no regular file, before
  anything is read; `trustmay`, `trustof` and `trustprint` open
  through it, and `trustopen`, which only asks a name, opens with
  `osnowait` too. `tests/cli_index_fifo.aiw`, each command under
  five seconds: `-f` of a pipe is the status 2 with nothing made,
  and with a pipe in the place of a file of an allowed command a
  run and a search end with 2 as for a command that was not
  allowed, the provider not asked. With the source of before the
  test printed nothing and failed.
- [x] The lock of a build keeps its name on Windows (a review of
  `16fcbcc`, user, 2026-11-28): `lock` of `src/main.aiw` opened the
  file by its path, which on Windows shares it with a process that
  renames or removes it, and the lock is of the file and not of the
  name: with the file renamed, a second build made a file of the
  name, locked it and published. The file is opened below its
  directory with `rt openat` and 0x800000 now, as the file of the
  lock of an index is, so Windows refuses to rename or to remove it
  while a build holds it. A symbolic link at the name is not
  followed any more, on both systems. `tests/cli_build_publish.aiw`
  asks for the rename and the removal where the runtime says Windows
  and has a second build end with 5 after them; it has a `sys` still
  and runs on Linux alone until the tests are without one. On
  Windows 11 on NTFS, by hand: with a build stopped before its
  rename, `ren` of the file of the lock ended with 0 before and the
  second build with 0, and ends with 1 now and the second build with
  5; a build after the first was ended published.
- [x] The lock of a build asks no right to read the names of the
  directory (a second review, of `a1c8309`, user, 2026-11-28): since
  the file of the lock is opened below its directory, the directory
  was opened to be read, and on Linux a build into a directory in
  which the user may make files and not read the names (the mode
  0300) ended with 4 and nothing published, where it published and
  ended with 6. The directory is opened with `osbelow` of
  `src/lib/os.aiw` now, `O_PATH` on Linux and nothing on Windows.
  `tests/cli_build_publish.aiw` builds into such a directory: the
  status 6, and `check` reads the snapshot by its name.
- [x] A directory that may be entered and not read is no program (a
  second review, of `a1c8309`, user, 2026-11-28): `rt access` says
  of such a directory (the mode 0111) that it may be run, the open
  to read it and the open of it as a directory both say -13, and
  `trustmay` took it for a file that may be run and not read; one
  named as the provider in a directory of `PATH` before the provider
  was chosen, and the run ended with 4. On Linux what is there is
  now opened only to be asked (`osbelow`) and must be a regular
  file. `tests/cli_index_path.aiw` has such a directory first in
  `PATH`.
- [x] `tests/lib_config.aiw` asks as Linux for its paths of Linux (a
  second review, of `a1c8309`, user, 2026-11-28): compiled for
  Windows the test refused them and printed another count, before it
  reached the paths of Windows. It prints the same on Linux and,
  compiled for Windows, on Windows 11.
- [x] `aildb-llama` gives its program the texts in a file on Windows
  (user, 2026-11-28, who asked whether the runtime should say what
  differs by system and took the proposal of a file with a name, in
  AIL 0.2.5): the adapter told `llama-embedding` to read
  `/dev/stdin`, which Windows has not. `osstdin` of `src/lib/os.aiw`
  is that path on Linux and none on Windows, and where there is none
  the adapter writes the texts to a file of `rt temp`, the new
  service of AIL 0.2.5, gives the program its path after `-f` and
  removes it when the program has ended or could not be started. On
  Linux nothing changes and nothing is on a disk. The file is left
  if the adapter is killed, as after the time a request may take.
  On Windows 11 on NTFS, with `build/llama-fake` compiled for
  Windows: `aildb.exe index` through `aildb-llama.exe` published,
  indexed again and searched by text; the adapter alone answered a
  request, gave the status 1 for a program that fails and for one
  that is not there, and no file was left in the directory of the
  temporary files. Not run: `llama-embedding` of llama.cpp for
  Windows itself (`TODO.md`).
- [x] The file of the texts of a request is aildb's to remove (a
  third review, of `6a9f207`, user, 2026-11-28): the adapter made the
  file in the directory of the user's temporary files and removed it
  itself, so a request that took longer than it may, whose provider
  is killed, left the texts of the directory there, each time. Where
  the system has no path for the standard input (`osstdin`: Windows),
  a request now names a file to the provider, the member `scratch`:
  `.aildb/request.` with sixteen random digits, which the provider
  makes new and `provask` removes when the provider has ended or was
  killed (`provplace`, `provhold`, `provdrop` of
  `src/lib/provider.aiw`). Beside it the process that asks holds a
  lock, `request.<digits>.lock`, open and with its name kept: the
  next request takes the locks that can be taken, those of processes
  that are gone, and removes their files (`provsweep`), so a run that
  was killed itself leaves nothing for longer than until the next
  request, and nothing is looked for outside `.aildb`. A file that
  cannot be removed is the new reason `provleft`, status 7, said
  before every other. `aildb-llama` writes the texts to the file the
  request names, on Linux too if one is named, and refuses a name
  that something has; a request of Windows without the member still
  gets a file of `rt temp`. `tests/provider_scratch.aiw` and
  `tests/adapter_llama_file.aiw`, which print the same on Linux and,
  compiled for Windows, on Windows 11. There too, with
  `build/llama-fake` kept waiting: `aildb.exe index` with a `timeout`
  of 600 ended with 7 twice and left no file in `.aildb` and none in
  the temporary files; a run that was killed with `taskkill /F` left
  the two files of its request, and the search after it removed them
  and answered.
- [x] `aildb-llama` says a file of the texts that it could not remove
  (a third review, of `6a9f207`, user, 2026-11-28): it did not look
  at what the system answered when it removed the file, so with the
  file open in another process that does not share it to be removed,
  which Windows then refuses, it ended with 0 and vectors and left
  the texts; and a failure after the file was written, no memory for
  the arguments or no file for what the program prints, ended it
  before the file was removed. The file is now made empty, and the
  texts are written last, after the arguments and the three files of
  the program. Every way out after that goes by one function, `drop`,
  which `fail` calls too: it asks again for a second while the system
  refuses, and a file that is still there is a line with its path,
  the status 1 and no answer. `tests/adapter_llama_file.aiw`: a
  directory that `build/llama-fake` puts where the file was, on both
  systems, and on Windows the file itself, which the test opens with
  0x800000 of `rt openat` while the program waits, so that it is not
  shared to be removed. Compiled for Windows and run on Windows 11
  on NTFS three times, it printed what it is to print; and the
  adapter alone, with a request that names no file, answered, gave 1
  for a program that fails and for one that is not there, and left
  no file in the temporary files.
- [x] The files of requests in a directory of their own, with one
  owner (a fourth review, of `ac4d0f0`, user, 2026-11-28, with five
  findings and the user's word on the way: the files on the volume of
  the index in a reserved directory with restricted rights and a
  single process that cleans up, a request that says so when it has
  no file, so that Ollama goes on and the adapter of llama refuses
  before a text is written outside that place). One change of the
  layout answers the five:
  - *What was removed that no request made.* The files were in
    `.aildb` itself, and a name of 24 bytes that began with
    `request.` and had no lock was taken for one that was left: a
    search removed `request.notes-backup-001`. They are now in
    `.aildb/scratch`, which holds nothing else, and only the name of
    a lock, whole, with its sixteen digits, is looked at
    (`provsname`); a lock that can be taken has its file removed and
    then itself, and nothing without a lock is removed.
  - *A search that failed beside a request.* `ixnames` asked each
    name of `.aildb` what it is, and a file of a request that was
    removed meanwhile was "no file of an index", status 4. The
    directory `scratch` is asked what it is and not looked into, and
    a name of `.aildb` that is gone when it is asked is no error.
  - *Rights on Windows.* The adapter made the file with the mode
    0600, which Windows does not look at: it got what `.aildb` hands
    down. aildb now makes the directory, the lock and the file
    itself, with 0x1000000 of `rt openat`, new in AIL 0.2.5: the
    user's alone, nothing taken over.
  - *A file in the temporary files after all.* A request whose file
    could not be made had no member, and `aildb-llama` then made one
    of `rt temp`, which a timeout left. Such a request now says
    `"scratch": null`, and the adapter refuses it before it writes;
    the file of `rt temp` is only for a request without the member.
  - *Two that removed the file.* The adapter removed the file and
    said so when it could not, though aildb removed it a moment
    later. The adapter now leaves the file of a request alone, and
    `provdrop` alone removes it and says what is left.
  `tests/provider_scratch.aiw`, `tests/adapter_llama_file.aiw` and
  two cases more in `tests/cli_index_links.aiw`. On Windows 11 on
  NTFS, compiled for Windows: the two tests print what they are to
  print. With `.aildb` handing down a right to read to everybody,
  `icacls` said of `scratch`, of the file of a request and of its
  lock one entry each, for the user, protected. With `aildb-llama`,
  a `scratch` in which no file may be made, and a `.aildb` in which
  no directory may be made, ended the search with 7 and the line of
  the adapter, and left no file in `scratch` and none in the
  temporary files; with a provider that needs no file the search
  answered. A `timeout` of 600 with the program kept waiting: 7
  twice, nothing left; a run killed with `taskkill /F` left its two
  files in `scratch`, and the search after it removed them.
- [x] `aildb-llama` on Windows with `llama-embedding` itself (user,
  2026-11-28: "Pode executar"; it was an item of `TODO.md` and a
  condition of the reviews for a version that supports the adapter
  there). On 2026-11-28, Windows 11 Pro build 26300, NTFS, with
  aildb at `0e91ee8` and AIL at `969e21f`, both compiled for Windows:
  llama.cpp at its tag `b12676` (`d35dc4d`), the target
  `llama-embedding` alone, built with CMake 4.4.0-rc2 and gcc 16.1.0
  of MSYS2 (MinGW Makefiles, Release, static libraries, no curl, and
  `-D_WIN32_WINNT=0x0A00`, without which its `cpp-httplib` does not
  compile there), for the processor alone; the model file is the one
  Ollama keeps for `nomic-embed-text`, 274290656 bytes, sha256
  `970aa74c...f0e6`. `aildb index` of a directory of three files with
  `-x` the program and `-f` the model, 768 dimensions and the two
  prefixes of the model: three records, published, 5759 ms. `check`
  took the snapshot. Three searches by text each ranked first the
  file that answers them (0.785625 for the question about the angle
  between vectors against 0.515746 and 0.423943 for the two others),
  the first in 2042 ms. A run with nothing changed asked for no
  vector, and one with a fourth file for one. With a `timeout` of
  300 the search ended with 7; after it and after every other
  command `.aildb/scratch` and the temporary files had no file. The
  adapter by hand, with a request that has no member `scratch`,
  answered with a vector of 768 numbers and left no file. Seen on
  the way: the program opens the path after `-f` with an `ifstream`,
  reads all of it and closes it before it loads the model
  (`read_file` of `common/arg.cpp`), and has no way to read the
  prompt of its standard input, so on Windows it needs a path; and
  the program as built needs four libraries of MinGW beside it,
  without which the adapter said it "was ended by the signal 6".
  Not run: a build with the compiler of Microsoft, a graphics card,
  the archive of a release of aildb.
- [x] A directory `scratch` that was there is taken only if nobody
  but the user can change it (a fifth review of the pull request 33,
  at `0e91ee8`, and of the pull request 44 of AIL, at `969e21f`,
  user, 2026-11-28, `REVIEW.md`). aildb opened a `scratch` that was
  there without asking whose it is, made the file of the texts with
  rights of its own and closed it, and the provider and its program
  opened the path after that: whoever may remove and make files in
  the directory can have that path lead to another file by then. The
  rights of the file say nothing of that. `rt openat` of AIL, with
  the flag 0x1000000 that `ixscratch` already gives, now refuses what
  it opens unless it is the user's alone to change (its commit
  `99c2a6a`): the owner the user, the system or the administrators,
  and nobody else allowed to write, add, remove or change the rights.
  The directory is then not used, its rights and what is in it left
  as they are, and the request says `"scratch": null`, with which
  `aildb-ollama` answers and `aildb-llama` refuses before it writes.
  Nothing changed in the code here but what its comments say; the
  tests of the flag are those of AIL. Not done: the review also asked
  for the name of the file to be held by a handle of aildb until the
  provider has ended, as a second defence. With it a provider cannot
  put a directory at the name, which is how `provider_scratch` shows
  on both systems a file that cannot be removed, and in a directory
  that nobody else can change it holds the name against the user
  alone (agent; an open item). On 2026-11-28, Windows 11 Pro build
  26300, NTFS, aildb at this commit and AIL at `99c2a6a` compiled for
  Windows, with `aildb-llama` and `build/llama-fake`: a `scratch`
  made by `mkdir` below the temporary files of the user, where two
  other accounts have a right to modify that is handed down: status 7
  with the line of the adapter, the rights as before, no file in
  `scratch` or in the temporary files. One with nothing handed down,
  everything for the user and a right to read for everybody: status
  0, the rights as before, and `icacls` said of the file of a request
  and of its lock one entry each, for the user, protected. One that
  everybody may modify: status 7, the rights as before, the two files
  that were put there with the names of a request and a record still
  there; with a provider that needs no file, status 0 and nothing
  made in it; and once the entry of everybody was taken away, status
  0.
- [x] What a request left is removed only by the record in its lock
  (the same review, its second finding). `provsweep` took every file
  with the whole name of a lock that it could lock for the lock of a
  request that was left, and removed it and the file beside it: two
  ordinary files with those names, put into a `scratch` that was
  there, were removed by a search. A request now writes into its
  lock, before it makes the file of the texts, one line: `aildb-request
  1` and the name of that file (`provsrec`), and gives it to the
  disk. Only a lock that holds that line for its own name, and
  nothing else, has its file and itself removed. A lock that is
  empty, as a process leaves it that was killed between the two
  steps, is left, and no file of texts is beside such a one. With
  the item above, what is removed is in a directory that nobody but
  the user can change. `tests/provider_scratch.aiw`: beside the files
  of a process that is gone, which have the record and are removed,
  and those of one that is there, four pairs with the names of a
  request that are left, the lock empty, with other bytes, with the
  record of another name, and with a record and a line more. On
  2026-11-28, Windows 11 Pro build 26300, NTFS, aildb at this commit
  and AIL at `99c2a6a` compiled for Windows: `provider_scratch` and
  `adapter_llama_file` print what they are to print; in a `scratch`
  that the user alone may change, two pairs put there with an empty
  lock and with other bytes were still there after a search that
  answered, a run killed with `taskkill /F` while its program waited
  left its two files beside them, and the search after it removed
  those two and left the four.
- [x] The record of a request is written after its file is made (a
  sixth review of the pull request 33, at `ba25d63`, and of the pull
  request 44 of AIL, at `99c2a6a`, user, 2026-11-28, `REVIEW.md`).
  `provhold` wrote the record into the lock and then made the file of
  the texts, refused if the name was taken. A process that ended
  between the record and that refusal left a record beside a file
  that it did not make, and the next request removed that file; the
  review made that state with files and saw a search remove it. The
  file is now made first, new and empty, under the lock, and the
  record is written and synced after it, before the request names the
  path. A process that ends before the record leaves an empty lock
  with no file, with its own empty file, or with the file that had
  the name, and all of them are left. A record that cannot be written
  has the two files removed, which this call made. `tests/provider_scratch.aiw`
  has a pair more that is left, the lock and the file both empty,
  beside the one with an empty lock and a file of other bytes; the
  two names meeting is not made to happen in a test, since the name
  is sixteen random digits.
- [x] `kill_build` does not expect a build to end before its signal
  (the same review). Of the 48 builds that are killed at moments
  spread over one and a half times the length of a build, the
  expected output said that some ended first; the length is measured
  once, and on a machine that was busy then none did, so the test
  failed now and then ("some finished 0"), once in three runs of the
  review. The expected output now has that a build was killed and
  that no destination was anything but the old or the new snapshot;
  how many were killed and how many ended is written to stderr, which
  is not compared. The whole build before the 48 and the one after
  them show that a build that is left alone publishes. The stop
  points, which do not depend on time, are as they were. On
  2026-11-28: stderr said "killed 30, finished before the signal 18".
- [x] The command says why a request had no file (the same review,
  among the decisions it looked at). When `scratch` was refused
  because another account may change it, `aildb-llama` said that
  aildb could not make the file in `scratch`, which is also what it
  says when the directory cannot be made. `ixscratch` keeps the error
  of its open, and `ixnoprov` adds to the line of a provider that
  ended with a status the path of the directory and which of the two
  it was. The request still says `"scratch": null` and no more, so a
  provider is given nothing new, and a search that a provider answers
  without a file says nothing. The directory is opened on Windows
  alone, so no test of `make test` shows the line. On 2026-11-28,
  Windows 11 Pro build 26300, NTFS, compiled for Windows with AIL at
  `99c2a6a`, with `aildb-llama` and `build/llama-fake`: for a
  `scratch` made by `mkdir` where other accounts have a right to
  modify, and for one that everybody may modify, the line ended
  "; aildb gave the request no file in p/.aildb/scratch, a directory
  that was there and that another account may change", status 7.
- [x] The command says what could not be done for the file of a
  request in a directory that was opened (a seventh review of the
  pull request 33, at `dd31bd4`, user, 2026-11-28, `REVIEW.md`). The
  line that says why a request had no file was added only when
  `scratch` itself was refused or could not be opened. In a `scratch`
  that is the user's alone and whose rights refuse a new file,
  `provhold` gave no file and kept no error, and the command had the
  line of the adapter alone, status 7, with no path and no reason;
  the review made that directory on Windows. `provhold` now keeps
  what could not be done and the error of the system, which
  `provnofile` gives: the lock, the file of the texts, the record,
  eight names taken, or no name. `ixnoprov` adds it after the line of
  a provider that ended with a status, with the path of `scratch`.
  The request says `"scratch": null` as before, and a provider that
  answers without a file is told nothing and nothing is said.
  `tests/provider_scratch.aiw` gives `provplace` the descriptor of a
  file as the directory, where no system makes a lock: the request
  has no file and `provnofile` says the lock, with an error, and
  after a request that had a file, and with no directory, it says
  nothing. The other three are not made to happen in a test.
- [x] The documents say what the flush of a record is for (the same
  review). `provhold` asks the system to give the record to the disk
  and goes on whatever it answers, and `docs/provider.md` and the
  comment of the function said that the record is given to the disk
  before a text is written. They now say that the order of the lock,
  the file and the record is for a process that ends, that the flush
  is asked and its answer is not, that the directory is not flushed,
  and what a loss of power may leave: a file with texts beside a
  lock without its record, left for the user to remove. Nothing that
  runs changed, and no loss of power was made to happen.
- [x] A lock that cannot be taken, and a `scratch` without a path,
  have their cause said (an eighth review of the pull request 33, at
  `5ebd037`, user, 2026-11-28, `REVIEW.md`, both seen in the code).
  `provhold` tried another name after every answer of `rt lockfd` that
  was not 0, so eight locks that could not be taken for any reason
  were said as eight names taken. Another name is now tried for a
  name that is taken and for a lock that another process has (-11) or
  removed; any other answer ends the call, and `provnofile` says the
  lock that could not be taken, with the error. The line for eight
  names says what it counts. And `ixscratch`, when the directory
  opened and `ospin` gave no path for it, gave the request no file
  and kept no cause: it keeps one, and `ixnoprov` says it.
  `provsas` has a test answer for the lock in the place of the
  system: `tests/provider_scratch.aiw` shows -11, eight names and no
  file, and -22, no file at the first name, each with nothing left
  in the directory and with a provider that needs no file answering.
  No test of `make test` shows the directory without a path, which
  is opened on Windows alone.
- [x] In AIL, a target for `ail build` and `ail test`, and the
  compiler for Windows in the archive of a release (agent,
  2026-11-28, its pull request 44, in AIL 0.2.5, whose tag `v0.2.5`
  names the merge `7a37295`): `--target windows-x86_64` compiles with
  `ailc-windows-x86_64` into `build/windows-x86_64/<name>.exe` and
  runs each test with a program named `wine`, but for the tests that
  `tests/windows-x86_64.skip` names, a name a line. The archive of
  AIL for Linux has that compiler, and its release has an archive
  for Windows too, with `ail.exe`. Here `tools/dist.sh` builds the
  archive for Windows with it (below). The list of the tests that are
  not for Windows, and a run of the others for that target, are an
  item of `TODO.md`.
- [x] The archive for Windows (user, 2026-11-28: the pull request 33
  merged and the version 0.2.0 released, whose release is the first
  with that archive; how it is made is the agent's). `tools/dist.sh`
  wrote the archive for Linux alone. For a revision that has
  `src/lib/os.aiw`, whose sources are compiled for Windows, it now
  builds the same four programs with `ail build --target
  windows-x86_64`, in the package and in `mcp/`, and writes
  `aildb-<version>-x86_64-windows.tar.gz` beside the other, with
  `LICENSE`, `NOTICE`, a file `BUILD` and its `.sha256`: `aildb.exe`,
  `aildb-llama.exe`, `aildb-ollama.exe` and `aildb-mcp.exe`. It needs
  an AIL with the compiler for Windows, 0.2.5 or later. On
  2026-11-28, Ubuntu under WSL 2, with the command of AIL at
  `7a37295` (0.2.5) and the sources of `d03a1f1`: `tools/dist.sh HEAD`
  twice gave the same two archives, by their sums. `make dist-check`
  is for the archive for Linux alone and was not run: Docker does
  not run on that machine.
- [x] The version 0.2.0 of aildb (user, 2026-11-27: once it has an
  executable for Windows; user, 2026-11-28: "Pode fazer o merge do PR
  #33 e a release da v0.2.0 do aildb"). `Ailfile` and `mcp/Ailfile`
  say it, `aildb-mcp` names it to a client, which its two expected
  outputs show, and the README names its archive. `example/consumer`
  stays at 0.1.1, the tag whose library it builds. The tag `v0.2.0`
  is to name the merge of this, and its release is the first with
  the archive for Windows beside the one for Linux.
- [x] A run of the archive on Windows itself, noted with its day and
  machine, before a version says it supports Windows. On 2026-11-28,
  Windows 11 Pro build 26300, NTFS: the archive for Windows that
  `tools/dist.sh HEAD` made at `3b907aa` with the command of AIL at
  `7a37295` (0.2.5), its sum checked, unpacked by the `tar` of
  Windows. `aildb.exe build`, `check` and `search` with the inputs of
  `tools/dist-check.sh` printed the five lines that script expects
  of the archive for Linux. `aildb-llama.exe -x` and
  `aildb-ollama.exe -x` ended with 2, as there, and `aildb-mcp.exe`
  without options with 2 and its usage. With the Ollama of that
  machine and nomic-embed-text: `aildb index` of a directory of two
  files with `aildb-ollama.exe`, status 0 and two records; a search
  in words, status 0; a third file written and the same search,
  which had it first of three, status 0. Not run: the steps of
  `dist-check` that need a shell (its provider is a script, and the
  session of `aildb-mcp`), and `aildb-llama.exe` with a
  `llama-embedding` of Windows. `docs/install.md` has a part for
  Windows with this run and with what is not known, and the README
  names the archive.
- [x] A line that ends with a carriage return and a line feed, in a
  configuration and in the metadata of `build` (agent, 2026-11-29, at
  the user's word to go on with step 19; that it is so on every
  system is the agent's). A file that an editor of Windows wrote was
  refused: the carriage return was taken for a byte of the last value
  of the line, the language of a record or an argument, which has no
  control byte. `textrow` of `src/lib/text.aiw` gives a line without
  its end, which is a line feed with or without a carriage return
  just before it, and `metaparse` and `confparse` read their lines
  with it. A carriage return anywhere else is still a byte of the
  line, and one with no line feed after it ends no line. Nothing
  that is written has the byte. `tests/lib_meta.aiw` and
  `tests/lib_config.aiw` have the lines of Windows, read as the
  others and written as the others, and the byte in a path, in a
  language, in the name of a provider, alone on a line and at the
  end of the text; `tests/cli_build.aiw` builds from such metadata
  the snapshot of the format, byte for byte; `tests/cli_malformed.aiw`,
  which refused such a file, now has the byte inside the language
  and prints what it printed.
- [x] The tests without a shell, and the list of the tests that only
  Linux has (agent, 2026-11-29, at the user's word to go on with step
  19; four commits). `tests/lib/cmd.aiw` asks the runtime which
  system it is: the executables are where the test itself is, one
  directory above it, `.exe` ends a name on Windows, the device that
  is empty is `NUL` there, a command is started with an environment
  (`cmdstart`, `cmdwith`) and a child ended by `rt kill` (`cmdkill`).
  `tests/lib/dir.aiw` starts `aildb` with `rt start`, in the place of
  `/usr/bin/env`, and has the steps between two commands as functions
  that print what `ls`, `cksum`, `find -newer`, `wc -l` and `grep`
  printed, so that no expected output changed; the steps of a shell
  are `tests/lib/sh.aiw`, for the tests of Linux alone. Converted:
  `cli_index_notime`, `cli_index_plain`, `cli_index_refresh`,
  `cli_search_pending`, `cli_search_text`, `kill_index`,
  `adapter_ollama`, and every test that ended a child with `sys
  kill`. What only Linux has is in tests of its own, with the lines
  it printed: `linux_paths`, `provider_command_linux`,
  `cli_build_publish_linux`, `cli_index_plain_linux`,
  `cli_index_refresh_linux`, `cli_search_text_linux` and
  `kill_index_linux`. `tests/windows-x86_64.skip` names 25 tests,
  each with its reason. `make test` passes with 62 tests on Linux.
  On 2026-11-29, Windows 11 Pro build 26300, NTFS, the command of AIL
  0.2.5 (`7a37295`) in Ubuntu under WSL 2 and the programs started on
  Windows itself: `ail test --target windows-x86_64` printed `37
  tests, 0 failed, 25 skipped`, where 21 of 55 passed before.
  `make test-windows` is that command. Left in `TODO.md`: the tests
  that are whole in the list and have cases Windows could run, and
  `mcp/` for the target.
- [x] What is said of a program that Windows could not load (agent,
  2026-11-29). `llama-embedding` built with MinGW and started without
  the libraries of MinGW beside it "was ended by the signal 6", by
  `aildb-llama` and, for any provider, by `aildb`: Windows ends such
  a program with a status of its own (0xC0000135), and the runtime
  of AIL gives -6 for every way Windows ended a program that is none
  of the three faults it has a signal of Linux for. `osended` of
  `src/lib/os.aiw` has the words, which `adapters/llama.aiw` and
  `provtell` of `src/lib/provider.aiw` add: on Linux the signal, as
  before; on Windows "was killed" for -9, the fault with the signal
  that Linux has for it for -11, -8 and -4, and for -6 that Windows
  ended the program as it started or ran, as one is that needs a
  library (.dll) which is neither beside it nor in a directory of
  `PATH`. The runtime does not pass on the status of Windows, so the
  words name the cause that was seen and say that it is one of
  several. `tests/lib_os.aiw` prints the three for each system, the
  same lines on both; `docs/provider.md` has them. Not run again:
  `llama-embedding` itself without its libraries.
- [x] A test of a file of a request that another process holds open
  (agent, 2026-11-29; a review of 2026-11-28 ran it by hand, with 350
  and 1700 milliseconds, and asked for it to be kept beside the case
  of the directory). `tests/provider_scratch.aiw` has it, for both
  systems: `build/provider-fake hold DIRECTORY MILLISECONDS` waits
  for the file of a request, opens it with 0x800000 of `rt openat`,
  so that it keeps its name while it is open, and holds it; the
  provider, with the new word `pause`, runs for 200 milliseconds, so
  that the file is found while it runs. Held for 550 milliseconds,
  350 past the end of the provider and less than the second in which
  `provdrop` asks again: the request answers and nothing is left, on
  both systems. Held for 2000: on Windows the request ends with the
  reason of a file that is left and the directory has the file and
  its lock; on Linux, where a file that is open may lose its name,
  it answers and nothing is left. The test prints one line for that,
  which says that it is as the system it runs on has it, and asks
  the system which it is; the request after it leaves nothing on
  either. Its ten new lines were written before the run. On
  2026-11-29: on Ubuntu under WSL 2 three runs of three passed, and
  with `ail test --target windows-x86_64` on Windows 11 Pro build
  26300, NTFS, four of four, each in about 8 of the 20 seconds a
  test has there.
- [x] A check of the archive for Windows, and the tests for Windows
  on GitHub (agent, 2026-11-29). `make dist-check-windows`
  (`tools/dist-check-windows.sh`) verifies the checksum of the
  archive, unpacks it in a directory of Windows and has the programs
  do what `make dist-check` has those of the archive for Linux do,
  with the lines that script expects: `aildb.exe` builds, checks and
  searches a snapshot of two records; a directory of two files is
  indexed and searched by text, a third file written and the search
  made again; the same search goes through `aildb-mcp.exe`; and the
  two providers say their usage. The provider is a file of two lines
  for `cmd.exe`, named with `-f`, and the allowed commands are noted
  in the directory of the check. It runs from WSL on a machine with
  Windows, from a shell of Windows, or with Wine (`RUN=wine`). On
  2026-11-29, Windows 11 Pro build 26300, NTFS, for the archive that
  `tools/dist.sh HEAD` made of `5c53bac` with the command of AIL
  0.2.5 (`7a37295`) in Ubuntu under WSL 2: it printed that the
  archive builds, checks and searches, and indexes and searches a
  directory by text. Wine was not tried. The pull request runs a
  second job on GitHub, on `windows-latest` with the `ail.exe` of
  the release of AIL that `Ailfile` asks for: `ail test` with the
  names of the tests that `tests/windows-x86_64.skip` does not
  have, since the command reads that list for a target alone.
- [x] The documents of Windows (agent, 2026-11-29).
  `docs/durability.md` has a section for Windows: what the lock, the
  two flushes and the rename are there, that the flush of a directory
  is one Windows documents for a file and a volume alone, that a
  reader reads the snapshot into memory, what is asked of NTFS and
  that none of it was tried with a loss of power, and that the tests
  of a killed build and of a killed run of `index` pass there.
  `docs/usage.md` has what is another thing on Windows: `\` and `/`
  in a path, a path from the root, the 259 bytes of a path, the
  names of files in the code page of the process, a carriage return
  before a line feed, `NUL`, and the snapshot read into memory;
  `docs/index.md` and `docs/install.md` point there. Two things were
  tried for it on 2026-11-29, Windows 11 Pro build 26300, NTFS, the
  code page 1252, with `aildb.exe` of `5c53bac`: of three files
  named `plain.txt`, `café.txt` and one in Japanese, the first was
  indexed, the second passed over with a line and the third left
  out with none; and with a directory whose path is longer than 259
  bytes below it, `aildb index` ended with status 4 and `cannot list
  the files: path too long`. Both are items of `TODO.md` now.
- [x] The check of the archive for Windows removes nothing it did not
  make (the review of `d2f16df`, 2026-11-29). `make
  dist-check-windows WORK=DIRECTORY` gave the directory to `rm -rf`
  before the checksum was verified, so a directory that was there
  lost its files. The archive is unpacked in a new directory that
  `mktemp -d` makes below the one that is named, or below the
  temporary files, and that one alone is removed. Run on Windows 11
  Pro build 26300 from WSL with a directory that had a file and a
  directory with a file: the check passed and both were there after
  it.
- [x] The check of the archive for Windows fails when a step of it
  fails (the review of `d2f16df`, 2026-11-29). Its steps ran in a
  command substitution that was the first part of a list with `||`,
  where a shell does not end at a command that failed: an empty
  `LICENSE`, or an `aildb-mcp.exe` that ended with 1, passed as long
  as the lines that were printed were the expected ones. The steps
  now run in a shell that is no part of such a list, with what they
  print in a file, each with a name that the line of a failure says;
  the status of `aildb-mcp.exe` and the `"isError":false` of its last
  line are looked at one by one; and the checksum is verified before
  a directory is made. Run on Windows 11 Pro build 26300 from WSL:
  the archive of `d2f16df` passed, and the same archive failed with
  the status 1 and the name of the step with `LICENSE` emptied, with
  `aildb-mcp.exe` replaced by a program that ends with 2, with it
  removed, and with a wrong checksum. Not tried: a server that ends
  with 0 after a call that failed, for which no program was at hand.
- [x] The check of the archive for Windows from a shell of Windows
  (the review of `d2f16df`, 2026-11-29). The script said it runs
  from Git Bash, where it had not been run: that shell gives a
  program of Windows the argument `/c` as `C:/`, so `aildb.exe index`
  kept `cmd.exe C:/ ...provider.cmd` as the command of the provider,
  `cmd.exe` read the request as its commands, and the index ended
  with 7, "the answer is not one object of JSON". The script exports
  `MSYS2_ARG_CONV_EXCL=/c` before that step, which has the shell
  leave that argument as it is. Run on Windows 11 Pro build 26300
  with the archive of `d2f16df`, from the bash 5.3.9 of Git for
  Windows 2.54.0: 7 at the step of the index before the change, and
  after it the line that the archive builds, checks, searches and
  indexes; from WSL the same line as before.
- [x] `kill_build` has a time of its own for its timed part (the
  review of `d2f16df`, 2026-11-29). Its 48 moments were spread over
  one and a half times the length that one build had when the test
  measured it, and waited some 35 times that length together: a
  build that was slow once made the test longer than the 10 seconds
  it has, and the review saw the native command of AIL 0.2.5 end it
  there on Windows at both revisions. The moments are now taken in
  an order that covers the whole span however many are reached
  (every eleventh of the 48), none is begun after five seconds of
  the test but the first eight, and a build that took more than half
  a second counts as that for them. The three stop points are as
  they were. The line of the expected output no longer says 48; the
  line on stderr says how many moments were reached and how long the
  build took. On 2026-11-30, in Ubuntu under WSL 2 on the i7-12700H:
  20 runs by `ail test` and 40 by hand passed, of which 39 reached
  all 48 moments in 1.6 to 2.8 seconds, and one, whose build took
  106 ms where the others took 25 to 54, reached them in 5.1.
  Compiled for Windows on Windows 11 Pro build 26300, NTFS: 25 runs
  by `ail test --target windows-x86_64` passed; six by hand before
  the last change reached 12 to 19 moments with a build of 201 to
  329 ms and ended in 5.4 to 5.7 seconds. Before the half second
  was added, one run of three failed on each system and 180 and 47
  others passed; what the two printed was not kept.
- [x] The check of the archive for Windows indexes its three files
  wherever `WORK` is (the second review, of `4ef0ddf`, 2026-11-30).
  With `WORK=build` in a checkout the directory `proj` of the check
  was in a work tree of git, in which `aildb index` takes the files
  git lists: none, for a directory that is ignored, so the index had
  no records, the search through `aildb-mcp.exe` no hits, and the
  check failed with programs that work.
  `tools/dist-check-windows.sh` names the directory it unpacked in
  `GIT_CEILING_DIRECTORIES`, as `tests/lib/dir.aiw` does for the
  tests of an indexed directory, and in `WSLENV`, so that a program
  started from WSL has it. Run from WSL on Windows 11 Pro build 26300
  with `WORK` the ignored directory `build` of a repository made by
  git 2.54.0 for Windows: status 1 before the change, at the search
  through `aildb-mcp.exe`, and it passes after it.
- [x] `make dist-check-windows WORK=` takes a path with a space as
  one directory (the second review, of `4ef0ddf`, 2026-11-30). The
  recipe gave `$(WORK)` to the script without quotes, and the script
  read its first argument alone: `WORK="build/with space"` was the
  directory `build/with`. The recipe quotes it, and
  `tools/dist-check-windows.sh` ends with 2 and its usage for more
  than one argument. Run from WSL on Windows 11 Pro build 26300 with
  a `WORK` that ends in `with space`: the directory `with` was made
  before the change and `with space` after it, and the check passes
  in it; two arguments end with 2 and make nothing.
- [x] The test of a search by text is four tests, each a process
  (the second review, of `4ef0ddf`, 2026-11-30). `cli_search_text`
  had the search, a search beside a run that holds the index, three
  changes of the provider that fail or are killed and two killed
  after their snapshot, in the ten seconds a test has; the native
  AIL 0.2.5 ended it at that limit in two of three runs of the
  review. It keeps the search alone, and
  `cli_search_text_wait`, `cli_search_text_change` and
  `cli_search_text_killed` have the rest, each from the files the
  old test had at that point (`findfiles` of `tests/lib/find.aiw`,
  which has what the four share), so that what they print is what
  the old test printed there, read against it line by line: the
  first index of each is new, and the stopped run of the first asks
  for one document where it asked for two. A wait for a run to get
  to its stop point is `dirawait` of `tests/lib/dir.aiw`, which says
  which file was not made in which time, ends the run and ends the
  test with 1; tried with a run that has no stop point. From WSL on
  Windows 11 Pro build 26300, `ail test --target windows-x86_64`
  with one name, three runs each, the 2.0 seconds that a test of no
  command takes there included: the old test 10.6 to 11.4 seconds,
  the four 5.6 to 6.5, 4.9 to 5.6, 4.3 to 5.0 and 4.1 to 4.7. For
  Windows 40 of the 65 tests run.
- [x] `Ailfile` and `mcp/Ailfile` ask for AIL 0.2.7 (user, 2026-11-30,
  the day that version was released; its tag `v0.2.7` at `b5d5df9`).
  It is the first version with the statement `box2` and with the
  forms of `ssd2` and `box2` that take 16 elements a round on a
  processor with AVX2. No source here uses either, so nothing but
  the two lines and the documents that name the version changed;
  `example/consumer` stays at the AIL 0.2.1 of its tag. Run on
  2026-11-30 with the command of a checkout of AIL at that version
  (`ail 0.2.7`), on a Core i7-12700H with Linux 7.0: `make test`,
  67 tests, then 1 and 3 of the two other packages, 0 failed, and `make test-windows` under
  Wine 10.0, 42 tests with 0 failed and 25 skipped.

## 18. A provider for searches

- [x] What it is (user, 2026-11-29, asked the three questions of the
  item): a request reaches the model through `llama-server` of
  llama.cpp over HTTP, behind an adapter that speaks the protocol of
  `docs/provider.md` unchanged; the user starts the server and ends
  it, as Ollama, and aildb starts none; a search that finds no
  server fails and says how one is started, and does not fall back
  to a process a request. What follows for the rule of which
  commands are run and for the identity of a configuration is the
  agent's, for the user to review: the allowed command is the
  adapter with its endpoint, the endpoint is of the identity, and
  the model the server holds is declared and not verified.
  `.agents/knowledge/architecture/provider-server.md` has each with
  what was rejected.
- [x] The provider, `aildb-llama-server` (agent, 2026-11-29, as the
  user decided it): `adapters/llamaserver.aiw`, a program that reads
  a request of the protocol and asks `/v1/embeddings` of a
  `llama-server` at `-e ENDPOINT`, `http://127.0.0.1:8080` if none is
  given, with the prefix of the operation before each text, and
  passes on the vectors with the indexes the server gave them. It
  starts no server: with none at the address it ends with the status
  1 and a line that says how one is started, which `aildb` ends with
  7. A request of no texts is answered without the server, which
  refuses one. `adapters/lib/ollama.aiw` has `ollat`, an address
  with no default of Ollama. The route and the shape of the answer
  were read from a llama-server (e365e65) started with `--embedding`
  on 2026-11-29. `tests/adapter_llama_server.aiw`, without a shell,
  against `build/embed-fake`, which answers that route as the server
  does: the answers with their indexes, a server that refuses, a
  request that is none, wrong arguments; and behind `aildb`, a
  directory indexed and searched in words, the server ended with
  `rt kill` and the same search again, status 7 with the line and
  the index what it was. It passes on Linux and, compiled for
  Windows, on Windows 11. `Ailfile` has the program as a `bin`, and
  the archive of a release has it from this revision on, with its
  usage tried by both checks of an archive. `docs/provider.md` has
  its section. Left in `TODO.md`: the set-up in `docs/install.md`
  and the run against a real server.
- [x] The set-up and the run against a real server (agent,
  2026-11-29). `docs/provider.md` says how the server is started, and
  `docs/install.md` has a section for a search that loads no model.
  `tools/search-time.sh` prints the time of a search by text, five
  runs and their median. On 2026-11-29, Windows 11 Pro build 26300,
  an Intel Core i7-12700H with 32 GB, NTFS, the model on the
  processor: `llama-server` and `llama-embedding` of llama.cpp at
  `b12676` (`d35dc4d`), built with CMake and gcc 16.1.0 of MSYS2, the
  model file of Ollama for `nomic-embed-text` (274290656 bytes),
  aildb of `cd7ea4c` compiled for Windows. The 13 files of `docs/`
  were indexed with `aildb-llama` and with `aildb-llama-server`, 298
  records each. The two snapshots are not the same bytes, since the
  two programs print their numbers with other digits; three searches
  gave the same three records in the same order from both, and the
  largest difference of a score was 0.000457. The medians of
  `tools/search-time.sh`, three runs each: 2135, 2202 and 2042
  milliseconds with `aildb-llama`, 751, 705 and 735 with the server.
  With the server ended a search ended with 7 and the line that says
  how one is started. Seen on the way: a server started without
  `-b` and `-ub` refused a chunk of 573 tokens, which the documents
  now say; and a search with `aildb-llama` failed twice with no
  cause found, which is an item of `TODO.md`. Not run: Linux with a
  real server, a card.
- [x] An archive without `aildb-llama-server` fails its check (the
  review of `74dbc65`, 2026-11-29). Both checks of an archive looked
  into the archive for the program and tried it only if it was
  there, so an archive that `make dist` had packed without it
  passed. Which programs an archive is to have is now read from the
  sources it was made of, `build/dist/src` as `tools/dist.sh` leaves
  them: `aildb` alone for a revision without `adapters/`, and else
  the two providers, `aildb-mcp` and, for a revision with
  `adapters/llamaserver.aiw`, the provider for a llama-server. A
  program that is missing ends the check with 1 and its name, and so
  do sources that are not there. Run on 2026-11-30 with AIL 0.2.5:
  the archives of `36841d5`, five programs, and of `d2f16df`, four,
  pass both checks; the archives of `36841d5` with
  `aildb-llama-server`, `aildb-ollama` or `aildb-mcp` taken out fail
  both, and the check for Linux as it was at `74dbc65` passed the
  first of those. The check for Windows ran on Windows 11 Pro build
  26300 from WSL. The one for Linux did not run in Docker, whose
  daemon the user of the machine may not ask: the command it gives
  Docker ran under bubblewrap 0.11.1 with no network, the archives
  read-only at `/dist` and the `/usr` of Ubuntu in the place of the
  image.
- [x] An endpoint without a port is the port 8080 for
  `aildb-llama-server` (the review of `74dbc65`, 2026-11-29).
  `-e localhost` was read by the parser of HTTP, which takes 80 for
  a text with no port, so the adapter asked the port 80 and told the
  user to start a server with `--port 80`, where with no `-e` it
  asks 8080. `ollat` of `adapters/lib/ollama.aiw` takes the port of
  an address that names none, which the adapter gives as 8080, and
  the text it returns for a message has that port; a port that is
  named is kept, and a text that is no address is said as it was
  given. `ollwhere`, of `aildb-ollama` and `build/embed`, gives no
  port and is what it was, 80 for such a text.
  `tests/adapter_endpoint.aiw` has the two functions for thirteen
  texts; it passes on Linux and, compiled for Windows, on Windows 11
  Pro build 26300. By hand on Linux, with nothing listening:
  `-e localhost` and `-e http://127.0.0.1` say "no llama-server
  answers at" with `:8080` and `--port 8080`, `-e localhost:8081`
  with 8081. No test starts the adapter so: one would need the port
  8080 of the machine to be free.
- [x] The sources a check of an archive reads are those of that
  archive (the second review, of `52a0a8b`, 2026-11-30). The two
  checks took any `build/dist/src` with an `Ailfile` for the sources
  the archive was made of: an archive and its checksum put beside
  the sources an earlier `make dist` left, of a revision without
  `adapters/llamaserver.aiw`, passed with four programs though its
  `BUILD` named a revision that has five. `tools/dist.sh` writes the
  commit of the sources into `build/dist/src.revision` when it takes
  them out of git, and `tools/dist-check.sh` and
  `tools/dist-check-windows.sh` end with 1, before anything is run,
  unless that file names the commit the `BUILD` of the archive
  names; the check for Windows verifies the checksum before it reads
  the archive for that. Run on 2026-11-30 with AIL 0.2.5: what
  `tools/dist.sh` left of `a252cbe` (five programs) and of `d2f16df`
  (four) passes both checks; the archives of `a252cbe` with
  `aildb-llama-server` taken out, beside the sources of `d2f16df`,
  passed both checks as they were and end with 1 now, with the two
  commits said, and with 1 too with no `src.revision`; beside the
  sources of `a252cbe` they end with 1 for the program that is
  missing, as before. The check for Windows from WSL on Windows 11
  Pro build 26300 and, for the first two cases, from the bash of Git
  for Windows 2.54.0; the check for Linux under bubblewrap in the
  place of Docker, as before.
- [x] `aildb-llama-server` refuses an endpoint with a path (the
  second review, of `52a0a8b`, 2026-11-30). The parser took
  `-e http://localhost:8080/team-a`, the adapter said that address
  in its lines and asked `/v1/embeddings` at the host and port all
  the same: a path of a proxy that a caller gave did nothing, and
  the server asked could be another than the one meant. `ollpath` of
  `adapters/lib/ollama.aiw` says whether the address `ollat` returns
  has a path, and the adapter ends with 1 and a line for one that
  has, before it reads the request, so for a request of no texts
  too. A slash at the end is no path, as before. `aildb-ollama` is
  unchanged. `tests/adapter_endpoint.aiw` has `ollpath` for seven
  texts, and `tests/adapter_llama_server.aiw` the adapter with a
  path, for a request with a text and for one of none, and with a
  slash at the end; both pass on Linux and, compiled for Windows, on
  Windows 11 Pro build 26300. Before the change the adapter answered
  the request of no texts for that endpoint with the status 0.
- [x] `tools/search-time.sh` prints the median of an even number of
  runs (the third review, of `7b87a86`, 2026-11-30). It printed the
  lower of the two times in the middle: 100 for runs of 100 and 300
  milliseconds. It prints their mean, with `.5` where that is no
  whole number, and ends with 2 and a line for a `RUNS` that is no
  number of 1 or more (agent: 0 ended in an error of `sed`). The
  five runs it makes if none is said, and so the figures of
  `docs/provider.md`, are what they were. Run with a `date` whose
  clock is a file and a command that does nothing: 100 and 300 gave
  100 before the change and 200 after it; 100 and 201 give 150.5;
  400, 100, 300 and 200 gave 200 and give 250; one run and five give
  what they gave.
- [x] `tools/search-time.sh` takes a number of runs with zeros before
  it (a fourth review, of `3f54d13`, 2026-11-30). The check of `RUNS`
  that the commit of the median added refused every text that begins
  with 0, so `02`, which made two runs before it, ended with 2. The
  zeros before a number of digits are taken off, so `02` is two runs
  and `010` ten, not the eight of the shell's arithmetic, and a number
  of zeros alone, like a text that is no number, ends with 2. Run with
  the `date` whose clock is a file: `02` ended with 2 before the
  change and gives the median 200 of 100 and 300, as `2` does; `010`
  and `10` give 55 for ten runs of 10 to 100; `0005` gives 30; `0`,
  `00`, `000`, `x` and `0x` end with 2.

- [x] `aildb-llama-server` on Linux and on a card with a real server
  (2026-12-01). `make pod-check` runs it so, on the processor and on
  a card ([container.md](container.md)); what was left was a text
  longer than the model reads, which the server refuses with its
  status 500, so that the command ends with 7
  ([provider.md](provider.md#aildb-llama-server-a-model-that-a-llama-server-holds-loaded)).

## 20. Containers
- [x] The check of the archive in a container of podman (user,
  2026-11-30: aildb in containers of podman). `tools/dist-check.sh`
  runs the container with podman, with docker where there is no
  podman, or with the command `CONTAINER=` names, and names the image
  with its registry, which podman asks for. On 2026-11-30 `make
  dist-check` passed with podman 5.7.0, without root, on Ubuntu under
  WSL 2, on the archive of 0.2.1 (`986121a`, AIL `7a37295`): the first
  run of the check in a container on the machine of the releases.
- [x] An image of the programs (user, 2026-11-30). `Containerfile`
  builds the programs of the two packages in a first stage, with the
  release of AIL that `Ailfile` asks for, checked against its
  `.sha256`, and leaves the five in an image of Alpine with git, whose
  command is `aildb`, whose directory is `/work` and whose
  configuration of the user is the volume `/config`. `make image`
  builds it as `localhost/aildb:<version>`, and `make image-check`
  (`tools/image-check.sh`) has containers of it without a network
  build, check and search a snapshot, index a directory and search it
  by text in the next container, refuse the command without that
  `/config`, index a work tree made with the git of the image, and
  search through `aildb-mcp`. `docs/container.md` is its document. On
  2026-11-30, podman 5.7.0 without root on Ubuntu under WSL 2: the
  image is 22.5 MB and the check passed.
- [x] A `llama-server` beside aildb in a pod (user, 2026-11-30).
  `docs/container.md` has the four commands: a pod without a network,
  the server of the image `ghcr.io/ggml-org/llama.cpp:server` with a
  model file of the host, and `aildb index` and `aildb search --text`
  with `aildb-llama-server` in containers of the same pod, and
  `aildb-mcp` as a container for an agent. On 2026-11-30, on the
  processor of an Intel Core i7-12700H, with llama.cpp build 12855:
  `docs` of this repository indexed in 252 seconds, 315 records; a
  search a median of 2730 milliseconds of nine
  (`tools/search-time.sh`), a container that does nothing 1037; with
  the server stopped, the status 7.
- [x] A graphics card for the server of the pod, and a check of the
  pod (user, 2026-11-30: "Vamos adicionar suporte e validar GPU").
  `docs/container.md` has the section: the image `server-cuda` of
  llama.cpp and `--device nvidia.com/gpu=all`, a name of CDI that the
  Container Toolkit of NVIDIA writes, in the container of the server
  alone. `make pod-check MODEL=FILE` (`tools/pod-check.sh`) runs the
  pod in one command and prints what a document needs; with
  `DEVICE=` it ends with 1 unless the server lists a device and puts
  layers of the model on one. On 2026-11-30 it passed on the
  processor (324 records in 152.4 seconds, a search a median of 1334
  milliseconds) and refused, as it is to, a device that is not there
  and a server that finds none. The run on a card is left
  (`TODO.md`): the machine of the work is a virtual one without a
  card.
- [x] The checks with Docker, and the pod on a card (user,
  2026-11-30: there is no podman on the machine with the card, so the
  check is made in Docker, which was not tried either). Three things
  kept Docker from them: `make image` named no file, and docker looks
  for no `Containerfile` nor for `.containerignore`, which is
  `.dockerignore` now; a Docker that runs as root writes as root in a
  mounted directory, where git refuses the work tree, so the two
  checks of the image give their containers `--user` when a file a
  container writes is not the user's; and `tools/pod-check.sh` asked
  for podman, where with Docker a container that sleeps holds the
  network of the others. `docs/container.md` has a section for
  Docker. On 2026-11-30, with Docker 29.10.1 and an RTX 3050 Laptop
  GPU: `make image-check` and `make dist-check` passed, and `make
  pod-check` passed on the card (26 of 26 layers on `CUDA0`, 328
  records in 5.0 seconds, a search a median of 154 milliseconds) and
  on the processor (122.0 seconds, 166 milliseconds). Not run again
  with podman.
- [x] The image checked on a pull request (2026-12-01): a third job of
  the workflow runs `make image` and `make image-check` with the
  docker of the machine.

## 21. A vector database of general use

- [x] A record that is no place in a source file (2026-12-01).
  Version 3 of the format: a record is a name of the producer's
  choosing, a string that is not read as a path, and fields, each a
  key and a value, at most 64 of them in one run of bytes with a tab
  between two; it has a tree as version 2 has one, or none.
  `build -n RECORDS` writes it from lines of a name and
  `key=value`, with `-g` too. `search` prints `name` and `fields`
  for a result of it, takes `-p` for a prefix of the name and `-l`
  for the field `language`, and has `-f KEY=VALUE`, as often as it
  is given, for the equality of a field; in a snapshot of the
  versions before `-f` takes `path`, `language`, `start_line` and
  `end_line`. The versions 1 and 2 and what is printed of them are
  as they were. A test writes a snapshot of version 3 from
  `docs/format.md` with no code of the engine, and `build -n` writes
  the same bytes (`tests/snap_named.aiw`). What stays of the path:
  nothing in version 3, where a name is no path; the records of
  `aildb index` are still of the versions 1 and 2. Left: `TODO.md`.
