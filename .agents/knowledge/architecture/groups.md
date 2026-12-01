---
title: Groups of records and the tree of a snapshot
last-verified: 2026-12-01
sources: [src/lib/split.aiw, src/lib/search.aiw, src/lib/snap.aiw, src/lib/pack.aiw, src/main.aiw, docs/format.md, docs/usage.md, docs/BACKLOG.md step 13, tests/cli_groups.aiw, tests/snap_tree.aiw, tests/lib_split.aiw]
status: current
---
# Groups of records and the tree of a snapshot

**Summary.** Since 2026-12-01 `build -g RECORDS` writes a snapshot of
version 2: the records cut into groups of vectors that lie near each
other, and a tree whose nodes have a mean, a radius and the square of
the length of the mean. `search` leaves out the nodes that cannot hold a
result and prints what a search of every record prints; `search -a`
scores a limited number of groups and may miss records. It was written
after a submission to a contest of nearest neighbours was compared with
aildb, which scored 3,000,000 vectors a query where the submission
scored a few hundred. What the choices below were for that contest's
vectors and for embeddings is in `docs/BACKLOG.md`, step 13.

## Decisions

All of 2026-12-01, and all waiting for review.

- **Exact unless asked.** A search without `-a` gives the records, the
  bits and the order of a search of every record of the same file. The
  version 1 of aildb was built on results that an independent
  implementation reproduces, and a tree that changed them without
  being asked would have given that up. The approximate search is an
  option of `search`, not a property of the snapshot.
- **In the snapshot, as version 2.** The index stays one file that is
  published at once. A reader of version 1 refuses it by its version;
  `build` without `-g` writes version 1 as before, so nothing that
  exists changes.
- **A tree, not a list of groups.** With groups small enough to gain
  in few dimensions, 3,000,000 records are tens of thousands of
  groups, and scoring the mean of each for every query costs more than
  the search is to take. A tree reaches a group in as many steps as it
  has levels.
- **Cut by two means.** A group that is too large is cut by k-means
  with two centres, which start at the records with the least and the
  greatest element in the widest dimension, so nothing is drawn at
  random and a build gives the same file twice. K-means over all
  groups at once costs the records times the groups for each round,
  which was too slow for the sizes above.
- **Each record is then put in the group whose mean is nearest**
  (2026-12-01). The cuts alone leave records beside a cut in a group
  that is not the nearest, and a query near them needs both groups.
  After the first tree a record is compared with sixteen groups, the
  first that a walk of that tree by the distance of the means comes
  to, and put in the nearest; the means are taken again, three times
  in all. A tree is then made of the means of the groups, as the
  first was of the records, and the tree of the records after it; a
  group over the limit is cut again. It is k-means over all groups
  with the records times sixteen products a round and not the
  records times the groups. Tried with a program in no repository,
  on 69,495 chunks of CPython and a hundred queries in words, a
  tenth of the records scored: 0.90 of the ten best records without
  this step, 0.955 with it, and 0.97 with every record compared
  with every group, which is not affordable; four groups for a
  record gave 0.925. `docs/evaluation.md` has the figures of the
  repository's own command.
- **The bound is of a distance.** For vectors of the norm 1 a score is
  1 less half the square of the distance. The node keeps a radius about
  its mean, and no record of it is nearer to the query than the
  distance of the mean less that radius. Two other bounds were written
  first and replaced (`docs/BACKLOG.md`): a box of least and greatest
  elements, and the score of the mean with the radius added, which is
  loose by the radius where this one is loose by its square.
- **The bound is verified by `check`, not by `search`**, as the
  vectors are. `check` computes every distance again with the sums in
  the order the format gives, and that no vector is longer than
  1.000001 in its square, which the bound assumes. The radius and the
  square of the length of the mean are binary64 so that they are the
  bits of those sums and need no tolerance.
