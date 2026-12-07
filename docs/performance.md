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

All three runs: 2026-12-06, the revision `f68a310` with the benchmark
of this commit, rustc 1.99.0, a 12th Gen Intel Core i7-12700H with 20
threads and 61 GB of memory, Linux, the machine doing nothing else,
the measure `cosine`, 200 queries. The last two rows of each are of
the same records written as 16 segments, each with integers and
groups of its own.

`make bench N=1000000 D=768 CENTRES=1024`:

| index | build s | bytes | check s | search | p50 ms | p99 ms | found | scored |
|---|---|---|---|---|---|---|---|---|
| plain | 4.1 | 3130153024 | 0.79 | exact | 70.93 | 75.54 | all | 1.0000 |
| plain | 4.1 | 3130153024 | 0.79 | exact, language=l3 | 15.06 | 16.54 | all | 1.0000 |
| plain | 4.1 | 3130153024 | 0.79 | exact, path^=dir5/ | 10.18 | 11.07 | all | 1.0000 |
| int8 | 7.8 | 3898153056 | 2.82 | exact | 30.43 | 33.16 | all | 0.0010 |
| int8 | 7.8 | 3898153056 | 2.82 | exact, 1 thread | 225.90 | 244.08 | all | 0.0010 |
| int8, groups | 47.5 | 3900910352 | 3.31 | exact | 29.81 | 33.70 | all | 0.0031 |
| int8, groups | 47.5 | 3900910352 | 3.31 | recall 0.95 | 1.16 | 2.11 | 0.970 near, 0.548 anywhere | 0.6023 |
| int8, groups | 47.5 | 3900910352 | 3.31 | exact, language=l3 | 12.17 | 13.65 | all | 0.0058 |
| int8, groups | 47.5 | 3900910352 | 3.31 | exact, path^=dir5/ | 9.76 | 11.56 | all | 0.0075 |
| int8, groups, 16 segments | 25.8 | 3910494536 | 3.34 | exact | 32.27 | 35.12 | all | 0.0012 |
| int8, groups, 16 segments | 25.8 | 3910494536 | 3.34 | recall 0.95 | 3.44 | 4.57 | 0.996 near, 0.069 anywhere | 0.1753 |

`make bench N=100000 D=768`:

| index | build s | bytes | check s | search | p50 ms | p99 ms | found | scored |
|---|---|---|---|---|---|---|---|---|
| plain | 0.4 | 312815520 | 0.09 | exact | 7.75 | 9.45 | all | 1.0000 |
| plain | 0.4 | 312815520 | 0.09 | exact, language=l3 | 1.90 | 2.41 | all | 1.0000 |
| plain | 0.4 | 312815520 | 0.09 | exact, path^=dir5/ | 1.34 | 1.72 | all | 1.0000 |
| int8 | 0.8 | 389615552 | 0.30 | exact | 4.27 | 4.63 | all | 0.0047 |
| int8 | 0.8 | 389615552 | 0.30 | exact, 1 thread | 25.66 | 36.38 | all | 0.0047 |
| int8, groups | 3.1 | 390463832 | 0.34 | exact | 3.45 | 4.45 | all | 0.0126 |
| int8, groups | 3.1 | 390463832 | 0.34 | recall 0.95 | 0.34 | 0.66 | 0.950 near, 0.624 anywhere | 0.7576 |
| int8, groups | 3.1 | 390463832 | 0.34 | exact, language=l3 | 1.43 | 2.29 | all | 0.0232 |
| int8, groups | 3.1 | 390463832 | 0.34 | exact, path^=dir5/ | 1.20 | 1.81 | all | 0.0305 |
| int8, groups, 16 segments | 2.2 | 393518904 | 0.34 | exact | 3.95 | 5.45 | all | 0.0055 |
| int8, groups, 16 segments | 2.2 | 393518904 | 0.34 | recall 0.95 | 1.14 | 1.80 | 1.000 near, 0.194 anywhere | 0.2343 |

