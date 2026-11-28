---
title: The fixes after the review of 16fcbcc
last-verified: 2026-11-28
sources: [conversation 2026-11-28, REVIEW.md (never part of the repository), docs/BACKLOG.md (step 19), docs/TODO.md (step 19), src/lib/config.aiw (conffile), adapters/llama.aiw, src/lib/trust.aiw (trustread, trustmay, trustof, trustprint, trustopen), src/main.aiw (lock), tests/lib_config.aiw, tests/cli_index_fifo.aiw, tests/cli_build_publish.aiw, the pull request 44 of AIL (d3cfd52, then its commit for access), rt/windows-x86_64/rt.aiw and tests/win/access.aiw of AIL at that branch]
status: current
---
# The fixes after the review of 16fcbcc

**Summary.** On 2026-11-28 the user gave the agent a review of the pull request
33 (`16fcbcc`) and of the pull request 44 of AIL (`d3cfd52`), a file `REVIEW.md`
that is no part of the repository. It had four findings, all P2: three here and one
in AIL. Each is fixed in one commit, on the branch `windows-port` and on
`windows-target` of AIL, in the way the review suggested; where the agent chose
something more, it is said below, for the user to review.

## The findings here
- **A file of a command with a path of Windows was refused** (`814642a`).
  `conffile` and `aildb-llama` took a path for one from the root if it started with
  `/`. Both ask `osabs` now. The paths stay the bytes that were found: on Windows
  the directory as Windows names it, a `/`, and the name that was given, so the
  configuration, the request and what the adapter compares are the same bytes
  (agent: no path is rewritten). A share is taken, since `osabs` has it. A
  configuration that was written on one system is refused on the other at its first
  line `file` (agent: a path from the root of one system names nothing on the
  other).
- **What the fix of it showed and did not fix: `aildb-llama` on Windows gives its
  program no texts.** The adapter tells `llama-embedding` to read `/dev/stdin`,
  which Windows has not; with `build/llama-fake` compiled for Windows the program
  was started by its path with the drive and found no texts. It is an item of
  step 19 in `docs/TODO.md`, to be decided by the user: a file that is made for the
  run would have the texts on a disk for that time, which the adapter avoids on
  Linux.
- **A named pipe among the files of a command was waited for** (`a47d833`).
  `trustread` opens with `osnowait`, asks the descriptor what it is and gives -22
  for what is no regular file; `trustmay`, `trustof` and `trustprint` open through
  it, and `trustopen` opens with `osnowait`. Rejected: an open only to be asked
  (0x200000) for the kind, as the review offered for where no bytes are needed: one
  open that is then read through keeps the file that was looked at the file that is
  read (agent). A file that may be run and not read is taken for a regular file
  only where the open said -13.
- **The lock of a build could lose its name on Windows** (`aae792a`). `lock`
  opens the file below its directory with `rt openat` and 0x800000, as `ixlock`
  does. With it a symbolic link at the name of the lock is not followed any more,
  on Linux too, and the build ends with an I/O failure (agent: `openat` of the
  runtime follows no link, and a lock through a link was never offered;
  `docs/durability.md` says it). The check in `tests/cli_build_publish.aiw` is
  tried where the runtime says Windows, and that test runs on Linux alone until
  the tests have no `sys`; until then the run on Windows is the one by hand below.

## The finding in AIL
- **`access` on Windows gave 0 for a junction whose directory is gone.** It asked
  for the attributes of the path, which are of the junction. It opens what the path
  leads to now, a directory too (`FILE_FLAG_BACKUP_SEMANTICS`), and asks the handle
  whether it is a directory. `tests/win/access.aiw` of AIL, with a junction that
  `cmd` makes, is the check `win_access_link` of `tests/win.sh`.

## What was checked
On 2026-11-28, Windows 11 Pro build 26300 with Ubuntu under WSL 2, with the command
`ail` of AIL at its branch `windows-target`:
- `make test` at `aae792a`: 53 tests, 0 failed, the test of `example/consumer` and
  the three of `mcp`.
- `tests/cli_index_fifo.aiw` printed nothing and failed with `src/lib/trust.aiw` of
  `814642a`, and passes with the fix.
- On Windows itself, on NTFS: `aildb.exe index` with `-x` and `-f` of names of the
  directory wrote both with the drive, indexed again from that configuration and
  searched by text, with the test provider. With a build stopped before its rename,
  `ren` of the file of the lock ended with 0 and a second build with 0 with
  `src/main.aiw` of `a47d833`; with the fix `ren` ends with 1 and the second build
  with 5.
- `tests/win/access.aiw` of AIL ended with 55 with the runtime of `d3cfd52` and with
  63 with the fix. The runs of the whole suites of AIL are in its pull request 44.

Not checked: the build lock under Wine, and on a file system of Windows that is not
NTFS.
