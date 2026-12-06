---
title: The search
last-verified: 2026-12-06
sources: docs/format.md, src/search/, tests/oracle_search.rs, tests/search_int8.rs
status: current
---

# The search

What was chosen for the exact search on 2026-12-06, and why. All of it
waits for review.

- **A score is binary32, in 16 partial sums.** aildb in AIL added the
  products of a score one after another, which no compiler may turn
  into vector instructions, since it changes the sum. Sixteen partial
  sums that are added in fixed pairs are a definition that a loop on
  vector registers computes as it stands, so the score has the same
  bits in a debug build, a release build and on another processor,
  and `tests/oracle_search.rs` can compute it apart. Binary32 because
  the vectors are binary32 and LanceDB computes so; the difference
  from binary64 is about 1e-7.
- **The distance, not its square, is the score of `l2`.** The order
  is that of the sums before the root, so two records whose roots
  round to one number are still in the order of their sums.
- **A zero of either sign is one score.** A product of -0 would
  otherwise be ordered before one of +0 by the bits alone.
- **The integers of 8 bits give bounds, not an approximation.** The
  open item of aildb in AIL was to scan integers and score the best
  again, and to measure what is lost. Here the error of an integer is
  bounded, half a step, so the search knows which records cannot be
  in the result and scores every other one from its vector: nothing
  is lost and the result has the same bits. What it costs is that a
  query whose nearest records are many and close reads many vectors;
  step 9 measures it. One scale for a segment, the largest magnitude,
  is the simplest that is sound; a scale for each dimension, or one
  that cuts off a few large elements, would make the bounds tighter
  and is not tried.
- **The integers are asked for, `build --int8`.** They make the file
  a quarter larger, and what they gain is not measured yet.
- **A filter reads the record.** Records are rows, so a filter costs
  a read of every record it tests; the scan reads no record when
  there is no filter.
- **Tasks of 4096 records.** Each thread keeps its nearest and the
  threads' are merged; the order by score and then by place makes the
  result that of one thread.
- **The key of a filter ends at the first of `=`, `<`, `>`, `^`.** A
  key with one of them cannot be asked for; no quoting was added.
- **`--data` prints `null` for data that are not UTF-8.** Data that
  are not text, an image for one, come with step 5, which is to say
  how they are given back.

## Groups (2026-12-06)

- **A flat list of groups, not a tree.** aildb in AIL had a tree of
  groups. With the square root of the records as the number of groups
  a search ranks them all, which at 1,000,000 records is 1,000 means,
  less than one group of records; a tree is not needed for that.
- **The records are written in the order of their groups.** A group
  is then one run of the file, which a cold search reads in one
  piece, and the part needs no list of records.
- **The bound holds for the three measures.** A product with a record
  is at most the product with the mean and the length of the query
  times the radius, so the product and the cosine have a bound as the
  distance has. For the product it seldom leaves a group out, since a
  long vector far away can win.
- **`--recall` reads a table that `build` measured.** A number of
  groups means another share of the result in every index; the table
  is the share that each number found for 64 records of the segment
  as queries and their ten nearest. It says nothing certain of a
  query unlike the records, which the documents say.
- **`check` computes every distance to a mean.** A radius that is too
  small makes an exact search wrong without any sum being wrong, so
  it is checked from the vectors.
- **The means are found on a sample** of 64 records a group, in 8
  rounds, with numbers that are the same on every run: the same input
  gives the same file. Not tried: more rounds, another start.
- **A compaction makes the groups again**, with the square root of
  the records that are left, whatever number the index was built
  with.
