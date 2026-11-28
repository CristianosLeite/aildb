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
  Linux. **Decided the same day** (user, who asked whether the runtime of AIL
  should say what differs by system, and took the agent's proposal for AIL 0.2.5):
  a service `temp` of AIL, a file with a name in the directory of the system for
  temporary files, and `osstdin` of `src/lib/os.aiw`, which is `/dev/stdin` on Linux
  and nothing on Windows. Where it is nothing the adapter writes the texts to such a
  file, closes it, names it after `-f` and removes it when the program has ended or
  could not be started. Rejected: a service that names the standard input, which
  Windows has no path for; the path of a file of `rt anon`, which Windows removes
  with its last handle and lets no program open that does not share that. Not
  done: the file is left when the adapter is killed, as after the time a request
  may take, and `llama-embedding` for Windows itself was not run (`docs/TODO.md`).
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

## The second review, of a1c8309
The user gave a second review the same day, of `a1c8309` and of `d3d5afb` of AIL.
It found the four findings answered and three things more here, each fixed in one
commit as it suggested:
- **The lock of a build asked for the right to read the names of its directory**
  (`e940aab`). On Linux a build into a directory of the mode 0300 published and
  ended with 6; with the directory opened to be read for `rt openat` it ended with
  4. `osbelow` of `src/lib/os.aiw` is `O_PATH` on Linux and nothing on Windows
  (agent: one more flag that only Linux has, beside `osnowait` and `osnofollow`;
  `rt open` of AIL gives the flags of Linux to the kernel as they are, and its
  documents name 0x200000 for `openat` alone).
- **A directory that may be entered and not read was taken for a program**
  (`41a3916`). On Linux what is at the path is opened with `osbelow` and must be a
  regular file by `rt fstat`.
- **`tests/lib_config.aiw` asked as no platform for its paths of Linux**
  (`79727f3`), and failed compiled for Windows. It asks as Linux there.

The tests of the two fixes make a directory that the user may not read, so they
say what they say for a user that is not root (agent; the tests are run so here
and on GitHub).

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

After the second review, the same day: `make test` with 53 tests, 0 failed;
`tests/lib_config.aiw` and `tests/lib_os.aiw` compiled for Windows print on Windows
11 what they are to print; `aildb.exe index` through `aildb-llama.exe` and
`llama-fake.exe` published, indexed again and searched by text, the adapter gave
the status 1 for a program that fails and for one that is not there, and no file of
the texts was left.

Not checked: the build lock under Wine, and on a file system of Windows that is not
NTFS.
