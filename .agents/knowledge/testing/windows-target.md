---
title: The tests for Windows
last-verified: 2026-11-29
sources: [conversation 2026-11-29, docs/TODO.md step 19, tests/lib/cmd.aiw, tests/lib/dir.aiw, tests/lib/sh.aiw, tests/windows-x86_64.skip, docs/cli.md and docs/runtime.md of AIL at v0.2.5 (7a37295), runs of 2026-11-29 on Windows 11 Pro build 26300 with WSL 2]
status: current
---
# The tests for Windows

**Summary.** `ail test --target windows-x86_64` (`make test-windows`) runs the tests of
`tests/` for Windows: 37 of 62 on 2026-11-29 and, on 2026-11-30, 40 of 65 on the branch `windows-tests` and 42 of 67 on `provider-server`, with 25 named in
`tests/windows-x86_64.skip`. The user asked for step 19 to go on (2026-11-29); how the
tests were made to run there is the agent's, for the user to review.

## Decisions

- **A test that both systems run asks the runtime for everything** (agent, 2026-11-29): no
  `sys`, no shell, no `/usr/bin/env`, no path of one system. `tests/lib/cmd.aiw` finds the
  executables where the test itself is (`rt self`, one directory above it), adds `.exe` on
  Windows, opens `NUL` there, and ends a child with `rt kill`, after which `procwait`
  gives -9 on both. Rejected: a path built from the directory the test was started in,
  which is `build/` for one platform alone.
- **The steps between two commands are functions of `tests/lib/dir.aiw` that print what
  the commands of a shell printed** (`ls`, `cksum`, `find -newer | sort`, `wc -l`,
  `grep`). So the expected output of a test that was converted did not change, and the
  old output is what the new steps were checked against, the sums of `cksum` (the CRC of
  POSIX, written out in AIL) among them. Rejected: other, simpler lines, which would have
  made every converted test a new expected output to be read.
- **A command gets its environment and its directory with the start** (`rt start` with an
  environment; `rt chdir` around the start for a directory), in the place of `env -C` and
  `env NAME=value`. The directory of the allowed commands of a test is given as
  `XDG_CONFIG_HOME` and as `APPDATA`, each read by one system.
- **What only Linux has is in a test of its own**, named `<name>_linux` where it was
  taken out of the test `<name>`, and in `linux_paths` for three small cases: a link or
  a named pipe that a test makes, a mode that refuses (0300, 0555, 0111), a limit of a
  process, a device as a file, git, a process that is no child asked of `/proc`, a
  script as a provider. Such a test keeps its steps of a shell (`tests/lib/sh.aiw`) and
  is named in the list. Rejected: one test with a branch for each system, whose expected
  output would then differ by system, and `ail test` has one `.out` a test.
- **`.aildb` has the directory `scratch` on Windows alone**, so a test lists `.aildb`
  without that name (`dirlsbut`, `dirnewerbut`, `dirleft`).
- **That a search did not publish is shown by the size and the two times of the
  snapshot** (`rt stat`), where the tests compared its inode, which the runtime does not
  give. A file that had got the name later would have been written later.
- **Whole tests are in the list where the subject is of Linux**: `cli_index` (a work
  tree of git), `cli_index_trust`, `cli_index_path` and `lib_trust` (modes, links,
  scripts), `cli_index_links`, `lib_below` and `lib_tree` (links, pipes), `adapter_llama`
  (a link to the program), the tests of pipes, `tools_index` (a script), `example_chunk`
  and `example_embed` (a limit of memory), and `notice_ail`, whose `AIL_HOME` is a path
  of the machine that builds.

- **On GitHub the tests for Windows run on Windows** (agent, 2026-11-29): a second job
  of `.github/workflows/test.yml`, `windows-latest`, with the `ail.exe` of the release
  that `Ailfile` asks for. The command reads `tests/<target>.skip` only when a target is
  named, and on Windows it builds for Windows with none, so the job gives it the names
  of the tests that the list does not have. Rejected: Wine on a machine with Linux,
  under which the services of the runtime of 2026-11-27 and later were never run.
- **The archive for Windows is checked by a script of a shell**, `make dist-check-windows`,
  with a file for `cmd.exe` as the provider, since the archive has no program that
  answers without a model. It runs where a shell can start a program of Windows: WSL,
  Git Bash, or with Wine. It was run from WSL and, since the review of `d2f16df`
  ([page](../architecture/review-d2f16df.md)), from Git Bash, where it had failed: it
  unpacks in a directory it makes, ends at the step that failed, and keeps the `/c` of
  `cmd.exe` from that shell.

## What is not checked on Windows

- The allowed commands (`cli_index_trust`, `lib_trust`, `cli_index_path`), an index in a
  work tree of git (`cli_index`, `lib_tree`), `lib_below` and `adapter_llama` have no
  part that Windows runs: each would need its cases without a link, a mode or a script
  written apart. It is an item of `docs/TODO.md`.
- The packages `mcp/` and `example/consumer`: the testbin `nofile` of `mcp/` sets a limit
  of descriptors with `sys`, so nothing of `mcp/` is built for the target, and the test
  of the consumer has a pipe.
- Wine. The machine has none: the programs were started by Windows itself.

## How it is run on the machine with Windows

The command `ail` runs in WSL 2 and the programs on Windows: a script named `wine` first
on `PATH` that makes its first argument executable, names `AIL_TMP` and `AIL_HOME` in
`WSLENV` and starts it. The tree is copied to a directory of NTFS (`/mnt/c/...`), since
on the file system of WSL a program of Windows sees a share on which locks and renames
fail.

## Runs

- 2026-11-29, Windows 11 Pro build 26300, NTFS, the command of AIL 0.2.5 (`7a37295`) in
  Ubuntu under WSL 2, aildb at the commit of the list: `ail test --target windows-x86_64`
  printed `37 tests, 0 failed, 25 skipped`. Before the first change of that day the same
  command had 21 of 55 tests pass. Seen on the way: `.aildb/scratch` in every list of
  `.aildb`; Windows refuses to rename and to remove the file of the lock of a build that
  holds it (`cli_build_publish`); a program without `.exe` at its path is started
  (`cli_search_pending`); the snapshots of `cli_index_refresh` have the sums they have
  on Linux.
- 2026-11-30, the same machine and command, aildb at `d3c89e3`: `40 tests, 0 failed, 25
  skipped`. `cli_search_text` is four tests since that commit
  ([page](../architecture/review-4ef0ddf.md)): the one test took 8.6 to 9.4 of the 10
  seconds a test has, the four 2.1 to 4.5 each, a test that starts no command taking
  2.0 seconds of what `ail test` with one name takes.
- 2026-11-30, the same machine and command, aildb at `878bb1e` (the branch
  `provider-server`): `42 tests, 0 failed, 25 skipped`.
