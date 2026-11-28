---
title: The fixes after the review of c5ed7fb of AIL
last-verified: 2026-11-28
sources: [conversation 2026-11-28, REVIEW.md (never part of the repository), the pull request 42 of AIL (c5ed7fb, then 2751fe7, b7cba19 and a5889e0 with what stands on it), rt/linux-x86_64/rt.aiw, rt/windows-x86_64/rt.aiw and docs/runtime.md of AIL at that branch, docs/TODO.md (step 19)]
status: current
---
# The fixes after the review of c5ed7fb of AIL

**Summary.** On 2026-11-28 the user gave the agent a review of the pull request
42 of AIL at `c5ed7fb`, the five services that step 19 named and `sync` of a
directory on Windows, a file `REVIEW.md` that is no part of the repository, and
had its findings fixed. It had five, all in AIL, each answered in one commit of
that pull request; the fourth is about what aildb asks of the lock of an index,
and `docs/TODO.md` now names the flag it got. How each was answered is the
agent's choice, for the user to review. The same day the pull request 43 of AIL
(an executable that Windows loads where it chooses) was merged by the user, and
`main` of AIL was merged into the branch of the pull request 42, where both had
added to the end of `docs/BACKLOG.md`.

## The findings, and the commits of AIL
- **`kill` of Linux could signal a number that was another process (P1).**
  Without a descriptor of the child, an old kernel or a process that has every
  descriptor it may have, it asked the number and then sent the signal to the
  number. It now does both under the lock of the list of `reap`, and sends
  nothing for a number that a `reap` of another thread waits for or in a process
  whose children the kernel takes: the result is the error that kept the
  descriptor away (`366d5da`, test `rt_kill_nofd`). Rejected: no way at all
  without a descriptor, which would leave a kernel before 5.3 without `kill`.
  Not tested: a kernel before 5.4. A `kill` while another thread waits in `reap`
  has a test since the second review (below).
- **`openat` of Linux took a number that is no descriptor (P2).** -100 was the
  directory of the process and a descriptor with 2^32 added was the descriptor.
  `openat` and `lockfd` give -9 for a negative number and one above 2^31-1
  (`bd8ddf2`). `lockfd` was not named by the review and had the same way in.
- **A directory opened only to be asked was none on Windows (P2).** With
  0x200000 and without 0x10000 a second `openat` below it was refused, and with
  64 and 0x10000 no directory was made. A descriptor opened so is noted in the
  runtime of Windows, is the directory of another `openat` if its handle is one,
  and a directory to be made is made (`0224b85`, test `rt_openat_look`). The
  agent chose the first of the two ways the review offered, the same contract on
  both platforms, and made the rest of such a descriptor the same too: -9 for a
  read, a write, a lock and its names, as the kernel of Linux answers.
- **The file of a lock could be renamed on Windows (P2, for aildb).** `openat`
  shares a file with those that remove or rename it, so a file locked by
  `lockfd` was renamed and a second file locked under its name. `openat` takes
  0x800000: the file is then not shared so and keeps its name while the
  descriptor is open (`2751fe7`, test `rt_openat_kept`). It is the first way the
  review offered, an option of the open, since the requirement of step 19 is of
  the open of the file. On Linux the flag does nothing: no file keeps its name
  there, and `ixlock` does not depend on it. Rejected: a second handle taken by
  `lockfd` itself, which would hold the name only from the lock on and not while
  a run waits for it; and one service that opens and locks, a second way to open
  a file below a directory.
- **`fdpath` of Linux gave the name that was removed (P3).** A file with two
  names, opened by the one that was removed, had that name with ` (deleted)`
  behind it as its path. The path is asked what is at it, and is -2 unless that
  is the file of the descriptor (`47972d9`, test `rt_fdpath_gone`). The review
  also said to keep decisions about a path on open descriptors: `docs/runtime.md`
  of AIL says that the path is what it was when it was asked for.

## What the review said of `sync` of a directory
- That Windows accepts the flush of a directory on NTFS shows that it took the
  request, and not that a renamed snapshot outlasts a loss of power: that stays
  the item of step 19 it was (review; nothing changed for it).

## The second review, of b7cba19
The user gave the agent a second review the same day (2026-11-28, `REVIEW.md`
again), of the pull request 42 at `b7cba19`. It found the five findings answered
and confirmed two of the choices with probes of its own: 0x800000 holds the name
of a file from the open on, also for a descriptor that waits for the lock, which
is what the lock of an index needs; and `kill` gives the error of `pidfd_open`
while another thread waits in `reap`, the child ending as it would. Two things
were left, both in AIL, one commit each, and a test it advised:
- **A program must not change `SIGCHLD` during a `kill` that has no descriptor
  (P2, by reading).** The documents of AIL say it now (`ad64291`); the runtime
  is as it was. Rejected by the agent: no signal by a number at all, which the
  review also offered. aildb changes `SIGCHLD` nowhere.
- **A junction opened only to be asked was -5 as the directory of `openat` on
  Windows (P3).** It is -20 now, before Windows is asked (`df10e0a`); nothing
  behind the junction was opened before either.
- **The test `rt_kill_nofd` has the thread in `reap`** (`a5889e0`), as the review
  advised.

## What this changes here
- **The file of the lock of an index is opened with 0x800000** (agent, from the
  review): the item "No link on the way" of `docs/TODO.md` says so. The services
  are in no version of AIL yet, and `Ailfile` asks for 0.2.3 as before.

## Runs
- 2026-11-28, AIL at `a5889e0` (the answers to the second review), Ubuntu under
  WSL 2 (kernel 6.18): `make test` of AIL status 0, 3164 lines of ok; and
  `tests/win.sh all` of AIL with the tree on NTFS and the programs started on
  Windows 11 (build 26300) itself: status 0, 616 tests and fifteen named checks.
- 2026-11-28, AIL at `2751fe7` (the five fixes on its `main` with the pull
  request 43), Ubuntu under WSL 2 (kernel 6.18): `make test` of AIL status 0,
  3164 lines of ok.
- The same day and revision, `tests/win.sh all` of AIL with the tree on NTFS and
  the programs started on Windows 11 (build 26300) itself: status 0, 616 tests
  and fifteen named checks, among them `win_stale_watch`, whose program
  Microsoft Defender had stopped at every head of that branch before.
- Nothing of aildb was run for this: no source here changed, and `make test`
  here runs with AIL 0.2.3, which has none of those services.
