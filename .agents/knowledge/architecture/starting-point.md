---
title: Starting point
last-verified: 2026-12-06
sources: docs/TODO.md, AGENTS.md, docs/TODO.md of aildb in AIL at 5f20649
status: current
---

# Starting point

aildb in AIL is five programs and a desktop client, and it needs a
program or a server of other authors to compute an embedding. This
repository is the same engine begun again in Rust, as one executable
that needs nothing else. This page has the decisions it starts from
(2026-12-06) and where each item that aildb in AIL still had open went.

## Decisions

- **Rust, in a repository of its own.** The rules and the structure
  are those of aildb in AIL: the documents the code follows in
  `docs/`, the work in `docs/TODO.md` and `docs/BACKLOG.md`, the
  knowledge base. aildb in AIL is not changed.
- **It is version 0.3.0 of aildb, in the repository of aildb**
  (2026-12-06). It was begun in a directory of its own, `aildb-rs`,
  so that the engine in AIL stayed whole while this one was
  written; it is not a second product. A snapshot of a version
  before it is not read, which a change of the second number of the
  version says.
- **One executable.** With a command it is the command line, and
  `aildb mcp` is the MCP server. Reason: one file to install on each
  platform. Until 2026-12-06 it was the desktop interface too, opened
  with no argument and written with iced; since then the window is
  the program `aildb-desktop`, in a repository of its own, which has
  the library of this package in it. Reason: the engine then has no
  dependency of a window, needs nothing of a display where it is
  started, and has one set of features for its archive and its
  image; whoever wants the window installs it. Waits for review.
- **Embeddings in the process.** llama.cpp is linked into the
  executable and reads a model file of GGUF that the configuration of
  an index names by a path. Reason: no server and no second program;
  GGUF is what the indexes and the evaluation of aildb in AIL used,
  so their figures can be compared. The model is not in the
  executable and is not fetched: the executable stays small and uses
  no network. Rejected: candle, which reads no GGUF of the model in
  use and is slower on a processor; ONNX Runtime, a large native
  library that is hard to link statically on three platforms.
- **No provider that is a command.** The protocol of JSON, the file
  of allowed commands and the three adapters are not ported. Reason:
  with the engine in the process they serve nothing that was asked
  for, and they were most of what had to be defended (a command that
  an indexed directory names).
- **A new file and a new interface.** Nothing of a snapshot of aildb
  in AIL is read. Reason: the open items below need what that format
  cannot have without a fourth version, a file that is added to and
  records that are more than a place in a source file.
- **An index is one file, and it is appended to.** A publication
  appends a segment and a root, and a reader takes the last root that
  is valid, so an append that was torn leaves the root before it. The
  manifest and the configuration of an indexed directory are in the
  root: an indexed directory has one file `.aildb` where it had a
  directory. `compact` writes the file again and replaces it. The
  details are step 2 of `docs/TODO.md` and wait for review.
- **A process that stays is the client's.** `aildb mcp` and the
  interface hold the model and the mapping between two searches; no
  daemon is started. That is what the worker and the provider for
  searches of aildb in AIL were to give.

## The open items of aildb in AIL

Its `docs/TODO.md` at `5f20649`, by step, and the step here that has
each:

| There | Here |
|---|---|
| 13: a latency target, a parallel scan | step 9, step 3 |
| 13: the measurements of groups, of a language filter, of a prefix of the path | step 9 |
| 13: `build -g` in less memory | step 4 |
| 13: vectors as integers of 8 or 16 bits | step 3 |
| 13 and 21: the Euclidean distance, the product | step 3, and step 4 for its bound |
| 16: a worker that holds the mapping, with its reload | step 7 |
| 18: a provider for searches; the search with `aildb-llama` that failed on Windows | step 5; the adapter is not ported |
| 19: a mapping on Windows, names beyond ASCII, long paths, the tests Windows did not run, `llama-embedding` without a named file | steps 2 and 6; the workflow runs every test on Windows |
| 20: SELinux, a card given by podman, the second a container takes | step 10, said to be unverified where no machine has them |
| 21: an approximate search that can be relied on | step 4 |
| 21: groups in the index of a directory and in the MCP server | steps 6 and 7 |
| 21: a record that is no place in a source file, filters of a number | steps 2 and 3 |
| 21: the data of a record given back | step 2 (kept in the segment) |
| 21: providers for data that is no text | step 5, an experiment first |
| 21: a change without writing all of it | step 2 |
| 21: a million records of real text | step 9, `make eval-large`, not run yet |

## Into the repository of aildb (2026-12-06)

- **A merge of the two histories whose tree is the engine in Rust
  alone**, the branch `rust-engine`. Every commit of both stays, so
  each item of the new engine is still one commit, and the sources in
  AIL are read at `v0.2.3`. Rejected: one commit that replaces the
  tree, which would lose the commits of the items. It waits for
  review.