- **The order of the sum of a mean is no part of the format**
  (2026-12-01, after a review of `9c737e2`). The format said that a
  mean is the sum of the vectors in the order of the records, and
  `splitbuild` takes the mean of a node before the nodes below it put
  its records in another order: for `(1,0)`, `(-1,0)`, `(2^-70,1)` and
  `build -g 1` the stored mean of the first node has about 2.8e-22
  where the sum in the order of the file gives 0 (a run by hand of
  that day, the mean read out of the file). Nothing reads those
  bits: `check` and a search take the mean as it is stored, and the
  radius is computed around the stored mean. So `docs/format.md` now
  says that the order is the writer's. Rejected: the means computed
  again after the last cut, one more pass over the vectors for each
  level of the tree, for bits that no reader uses.
- **The records are stored in the order of the groups.** The vectors
  of a group are then one run of memory, which is what makes a group
  cheap to score. The ordinal of a record is its place in the file and
  no longer the number of its line of metadata, so equal scores may
  come in another order than from a snapshot without groups.
- **With `-a` the groups are taken in the order of the distance of
  the query from the mean of each**, the distance taken of every
  group. Until 2026-12-01 they came from a heap of the nodes that
  waited, a node giving its two halves when it was the nearest; on
  69,495 chunks of CPython with a hundred queries in words that found
  0.83 of the ten best records from a tenth of the records, and the
  order of the groups themselves 0.90 (a program in no repository;
  `docs/evaluation.md` has the figures of `make eval-groups` after
  the change). It costs a product for each group, about one for
  every forty records with groups of 64. Going down to the nearer
  half and back, as the exact search does, found fewer still.
- **The work of `build -g` is shared out so that the file does not
  depend on it** (2026-12-01). The nodes of a level are done by
  tasks of `lib/std/task.aiw`, some nodes each with memory of their
  own, and their halves are added afterwards in the order of the
  nodes; within a cut and within the two steps that put records
  again, a task has a run of records and writes a number for each,
  and the sums are taken after, in the order of the records. Nothing
  is summed in the order tasks end in, so one thread and twenty give
  the same bytes, which was compared. The two means of a node of
  8192 records or more are those of a sample, every so many records,
  which changes the groups of such a node and not what a search
  without `-a` prints; on `cpython` a tenth of the groups gave 0.951
  of the records where it gave 0.957. A sample that is all on one
  side of the centres is no reason to cut the node in the middle of
  its places (2026-12-01, after a review of `bafc451`): every second
  record of 8192 that are of two kinds in turn is of one kind, and
  the two groups each had both. Every record is then asked with the
  centres as they are, those the node began with if it was the first
  turn, and the middle is for when that leaves a half empty too
  (`tests/lib_split_sample.aiw`). The snapshot of `cpython` is the
  same bytes with and without it (`cmp`, by hand). Left as it is: a
  sample of every so many records is still a poor one for records
  that come in turns, where it may find centres that are worse
  without being on one side; a sample that the order of the records
  says nothing of was not written.
- **`aildb index -g` makes groups of one language each**
  (2026-12-01). Its records are in the order of their languages
  (`record-order.md`), which groups over all records would undo. So
  `splitbuild` takes a class for each record, here how many
  languages come before its own: a node with records of more than
  one class is cut between two classes, nearest to its middle,
  whatever its size; a record is put again only in a group of its
  class; and the tree of the means keeps the classes together the
  same way. The top of the tree is so a tree of the languages. The
  number is the line `groups` of the configuration, no part of its
  identity and a part of the state of the snapshot. No number is
  the usual one: without `-g` an index has no groups, until it is
  known for which sizes they are worth it.

