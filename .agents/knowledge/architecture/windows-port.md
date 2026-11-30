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

- **The lock of a build and of an index is `rt lockfd`** of the descriptor
  that was opened (agent, 2026-11-28), in the place of `flock` with
  `LOCK_NB`: not waited for, -11 while a process has it. The wait of an index
  stays the loop it was.
- **The directory of a path is `osdir`** (agent, 2026-11-28): the bytes up to
  the last separator, without it, but with it where the directory is a root
  (`/`, `\`, `C:\`), since `C:` alone is the directory of the process on that
  drive. `build` flushes that directory after the rename.
- **A reader maps the snapshot on Linux and reads it into memory on
  Windows** (user, 2026-11-28, after the agent had it mapped on every
  platform): the bytes are read through the descriptor that was opened, the
  descriptor is closed when the last is read, and they are validated as a
  mapping is. It shortens the time in which a reader can keep a build from
  publishing and costs memory of the size of the snapshot. Later (user, the
  same day): the mapping for the pairs of a Windows and a file system on
  which the test with two processes shows a replacement with a reader open,
  chosen by the name of the file system asked of the descriptor; NTFS at
  build 26300 is the first, and the share of WSL stays read. That needs a
  service of AIL that gives the name, and is in `docs/TODO.md`. Since the
  choice is by the platform alone, `snapclose` asks the platform too; a
  record that says which of the two a snapshot is comes with the mapping
  on Windows.
- **`rt fstat` gives the kind and the size of a snapshot**, 1 for a file and
  2 for a directory; what is neither is the error -19, as it was.

- **The item of the links is done a file at a time** (agent, 2026-11-28):
  `src/lib/below.aiw` first, then `src/index.aiw`, then `src/lib/trust.aiw`,
  each a commit with its tests, since each can be read and tested alone.
- **`belowopen` opens its directory to be read**, 0x10000 of `rt open`, where
  it had `O_PATH`: the runtime documents 0x200000 for `openat` alone. A
  directory that may be entered and not read is so not walked below.
  Rejected: 0x200000 given to `rt open`, which Linux would take and which
  the runtime of Windows does not know.
- **A link on the way is -40 on both platforms**, as `rt openat` says it; the
  kernel said -20 where a directory was asked for. Callers took both and
  take both still.
- **The path that starts at an open directory of an index is `ospin`**
  (agent, 2026-11-28): the one of `/proc` on Linux, which leads to the
  directory whatever is at its name, as it was; on Windows the path Windows
  has for the handle (`rt fdpath`), where a directory that `openat` opened
  keeps its name while it is open. `rt rename` and the removal of a file take
  paths, so a path is needed. Rejected: `rt fdpath` on Linux too, whose path
  is looked up again by its names, so that a directory moved meanwhile, or a
  link put at one of its parts, would lead elsewhere. The item was called
  "without `/proc`": what it has now is no `sys`, and `/proc` where it was.
- **A file of an index that must be no link is opened below the descriptor
  of its directory** (`ixopen`; `cacheunder` for the kept vectors), by
  `rt openat`, on both platforms. The flag `O_NOFOLLOW` was one of Linux
  that the runtime of Windows passes over. Before `.aildb` is open, and for
  a cache that a program opens by a path alone, the open is by the path,
  with the flag where the platform has it (`osnofollow`).
- **One message for a `.aildb` or a `cache` that a run cannot make or
  open**, "cannot create", since `rt openat` makes and opens in one call;
  a run that does not make them says "cannot open" as before.

- **The time of a run is asked through a hook, `hooktime`** (agent,
  2026-11-28). `rt time` may be an error, and the review of `721ed45`
  asked for a test of a run that gets none; on Linux the service does not
  fail, so the test needs a place to make it. The hook file is the one seam
  the executable of the tests has. It costs aildb-bench a function in its
  own hook, at the version of aildb that has this. Rejected: a variable of
  the environment that makes the shipped command fail, which is a way to
  break it that every user would have.
- **A run with no time ends before it does anything**, `ixtidy` included,
  with the status 4.
- **`treestat` passes on the four numbers of `rt fstat` and `rt stat`**: the
  kinds of `src/lib/tree.aiw` are the kinds of the runtime, 1 to 4.

- **`rt access` of AIL 0.2.5 says whether a file may be run or read** (user,
  2026-11-28). The manifests ask for 0.2.5 with the source that calls it,
  so the tests on GitHub pass only once that version is released. It is
  released since 2026-11-28 (user: "O PR #40 pode ser mergeado e a release
  v0.2.5 publicada"; the pull request that was open and has that version is
  44, and the agent merged it and published the release at that word): the
  tag `v0.2.5` of AIL names the merge `7a37295`. The tests of the pull
  request 33 passed on GitHub for the first time that day, at `44f1591`,
  with the archive of that release: 55 tests and 0 failed, the test of
  `example/consumer` and the three of `mcp`.
- **A file of the allowed commands is opened to be read**, its name asked of
  the descriptor and its bytes read through it (agent, 2026-11-28), where it
  was opened with `O_PATH`: the runtime has that for `openat` alone, and a
  path is followed with its links here. A program that may be run and not
  read cannot be allowed any more; it could not be summed before either
  unless `/proc` let it be read.
- **Where a program is looked for on Windows** (agent, as the user asked):
  the directory of the program that starts, the directory of the process,
  `System32`, `System` and the directory of Windows from `SystemRoot`, then
  `PATH`; `.exe` after a name with no dot. It is the order `CreateProcess`
  documents, and the path that is found is the one that is allowed and run.
  A file to run on Windows is one that starts with `MZ` (`rt access`).

- **A carriage return just before a line feed is of the end of a line, on
  every system** (agent, 2026-11-29), in `.aildb/config` and in the metadata
  of `build`, the two texts a user writes by hand. Until then such a file
  was refused, and `tests/cli_malformed.aiw` had it among the malformed
  inputs. Rejected: to take it on Windows alone, which would make a file
  that is copied between the two systems valid on one of them; and to take
  it in the file of the allowed commands and in a manifest, which only
  `aildb` writes. A carriage return elsewhere stays a control byte, which no
  value has, so no value that was valid means another thing now.

- **A program that did not end with a status has other words on Windows**
  (agent, 2026-11-29; `osended` of `src/lib/os.aiw`). The runtime gives -6 for
  whatever Windows ended a program with that is not one of three faults, a
  missing library among them, and "the signal 6" names nothing there. The
  words say that Windows ended it and name that cause as one that ends a
  program so. Rejected: the status of Windows in the line (0xC0000135),
  which the runtime does not pass on and which would need a service of AIL;
  and words for the adapter alone, since `aildb` says the same of any
  provider.

## What is not known

- Wine: this machine has none. A program of Windows is started by Windows
  itself from WSL 2, by a script named `wine` that also names `AIL_TMP` and
  `AIL_HOME` in `WSLENV`, since WSL gives a program of Windows only the
  variables that are named there, where Wine gives it all.
- `ail test --target windows-x86_64` runs since 2026-11-29: `../testing/windows-target.md`.

## Runs

- 2026-11-28, the allowed commands on the runtime, Ubuntu under WSL 2 with
  the command of AIL at its branch `access-service`: `ail test` and the
  tests of `example/consumer` and `mcp` as the commit says. On Windows 11
  in a directory of NTFS, `aildb.exe` and `tests/lib/provfake.aiw` compiled
  for Windows: `aildb index p -i m1 -d 8 -- prov spread` published one
  record, a second run after a file was added two with one embedded, and
  `aildb search p --text alpha -k 1` gave the record of the first file.

- 2026-11-28, the snapshot read into memory on Windows: `tests/snap_open.aiw`
  compiled for Windows passes on Windows 11 in a directory of NTFS, and
  `aildb.exe`, compiled by the compiler for Windows of AIL at its branch
  `access-service`, indexed a directory there twice and searched it by text,
  which reads the snapshot each time.

- 2026-11-28, the directory of an index on `rt openat`, Ubuntu under WSL 2
  with the command of AIL at `b2448f6`: `ail test` 51 tests and 0 failed, the
  test of `example/consumer` and the three of `mcp`. `tests/lib_os.aiw`,
  `tests/lib_cache.aiw`, `tests/lib_chunk.aiw` and `tests/snap_open.aiw`
  compiled for Windows, each in an empty directory of NTFS on Windows 11:
  as they are to print, status 0; the first reads a file by the path of
  `ospin` there. `aildb-ollama`, `aildb-llama` and `aildb-mcp` are compiled by
  the compiler for Windows; `aildb` is not, for `src/lib/trust.aiw`.

- 2026-11-28, the tree and the time of a run on the runtime, Ubuntu under
  WSL 2 with the command of AIL at `b2448f6`: `ail test` 51 tests and 0
  failed, `tests/cli_index_notime.aiw` among them, the test of
  `example/consumer` and the three of `mcp`. Not run on Windows: the command
  `index` is not built for it yet.

- 2026-11-28, the files of a child made by `rt anon`, Ubuntu under WSL 2 with
  the command of AIL at `b2448f6`: `ail test` 50 tests and 0 failed, the test
  of `example/consumer` and the three of `mcp`, one of which leaves a command
  two of its three files and then none. On Windows 11, a program that is not
  kept, compiled for Windows: `runcmd` of `src/lib/run.aiw` with
  `cmd.exe /c findstr std` and the input `from stdin` and `and more`, each a
  line, gave the status 0, the first line as the output and nothing as the
  error output.

- 2026-11-28, `belowopen` on `rt openat`, Ubuntu under WSL 2 with the command
  of AIL at `b2448f6`: `ail test` 50 tests and 0 failed, the test of
  `example/consumer` and the three of `mcp`. `tests/lib_chunk.aiw`,
  `tests/lib_os.aiw`, `tests/snap_open.aiw` and `tests/lib_cache.aiw`, compiled
  for Windows and each started in an empty directory of NTFS on Windows 11:
  each printed what it is to print and ended with 0.

- 2026-11-28, the snapshot on the runtime, Ubuntu under WSL 2 with the
  command of AIL at `b2448f6`: `ail test` 50 tests and 0 failed,
  `ail fmt --check`, the test of `example/consumer` and the three of `mcp`.
  `tests/snap_open.aiw`, `tests/lib_cache.aiw` and `tests/lib_os.aiw` compiled
  by the compiler for Windows of that revision and started on Windows 11 in
  a directory of NTFS: each printed what it is to print and ended with 0.

- 2026-11-28, `tests/lib_os.aiw` on Ubuntu under WSL 2 with the command of
  AIL at `b2448f6`: passes. The same source compiled by
  `build/ailc-windows-x86_64` of that revision and started on Windows 11 in
  a directory of NTFS: the same output, status 0.
