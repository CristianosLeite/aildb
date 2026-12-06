# BACKLOG

What is done, under the step of `TODO.md` it was an item of.

## 1. The skeleton

- [x] The repository: the crate `aildb` with a library and one
  executable, `make test` (the format of the sources, the lints,
  the tests), the workflow that runs it on Linux, Windows and macOS
  for a pull request, `LICENSE` and `NOTICE`, `AGENTS.md` with the
  rules, and the knowledge base. The executable prints its version
  and answers anything else with its usage and status 2
  (2026-12-06).

## 2. The file and its store

- [x] `docs/format.md`: the file of an index, version 1. A header (the
  dimension and the measure), blocks that are segments (vectors of
  binary32, records of a name and typed fields, the data of a record
  if they are kept) and roots (the segments that are alive, the
  ranges of records taken out, sections of bytes with a name), each
  part with a CRC-32; which root a reader takes, who checks what, the
  validation and the limits (2026-12-06). The column of 8-bit
  integers and the groups are parts that steps 3 and 4 add; the
  identity of a model, the manifest and the configuration are
  sections that steps 5 and 6 define.
- [x] `src/format/`: the header, a block header, the head of a
  segment, the records and data parts and a root, written as bytes
  and read back with every rule of the document checked, with a test
  of each refusal (2026-12-06).
- [x] The reader of a file, `src/store/reader.rs`: the file mapped,
  the blocks walked from the start, the last whole root taken and the
  heads of its segments checked; `verify` sums every part, checks the
  zeros, the vectors, the records, the data and the sequences of the
  roots (2026-12-06).
