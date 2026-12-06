# AGENTS.md

This file provides guidance to AI coding agents when working with code in this repository.

## What this is

aildb is a local, file-based vector database written in Rust: it turns data into embeddings, stores them in one portable file and gives the nearest records back for a query. It is one executable for Linux, Windows and macOS that is the command line, the server of the Model Context Protocol and the desktop interface, and it computes the embeddings itself, from a model file on the disk, with llama.cpp linked into it. No server is run and nothing else is installed. The model is the convenience of SQLite, with LanceDB as the reference for vector search.

It follows aildb in AIL (https://github.com/CristianosLeite/aildb, a checkout is usually beside this repository as `../aildb`), which is its reference for behaviour and is not changed from here. It is a new start: it reads no file of that engine, and its file format and its interface were designed again. What it has that the other has not is what `docs/TODO.md` of the other still listed on 2026-12-06; `.agents/knowledge/architecture/starting-point.md` says where each of those items went.

Two things hold above every other choice: an index is one portable file, and no daemon is run.

## State

The repository was made on 2026-12-06 and is local: it has no remote yet. To publish it and to give the tag of a release are the owner's. `docs/TODO.md` has the ten steps in the order they are taken and what each is to have; `docs/BACKLOG.md` has what is done, under its step. Step 1, the skeleton, is on the branch `skeleton`: the crate, `make test`, the workflow, the rules and the knowledge base. Step 2, the file and its store, is on the branch `store`, which stands on it, and step 3, the exact search, is being written on the branch `search`, which stands on that; step 4, the groups and the approximate search, is on the branch `groups`, which stands on `search`; step 5, the embedding engine, is on the branch `embed`, which stands on `groups`; step 6, the index of a directory and the search by text, is on the branch `index-directory`, which stands on `embed`; step 7, the MCP server, is on the branch `mcp`, which stands on `index-directory`. Much of what is built is chosen by the agent and waits for review: `.agents/knowledge/status/open-items.md` lists it.

The documents the code follows, each changed in the commit that changes what it describes:

- `docs/usage.md`: the commands, what each prints as lines of JSON, and the exit statuses.
- `docs/embedding.md`: the embedding engine: a model as a file of GGUF, its identity, the prefixes, `aildb embed`, a graphics card, how llama.cpp is built in, what was checked.
- `docs/index.md`: `aildb index`, the index of a directory: the one file `.aildb`, which files are taken, how a file is cut and what its records are, the options and the line of the command, what a run does again, another configuration, runs that fail, overlap or are killed, `search --text`, what was checked.
- `docs/mcp.md`: `aildb mcp`, the MCP server: its two targets and options, what stays between two calls and when the file is mapped again, the tool `search` and its result, what is a failure, how it is added to Claude Code and Codex, what was checked.
- `docs/format.md`: the file of an index, version 1: the header, the blocks (a segment of vectors, records and data; a root of segments, ranges taken out and sections), which root a reader takes, the CRC-32 of each part and who checks it, the validation of `check`, the limits.
- `docs/durability.md`: the lock of a writer, the steps of a new file and of an append and what an interruption leaves at each, a reader while the file changes, what is assumed for a loss of power.

How it is built and tested:

- `make` is `cargo build --release`, which writes `target/release/aildb`. The embedding engine is llama.cpp, which the crate `llama-cpp-2` compiles from its sources: a build needs CMake, a C++ compiler and libclang. `cargo build --no-default-features` leaves the engine out.
- `make test` is `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` twice and `cargo test` twice, once as the executable is distributed and once with `--features fake-embedder,failpoints`, which compile the engine of the tests (a model named `fake:<dimension>`) and the stop points at which a test named `kill_*` ends a writer; then `cargo test --release` for `oracle_search`, `search_threads`, `search_int8` and `search_groups`, the scores and the bounds as the optimized loops compute them. It needs no model file and no network. `cargo test NAME` runs the tests whose name has `NAME`. A test that needs one of the two features is compiled only with it (`cfg`), and a test of the usual build shows that the executable has neither.
- `make test-model MODEL=FILE` runs the tests marked `ignore`, which need a model file of GGUF (`AILDB_TEST_MODEL`).
- Every test is in a file of its own in `tests/`, named for what it tests (`format_root.rs`, `cli_version.rs`): no source in `src/` has a test module. A test calls the library as a program that depends on it would, or starts the executable (`env!("CARGO_BIN_EXE_aildb")`) and compares what it printed and its status. What a test needs of the library is public, with a comment that says what it is for.

Where things are:

- `src/main.rs` is the entry point, which with `src/cli/` is all that prints and ends the process: `cli/mod.rs` reads the arguments with clap, prints the line `aildb: ...` of an error and returns its status, and each command is a file beside it (`build.rs`, `search.rs`, `check.rs`, `compact.rs`). Their tests are `tests/cli_*.rs`, which start the executable through `tests/common/mod.rs`. `tests/oracle_search.rs` compares what `search` prints with scores it computes itself from `docs/format.md`, with no code of the engine; a change of how a score is computed changes that page and that test. `src/lib.rs` is the library, which a program that names aildb as a dependency calls.
- `src/format/`: the file as bytes, with nothing that opens one: `mod.rs` (the header, a block header, the measure, the limits), `segment.rs` (the head of a segment and the layout of its parts), `record.rs` (the records part, a name and typed fields for each record, and the data part), `root.rs` (a root) and `bytes.rs` (numbers read within their bounds, the CRC-32). Their tests are `tests/format_header.rs`, `format_segment.rs`, `format_record.rs` and `format_root.rs`.
- `src/store/`: the file on a disk. `reader.rs` is an index open for reading: the mapping, the root in use, the parts of a segment, and `verify`, what `check` does. `writer.rs` is the one writer: the lock (`<index>.lock`), a new file written as `<index>.tmp` and renamed, an append, records taken out, and the publication with its syncs. `compact.rs` writes an index again as one segment. `src/hook.rs` is the stop points of a writer, which do nothing without the feature `failpoints`: a test named `kill_*` ends the executable at one by the variable `AILDB_STOP`. The tests are `tests/store_reader.rs` and `tests/store_writer.rs`; `tests/common/mod.rs` puts a file together from the codec with no code of the store.
- `src/build.rs`: the records and vectors of `build` read and written as a new index.
- `src/search/`: `mod.rs` is a search of an open index, which a program that uses aildb as a library calls: the query checked and for the cosine normalized, the records scored on the threads of rayon, the nearest given back (`tests/search_threads.rs` shows that the number of threads changes nothing). `topk.rs` keeps the nearest seen so far. `int8.rs` is the vectors of a segment as integers of 8 bits and the bounds a search computes from them, by which it reads the vectors of few records and still gives the exact result (`tests/search_int8.rs`). `groups.rs` is the groups of a segment: how `build -g` cuts the records into them (k-means on a sample, then every record to its nearest mean, the vectors moved in place), the groups part read in place, the bound by which a search leaves a group out and still gives the exact result, the order of the groups for `--probes`, and the table of `--recall` (`tests/search_groups.rs`). `filter.rs` is a filter of one field, how it is written and which records pass (`tests/search_filter.rs`). `score.rs` is the score of a record as `docs/format.md` defines it, sums of binary32 in 16 partial sums in a fixed order, and the normalization of a vector.
- `src/embed/`: the embedding engine. `mod.rs` is the trait `Embedder`, `open`, which takes a model by its name, and the SHA-256 of a file; `llama.rs` is llama.cpp (the feature `llama`), started once in a process, a model loaded once and a context made for each call; `fake.rs` is the engine of the tests (the feature `fake-embedder`). `src/cli/embed.rs` is `aildb embed`; `tests/cli_embed.rs`.
- `src/index/`: the index of a directory. `tree.rs` lists its files, `chunk.rs` cuts one into chunks and names its language, `state.rs` is the configuration and the manifest, two sections of the root, and `mod.rs` is the run (`run`, which publishes after each batch of chunks) and `Texts`, the engine of an index for queries in words. `src/cli/index.rs` is `aildb index`, and `src/cli/search.rs` has `search --text`. Their tests are `tests/index_*.rs`, `tests/cli_index.rs`, `tests/cli_search_text.rs` and `tests/kill_index.rs`; a test that starts `aildb index` sets `GIT_CEILING_DIRECTORIES`, so that git finds no work tree above the directory of the test.
- `src/mcp/mod.rs`: the MCP server, `Server`: the messages of the protocol answered one line each (`answer`, `serve`), the tool `search`, the model kept loaded and the index mapped again when its file is another. `src/cli/mcp.rs` is `aildb mcp`; `tests/mcp.rs` speaks the protocol to the command on its pipes.
- `src/error.rs`: the error of the library and the exit status of each kind.
- `src/status.rs`: the exit statuses (0, 2 usage, 3 invalid file or input, 4 I/O, 5 another writer, 6 written without confirmed durability, 7 the embedding engine failed).

## Rules

The rules for commits, pull requests and written text are those of the AIL repository and of aildb in AIL; when one of them changes there, it changes here too.

- All repository text is in English: documentation, code comments, commit messages, test names, messages of the tools and the knowledge base. This holds even when the conversation is in another language.
- Sources are formatted by `cargo fmt` and pass `cargo clippy --all-targets -- -D warnings`. No lint is allowed away without a comment that says why.
- A commit message is `type: subject` (`feat`, `fix`, `test` or `docs`, no scope, lower case, no full stop) and a prose body wrapped at about 70 columns: the problem, what changed and why, how it was verified. One backlog item or fix is one commit, with its tests and documentation.
- Work goes to `main` through a pull request: a branch is checked out from `main` and named for what it does, its commits follow the rules above, it is pushed, and a pull request to `main` is opened whose title is in the form of a commit subject and whose description says what the branch changes and how it was verified. Nothing is committed on `main` and nothing is pushed to it. The owner merges, with a merge commit that keeps the commits of the branch. While the repository has no remote, a branch waits where it is, and the next one stands on it.
- Commit messages and pull request descriptions carry no trailers or attribution lines: no `Co-Authored-By`, no `Signed-off-by`, no "Generated with" footer. This holds even when the tool in use suggests one.
- Nothing that is committed tells the conversation it came from: no "the user said", "the user asked" or "the user decided", no quotation of a message, in a commit message, a pull request, a document, a comment or a page of the knowledge base. A text says what is so, why, and since when; a choice that is still to be reviewed is said to wait for review.
- A figure in a document is one that a command of this repository printed; say with which command, on which day, on which hardware and at which revision. Do not edit a figure by hand or carry one over from a run that was not made.
- A requirement is met when a test shows it. What is to be documented (precision, tolerance, the integrity check, storage assumptions) is written where the format is documented, not left in the code.
- A document is changed in the commit that changes what it describes.

## Rust

- The edition is 2024 and the oldest toolchain is the `rust-version` of `Cargo.toml`. `Cargo.lock` is committed.
- A function of the library returns its error; it does not print, and it does not end the process. Only the entry point and `src/cli/` do. No `unwrap` or `expect` is in the library outside its tests, but where a comment says why the value cannot be missing.
- `unsafe` is written only where a mapping or a call of another language needs it, each block with a comment that says why it is sound.
- No source calls llama.cpp but `src/embed/llama.rs`, and everything else asks the trait `Embedder`.
- A dependency is added in the commit that first uses it, and `NOTICE` is changed with it when its licence asks for a notice.
- What is another thing on each platform is in one module, and a test that only one platform can run says so with `cfg`.
- A test hook, a stop point or a fake of the embedding engine is no part of the executable that is distributed.

## Knowledge base

`.agents/knowledge/INDEX.md` lists the pages: `architecture/` for decisions and their reasons, `testing/` for how things are checked and what goes unchecked, `status/open-items.md` for pending decisions (the work itself is in `docs/TODO.md`). A page starts with front matter (`title`, `last-verified`, `sources`, `status`), then a summary and the decisions, each with its date and its reason, and what was rejected and why; who took it is not written. Write a page when a decision is taken or something non-obvious is learned, add its line to the index, and tick or add open items in the same change.
