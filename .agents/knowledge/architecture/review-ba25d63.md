---
title: The fixes after the review of ba25d63
last-verified: 2026-11-28
sources: [conversation 2026-11-28, REVIEW.md (never part of the repository), docs/provider.md (The file of a request), docs/BACKLOG.md (step 19), docs/TODO.md (step 19), src/lib/provider.aiw (provhold, provsweep), src/index.aiw (ixscratch, ixnoprov), tests/provider_scratch.aiw, tests/kill_build.aiw, the pull request 44 of AIL (its commit after 99c2a6a for tests/win/private.aiw)]
status: current
---
# The fixes after the review of ba25d63

**Summary.** On 2026-11-28 the user gave the agent a sixth review of the pull
request 33, at `ba25d63`, and of the pull request 44 of AIL, at `99c2a6a`, a file
`REVIEW.md` that is no part of the repository. It had three findings of its
lowest rank, two here and one in AIL, each one commit (`ba7e98b`, `db75067`, and
in AIL `03f7690`), and among the decisions it looked
at one thing to change, a commit too (`e42c392`). It took the other decisions of
[review-0e91ee8.md](review-0e91ee8.md) as they are.

## What was decided, and by whom

- **The file of the texts is made before the record is written** (the review).
  The order was lock, record, file. With the name of the file taken and the
  process ended between the record and the refusal, a record stood beside a
  file that its request did not make, and the next request removed it. The
  order is lock, file, record, and the request names the path after the record.
- **What a process leaves that ended before its record is left** (the review:
  "at most empty, unclaimed objects"): an empty lock alone, with its own empty
  file, or with the file that had the name. Nothing tells them from files that
  somebody put there.
- **A record that cannot be written has both files removed** (agent): this call
  made both new, under its lock.
- **The sync of the record is after the file is made** (agent; it follows from
  the order). A loss of power before it leaves a lock that may be empty beside
  an empty file. This page said that no text is in a file before its record is
  on the disk; that was more than the code does, which does not ask what the
  flush answered ([review-dd31bd4.md](review-dd31bd4.md)).
- **`kill_build` expects no build to end before its signal** (the review). The
  count is on stderr. That it is stderr, and that the line names both counts,
  is the agent's.
- **The command says why a request had no file, and the request stays
  `"scratch": null`** (the review). `ixnoprov` adds it to the line of a provider
  that ended with a status: the path, and whether the directory was there and
  another account may change it or could not be made or opened. That it is
  said only then, and not as a warning of every run, is the agent's: the review
  asked for Ollama to stay quiet when it answers. It is said after every
  provider that ended with a status, also one that ended for another reason:
  aildb does not know why a provider refused. Since the review after this one
  it also says what could not be done in a directory that was opened.
- **The name of the file is not held while the provider runs** (the review took
  the agent's choice as reasonable for this pull request). The test of Windows
  with a second handle that does not share the file to be removed is an item of
  `docs/TODO.md` now, with the tests that are of Windows alone.
- **The system and the administrators as owners and writers** of a directory
  that was there: taken by the review as consistent.

## What is left

- **The two names of a request meeting is not made to happen in a test**: the
  name is sixteen random digits, and `provhold` has no way in for a test to
  give it one. `provider_scratch` has the states on the disk that the review
  named, an empty lock beside an empty file and beside a file of other bytes,
  and that both are left.
- **No test of `make test` shows the line that says why**: `ixscratch` opens the
  directory on Windows alone. It was run there by hand.
- **`(fd>2)` in other tests** of both repositories is the only word on an open
  in places; the review asked for those to be looked through apart from this.
  It is an item of `docs/TODO.md` of AIL and an open item here.

## Runs

- 2026-11-28, Ubuntu under WSL 2 on Windows 11 Pro build 26300, AIL at `99c2a6a`
  (the commit after it changes a test alone), at `e42c392`: `make test`, 55
  tests and 0 failed, the test of `example/consumer` and the three of `mcp`.
  stderr of `kill_build` in the run before the commits: "killed 30, finished
  before the signal 18".
- The same day, compiled for Windows and run on Windows 11 on NTFS, at `e42c392`:
  `provider_scratch` and `adapter_llama_file` print what they are to print.
- The same day there, with `aildb-llama` and `build/llama-fake`, at `e42c392`: a
  `scratch` made by `mkdir` where two other accounts have a right to modify, and
  one that everybody may modify: status 7, the line ending "; aildb gave the
  request no file in p/.aildb/scratch, a directory that was there and that
  another account may change". One that the user alone may change: status 0;
  two pairs put there without a record left by a search; a run killed with
  `taskkill /F` left its two files, and the search after it removed them and
  left the four.
- AIL with the fixture changed: `tests/win.sh all` on NTFS, status 0, 618 tests
  and nineteen named checks, `win_private` among them.
