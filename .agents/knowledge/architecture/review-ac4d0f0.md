---
title: The fixes after the review of ac4d0f0
last-verified: 2026-11-28
sources: [conversation 2026-11-28, REVIEW.md (never part of the repository), docs/provider.md (The file of a request), docs/index.md, docs/BACKLOG.md (step 19), src/lib/provider.aiw (provplace, provsname, provsweep, provhold, provdrop), src/index.aiw (ixnames, ixscratch), adapters/llama.aiw, Makefile, tests/provider_scratch.aiw, tests/adapter_llama_file.aiw, tests/cli_index_links.aiw, the pull request 44 of AIL (3bdf641, then its commit for 0x1000000 of openat), tests/win/private.aiw and tests/win.sh of AIL at that branch]
status: current
---
# The fixes after the review of ac4d0f0

**Summary.** On 2026-11-28 the user gave the agent a fourth review of the pull
request 33, at `ac4d0f0`, and of the pull request 44 of AIL, at `3bdf641`, a file
`REVIEW.md` that is no part of the repository. Its five findings are all about the
file that a request gives the provider for its texts on Windows, as the agent had
laid it out after the third review ([review-6a9f207.md](review-6a9f207.md), whose
layout this page replaces). With it the user said which way to go: the files stay
on the volume of the index, in a reserved directory with restricted rights and one
process that cleans up; a request says so when it has no file, so that Ollama goes
on and the adapter of llama refuses before a text is written outside that place.
One change of the layout answers the five, so it is one commit here, `4d5ec4b`,
and one in AIL, `969e21f`.

## What was decided, and by whom

- **`.aildb/scratch`, a directory that holds nothing but the files of requests**
  (user). It is made by the first request that needs it, opened from `.aildb` with
  no link followed and kept open, as `cache` is.
- **Restricted rights** (user). On Windows a mode is nothing: a file gets what its
  directory hands down. AIL got a flag for it, 0x1000000 of `rt openat`: what the
  call makes has one entry, everything for the user of the process, and is
  protected. That it is a flag of `openat`, and not a meaning of the mode 0600
  for every file a program makes, is the agent's: a program that makes a file
  with 0600 today would change its rights on Windows without having asked.
  Neither the system nor the administrators have an entry (agent: the review
  asked for the account that runs the provider to be able to open the file, and
  no more).
- **aildb makes the file, not the provider** (agent). The rights are then aildb's
  to set, the name is one that this process made, and the provider only opens.
  The adapter refuses a name that has nothing.
- **One owner of the cleanup** (user; the review): `provdrop`. The adapter leaves
  the file of a request alone and gives the result of its program. It still
  removes, and says, a file of `rt temp` that it made itself for a request by
  hand.
- **A request says that it has no file** (user; the review offered `null`):
  `"scratch": null`. No member at all is a request that aildb did not write on
  such a system. `aildb-llama` refuses null on Windows before it writes; on Linux
  it reads no file and answers (agent).
- **What is removed** (the review; the way is the agent's): only what a lock says
  a request made. The name of a lock is matched whole, `request.`, sixteen digits
  of `0` to `9` and `a` to `f`, `.lock`; a lock that can be taken is of a process
  that is gone. A file named like the file of a request with no lock is left: it
  was removed before, as one that a provider made late, which cannot happen now
  that aildb makes the file under its lock.
- **`ixnames` does not look into `scratch`, and a name of `.aildb` that is gone
  when it is asked is no error** (the review asked for the first; the second is
  the agent's). The files that a run gives their last name, `config.new`,
  `manifest.new`, the temporary file of a snapshot, go the same way between the
  list and the look; a name that is gone can lead no write anywhere.
- **`make test` refuses to run as root** (`600e458`; the review asked for the need
  to be said where the tests start, or for a wrapper that lets go of the rights).
  The two tests with a directory that may not be read show nothing then. The
  check was not run as root on this machine.

## What is left for the user

- A directory `scratch` that somebody else made before, with other rights, keeps
  them: the files in it get their own, the directory is not changed. The review
  after this one found what that leaves open, and such a directory is now used
  only if nobody but the user can change it
  ([review-0e91ee8.md](review-0e91ee8.md)); a lock also holds a record since
  then, without which nothing is removed.
- `provider_scratch` shows a file that cannot be removed, for good and for a
  while, with a directory at its name, which both systems refuse; a second handle
  on Windows that does not share the file to be removed was shown for the adapter
  before this change and is not a test now, since the adapter removes no file of a
  request.
- `llama-embedding` of llama.cpp for Windows was run the same day, after the
  user's word (below, the last of the runs). What it needs to be given its texts
  without a file that has a name, a named pipe, is an item of `docs/TODO.md`.

## Runs

- 2026-11-28, Ubuntu under WSL 2 on Windows 11 Pro build 26300, AIL at `969e21f`:
  `make test`, 55 tests and 0 failed, the test of `example/consumer` and the three
  of `mcp`.
- The same day, compiled for Windows and run on Windows 11 on NTFS:
  `provider_scratch` and `adapter_llama_file` print what they are to print.
- The same day there, `.aildb` handing down a right to read to everybody: `icacls`
  said `D:P(A;OICI;FA;;;<user>)` of `scratch` and `D:P(A;;FA;;;<user>)` of the
  file of a request and of its lock, while a search waited for its program.
- The same day there, `aildb-llama` with a `scratch` in which no file may be made,
  and with a `.aildb` in which no directory may be made and no `scratch`: the
  search ended with 7 and the line of the adapter, nothing in `scratch`, nothing in
  the temporary files. With `build/provider-fake`, which needs no file, and the
  same `.aildb`: status 0 and the answer.
- The same day there, a `timeout` of 600 with the program kept waiting: 7 twice,
  nothing left; a run killed with `taskkill /F` left its two files in `scratch`,
  and the search after it removed them and answered.
- The same day there, `llama-embedding` itself (user: "Pode executar"), llama.cpp
  `b12676` built with gcc 16.1.0 of MSYS2, and the model file Ollama keeps for
  `nomic-embed-text`: `aildb index` published three records in 5759 ms, three
  searches by text each ranked first the file that answers them, a run with a
  file more asked for one vector, a `timeout` of 300 ended a search with 7, and
  no file was in `scratch` or in the temporary files after any of them; the
  adapter by hand answered too. `docs/BACKLOG.md` has the figures and how the
  program was built.
- AIL at `969e21f`: `make test` status 0, 3191 lines of ok; `tests/win.sh all` on
  NTFS, status 0, 618 tests and nineteen named checks, `win_private` among them.
