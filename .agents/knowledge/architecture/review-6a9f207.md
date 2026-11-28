---
title: The fixes after the review of 6a9f207
last-verified: 2026-11-28
sources: [conversation 2026-11-28, REVIEW.md (never part of the repository), docs/provider.md (The file of a request), docs/BACKLOG.md (step 19), docs/TODO.md (step 19), src/lib/provider.aiw (provplace, provsweep, provhold, provdrop, provleft), src/index.aiw (ixscratch), adapters/llama.aiw (drop), tests/provider_scratch.aiw, tests/adapter_llama_file.aiw, tests/lib/provfake.aiw, tests/lib/llamafake.aiw, the pull request 44 of AIL (a3255a2, then its commit for 0x200000 of open), docs/runtime.md and tests/rt_open_look.aiw of AIL at that branch]
status: current
---
# The fixes after the review of 6a9f207

**Replaced in part the same day.** The layout below, the files of a request in
`.aildb` itself, made by the provider and removed by both, was changed after the
next review: [review-ac4d0f0.md](review-ac4d0f0.md).

**Summary.** On 2026-11-28 the user gave the agent a third review of the pull
request 33, at `6a9f207`, and of the pull request 44 of AIL, at `a3255a2`, a file
`REVIEW.md` that is no part of the repository. It had three findings, two P2 here,
both about the file that `aildb-llama` writes the texts of a request to on
Windows, and one P3 that is answered in AIL. Each is one commit. The review said
what a fix is to hold to and left the way open; the way is the agent's, and is
said below for the user to review.

## The file of the texts has an owner that outlives the provider (`ae45ff7`)

**The finding.** A provider that takes longer than `timeout` is killed and removes
nothing, so each such request left the texts in the directory of the user's
temporary files. The review asked for a process that survives the timeout to own
a private place for each request and to clean it up, for explicit ownership rather
than a search of the shared temporary directory, for recovery that is scoped to
that place when the supervisor itself is killed, and for a stale file to be
neither used again nor gathered silently.

**What was done** (agent, 2026-11-28):

- **aildb is the owner.** It starts the provider and kills it, so it is there after
  the timeout. `provask` of `src/lib/provider.aiw` gives the request a name
  (`provhold`), and removes what is at it when the provider has ended or was killed
  (`provdrop`), asking again for a second while the system refuses.
- **The place is `.aildb`**, the directory of the index: `request.` and sixteen
  random digits. The texts are of the indexed directory and stay in it, on its
  volume and under its rights; nothing is written where other programs write.
  Rejected: a directory of aildb's own in the temporary files, which a run that
  was killed leaves where only a search of the shared directory finds it; the
  directory of the user's configuration, which is no place for texts of a
  directory that may have other rights.
- **A file and not a directory.** `.aildb` is looked at by every command, and
  what is in it must be regular files (`ixnames`); a file of a request is one, so
  a run beside a request does not refuse the directory. A provider that puts a
  directory at the name has both refused, which is said with its path.
- **Who is gone is known by a lock.** Beside the file the process that asks makes
  `request.<digits>.lock`, new, locks it (`rt lockfd`) and holds it open with
  0x800000, which keeps its name on Windows. The next request, of any process,
  takes every lock that can be taken, which is one of a process that ended, and
  removes its two files, the lock last and only if the other is gone
  (`provsweep`); a file with no lock is removed too. Between the making and the
  locking of a lock another process may take it for one that was left: on Linux
  the file is then removed and `rt fdpath` says so, on Windows the lock is found
  held, and in both cases another name is taken. Rejected: the age of a file,
  which needs a clock and the longest `timeout`; a removal that is tried and
  refused while the file is open, which holds on Windows alone and not between
  the adapter's close and the program's open.
- **Only where it is needed.** The member `scratch` is in a request where the
  system has no path for the standard input (`osstdin`: Windows). On Linux
  nothing changes and nothing is written to a disk; `.aildb` is reached by a path
  in `/proc` there, which names nothing to another process.
- **A file that cannot be removed fails the request**, the reason `provleft`,
  status 7, before every other reason and for a provider that answered well too:
  texts left on a disk are not to pass for a success. Its lock stays, so the next
  request tries again.
- **A `.aildb` that cannot be written to on Windows** gives a request without the
  member, and `aildb-llama` then makes a file of `rt temp` as before, which is
  left if it is killed. The agent chose not to fail there, since a provider that
  needs no file, `aildb-ollama`, would fail for nothing.

## The adapter says a file it could not remove (`3036c72`)

The adapter did not look at the answer of the removal, and two failures after the
file was written ended it before the removal. Now the file is made empty, the
texts are written last, and every way out goes by `drop`, which `fail` calls. It
asks again twenty times, 50 ms apart (agent: the adapter does not know how long
its request may take, and a second is short against any `timeout`), and a file
that is left is status 1 with its path and no answer, also when the program
printed vectors. The adapter writes to the file of the request on Linux too if a
request names one (agent: so that `make test` on Linux runs the same code), and
refuses a name that something has.

The review asked for a test on Windows with a second handle that does not share
the file to be removed. `tests/adapter_llama_file.aiw` has it: the test opens the
file with 0x800000 of `rt openat` while `build/llama-fake` waits. On Linux that
branch is not run, since such a file is removed there; a directory that the fake
puts where the file was is what both systems refuse.

## 0x200000 of `open` (AIL, `3bdf641`)

`osbelow` gives `O_PATH` to `rt open` on Linux, which the runtime gives on to the
kernel, while `docs/runtime.md` of AIL had the flag for `openat` alone. The
document now says it of `open` on Linux and that the runtime of Windows does not
look at it there, and the test `rt_open_look` holds it, on Linux alone.

## What the review noted and is not changed

- The two tests with a directory that may not be read
  (`tests/cli_build_publish.aiw`, `tests/cli_index_path.aiw`) show nothing for a
  user that the kernel lets read everything. They are not made to say so: `ail
  test` has no test that is left out, and the tests run as the user who builds.
  For the user to decide.
- `llama-embedding` of llama.cpp for Windows was not run; it stays an item of
  step 19 in `docs/TODO.md`, with the question whether it can be given its texts
  without a file that has a name.

## Runs

- 2026-11-28, Ubuntu under WSL 2 on Windows 11 Pro build 26300, AIL at `a3255a2`:
  `make test` at `3036c72`, 55 tests and 0 failed, the test of `example/consumer`
  and the three of `mcp`.
- The same day, compiled for Windows and run on Windows 11 on NTFS:
  `provider_scratch` and `adapter_llama_file` print what they are to print, three
  times in a row.
- The same day there, `aildb.exe index` through `aildb-llama.exe` with
  `build/llama-fake` kept waiting and a `timeout` of 600: status 7 twice, no file
  of a request in `.aildb` and none in the temporary files after each; then, not
  kept waiting, status 0. A run killed with `taskkill /F` while its program
  waited left `request.<digits>` and its lock; the search by text after it
  answered and left neither.
- AIL at `3bdf641`: `make test` status 0, 3191 lines of ok; `tests/win.sh all` on
  NTFS, status 0, 618 tests.
