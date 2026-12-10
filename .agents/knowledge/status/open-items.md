# Open items

The decisions still to be taken or reviewed. The work, step by step, is
in `docs/TODO.md`.

- [x] 2026-12-06 — The name and the place of the published repository: it is released as version 0.3.0 of aildb, in the repository of aildb ([page](../architecture/starting-point.md))
- [ ] 2026-12-06 — How the history of the engine in Rust got into the repository of aildb: the branch `rust-engine`, a merge of `main` and of that history whose tree is the engine in Rust alone, so the sources in AIL and the tags up to `v0.2.3` stay in the history; chosen by the agent, to be reviewed ([page](../architecture/starting-point.md))
- [ ] 2026-12-06 — The platforms: x86-64 Linux, x86-64 Windows and macOS on both processors, chosen by the agent ([page](../architecture/starting-point.md)); since 2026-12-07 the workflow of a release builds an archive for Linux on ARM of 64 bits too ([page](../architecture/distribution.md))
- [ ] 2026-12-07 — The executable for Linux is built on AlmaLinux 8 and asks for the C library 2.28, where it was Debian 12 and 2.36: chosen by the agent, to be reviewed ([page](../architecture/distribution.md))
- [ ] 2026-12-07 — The data of a record are not compressed, the records of a language are not kept together, and a run compacts after 16 segments as before: each measured, and decided by the agent on the figures; on 2026-12-09 the records of one language as an index of their own were searched in half the time of the filter, 1.86 ms against 3.44 ms at 100,000 records, where the first figures told the two apart not at all (`docs/performance.md`) ([page](../architecture/index-directory.md))
- [ ] 2026-12-07 — A search by `recall` with the measure `l2` adds to the distance of a mean the spread of its group, which it computes from 2 records of the group, and reads the other groups in steps; it finds 0.895 of the ten nearest for queries unlike every record where it found 0.115, and in 16 segments is no faster than the exact search (`docs/performance.md`). Chosen by the agent, to be reviewed; the spread as a number of the file is in `docs/TODO.md` ([page](../architecture/search.md))
- [ ] 2026-12-06 — The file of an index as a file that is appended to, with the manifest and the configuration in its root and one file `.aildb` for an indexed directory: chosen by the agent, to be reviewed with `docs/format.md` ([page](../architecture/starting-point.md))
- [ ] 2026-12-06 — The latency target of step 9 (a warm search of 1,000,000 records of 768 dimensions within 50 ms at the 99th percentile with 0.95 of the ten best): proposed by the agent; the exact search with the integers of 8 bits met it at 33.16 ms on 2026-12-06 (`docs/performance.md`)
- [ ] 2026-12-06 — Whether llama.cpp gives an embedding of an image that shares a space with texts: the experiment of step 5
- [x] 2026-12-07 — Nothing was run on Windows or on macOS: the workflow ran every test on the three systems for the pull request 54, and they passed. The replacement of a mapped file on Windows has a test, which passed on Windows 11 (`docs/durability.md`)
- [ ] 2026-12-06 — A search does not sum the parts of a segment, only `check` does ([page](../architecture/format.md)): to be reviewed
- [ ] 2026-12-06 — A search by `recall` reads groups beyond those of its table, by a share that it measures in the query; chosen by the agent, to be reviewed with its figures in `docs/performance.md` ([page](../architecture/search.md))
- [ ] 2026-12-06 — The window is a program of its own, `aildb-desktop`, and no command of this executable ([page](../architecture/starting-point.md))
