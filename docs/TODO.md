# TODO

Work remaining after version 1. Completed steps and items are in
`BACKLOG.md`. Version 1 was stated in `REQUIREMENTS.md`, which left the
repository on 2026-11-21 (its last form is at commit `ddc2b4d`). Its four
acceptance checks are met. `BACKLOG.md` quotes the first and fourth under
their steps. The decisions behind the steps are in
`.agents/knowledge/architecture/`, and the questions still to be
decided in `.agents/knowledge/status/open-items.md`.

An item is a checkbox under the section of its step. One item is one
commit, with its tests and its documents. When it is completed it is moved
to `BACKLOG.md`, under the same section.

## 1. binary32 in AIL (work in the AIL repository)

The statements are written and in `main` of AIL, and float literals are
in AIL since its version 0.1.2 (`docs/BACKLOG.md`).

Nothing is left of this step here.

## 12. aildb as a package

AIL has packages (a manifest `Ailfile`, `use "name:path"`, the command
`ail`; its pull requests 17 to 26, in its `main` since 2026-11-22). aildb
is one, and `example/consumer` imports it.

Nothing is left of this step (`BACKLOG.md`).

## 11. Release

Versions 0.1.0, 0.1.1 and 0.1.2 are tagged, and each release has its archive
(`BACKLOG.md`). The release of `v0.1.0` is a draft: to publish it is the
user's.

## 13. The measurements in a repository of their own

