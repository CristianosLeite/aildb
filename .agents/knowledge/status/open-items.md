# Open items

The decisions still to be taken or reviewed. The work, step by step, is
in `docs/TODO.md`.

- [ ] 2026-12-06 — The name and the place of the published repository: `aildb-rs` is what `Cargo.toml` says, chosen by the agent; it has no remote yet
- [ ] 2026-12-06 — The platforms: x86-64 Linux, x86-64 Windows and macOS on both processors, chosen by the agent ([page](../architecture/starting-point.md))
- [ ] 2026-12-06 — The file of an index as a file that is appended to, with the manifest and the configuration in its root and one file `.aildb` for an indexed directory: chosen by the agent, to be reviewed with `docs/format.md` ([page](../architecture/starting-point.md))
- [ ] 2026-12-06 — The latency target of step 9 (a warm search of 1,000,000 records of 768 dimensions within 50 ms at the 99th percentile with 0.95 of the ten best): proposed by the agent
- [ ] 2026-12-06 — Whether llama.cpp gives an embedding of an image that shares a space with texts: the experiment of step 5
