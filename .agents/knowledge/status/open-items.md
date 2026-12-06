# Open items

The decisions still to be taken or reviewed. The work, step by step, is
in `docs/TODO.md`.

- [x] 2026-12-06 — The name and the place of the published repository: it is released as version 0.3.0 of aildb, in the repository of aildb ([page](../architecture/starting-point.md))
- [ ] 2026-12-06 — How the history of this repository gets into the repository of aildb for that release: as a branch of it that replaces the tree of AIL, or another way; and what becomes there of the sources in AIL and of the tags up to `v0.2.3`
- [ ] 2026-12-06 — The platforms: x86-64 Linux, x86-64 Windows and macOS on both processors, chosen by the agent ([page](../architecture/starting-point.md))
- [ ] 2026-12-06 — The file of an index as a file that is appended to, with the manifest and the configuration in its root and one file `.aildb` for an indexed directory: chosen by the agent, to be reviewed with `docs/format.md` ([page](../architecture/starting-point.md))
- [ ] 2026-12-06 — The latency target of step 9 (a warm search of 1,000,000 records of 768 dimensions within 50 ms at the 99th percentile with 0.95 of the ten best): proposed by the agent; the exact search with the integers of 8 bits met it at 32.86 ms on 2026-12-06 (`docs/performance.md`)
- [ ] 2026-12-06 — Whether llama.cpp gives an embedding of an image that shares a space with texts: the experiment of step 5
- [ ] 2026-12-06 — Nothing was run on Windows or on macOS: the workflow runs the tests there once the repository has a remote; until then the code for them is only compiled (`cargo check --target x86_64-pc-windows-msvc`). The replacement of a mapped file on Windows has no test yet (`docs/durability.md`)
- [ ] 2026-12-06 — A search does not sum the parts of a segment, only `check` does ([page](../architecture/format.md)): to be reviewed
