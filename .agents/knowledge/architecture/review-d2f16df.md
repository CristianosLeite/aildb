---
title: The fixes after the review of d2f16df and 74dbc65
last-verified: 2026-11-30
sources: [conversation 2026-11-29, REVIEW.md (never part of the repository), tools/dist-check-windows.sh, tests/kill_build.aiw, docs/durability.md (When a process is interrupted), docs/BACKLOG.md (step 19)]
status: current
---
# The fixes after the review of d2f16df and 74dbc65

**Summary.** On 2026-11-29 the user gave the agent a review of the three pull
requests of that day, 36 at `6dc30a6`, 37 at `d2f16df` and 38 at `74dbc65`, a file
`REVIEW.md` that is no part of the repository. It had no finding for 36, four for
37 and two for 38, and each finding is one commit on the branch of the pull
request that brought it. This page has the four of the branch `windows-tests`:
three in `tools/dist-check-windows.sh` (`269afcf`, `de2875f`, `ed52e3d`) and one
in `tests/kill_build.aiw` (`3abb21c`). The reviewer ran the tests with the native
command of AIL 0.2.5 on Windows: 36 of 37 at `d2f16df`, `kill_build` ended at
its limit of 10 seconds.

## What was decided, and by whom

- **The check of the archive removes only a directory it made** (the review; the
  way is the one it named). `WORK=` and the temporary files are where
  `mktemp -d` makes `aildb-dist-check.XXXXXX`, and that is what is removed after
  a check that passed. A check that failed leaves it and says its name (agent,
  as before).
- **The steps run in a shell that is no part of a list** (the review). They were
  in `got=$( ... ) || { ... }`, where `set -e` does nothing. They are now a
  subshell that writes a file, `steps.out` beside what was unpacked; the shell
  of the script ends when it fails, and a trap in the subshell says the status
  and the name of the step (agent: the names, and that a file takes what a
  command substitution took). The status of `aildb-mcp.exe` and the
  `"isError":false` of its last line have a line each. Rejected: the steps in
  the background with `wait`, which reads worse and gives the same.
- **The checksum is verified before the directory is made** (agent, seen while
  the fixtures were run: a wrong checksum left an empty directory).
- **`MSYS2_ARG_CONV_EXCL=/c` for the steps** (the review named the cause; the
  variable is the agent's). It is exported once in the subshell, before the
  index, and names the one argument that Git Bash is to leave: the paths the
  script gives the programs are already those of Windows, by `cygpath -w`.
  Rejected: `MSYS_NO_PATHCONV=1`, which only Git for Windows reads, and `//c`,
  which reaches `cmd.exe` as `/c` under Git Bash and as `//c` from WSL.
- **`kill_build` is bounded three ways** (the review asked for a bound and for
  the stop points to stay; the numbers are the agent's): the 48 moments in the
  order of every eleventh, so that few of them still cover the span; no moment
  begun after five seconds of the test, but the first eight; and the length of
  a build taken as half a second at most for the moments. The second alone was
  not enough: eight moments in that order wait 5.1 times the length that was
  measured. The expected output lost its "48", and the line on stderr has the
  count, the length of the build and the time of the test.
- **Fewer moments on a slow machine is accepted** (agent). On Windows on this
  machine 12 to 19 of the 48 are reached. Rejected: fewer records, which makes
  a build too short to be killed in on Linux (it takes 25 to 54 ms there for
  8000), and a longer limit for the test, which `ail test` has no way to say.

## What was run

Windows 11 Pro build 26300 on an Intel Core i7-12700H, NTFS, and Ubuntu under
WSL 2 on the same machine, AIL 0.2.5 (`7a37295`), 2026-11-29 and 2026-11-30.

- `make dist-check-windows` on the archive that `tools/dist.sh HEAD` made of
  `d2f16df`: from WSL with `WORK=` naming a directory with a file and a
  directory with a file, which were there after it, and with no `WORK`; from
  the bash 5.3.9 of Git for Windows 2.54.0, where it ended with 7 at the index
  before `ed52e3d` and passes after it. This was the first run from Git Bash:
  the script said it ran there before anybody had run it there.
- The same archive changed: `LICENSE` emptied, `aildb-mcp.exe` replaced by
  `aildb.exe` (status 2) or removed (127), a wrong checksum. Each ended with 1
  and, but for the checksum, the name of the step.
- `kill_build`: the counts are in `docs/BACKLOG.md`. One run in forty by hand
  on Linux had a build of 106 ms for the usual 25 to 54 and took 5.1 seconds
  for its 48 moments, where the others took 1.6 to 2.8: a slow sample is real
  on this machine too.

## Unchecked

- A server of MCP that ends with 0 after a call that failed: no program for
  Windows was at hand to stand in for `aildb-mcp.exe` so.
- **Two runs of `kill_build` failed and were not explained**: one of the first
  three on each system after the first form of the change (the deadline
  without the half second), on Linux after 10.3 seconds with the compiling.
  227 runs of that form passed after them, and what the two printed was not
  kept. A slow sample would explain both and is what the half second is for,
  but that is a guess.
- The native `ail.exe` on this machine: the tests for Windows were run by
  `ail test --target windows-x86_64` from WSL. The job `windows` of the pull
  request runs the native one.
- Wine, as before.