- **A killed change of the records of a group is not taken for a
  published one** (2026-12-01, after a review of `3c87a31`). The
  number is outside the identity of a configuration, so that another
  number keeps the vectors. Recovery took `config.new` when the
  manifest was of the snapshot there and named its identity
  ([the review of cb9285a](review-cb9285a.md)), and with the number
  changed alone the manifest of the run before does: a run with
  `-g 1` killed before its snapshot was written left `config.new`,
  and the next plain `aildb index` gave it its name and printed
  `"groups":2,"published":true` with no vector asked for. What says
  that the snapshot of `config.new` was published is now
  `manifest.new`, which has the size and the sums of that snapshot:
  a run gives `config.new` its name before `manifest.new`, so the one
  waits only beside the other, and `ixrecover` takes `config.new`
  only with a `manifest.new` that is of the snapshot there and names
  its identity, the configuration first. `config.new` alone is
  removed. That is also so for a run that found nothing to publish
  and ended between `config.new` and its name, which was taken
  before: its options are given again. The stop 6 of the tests is
  between the two renames (`tests/cli_index_groups_killed.aiw`).
- **A snapshot of the same bytes is not published** (2026-12-01,
  after a second and a third review, of `4b03621` and `2253207`).
  `-g 2` and `-g 3` of two records give one file, so `manifest.new`
  was of the snapshot there before the rename, and a run killed at
  the stop 2 had its number committed. The first answer, the manifest
  of the snapshot before removed after the rename and `manifest.new`
  counted only without it, failed when that manifest was not there
  to begin with, and it may be removed. Now a run that has written a
  file of the size and the two sums of the snapshot there
  (`ixasdst`) removes it, writes no `manifest.new`, gives
  `config.new` its name and then writes the manifest. So a
  `manifest.new` beside `config.new` is always of a snapshot that
  was not there when it was written, and that it is of the snapshot
  there says that the rename was done, with nothing else in the
  directory asked. Such a run prints `"published":false`, and killed
  before `config.new` has its name it loses its options, as a run
  with nothing to publish does. Rejected: the inode or the time of
  the file in the manifest, a new line of its format and a thing of
  one file system; a file of a new name in `.aildb`, which the
  versions before refuse as no file of an index; and to look for the
  temporary file, which may be removed as the manifest may.
- **The snapshot there must be whole to stand for the one a run
  wrote** (2026-12-01, after a fourth review, of `4eacffe`). The
  size and the two sums are fields of the header, and a file with a
  byte of a record or of a vector changed has them still: a run
  that made the same snapshot threw its own away and left the
  damaged one, where it had written it again before. `ixasdst` now
  opens the snapshot there and checks it as `check` does, one read
  of the file, only when the three numbers are the same; and
  `ixrecover` checks it too before `manifest.new` counts
  (`ixwhole`), since a run beside a damaged file does write
  `manifest.new` with those numbers before its rename
  (`tests/cli_index_damaged.aiw`). The cost is one reading of the
  snapshot in a run that makes the same one again, and in the run
  after a killed one.
- **What a version of the other order left is still ended** (the
  same review). Up to 0.2.3 `manifest.new` got its name first, and a
  run killed before `config.new` got its own left a published
  snapshot of a new provider that the recovery of `4b03621` undid by
  removing `config.new`. With no `manifest.new`, `config.new` is
  taken when the manifest is of the snapshot there and names its
  identity and `config` has another identity or is not there. This
  order leaves no such state, and with the same identity, the case
  of the first review, the manifest proves nothing. Rejected: a
  line of the manifest with a sum of the whole configuration, which
  every manifest written before would lack.

## Rejected

- **Groups by a k-d tree with boxes**, as the proof of concept of
  2026-11-29 had: it leaves out next to nothing at 768 dimensions, and
  its bound for a cosine, the greatest product in a box, was loose.
- **A bound that assumes nothing of the lengths of the vectors.** The
  score of the mean with the radius added holds for any vectors, and
  was too loose to use.

## What is not known

- How `-a` does on a collection large enough for it to matter. On
  the three corpora of the evaluation (2026-12-01, `make eval-groups`,
  `docs/evaluation.md`) a query in words needs a sixth to more than a
  third of the groups for 0.95 of its ten best records, about twice
  what a chunk taken as a query needs, so a figure from vectors that
  are among the records says too much for it. `-a` is recommended for
  nothing until the groups are made better.
- Whether a search without `-a` ever leaves a group out at 768
  dimensions. It did not on the corpus `ail` nor on vectors drawn
  about centres.
