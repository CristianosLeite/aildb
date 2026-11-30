---
title: The fixes after the review of 4ef0ddf and 52a0a8b
last-verified: 2026-11-30
sources: [conversation 2026-11-30, REVIEW.md (never part of the repository), tools/dist-check-windows.sh, Makefile, tests/cli_search_text.aiw and the three beside it, tests/lib/find.aiw, tests/lib/dir.aiw, tools/dist.sh, tools/dist-check.sh, adapters/lib/ollama.aiw, adapters/llamaserver.aiw, docs/BACKLOG.md (steps 18 and 19)]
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
ended at its limit of 10 seconds, and all 39 at `52a0a8b`. The two of the
branch `provider-server`, into which the other is merged (`a252cbe`), are the
commit of the sources beside an archive (`484cbcd`) and an endpoint with a
path (`878bb1e`).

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

- **`build/dist/src.revision` has the commit of the sources of `make dist`**
  (the review asked for the staged revision to be recorded when packaging and
  compared with the `BUILD` of the archive; the file and its name are the
  agent's). It is beside `src` and not in it, so that the sources are what git
  has. A check ends with 1 before it runs anything unless the two commits are
  the same, and so too for sources that an older `tools/dist.sh` left, which
  have no such file. Rejected: reading the list from the repository at the
  commit of `BUILD`, which asks a check to be run in a clone that has the
  commit; and the list in the archive itself, which is what the first review
  found wrong.
- **The check for Windows verifies the checksum before it reads `BUILD`**
  (agent): it was verified after the list was made. The check for Linux reads
  `BUILD` on the host and verifies the checksum in the container, as it did
  (agent: an archive that is damaged has no `BUILD` that can be read, or fails
  in the container).
- **A path in the endpoint of `aildb-llama-server` ends it with 1** (the review:
  refuse it, a slash at the end allowed; the status is the agent's, the one of
  an address that is none, where 2 is for arguments that are wrong in their
  form). It is refused before the request is read, so also for a request of no
  texts, which the review saw accepted. Rejected: the path put before
  `/v1/embeddings`, which would make a proxy work and which nobody asked for.
- **`aildb-ollama` takes a path as it did** (agent): it has the same parser and
  asks `/api/embed` at the host and port whatever the path. The review named
  the one adapter; this is noted beside its port 80 for the user.

- **The median of an even number of runs is the mean of the two in the
  middle** (a third review, of `a5c087d` and `7b87a86`, user, 2026-11-30, which
  found the five findings above answered, passed all 40 and 42 tests with the
  native AIL 0.2.5, and had this one finding, for `tools/search-time.sh` of the
  pull request 38). The script prints `.5` where the mean is no whole number
  of milliseconds, and refuses a `RUNS` that is no number of 1 or more with
  the status 2 (agent, both). Tried with a `date` whose clock is a file: 100
  and 300 gave 100 and give 200. The figures of `docs/provider.md` are of five
  runs each and stand.

- **Zeros before a number of runs are taken off** (a fourth review, of
  `3f54d13`, user, 2026-11-30, with the way to go: strip them from a text of
  digits and refuse one of zeros alone). The check of `RUNS` that the agent
  added with the median refused every text that begins with 0, so `02`, two
  runs before, ended with 2. Now `02` is two runs and `010` ten, where the
  arithmetic of the shell reads `010` as eight; `0`, `00` and a text that is
  no number end with 2. Tried with the same clock: `02` gives 200 as `2`
  does, `010` gives 55 as `10` does.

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
- On `provider-server` at `878bb1e`: `make test`, 67 tests, 1 and 3, and for
  Windows `42 tests, 0 failed, 25 skipped`.
- What `tools/dist.sh` left of `a252cbe`, five programs, and of `d2f16df`,
  four: both checks pass. The archives of `a252cbe` with `aildb-llama-server`
  taken out and their checksums made again, beside the sources of `d2f16df`:
  the checks of `52a0a8b` passed, which is the finding, and both end with 1
  now and say the two commits; with no `src.revision` they end with 1; beside
  the sources of `a252cbe` they end with 1 for the program that is missing.
  The check for Windows from WSL, and from Git Bash for a `src.revision` that
  matches and one that does not.
- The adapter built from `484cbcd` answered a request of no texts for
  `-e http://localhost:8080/team-a` with the status 0; the one of `878bb1e`
  ends with 1 and its line.

## Unchecked

- The native `ail.exe`, where the review saw the limit: the times above are of
  the command of Linux starting programs of Windows from WSL. The job `windows`
  of the pull request runs the native one.
- The check with Wine, as before.
- The check for Linux in Docker: the daemon of WSL refuses this user and Docker
  Desktop was not running, so its command ran under bubblewrap with no network,
  as for the first review. The image `debian:stable-slim` was not tried.
- A real llama-server, which this review did not need.
