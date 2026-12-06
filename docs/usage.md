# The command

`aildb` is one executable. This page is its commands, what each reads
and prints, and how it ends.

```
aildb check FILE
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
| `removed` | the records that are in its segments and were taken out |
| `segments` | the segments of the root in use |
| `sequence` | how many times the file was published to |
| `bytes` | where the root in use ends |
| `tail` | the bytes of the file after that, which a writer that was interrupted left; they are no fault |
| `sections` | the name of each section of the root and the length of its bytes |

For a file it does not accept it ends with 3 and says the first thing
that is wrong, and with 4 for a file it cannot read.
