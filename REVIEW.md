# Review of aildb PR #44

Reviewed `bc77b4d` against `3157fe3`. The PR groups directory-index
records by language to improve locality during filtered searches.

## Findings

### [P2] Skip copying metadata and keys when the records are already grouped

[`src/index.aiw` line 1834](src/index.aiw#L1834) calls the grouping code
on every publication. [`src/lib/group.aiw` lines 46 and 168](src/lib/group.aiw#L46)
allocate a 32-byte entry per record and copy the full metadata and key
buffers. `ixgroup` then keeps the original buffers allocated through
vector gathering and publication. A single-language directory pays
these costs even though its record order is already correct.

On Linux with AIL 0.2.7, I built a directory index with 800 files named
`{i:04d}-` followed by 180 `p` characters and `.txt`, each containing
10,000 lines of `x`. I used `build/provider-fake` with model `m1` and
dimension 3. From the same saved 0.2.2 index, I added `new.txt` containing
one line of `z` and ran `aildb index` with a 200 MiB address-space limit.
The base published 200,001 records. The PR returned status 4 with
`aildb: out of memory` and left the previous snapshot in place. With
the limit removed, peak RSS for that update was 116,132 KiB on the base
and 162,324 KiB on the PR, as reported by `/usr/bin/time`.

Detect when the record order is already correct before allocating the
per-record table or destination buffers. When reordering is needed,
release the originals after the replacement buffers are ready.

### [P3] Cover the upgrade of a path-ordered snapshot

[`src/index.aiw` line 2040](src/index.aiw#L2040) changes the state hash
to force a one-time republication of existing snapshots.
[`tests/cli_index_refresh.aiw` line 36](tests/cli_index_refresh.aiw#L36)
starts from an index built by the current binary. The suite could
still pass if the state marker were removed and upgrades silently
kept the old layout until the next source edit. Add a fixture with a
path-ordered snapshot, a matching legacy manifest and warm cached
vectors. Assert that the first refresh publishes the grouped layout
with `embedded: 0` and the second reports `published: false`.

### [P3] Qualify the claim about physical reads on Linux

[`docs/index.md` lines 128–131](docs/index.md#L128) present reading
only the matching part of the file as a consequence of grouping.
The search still reads and validates metadata across the snapshot,
and the kernel can read vector pages beyond the matching run. A mixed
layout can also have sparse matches, so its search need not read the
whole file. Describe the guarantee in terms of contiguous vector
access and present physical I/O savings as dependent on the workload
and read-ahead, as in the measurements in
[`docs/BACKLOG.md`](docs/BACKLOG.md#13-the-measurements-in-a-repository-of-their-own).

## Verification

- `make test AIL=../ailang/build/ail` passed on Linux with 68 main
  tests, 1 consumer test and 3 MCP tests. Both formatting checks passed.
- `make test-windows AIL=../ailang/build/ail` passed under Wine with
  43 tests run and 25 skipped.
- An unchanged 0.2.2 index with a warm cache published once with
  `embedded: 0` on the PR. The following refresh also reported
  `embedded: 0` and reported `published: false`.
