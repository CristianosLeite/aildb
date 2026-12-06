# Performance

What a search costs, measured by a command of this repository on
vectors that it generates. A figure here is one that `make bench`
printed; the run, its day and its machine are named with it.

## What is measured

`make bench` (`benches/search.rs`) generates `N` vectors of `D`
dimensions that lie about `CENTRES` centres, each a centre with noise
added, and `QUERIES` queries: every second one near a centre, as the
records are, and the others anywhere in the space, unlike every
record. The numbers come from a generator of its own, so every run
has the same vectors.

From them it builds an index three ways, with `build` of the library:
plain, with the integers of 8 bits (`--int8`), and with those and
groups (`-g`). For each it says the seconds of the build, the length
of the file, the seconds of `check`, and for each kind of search the
median and the 99th percentile of the time of a search, in
milliseconds.

- A time is of `search` of the library for the ten nearest records,
  from the query vector to the hits, with the names of the ten
  records read: no process is started and nothing is printed. A
  command adds its start and its output to it.
- The searches are **warm**: eight searches are made before a time
  is taken, and the file was just written, so its pages are in the
  memory of the system. A cold search, of a file whose pages are
  not, is not measured yet.
- The records are scored on every processor of the machine.
- **found** is, for a search that may miss records, the share of the
  ten nearest that it gave, for the queries near a centre and for
  those anywhere. A search without `recall` gives all of them.
- **scored** is the share of the records that passed the filters
  whose vectors of binary32 were read: 1 without the integers of 8
  bits, and little with them, where the integers decide which
  records can be among the nearest.

The filters are of a field that an eighth of the records have
(`language=l3`) and of a prefix that a sixteenth have (`path^=dir5/`).

## The figures

All three runs: 2026-12-06, the revision `7df47c9` with the benchmark
of this commit, rustc 1.99.0, a 12th Gen Intel Core i7-12700H with 20
threads and 61 GB of memory, Linux, the machine doing nothing else,
the measure `cosine`, 200 queries.

`make bench N=1000000 D=768 CENTRES=1024`:

| index | build s | bytes | check s | search | p50 ms | p99 ms | found | scored |
|---|---|---|---|---|---|---|---|---|
| plain | 5.4 | 3130153024 | 0.77 | exact | 71.17 | 74.41 | all | 1.0000 |
| plain | 5.4 | 3130153024 | 0.77 | exact, language=l3 | 15.31 | 16.57 | all | 1.0000 |
| plain | 5.4 | 3130153024 | 0.77 | exact, path^=dir5/ | 10.35 | 11.77 | all | 1.0000 |
| int8 | 7.4 | 3898153056 | 2.74 | exact | 30.55 | 32.86 | all | 0.0010 |
| int8, groups | 46.8 | 3900910352 | 3.21 | exact | 29.53 | 32.91 | all | 0.0031 |
| int8, groups | 46.8 | 3900910352 | 3.21 | recall 0.95 | 1.15 | 1.94 | 0.970 near, 0.548 anywhere | 0.6023 |
| int8, groups | 46.8 | 3900910352 | 3.21 | exact, language=l3 | 12.26 | 14.21 | all | 0.0058 |
| int8, groups | 46.8 | 3900910352 | 3.21 | exact, path^=dir5/ | 10.01 | 11.69 | all | 0.0075 |

`make bench N=100000 D=768`:

| index | build s | bytes | check s | search | p50 ms | p99 ms | found | scored |
|---|---|---|---|---|---|---|---|---|
| plain | 0.6 | 312815520 | 0.09 | exact | 7.99 | 9.07 | all | 1.0000 |
| plain | 0.6 | 312815520 | 0.09 | exact, language=l3 | 1.95 | 2.40 | all | 1.0000 |
| plain | 0.6 | 312815520 | 0.09 | exact, path^=dir5/ | 1.47 | 2.49 | all | 1.0000 |
| int8 | 0.8 | 389615552 | 0.28 | exact | 4.28 | 4.81 | all | 0.0047 |
| int8, groups | 3.0 | 390463832 | 0.34 | exact | 3.35 | 4.44 | all | 0.0126 |
| int8, groups | 3.0 | 390463832 | 0.34 | recall 0.95 | 0.34 | 0.68 | 0.950 near, 0.624 anywhere | 0.7576 |
| int8, groups | 3.0 | 390463832 | 0.34 | exact, language=l3 | 1.50 | 2.69 | all | 0.0232 |
| int8, groups | 3.0 | 390463832 | 0.34 | exact, path^=dir5/ | 1.19 | 2.06 | all | 0.0305 |

`make bench N=10000 D=768`:

| index | build s | bytes | check s | search | p50 ms | p99 ms | found | scored |
|---|---|---|---|---|---|---|---|---|
| plain | 0.1 | 31261776 | 0.01 | exact | 1.31 | 1.61 | all | 1.0000 |
| plain | 0.1 | 31261776 | 0.01 | exact, language=l3 | 0.42 | 0.73 | all | 1.0000 |
| plain | 0.1 | 31261776 | 0.01 | exact, path^=dir5/ | 0.33 | 0.49 | all | 1.0000 |
| int8 | 0.1 | 38941808 | 0.03 | exact | 1.33 | 2.14 | all | 0.0088 |
| int8, groups | 0.2 | 39247280 | 0.04 | exact | 0.51 | 2.83 | all | 0.0248 |
| int8, groups | 0.2 | 39247280 | 0.04 | recall 0.95 | 0.11 | 0.21 | 1.000 near, 0.147 anywhere | 0.4251 |
| int8, groups | 0.2 | 39247280 | 0.04 | exact, language=l3 | 0.30 | 0.49 | all | 0.0607 |
| int8, groups | 0.2 | 39247280 | 0.04 | exact, path^=dir5/ | 0.27 | 0.35 | all | 0.0926 |

## What they say

**The target.** The target that was proposed, and still waits for
review, is a warm search of 1,000,000 records of 768 dimensions
within 50 ms at the 99th percentile, with 0.95 of the ten nearest
records. On this machine:

- the exact search with the integers of 8 bits meets it with every
  one of the ten nearest: 32.86 ms;
- the search with `recall 0.95` meets it at 1.94 ms for queries that
  are like the records, of which it found 0.970, and does not for
  queries that are unlike every record, of which it found 0.548;
- the exact search of a plain index does not: 74.41 ms.

**The integers of 8 bits** more than halve an exact search of a
million records, for a file a quarter longer, and change nothing of
its result: a thousandth of the vectors are read after them.

**The groups** do not make an exact search faster at 768 dimensions:
29.53 ms against 30.55 ms. The bound that lets a group be left out
is seldom met where every distance is nearly the same. Their gain is
the search that may miss records, twenty-five times faster at a
million.

**`recall` is a share measured on the records themselves** when the
index is built. A query unlike every record finds less than the
share it asks for, here about half. A search that must not miss is
made without it.

**A filter** makes a search faster by the share of the records it
leaves, less the cost of reading the fields.

**The build with groups** takes 46.8 s for a million records, against
7.4 s without them.

## What is not measured

A cold search; a search through the command, with the start of the
process; the measures `l2` and `dot`; fewer threads; an index of
several segments, as `aildb index` leaves it; the memory of a build,
which holds every vector; and a collection of real texts of that
size (`docs/TODO.md`).