The programs are in the repository
[aildb-bench](https://github.com/CristianosLeite/aildb-bench) (`BACKLOG.md`).

- [ ] The measurements of filters, of a process that stays and of
  1,000,000 records are made (`BACKLOG.md`; the figures are in
  `docs/performance.md` of aildb-bench). Left: make the run again on a
  machine that is left alone, state a latency target, and decide with
  both whether to prototype a parallel scan or an approximate index
  (user, 2026-11-22: measure only, for now).

A proof of concept of 2026-11-29, in the AIL repository's session and
not kept, searched 3,000,000 vectors of 14 dimensions for the five
nearest by Euclidean distance. Its figures are for the decision of the
item above; nothing of the items below was asked for by the user yet.

- [ ] A bound that leaves records out, for the decision above. aildb
  took 124 ms a query over those vectors, each with two dimensions
  more so that the cosine gives the Euclidean order, in an index of
  270 MB. A k-d tree with a box for each node, leaves of 64 points
  and a scan that leaves a point at the first coordinates whose sum
  is too large took 13 microseconds at the median and 98 at the 99th
  percentile, with the same five records for every query that was
  checked. That is 14 dimensions: at 768 a k-d tree leaves out next
  to nothing, so what may carry over is a cheap lower bound and a
  scan that ends early, which is to be measured on embeddings before
  anything is written.
- [ ] Vectors kept as integers of 8 or 16 bits for the scan, with the
  score of the best computed again from binary32. The proof of
  concept kept 16 bits a coordinate, 96 MB with its tree against 270
  MB, and its distances were exact since its data had four decimal
  places; embeddings have no such grid, so the loss is to be measured
  with `make eval`. The gain would be in the cold search, where the
  process waits for the file (65 of 182 ms at 100,000 records,
  [performance.md](performance.md)).
- [ ] The Euclidean distance as a measure of an index, if a use other
  than that proof of concept wants it: the two dimensions added there
  are a way round.

## 14. Snapshot input handling

Nothing is left of this step (`BACKLOG.md`).

## 15. Semantic retrieval evaluation

The fixed queries, their places, the measures and the comparison of
variants are done (`BACKLOG.md`, [evaluation.md](evaluation.md)). Whether
a default changes for what the comparison showed is the user's to decide
(`.agents/knowledge/status/open-items.md`).

## 16. MCP server for coding agents

The server is written (`BACKLOG.md`, [mcp.md](mcp.md)).

- [ ] If the measurements of aildb-bench justify keeping a mapping open,
  an AIL worker on `src/lib/search.aiw` in place of a command a query,
  with a test of its reload across atomic replacements.
  A proof of concept of 2026-11-29 had such a process: one thread
  that sleeps in `epoll_wait` with the index mapped and answers over a
  socket of the Unix domain, 0.3 ms at the 99th percentile for a
  request and its search at 1,200 a second. Its sources were not
  kept; AIL's `docs/TODO.md` has what the library lacked for it.

## 17. On-demand indexing and text search

The user wants indexing to run only when the aildb CLI is invoked, with
no daemon or filesystem watcher, and wants to choose an embedding provider
independently of the LLM that asks the questions. It is written
([install.md](install.md), [index.md](index.md), [provider.md](provider.md)).

The eight findings of the review of `5eeba0b` are fixed but one, the
six of the review of `6c707bc` but the same one, and the four others
of the review of `cb9285a`, the three of the review of `b515e72` and
the one of the review of `acb1a70` all (`BACKLOG.md`); their choices
wait for the user's review
(`.agents/knowledge/status/open-items.md`).

Nothing of them is open: the AIL that `Ailfile` asks for is 0.1.2
since 2026-11-24 (`BACKLOG.md`).

## 18. A provider for searches

A provider is a process a request, so a search by text loads the model
before it embeds the one text of its query, and on a graphics card that
load is most of the search
([provider.md](provider.md#on-a-graphics-card-with-cuda)). The user asked
for a provider that serves searches (2026-11-26): the model stays
loaded between two of them. Step 17 has no daemon and no watcher of
files, and that stays so for the index: this is of the provider alone,
and whoever wants nothing running keeps `aildb-llama` as it is.

- [ ] Decide what it is, with the user, before it is written: who
  starts the process that holds the model and who ends it (the user, the
  first search, `aildb-mcp -d` for the time of its session), how a
  request reaches it (a socket of the user under `XDG_RUNTIME_DIR`, or
  `llama-server` of llama.cpp over HTTP as `aildb-ollama` asks Ollama),
  and what the rule of which commands are run and the identity of a
  configuration mean for a process that was started before the search.
  The decision goes into `.agents/knowledge/architecture/`.
- [ ] The provider, as an adapter in `adapters/` that speaks the
  protocol of `docs/provider.md` unchanged, so `aildb` needs no word of
  it: a query is answered by the model that is loaded, and a search with
  no such process running fails with a line that says how it is
  started, or falls back to a process a request, as decided. Its tests
  run against a program in the place of the model, as
  `tests/adapter_llama.aiw` does, and one kills the process between two
  searches.
- [ ] `docs/provider.md` and `docs/install.md` say how it is set up, on
  the processor and on a card, and what was checked: the same vectors
  as `aildb-llama` gives for the same program and model, and the time
  of a search with and without it, by a command of this repository or
  of aildb-bench.

## 19. The runtime of AIL, and Windows

The user wants aildb on the version 0.2.1 of AIL and on Windows (user,
2026-11-26). AIL 0.2 has a runtime, the statement `rt`, whose services
have the same names on x86-64 Linux and on x86-64 Windows, and a
compiler that writes executables of Windows; the statement `sys` is no
statement there, so a source with one is not compiled for Windows. The
first part is done: `Ailfile` asks for 0.2.1 and what the runtime has
is asked of it (`BACKLOG.md`). The decisions are in
`.agents/knowledge/architecture/runtime-and-windows.md`.

The runtime has every service that was missing since AIL 0.2.4 (user,
2026-11-28), which `Ailfile` and `mcp/Ailfile` ask for (`BACKLOG.md`).
The tests of AIL for Windows run on Windows itself since 2026-11-27,
from WSL 2 (`BACKLOG.md`). The statements `sys` that are left in
`src/`, `adapters/` and `mcp/src/` and in the tests are taken out by
the items below, each with the services that are in its place.

In the AIL repository:

- [ ] What makes a published snapshot durable on Windows, decided
  before `publish` asks the runtime: `rt sync` of a directory gave 0
  there and flushed nothing, and `rt rename` is `MoveFileExA` with
  `MOVEFILE_REPLACE_EXISTING` alone. `publish` takes a sync of the
  directory that succeeds after the rename as the confirmation and
  ends with 6 without it, so `rt sync` in the place of `hooksync`
  would have said 0 on Windows with nothing confirmed. Decided
  (agent, 2026-11-28, for the user to review) and written in the
  pull request 42 of AIL: `rt sync` of a directory opens a handle
  that may write to it and asks Windows to flush it
  (`FlushFileBuffers`), 0 only if Windows said yes and its error
  otherwise, so `publish` ends with 6 where Windows refuses, as on
  the share that the file system of WSL is. Windows 11 (build 26300)
  said yes on NTFS. Left, with the merge: Windows documents the call
  for a file and a volume and not for a directory, and no loss of
  power was tried, which `docs/durability.md` is to say with the
  documents of a version for Windows.
- [ ] A target for `ail build` and `ail test`, the tests of a target
  for Windows run under Wine on Linux, with a list of the tests that
  are not for it; the compiler for Windows in the archive of a release.
- [ ] The name of the file system a descriptor is open on, a service
  of the runtime, for a reader on Windows (user, 2026-11-28). A
  reader there reads the snapshot into memory (`BACKLOG.md`). It is
  to map it, as on Linux, on the pairs of a Windows and a file system
  where the test with two processes shows that a snapshot is
  replaced while a reader has it mapped, and to choose them by that
  name. Known: Windows 11 at build 26300 on NTFS lets it be, the
  first such pair; on the share that the file system of WSL is to a
  program of Windows the rename fails, and it stays read. Not asked:
  Wine, an older Windows, FAT and exFAT, ReFS, a share of another
  machine. `docs/performance.md` is to say what the reading costs,
  from a measurement on Windows.

Here, on that version of AIL, one commit each:

- [ ] A line that ends with CR and LF in a configuration and in the
  metadata of `build`.
- [ ] The tests without a shell: the steps of `tests/lib/dir.aiw` and
  of the tests that run `/bin/sh` written in AIL, a process ended by
  the runtime, and the list of the tests that only Linux has (named
  pipes, limits of a process, links a test makes, `/dev/full`).
- [ ] A test of Windows alone for a file of a request that cannot be
  removed there: a second handle that does not share the file to be
  removed, held for less than the second that `provdrop` asks again
  (status 0, nothing left) and for longer (status 7, the file and its
  lock left, removed by the next request). A review ran it by hand
  on 2026-11-28 (350 ms and 1700 ms) and asked for it to be kept
  beside the directory at the name of `provider_scratch`, which both
  systems run.
- [ ] `llama-embedding` given its texts on Windows without a file
  that has a name: it opens the path after `-f` and has no other way
  in (`BACKLOG.md`, the run of 2026-11-28), so that needs a path
  that is no file on a disk, a named pipe, which the runtime of AIL
  has no service for. Not asked for by anybody yet.
- [ ] What `aildb-llama` says of a program that Windows could not
  load: `llama-embedding` built with MinGW and started without the
  libraries of MinGW beside it was "ended by the signal 6", which
  names nothing a user can act on.
- [ ] A check of the archive for Windows (`make dist` writes it,
  `BACKLOG.md`): `make dist-check` unpacks and runs the archive for
  Linux alone. Under Wine, or on a machine with Windows; and the
  tests of the target for Windows on GitHub.
- [ ] The documents: what a build assumes of NTFS in
  `docs/durability.md`, and the paths and the limits (a path of 260
  bytes, names that are not UTF-8) on Windows. The installation there
  has a part of `docs/install.md` (`BACKLOG.md`).
