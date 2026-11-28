---
title: The fixes after the review of 5ebd037
last-verified: 2026-11-28
sources: [conversation 2026-11-28, REVIEW.md (never part of the repository), docs/provider.md (The file of a request), docs/BACKLOG.md (step 19), src/lib/provider.aiw (provhold, provnofile, provsas), src/index.aiw (ixscratch, ixnoprov), tests/provider_scratch.aiw]
status: current
---
# The fixes after the review of 5ebd037

**Summary.** On 2026-11-28 the user gave the agent an eighth review of the pull
request 33, at `5ebd037`, and of the pull request 44 of AIL, still at `03f7690`,
a file `REVIEW.md` that is no part of the repository. It had one finding of its
lowest rank, two places seen in the code, answered in one commit (`197e7f7`), and
found the two of [review-dd31bd4.md](review-dd31bd4.md) answered. Nothing
changed in AIL.

## What was decided, and by whom

- **A lock that cannot be taken is not said as a name that is taken** (the
  review). Another name is tried for a name that is taken and for a lock that
  another process has (-11 of `rt lockfd`) or removed; any other answer ends
  `provhold`, and `provnofile` gives it as a step of its own, 6, with the error.
- **The line for eight names says what it counts** (the review; the words are
  the agent's): each "was taken or had a lock that another process held or
  removed".
- **A directory that opened and has no path has a cause of its own** (the
  review). `ixscratch` keeps 1 in `ixswhy`, and `ixnoprov` says "which it opened
  and could not have the path of". No error is beside it: `ospin` answers 1 or
  0, for no path of the system and for no memory alike (agent: `ospin` is left
  as it is, with its two other callers).
- **`provsas`, a test answer for the lock** (agent). No system can be made to
  refuse the lock of a file that the call just made, so the test names the
  answer, as `osas` of `src/lib/os.aiw` names the platform. It is a function
  and a variable of the library that the commands never call. Rejected: a
  function that only says what an answer leads to, which would not show that
  nothing is left in the directory.

## What is left

- **`provsas` is in every executable**, with nothing that calls it. The user
  may want it out, and the two cases then go unshown.
- **No test of `make test` shows the directory without a path**: `ixscratch`
  opens it on Windows alone, and nothing there makes `rt fdpath` fail. It was
  shown by a build changed for one run.
- **The command has no word for the error 22** and says "error 22".

## Runs

- 2026-11-28, Ubuntu under WSL 2 on Windows 11 Pro build 26300, AIL at
  `03f7690`, with the changes of `197e7f7`: `make test`, 55 tests and 0 failed, the
  test of `example/consumer` and the three of `mcp`.
- The same day, compiled for Windows and run on Windows 11 on NTFS:
  `provider_scratch` and `adapter_llama_file` print what they are to print.
- The same day there, three builds of `aildb` changed for that run alone, in a
  copy of the sources: the lock answered -22, answered -11, and `ospin` of
  `ixscratch` answered 0. With `aildb-llama` and `build/llama-fake`: status 7
  each, the lines ending "where it could not take the lock of a request: error
  22", "where each of eight names it made for one was taken or had a lock that
  another process held or removed" and "which it opened and could not have the
  path of". With `build/provider-fake`, which needs no file: status 0 and no
  byte on stderr, each. Nothing left in `scratch` or in the temporary files.
  The build that was not changed: status 0 for both.