`make bench N=10000 D=768 CENTRES=64`:

| index | build s | bytes | check s | search | p50 ms | p99 ms | found | scored |
|---|---|---|---|---|---|---|---|---|
| plain | 0.0 | 31261776 | 0.01 | exact | 1.27 | 1.51 | all | 1.0000 |
| plain | 0.0 | 31261776 | 0.01 | exact, language=l3 | 0.41 | 0.47 | all | 1.0000 |
| plain | 0.0 | 31261776 | 0.01 | exact, path^=dir5/ | 0.31 | 0.40 | all | 1.0000 |
| int8 | 0.1 | 38941808 | 0.03 | exact | 1.30 | 2.15 | all | 0.0205 |
| int8 | 0.1 | 38941808 | 0.03 | exact, 1 thread | 3.45 | 4.45 | all | 0.0205 |
| int8, groups | 0.3 | 39194840 | 0.03 | exact | 0.54 | 0.93 | all | 0.0534 |
| int8, groups | 0.3 | 39194840 | 0.03 | recall 0.95 | 0.14 | 0.29 | 0.978 near, 0.743 anywhere | 0.5874 |
| int8, groups | 0.3 | 39194840 | 0.03 | exact, language=l3 | 0.25 | 0.39 | all | 0.0935 |
| int8, groups | 0.3 | 39194840 | 0.03 | exact, path^=dir5/ | 0.23 | 0.35 | all | 0.1081 |
| int8, groups, 16 segments | 0.2 | 40180200 | 0.03 | exact | 0.66 | 1.07 | all | 0.0248 |
| int8, groups, 16 segments | 0.2 | 40180200 | 0.03 | recall 0.95 | 0.29 | 0.52 | 1.000 near, 0.437 anywhere | 0.2012 |

### The search with `recall` that reads on

