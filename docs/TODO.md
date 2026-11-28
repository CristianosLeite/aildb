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

What is left needs services that AIL 0.2.3 has not, and so a later
version of AIL (the user's to give): they are written and wait in the
pull request 42 of AIL (2026-11-28). The tests of AIL for Windows
run on Windows itself since 2026-11-27, from WSL 2 (`BACKLOG.md`).
The 74 statements `sys` that are
left, 40 of them in `src/`, `adapters/` and `mcp/src/`, are the ones
that wait for them.

In the AIL repository:

- [ ] Services of the runtime, each in both runtimes with a test that
  runs under Wine or on Windows itself. Left: the merge of the pull
  request 42 of AIL and the version that has it, both the user's.
  It has the five that were left (2026-11-28; the names, flags and
  errors are the agent's, for the user to review): `anon`, a file
  with no name for the input and the outputs of a child; `kill`,
  which ends a child, for which `reap` then gives -9; `openat`, one
  name below an open directory with no link followed, the error -40
  for a link, a directory made by 64 with 0x10000, and 0x200000 to
  open a thing only to be asked what it is; `fdpath`, the path of
  an open descriptor; and `lockfd`, the lock of `lock` for an open
  file, not waited for, which the lock of an index needs (below).
  Six are in AIL since its version 0.2.2
  (user, 2026-11-27; the pull request 40 of AIL), which `Ailfile`
  asks for with the first source that calls one: `seek`, `pwrite`,
  `truncate`, `sync` of a file, and `stat` and `fstat`, whose kinds
  and times on Linux are those `treestat` reads. Six more are in AIL
  since its version 0.2.3 (user, 2026-11-28; the pull request 41 of
  AIL), which `Ailfile` asks for in the same way: `time`, `random`,
  `platform`, `trylock`, and `map` and `unmap` (`BACKLOG.md`). `map`
  promises
  what is written to a file afterwards of Linux alone, which a
  snapshot never needs: it is not written once it has its name.
  `lock` and `trylock` give -22 for what is neither a directory nor
  a plain file, on Windows too (the review of `721ed45`); `lock` of
  AIL 0.2.2 took a named pipe and a device, which the notes of the
  release of 0.2.3 say.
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
- [ ] Where a snapshot may be replaced while another process has it
  mapped, by the Windows and by the file system both. Known: Windows
  11 at build 26300 on NTFS lets it be (`BACKLOG.md`), so a reader
  maps the snapshot there as on Linux; on the share that the file
  system of WSL is to a program of Windows the same rename fails.
  Not asked: Wine, a Windows older than that build, and the other
  file systems (FAT and exFAT, ReFS, a share of another machine).
  Where it is refused, a reader reads the file into memory, and
  `docs/performance.md` says what that costs; the documents of a
  version for Windows say on which of them a snapshot is mapped and
  on which it is read. A reader on Windows so chooses by the file
  system the snapshot is on, not by the platform alone: it maps on
  one where a replacement with a reader open was shown, and reads
  into memory on the share of WSL and on one that was not asked;
  what it validates of a snapshot is the same either way. Whether a
  published snapshot outlasts a loss of power is the item above, and
  is not answered by this one.

Here, on that version of AIL, one commit each:

- [ ] `src/lib/os.aiw`: what differs by platform, in one file: the
  separator and a path from the root, the paths of a snapshot kept with
  `/`, the directory of the user's configuration, the directories of
  `PATH` and the endings of a program's name, the device that is empty.
- [ ] The snapshot on the runtime: `src/lib/snap.aiw`, `src/main.aiw`,
  `src/lib/cache.aiw` and `src/hook.aiw` with no `sys`.
- [ ] No link on the way, without `/proc`: `src/lib/below.aiw`,
  `src/index.aiw` and `src/lib/trust.aiw` on the services for it,
  `openat` and `fdpath`, and `lockfd` for the lock.
  The lock of an index is of this item: `ixlock` opens `.aildb/lock`
  with no link followed and locks that descriptor, and `rt trylock`
  opens a path, a link at its end followed on Linux. So the lock
  stays `flock` of that descriptor until the runtime locks an open
  descriptor without waiting (the review of `721ed45`; the agent
  took its suggestion, for the user to review): `ixlock` then asks
  again for the same file while it waits, and a path is not looked
  up twice. On Windows the open of the file of the lock is to refuse
  a reparse point and to let no process remove the file while the
  lock is held: `openat` refuses the first, and with 0x800000 of its
  flags the file keeps its name while it is open (the review of
  `c5ed7fb`). Its tests: two runs that want the lock, and a link
  at `.aildb/lock`, which is refused with what it leads to left as
  it was.
- [ ] The files of an index looked at with the runtime
  (`src/lib/tree.aiw`), and the time a run starts. `belowopen` and
  `treestat` keep their walk from one open directory to the next:
  `rt stat` of a path put together leaves the links on the way
  unlooked at, and `rt names` of Windows reads a directory by its
  path. `rt time` may be an error: `ixbegin` looks at what it gets
  before it is the time of the run (`ixstarted`), and a run with
  none ends with 4 and a line that says so, the published snapshot
  and its manifest as they were, which a test shows.
- [ ] A child with files that have no name in place of files in memory
  (`src/lib/run.aiw`, `mcp/src/run.aiw`, `adapters/llama.aiw`), and a
  program found as Windows finds one.
- [ ] A line that ends with CR and LF in a configuration and in the
  metadata of `build`.
- [ ] The tests without a shell: the steps of `tests/lib/dir.aiw` and
  of the tests that run `/bin/sh` written in AIL, a process ended by
  the runtime, and the list of the tests that only Linux has (named
  pipes, limits of a process, links a test makes, `/dev/full`).
- [ ] The archive for Windows (`tools/dist.sh`), its check under Wine,
  and the tests of the target for Windows on GitHub.
- [ ] The documents: what a build assumes of NTFS in
  `docs/durability.md`, and the paths, the limits (a path of 260
  bytes, names that are not UTF-8) and the installation on Windows.
- [ ] A run of the archive on Windows itself, noted with its day and
  machine, before a version says it supports Windows.
- [ ] The version 0.2.0 of aildb, once it has an executable for
  Windows (user, 2026-11-27): `Ailfile` and `mcp/Ailfile` say it, and
  the tag `v0.2.0` is the first whose release has that archive.
