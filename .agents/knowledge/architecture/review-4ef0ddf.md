---
title: The fixes after the review of 4ef0ddf and 52a0a8b
last-verified: 2026-11-30
sources: [conversation 2026-11-30, REVIEW.md (never part of the repository), tools/dist-check-windows.sh, Makefile, tests/cli_search_text.aiw and the three beside it, tests/lib/find.aiw, tests/lib/dir.aiw, docs/BACKLOG.md (step 19)]
status: current
---
# The fixes after the review of 4ef0ddf and 52a0a8b

**Summary.** On 2026-11-30 the user gave the agent a second review of the pull
requests 36, 37 and 38, at `6dc30a6`, `4ef0ddf` and `52a0a8b`, a file `REVIEW.md`
that is no part of the repository. It found the six findings of the first
([page](review-d2f16df.md)) answered, and had three more for 37 and two for 38;
each is one commit on the branch of its pull request. This page has the three
of the branch `windows-tests`: two in `tools/dist-check-windows.sh` (`606078b`,
`7d6e112`) and the test of a search by text made four (`d3c89e3`). The reviewer
ran native Windows and Git Bash: 36 of 37 tests at `4ef0ddf`, `cli_search_text`
ended at its limit of 10 seconds, and all 39 at `52a0a8b`.

## What was decided, and by whom

- **git is not to look above what the check unpacked** (the review, which named
  the way: the ceiling the directory tests have). `GIT_CEILING_DIRECTORIES` is
  the directory of the archive, the one above `proj`, as a path of Windows, and
  its name is added to `WSLENV` (agent), without which a program started from
  WSL does not get it.
- **`WORK` is one argument, and more than one is wrong usage** (the review).
  The recipe has `"$(WORK)"`; a path with a `"` in it is not handled (agent:
  nobody has one).
- **`cli_search_text` is cut in four at its titles** (the review asked for
  separate processes; where it is cut and the names are the agent's): the
  search alone stays, `cli_search_text_wait` has the two parts in which a
  search meets a run that holds the lock, `cli_search_text_change` the change
  of a provider that fails, is killed before it publishes, and is made, and
  `cli_search_text_killed` the two kills after the snapshot is written.
  Rejected: one test a part (seven), which the times do not ask for; and a
  directory made anew for each with other files, since with the files the old
  test had at each point (`findfiles`) the new tests print what the old one
  printed, and the expected output could be read against it line by line.
- **A wait that fails ends the test, and says so** (the review asked for the
  failure to be reported at the wait; that the test ends there is the
  agent's). `dirawait` of `tests/lib/dir.aiw` prints the file and the time,
  ends the run it was given and ends the test with 1: the lines after a stop
  that was not reached would show another thing than their titles say. Only
  the three new tests call it; the nine other waits of `tests/`
  (`cmdawait`, whose result most do not read) are as they were (agent: the
  review named this test).

## What was run

Windows 11 Pro build 26300 on an Intel Core i7-12700H, NTFS, and Ubuntu under
WSL 2 on the same machine, AIL 0.2.5 (`7a37295`), 2026-11-30.

- The check with `WORK` the ignored directory `build` of a repository that git
  2.54.0 for Windows made, with the archive of `d2f16df`: from WSL and from the
  bash 5.3.9 of Git for Windows it ended with 1 at the search through
  `aildb-mcp.exe` before `606078b` and passes after it.
- `WORK` ending in `with space`: the directory `with` before `7d6e112`, `with
  space` after it, from WSL by `make` and from Git Bash by the script; two
  arguments end with 2.
- `ail test --target windows-x86_64` from WSL with one name, three runs each,
  the 2.0 seconds of a test that starts no command included: the old
  `cli_search_text` 10.6 to 11.4 seconds, the four 5.6 to 6.5, 4.9 to 5.6, 4.3
  to 5.0 and 4.1 to 4.7. The whole: `40 tests, 0 failed, 25 skipped`. `make
  test` on Linux: 65 tests, 1 and 3.
- `dirawait` with a run that has no stop point: its line, and the status 1.

## Unchecked

- The native `ail.exe`, where the review saw the limit: the times above are of
  the command of Linux starting programs of Windows from WSL. The job `windows`
  of the pull request runs the native one.
- The check with Wine, as before.