The rows `recall 0.95` above are of a search that read the groups its
table names and no other. Since 2026-12-06 it reads on where the
query asks for it
([format.md](format.md#what-a-search-may-leave-out)). The rows below
are of `make bench` before and after that change, both run on
2026-12-06 on one system, which is another than that of the tables
above: the same processor with 16 threads and 15 GB of memory, Linux
6.18 under WSL 2, in a container, rustc 1.100.1, the machine doing
nothing else. Its times are to be compared with each other and not
with those above; the shares that were found are of the records and
the queries alone, and those of the rows *before* are the ones above.
*Before* is the revision `c2174b9`, *after* is that revision with the
search of this commit.

`make bench N=1000000 D=768 CENTRES=1024`:

| index | search | | p50 ms | p99 ms | found | scored |
|---|---|---|---|---|---|---|
| int8, groups | exact | before | 83.00 | 196.97 | all | 0.0031 |
| int8, groups | exact | after | 80.63 | 157.69 | all | 0.0031 |
| int8, groups | recall 0.95 | before | 2.41 | 25.35 | 0.970 near, 0.548 anywhere | 0.6023 |
| int8, groups | recall 0.95 | after | 2.98 | 50.30 | 1.000 near, 0.910 anywhere | 0.1260 |
| int8, groups, 16 segments | exact | before | 102.93 | 140.26 | all | 0.0012 |
| int8, groups, 16 segments | exact | after | 94.88 | 140.82 | all | 0.0012 |
| int8, groups, 16 segments | recall 0.95 | before | 28.39 | 40.71 | 0.996 near, 0.069 anywhere | 0.1753 |
| int8, groups, 16 segments | recall 0.95 | after | 37.75 | 94.04 | 0.996 near, 0.332 anywhere | 0.0320 |

`make bench N=100000 D=768`:

| index | search | | p50 ms | p99 ms | found | scored |
|---|---|---|---|---|---|---|
| int8, groups | exact | before | 23.50 | 78.67 | all | 0.0126 |
| int8, groups | exact | after | 28.00 | 71.29 | all | 0.0126 |
| int8, groups | recall 0.95 | before | 0.62 | 2.77 | 0.950 near, 0.624 anywhere | 0.7576 |
| int8, groups | recall 0.95 | after | 0.81 | 23.36 | 1.000 near, 0.934 anywhere | 0.3768 |
| int8, groups, 16 segments | exact | before | 50.13 | 76.92 | all | 0.0055 |
| int8, groups, 16 segments | exact | after | 53.08 | 112.99 | all | 0.0055 |
| int8, groups, 16 segments | recall 0.95 | before | 27.13 | 61.00 | 1.000 near, 0.194 anywhere | 0.2343 |
| int8, groups, 16 segments | recall 0.95 | after | 35.59 | 92.30 | 1.000 near, 0.515 anywhere | 0.0715 |

## What they say

**The target.** The target that was proposed, and still waits for
review, is a warm search of 1,000,000 records of 768 dimensions
within 50 ms at the 99th percentile, with 0.95 of the ten nearest
records. On this machine:

- the exact search with the integers of 8 bits meets it with every
  one of the ten nearest: 33.16 ms;
- the search with `recall 0.95` that read the groups of its table
  alone met it at 2.11 ms for queries that are like the records, of
  which it found 0.970, and did not for queries that are unlike
  every record, of which it found 0.548. The search that reads on
  found all of the first and 0.910 of the second, still short of
  0.95, at a 99th percentile twice that of the search before it on
  the system both were measured on, and a third of that of the exact
  search there;
- the exact search of a plain index does not: 75.54 ms.

**The integers of 8 bits** more than halve an exact search of a
million records, for a file a quarter longer, and change nothing of
its result: a thousandth of the vectors are read after them.

**The groups** do not make an exact search faster at 768 dimensions:
29.81 ms against 30.43 ms. The bound that lets a group be left out
is seldom met where every distance is nearly the same. Their gain is
the search that may miss records, twenty-six times faster at a
million.

**`recall` is a share measured on the records themselves** when the
index is built, and a search that read the groups of that table
alone found about half of the ten nearest for a query unlike every
record. A search now reads on by what the query itself finds, which
costs a query that is like the records little, 2.98 ms against 2.41
ms at the median of a million, and gives the others most of what
they missed: 0.910 against 0.548 at a million records, 0.934 against
0.624 at a hundred thousand. Their searches are the slow ones of the
99th percentile, 50.30 ms against 25.35 ms. It is still a search
that may miss; one that must not is made without `recall`.

**A filter** makes a search faster by the share of the records it
leaves, less the cost of reading the fields.

**The build with groups** takes 47.5 s for a million records, against
7.8 s without them.

**One thread** scores a million records in 244.08 ms at the 99th
percentile where twenty take 33.16 ms: the search of every record is
what the threads are for, and a machine of few processors does not
meet the target with it.

**Sixteen segments** cost an exact search little: 35.12 ms against
33.70 ms for one segment with groups. A search with `recall` loses
more. It takes the probes of the table of each segment, so it is
slower, and for queries that are unlike every record the search that
read those groups alone found 0.069 of the ten nearest where one
segment found 0.548: each segment gives the share of its own nearest
records, few of which are among the ten nearest of all. The search
that reads on found 0.332 where one segment found 0.910. A segment
of a sixteenth of the records has a quarter of the groups, here
fewer groups than the records have centres, so the mean of a group
says little of where its records are, and the share that a query
measures reaches fewer of the groups that hold a result. For queries
that are like the records it found 0.996. So `aildb index` compacts
an index that has more than 16 segments ([index.md](index.md)), and
an index that is searched with `recall` is better compacted before.

## What is not measured

A cold search; a search through the command, with the start of the
process; the measures `l2` and `dot`; numbers of threads between one
and all; the memory of a build; and a collection of real texts of
that size (`docs/TODO.md`).
