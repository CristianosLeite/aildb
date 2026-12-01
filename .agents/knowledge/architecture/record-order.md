---
title: The order of the records of an index
last-verified: 2026-11-30
sources: [src/lib/group.aiw, src/index.aiw, src/lib/search.aiw, docs/index.md, docs/BACKLOG.md step 13, docs/performance.md of aildb-bench]
status: current
---
# The order of the records of an index

**Summary.** `aildb index` writes the records of a snapshot in the order of their
languages since 2026-11-30, so that a search with a language filter reads one run
of the file. A proof of concept of that day, kept nowhere, had reached the latency
it was after by another order of its records and not by faster instructions, and
the language filter of step 13 was what of it carries over to aildb. The choices
below wait for review.

## What was found
- `searchrun` already skips the score of a record whose language is another, so
  warm a filter costs about the share of the records it takes.
- Cold it read the whole file all the same. The measurements give every fourth
  record the language of the filter, so a search touches one page in three or
  four, and the kernel reads the pages around each page a mapping faults on
  (`read_ahead_kb` 128): the cache had 100% of the file after the search, as after
  one without a filter, and the search had 4,166 major faults where the scan of
  everything, which the kernel reads ahead of, has 1. Hence slower than no filter.
- With the same records in the order of their languages the cache had 26% of the
  file after the search and the time was a fifth (`docs/BACKLOG.md` has the
  figures and the command).

## What was chosen
- **The order is made by `index`, at the moment a snapshot is written**
  (`ixgroup`), and the run itself, the manifest and the state keep the order of the
  paths. Nothing else of a run knows the order of the records, so nothing else
  changed. Rejected: listing the files in another order, which the manifest and its
  lookup by path would have had to follow.
- **The format is version 1 still.** A reader needs no list of where a language
  starts to gain: the scan passes over the records of other languages, 24 bytes
  each, and reads no vector of them. A list would spare that pass, 2.4 MB at
  100,000 records, and cost a version of the format; not done.
- **`build` keeps the order of its metadata**, which `docs/format.md` says an
  ordinal is. Whoever makes a snapshot with it chooses the order.
- **Languages in the order of their bytes**, records of one in the order they had:
  the same files give the same snapshot, whatever the order they were listed in
  before.
- **An older snapshot is written again**: the state has the word `languages` after
  the revision, so the state of a manifest of 0.2.2 is another and the first run
  publishes, from the kept vectors. Without it a snapshot would have kept the old
  order until a file changed. Two versions used in turn on one directory write it
  again each time; no vector is asked for.
- **Results with the same score** come in the order of the snapshot, so they
  changed where two languages tie (`tests/cli_index_refresh.out`).

## What is not done
- No promise of what is read from a drive: the order makes the vectors of a
  language one run, and how much less the kernel then reads was measured for one
  layout, one record of four, on Linux. The documents say the first and give the
  second as a measurement.
- On Windows a reader reads the whole snapshot into memory (`snapopen`), so the
  order spares no reading there; that waits for the item of step 19 that maps a
  snapshot on Windows. The figures are of Linux alone.
- aildb-bench measures a snapshot of `build` with the languages mixed; it has no
  measurement of the order `index` writes now (`docs/TODO.md`).
- A filter by a prefix of the path now has a run for each language. Not measured.
- A filter that takes few records still pays the pass over all records.
