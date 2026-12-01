---
title: The fixes after the review of the pull requests 46 to 51
last-verified: 2026-12-01
sources: [REVIEW.md (never part of the repository), docs/format.md, example/recall.aiw, src/index.aiw, src/lib/split.aiw, docs/provider.md, docs/index.md, tests/example_recall.aiw, tests/cli_index_groups_killed.aiw, tests/lib_split_sample.aiw]
status: current
---
# The fixes after the review of the pull requests 46 to 51

**Summary.** A review of 2026-12-01, a file `REVIEW.md` that is no
part of the repository, read the pull requests 46 (`groups` at
`9c737e2`), 47 (`approximate-recall` at `e18675f`), 48
(`index-groups` at `3c87a31`), 50 (`build-groups-faster` at
`bafc451`), 49 (`server-long-text` at `ff4743a`) and 51
(`image-check-ci` at `2091045`). It had one finding for each of the
first five and none for the last. Each is one commit on the branch
of its pull request, and a branch of the stack is merged into the
one that stands on it, so the fixes of 46, 47 and 48 are in 50 too.
What was chosen for each waits for review.

## The findings and what was done

- **46, the stored mean of a node is not the sum in the order of the
  file** (`732d648`). The format promised an order of the sum that
  the writer does not keep, and no reader uses those bits. The
  format now says that the order is the writer's; the means are not
  computed again ([groups](groups.md)).
- **47, one printed result counted for several records**
  (`3450c5b`). `example-recall` now takes a line of the approximate
  search for one record of the exact one. The figures of `cpython`,
  which has twelve places with more than one chunk, were taken again
  by hand and are the same.
- **48, a killed change of the records of a group was committed by
  the next run** (`4b03621`). `config.new` is taken only beside a
  `manifest.new` that is of the snapshot there, and a run gives
  `config.new` its name before `manifest.new`
  ([groups](groups.md) has the reasons and what was rejected).
- **50, a sample on one side cut the node in the middle**
  (`3896dc7`). Every record is asked before the middle is taken.
  The snapshot of `cpython` did not change.
- **49, the limit of the server was said to be of queries alone**
  (`b418468`, on `server-long-text`, which is not in the stack).
  The text says that it is of what the server is sent, a prefix
  with it, for both operations.

## The second review

A second review of the same day found the five answered and had two
findings more for 48, at `4b03621`, both of the recovery, fixed in
one commit on `index-groups` ([groups](groups.md) has the reasons):
a snapshot of the same bytes as the one before made `manifest.new`
a proof before the rename, so a run now removes the manifest of the
snapshot before once its own has its name, and `manifest.new` counts
only without it; and what a version up to 0.2.3 left between its two
last renames, the manifest in its name and `config.new` beside it,
is taken again when `config` is of another identity.

## The third review

A third review of the same day, of `2253207`, found that answer to
the snapshot of the same bytes wrong when the manifest was removed
before the run. One commit on `index-groups` takes it back and does
another thing: a run whose snapshot has the size and the sums of the
one that is there publishes nothing, so no `manifest.new` of such a
snapshot is written before a rename ([groups](groups.md)).

## The fourth review

A fourth review, of `4eacffe`, found that a run which makes the same
snapshot again left a damaged one in its place, since the numbers it
compared are of the header. One commit on `index-groups`: the
snapshot there is checked whole before it stands for the one of the
run, and before `manifest.new` counts in recovery
([groups](groups.md)).

## What was checked

`make test` on `build-groups-faster` with the fixes of the four reviews:
77, 1 and 3 tests; `make test-windows` under Wine: 52 passed, 25 skipped. The
pull requests 47, 48 and 50 run no workflow on GitHub, since they are
not to `main`.
