---
title: The port to Windows, item by item
last-verified: 2026-11-28
sources: [conversation 2026-11-28, docs/TODO.md step 19, src/lib/os.aiw, tests/lib_os.aiw, docs/runtime.md and docs/cli.md of AIL at its branch windows-target (b2448f6), runs of 2026-11-28 on Windows 11 Pro build 26300 with WSL 2 (Ubuntu, kernel 6.18)]
status: current
---
# The port to Windows, item by item

**Summary.** The user had the pull request 42 of AIL merged and AIL 0.2.4
released on 2026-11-28, and told the agent to start what is left of step 19
of `docs/TODO.md`. This page has what the agent chose for each item as it is
written, on the branch `windows-port` here and `windows-target` of AIL. All of
it is for the user to review.

## Decisions

- **`Ailfile` and `mcp/Ailfile` ask for AIL 0.2.4 before the first item**
  (agent, 2026-11-28). The line was to move with the first source that calls
  a service of each version (`runtime-and-windows.md`). Every item that is
  left is written on 0.2.4, so it moves once. Rejected: 0.2.3 for the items
  that need no more, which would move the line a second time some commits
  later and test the first of them on GitHub with another AIL than the last.
- **A target for `ail build` and `ail test` is an option of the command of
  AIL** (agent, 2026-11-28; its pull request is the branch `windows-target`):
  `--target windows-x86_64` compiles with `ailc-windows-x86_64` into
  `build/windows-x86_64/<name>.exe` and runs the tests with `wine`, but for
  those `tests/windows-x86_64.skip` names. A test is told its directory by a
  path from the top of the package. The compiler for Windows is in an
  installation and in the archive of a release from that branch on. Rejected:
  a script here that calls the compiler for Windows, which every package
  would write again.
- **What differs by platform is asked of `src/lib/os.aiw`, which asks the
  runtime once** (agent, 2026-11-28): `rt platform`, 1 for Linux and 2 for
  Windows. A test sets the platform with `osas` and so prints what both are
  given, on either. Rejected: a file for each platform chosen by the build,
  which the manifest has no word for and which would leave the half that is
  not built untested.
- **A path from the root on Windows** is a letter, a colon and a separator
  (`C:\a`, `c:/a`) or two separators at the start (a share, `\\?\`). `\a` and
  `C:a` are none: what they name depends on the drive and the directory of
  the process, and a path from the root is one that does not.
- **Both `/` and `\` part the names of a path on Windows**, and a path that
  is kept (in a snapshot, a manifest, the answer of a search) has `/`
  (`osslash`), so that an index made on one platform reads the same on the
  other. On Linux `\` stays a byte of a name.
- **The directory of the user's configuration on Windows is `APPDATA`**, as a
  path from the root; the file of the allowed commands is `aildb\trusted`
  in it. On Linux it is as it was.
- **The name of a program on Windows ends in `.exe`** where it has no dot:
  that is what `CreateProcess` adds, and the runtime starts a program with
  it. The endings of `PATHEXT` are those of `cmd`, which is not asked.
- **The device that is empty is `NUL` on Windows.**
- **`osnowait`**: the flag 0x800 of an open on Linux, so that a named pipe
  with no writer is not waited for, and nothing on Windows, where a path of
  the file system names no pipe. The runtime documents no such flag; on
  Linux it passes the flags of `open` to the kernel.

## What is not known

- Wine: this machine has none. A program of Windows is started by Windows
  itself from WSL 2, by a script named `wine` that also names `AIL_TMP` and
  `AIL_HOME` in `WSLENV`, since WSL gives a program of Windows only the
  variables that are named there, where Wine gives it all.
- `ail test --target windows-x86_64` builds every executable of the manifest
  first, so it runs no test here until no source of them has a `sys`. Until
  then a test is compiled by the compiler for Windows alone and started in
  a directory of NTFS.

## Runs

- 2026-11-28, `tests/lib_os.aiw` on Ubuntu under WSL 2 with the command of
  AIL at `b2448f6`: passes. The same source compiled by
  `build/ailc-windows-x86_64` of that revision and started on Windows 11 in
  a directory of NTFS: the same output, status 0.
