---
title: The fixes after the review of dd31bd4
last-verified: 2026-11-28
sources: [conversation 2026-11-28, REVIEW.md (never part of the repository), docs/provider.md (The file of a request), docs/BACKLOG.md (step 19), src/lib/provider.aiw (provhold, provnofile), src/index.aiw (ixnoprov), tests/provider_scratch.aiw]
status: current
---
# The fixes after the review of dd31bd4

**Summary.** On 2026-11-28 the user gave the agent a seventh review of the pull
request 33, at `dd31bd4`, and of the pull request 44 of AIL, at `03f7690`, a file
`REVIEW.md` that is no part of the repository. It had two findings of its lowest
rank, both here, each one commit (`e0ce22e`, `3d57656`), and found the three of
[review-ba25d63.md](review-ba25d63.md) answered. Nothing changed in AIL.

## What was decided, and by whom

- **The command says what could not be done in a directory that was opened**
  (the review). The line of `e42c392` was added only when `scratch` itself was
  refused or not opened. `provhold` now keeps the step and the error of the
  system, `provnofile` gives them, and `ixnoprov` says them with the path of
  `scratch`. The request stays `"scratch": null`, and a provider that answers
  without a file has nothing said, as the review asked.
- **The five steps and their words** (agent): the lock, the file of the texts,
  the record, eight names taken, no name made (no random bytes, or no memory).
  A write of a part of the record is said as an error of input and output.
  The review after this one added a sixth, a lock that cannot be taken, and
  changed what the eight names count ([review-5ebd037.md](review-5ebd037.md)).
- **The path is that of the directory, not of the file** (agent): the name is
  sixteen random digits of a file that is not there.
- **The step is kept in the library and worded in the command** (agent): the
  words for an error of the system are in `src/main.aiw`, and a library
  function prints nothing.
- **The flush of the record is said to be asked and not waited on** (the
  review gave the two ways; that this one is taken is the agent's). The order
  of the lock, the file and the record is for a process that ends. The answer
  of `rt sync` is not checked and the directory is not flushed. Rejected: to
  check the answer and flush the directory before the provider has the path.
  Nothing asks for the files of a request to outlive a loss of power, a
  request would have no file on a disk that does not flush, and the texts a
  provider writes are not flushed either. The user may ask for it.

## What is left

- **Only the lock is made to fail in a test**: `provider_scratch` gives
  `provplace` the descriptor of a file as the directory. The file of the
  texts, the record and the names are not made to fail.
- **No test of `make test` shows the line of the command**: `ixscratch` opens
  the directory on Windows alone. It was run there by hand.
- **After a loss of power a file with texts may stay** beside a lock without
  its record, and nothing removes it. No loss of power was made to happen.

## Runs

- 2026-11-28, Ubuntu under WSL 2 on Windows 11 Pro build 26300, AIL at
  `03f7690`, with the changes of `e0ce22e`: `make test`, 55 tests and 0 failed, the
  test of `example/consumer` and the three of `mcp`.
- The same day, compiled for Windows and run on Windows 11 on NTFS:
  `provider_scratch` and `adapter_llama_file` print what they are to print.
- The same day there, with `aildb-llama` and `build/llama-fake`: a `scratch`
  that aildb made, then given an entry that refuses the user a new file
  (`icacls scratch /deny`, `WD`): status 7, the line of the adapter and then
  "; aildb gave the request no file in p/.aildb/scratch, where it could not
  make the lock of a request: permission denied", the rights as before,
  nothing in `scratch` or in the temporary files. With the entry taken away:
  status 0.
