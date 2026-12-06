# The command

`aildb` is one executable. This page is its commands, what each reads
and prints, and how it ends.

```
aildb build FILE -r RECORDS [-v VECTORS] [-d N] [-m MEASURE]
aildb check FILE
aildb compact FILE
aildb --version
aildb --help
```

A command prints lines of JSON, one object a line, on its standard
output, and nothing else there. When it fails it prints nothing there,
or stops printing, and writes one line `aildb: ` and what went wrong on
its standard error.

## Exit statuses

| Status | Means |
|---|---|
| 0 | the command did what it was asked |
| 2 | the arguments are not those of a command; the usage is on the standard error |
| 3 | a file of aildb, or an input, is not valid |
| 4 | the system refused something: a file that is not there, a disk that is full, an output that is closed |
| 5 | another process is writing the same index |
| 6 | the index was written and the system did not confirm that it is on the disk ([durability.md](durability.md)) |
| 7 | the embedding engine failed |

## build

`aildb build FILE -r RECORDS` writes a new index of the records in
`RECORDS` to `FILE`, in the place of what is there. `FILE` has what it
had until the new index is whole
([durability.md](durability.md#a-new-file)).

| Option | Is |
|---|---|
| `-r`, `--records FILE` | the records, one object of JSON a line |
| `-v`, `--vectors FILE` | the vectors of the records, in their order, each element a binary32, little-endian, with nothing between them; for records that have no `vector` |
| `-d`, `--dimension N` | the number of elements of a vector; needed with `-v` and for no records, and otherwise checked against the first record |
| `-m`, `--measure NAME` | how vectors are compared: `cosine`, which is the default, `l2` or `dot` |

A line of the records is an object with these members and no other:

| Member | Is |
|---|---|
| `name` | a string of 1 to 65535 bytes, the name of the record; names need not be distinct |
| `vector` | an array of numbers; every record has it, or none has it and `-v` gives the vectors |
| `fields` | an object, if it is there: a member that is a string is a text, one that is a number without a fraction or an exponent and within 64 bits signed is an integer, another number is a real number |
| `data` | a string, if it is there: what a search gives back with the record |

For the measure `cosine` each vector is divided by its length before it
is stored, and a vector of the length 0 is refused; for `l2` and `dot`
a vector is stored as it is given. An element that is not finite, or
that binary32 cannot hold, is refused.

It prints one line:

```
{"records":1200,"dimension":768,"measure":"cosine","bytes":3781120}
```

An input that is not valid ends the command with 3 and says the line of
the records or the record that is wrong; nothing is written to `FILE`.

## check

`aildb check FILE` reads every byte of an index that is in use and
checks all that [format.md](format.md#validation) lists. For a file it
accepts it prints one line:

```
{"version":1,"dimension":768,"measure":"cosine","records":1200,"removed":40,"segments":2,"sequence":3,"bytes":3904512,"tail":0,"sections":{"config":212}}
```

| Field | Is |
|---|---|
| `version` | the version of the format |
| `dimension` | the number of elements of a vector |
| `measure` | `cosine`, `l2` or `dot` |
| `records` | the records of the index |
| `removed` | the records that are in its segments and were taken out; `compact` frees their bytes |
| `segments` | the segments of the root in use |
| `sequence` | how many times the file was published to |
| `bytes` | where the root in use ends |
| `tail` | the bytes of the file after that, which a writer that was interrupted left; they are no fault |
| `sections` | the name of each section of the root and the length of its bytes |

For a file it does not accept it ends with 3 and says the first thing
that is wrong, and with 4 for a file it cannot read.

## compact

`aildb compact FILE` writes the index again as a file of one segment,
without the records that were taken out, without the roots and
segments that are no longer in use and without a tail, and puts it in
the place of the old file. The records keep their order and the
sections their bytes; the sequence of the new file is 1. It prints:

```
{"records":1200,"bytes_before":3904512,"bytes_after":3781120}
```

The old file is checked first as `check` checks it, and a file that is
not valid is left as it is, with status 3. The new file takes the name
in one step: a reader sees the old index or the new one
([durability.md](durability.md#a-new-file)). Every record that is kept
is held in memory while the new file is written.
