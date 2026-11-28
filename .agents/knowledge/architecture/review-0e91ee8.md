---
title: The fixes after the review of 0e91ee8
last-verified: 2026-11-28
sources: [conversation 2026-11-28, REVIEW.md (never part of the repository), docs/provider.md (The file of a request), docs/index.md, docs/BACKLOG.md (step 19), src/lib/provider.aiw (provsrec, provsweep, provhold), src/index.aiw (ixscratch), tests/provider_scratch.aiw, the pull request 44 of AIL (99c2a6a), rt/windows-x86_64/rt.aiw (rt_mine, rt_sidmine) and rt/linux-x86_64/rt.aiw (rt_openat) of AIL at that commit, its tests/rt_openat_mine.aiw, tests/win/private.aiw and tests/win.sh]
status: current
---
# The fixes after the review of 0e91ee8

**Summary.** On 2026-11-28 the user gave the agent a fifth review of the pull
request 33, at `0e91ee8`, and of the pull request 44 of AIL, at `969e21f`, a file
`REVIEW.md` that is no part of the repository. It confirmed the flag 0x1000000 of
`rt openat` and the layout of [review-ac4d0f0.md](review-ac4d0f0.md), and had two
findings, both about a directory `.aildb/scratch` that was there before aildb
came to it. Each is one commit here, `bd26147` and `7e70eb5`, and the first
stands on one commit in AIL, `99c2a6a`.

## What was decided, and by whom

- **A directory `scratch` that was there is used only if nobody but the user can
  change it; otherwise the request says `"scratch": null`** (the review). The
  rights of the file of the texts say who may open that file. They do not say
  which file its path leads to when the provider and its program open it after
  aildb has closed it: that is in the hands of whoever may remove and make files
  in the directory.
- **The flag of `rt openat` asks it, of everything it opens** (agent). The other
  way was a service of its own that is asked of a descriptor. The flag was
  written for this, is given at the one place that opens the directory, and the
  open and the question are then one call; and "what is made with it is the
  user's alone, what is there is taken as it is" was a meaning with a hole in it.
  The error is -1.
- **Who else may change it** (agent). On Windows the owner must be the user of
  the token, the system or the administrators, and so must the name of every
  entry that allows one of: to write, to add, which of a directory is to make a
  file or a directory in it, to write attributes, to remove what is in it or
  itself, to write the rights or the owner. The system and the administrators
  are let be: they take any thing whatever its rights say, a directory in the
  profile of a user has entries for both handed down, and a process with the
  rights of an administrator makes things that the administrators own. An entry
  that refuses is not counted, so a directory is refused where Windows would
  have refused the others; one that is only handed down is not of the directory
  itself, and what aildb makes in it takes nothing over; an entry of another
  kind is a no. On Linux: the owner the user the process acts as or root, and no
  bit to write for the group or the others.
- **That others may read the directory is no reason to refuse it** (the review).
- **The rights of the directory are not changed** (the review), not when it is
  refused and not when it is taken.
- **A record in the lock says that a request made the two files** (the review
  offered this or a directory for each request; the choice and the form are the
  agent's): one line, `aildb-request 1` and the name of the file of the texts,
  written and given to the disk before that file is made. `provsweep` removes
  only beside a lock that holds that line for its own name and nothing else.
  A directory for each request would have been one more thing to make with
  rights and to remove, and the path of the request would have changed.
- **An empty lock is left** (agent). A process that was killed between making
  its lock and writing the record leaves it, and nothing removes it: it cannot
  be told from an empty file that somebody put there. No file of texts is
  beside it.
- **What the disk says of the sync of the record is not asked** (agent): a disk
  that does not sync is no reason for a request to have no file.

## What is not done, and is the user's to decide

- **The name of the file is not held by aildb while the provider runs.** The
  review asked for it as a second defence, where the system can. `rt openat` has
  the flag (0x800000), the adapter and `llama-embedding` would still open the
  file, and aildb would close it before it removes it. The agent left it out for
  two reasons. In a directory that nobody else can change, it holds the name
  against the user alone. And `provider_scratch` shows a file that cannot be
  removed, for good and for a while, by a provider that puts a directory at the
  name, on both systems with the same output; on Windows that provider could
  then not do it, and the test would need a second process that holds the file
  there and another way on Linux.
- **The second handle on Windows that does not share the file to be removed**,
  which the review ran by hand (350 ms: status 0; 1700 ms: status 7, then
  removed by the next search) and asked to be kept as a test of Windows, is not a
  test: the tests of this repository print the same on both systems, and those
  that are of Windows alone wait for the item of step 19 on tests there.
- **A directory that is refused is not said** (it is since the review after this
  one, [review-ba25d63.md](review-ba25d63.md), which also put the file of the
  texts before the record). The search of a provider that
  needs no file goes on without a word; `aildb-llama` says that aildb could not
  make the file in `scratch`, and not that the directory is somebody else's to
  change.

## What was learned

- **A comparison of AIL knows no sign.** `(fd>2)` is true of an error. The two
  tests of AIL for this change first passed with a directory that was refused
  counted as opened; they now ask for a number above 2 and below 4096. Other
  tests of both repositories have the same `(fd>2)`.
- **On this machine the temporary files of the user hand down a right to modify
  to two other accounts** (a group of a sandbox of another tool and one more
  identifier). A directory made there by `mkdir` is one that aildb now refuses;
  one that aildb makes takes nothing over. The check of AIL makes its directory
  with nothing handed down for that reason.
- **`whoami.exe` on the path of WSL may be the one of Git for Windows**, which
  does not know `/user`: `tests/win.sh` of AIL takes the one beside `icacls.exe`.
- **`kill_build` failed twice** while the tests of AIL for Windows ran beside it
  ("some finished 0" where 1 is expected), and passed twelve times of twelve on
  the machine at rest, six of them without this change. It counts builds that
  end before they are killed.

## Runs

- 2026-11-28, Ubuntu under WSL 2 on Windows 11 Pro build 26300, AIL at `99c2a6a`:
  `make test` at `bd26147` and at `7e70eb5`, 55 tests and 0 failed, the test of
  `example/consumer` and the three of `mcp`.
- The same day, compiled for Windows and run on Windows 11 on NTFS, at `7e70eb5`:
  `provider_scratch` and `adapter_llama_file` print what they are to print.
- The same day there, with `aildb-llama` and `build/llama-fake`, at both commits:
  a `scratch` made by `mkdir` with the two other accounts handed down: status 7
  and the line of the adapter, the rights as before, no file in `scratch` or in
  the temporary files. One with nothing handed down, the user everything and
  everybody to read: status 0, the rights as before; `icacls` said
  `D:P(A;;FA;;;<user>)` of the file of a request and of its lock. One that
  everybody may modify: status 7, the rights as before, the two files put there
  left; with `build/provider-fake`, which needs no file, status 0 and nothing
  made in it; and status 0 once the entry of everybody was taken away.
- The same day there, at `7e70eb5`, in the `scratch` that the user alone may
  change: two pairs put there, the lock of one empty and of the other with other
  bytes, were there after a search that answered; a run killed with `taskkill
  /F` while its program waited left its two files beside them; the search after
  it removed those two and left the four. At `bd26147` the same search removed
  the two pairs, which is the finding.
- AIL at `99c2a6a`: `make test` status 0, 3193 lines of ok; `tests/win.sh all` on
  NTFS, status 0, 618 tests and nineteen named checks, `win_private` among them.
