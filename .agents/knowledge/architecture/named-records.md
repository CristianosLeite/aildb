---
title: Records of a name and fields, version 3 of the format
last-verified: 2026-12-01
sources: [docs/format.md, docs/usage.md, docs/library.md, src/lib/text.aiw, src/lib/meta.aiw, src/lib/snap.aiw, src/lib/pack.aiw, src/lib/search.aiw, src/main.aiw, tests/snap_named.aiw, tests/cli_named.aiw, tests/lib_meta_named.aiw, tests/lib/mk.aiw]
status: current
---
# Records of a name and fields, version 3 of the format

**Summary.** Since 2026-12-01 `build -n RECORDS` writes a snapshot of
version 3, whose records are a name and fields of a key and a value
each, for data that is no place in a source file: documents, images,
rows. `search` prints the name and the fields of a result and filters
by a field with `-f KEY=VALUE`. The versions 1 and 2, what writes them
and what is printed of them are as they were. It is the first item of
step 21 of `docs/TODO.md` that changes the format.

## Decisions

All of 2026-12-01, and all waiting for review.

- **A version of its own, and not fields added to version 1.** A
  record of version 1 is 24 bytes of a path, a language and two
  lines, and a reader checks the path as one that stays in a
  repository. A record that is no file has none of the four, so
  version 3 has another record, 16 bytes, and a reader of the
  versions before refuses it by its version. Nothing that exists
  changes: `build -m` writes what it wrote.
- **The name is no path.** It is a string of 1 to 4095 bytes and the
  check of a path (`textinside`) is not made of it: `../a` is a name.
  Two records may have the same name, as two records of version 1
  have the same path. That is what stays of the path in version 3;
  a producer that wants one writes it as the name or as a field.
- **Fields are one run of bytes**, `key=value` with a tab between
  two, the bytes of the line that `build -n` was given after the
  name. A record names it by an offset and a length, as a string, so
  the run of the record before is shared when it is the same, and a
  search asks a run once for the records that follow each other with
  it. Rejected: a table of fields with an offset and a length for
  each key and each value, 16 bytes a field and the strings, which
  is more to validate and to write for a filter that reads a few
  tens of bytes; and JSON in the snapshot, which needs a parser in
  the reader of every query.
- **No key twice, at most 64 fields, 4095 bytes.** A reader checks
  it, comparing each key with those before it, which the 64 bound.
  The order of the fields is the producer's and is the order they
  are printed in; they are not sorted, so `build` writes the bytes
  it was given. The limits keep a line of a result below 18000
  bytes.
- **A value is text, and a filter is equality.** `-f KEY=VALUE`
  compares bytes; a record without the key does not pass. Numbers
  and ranges are not in it; they are left in `docs/TODO.md`.
- **One version with or without a tree.** Version 2 is version 1
  with a tree, and a third and fourth version for records with and
  without one would have been two more. The number of nodes at 104
  is 0 for a snapshot of version 3 without a tree, and then the
  layout is that of version 1.
- **An option of its own for the input, `-n`.** The two forms of a
  line could be told apart, a second field that is a number and no
  `=`, but a file of one form with a line of the other would then be
  taken where it is a mistake. `-m` and `-n` together are wrong
  usage.
- **`-p` and `-l` keep a meaning.** In version 3 `-p` is a prefix of
  the name and `-l X` is `-f language=X`, so a caller that filters by
  a language need not know the version. With `-l ''` that is the
  records whose field `language` is empty, not those without one,
  where in version 1 an empty language is no language.
- **`-f` in the versions before** takes `path`, `language`,
  `start_line` and `end_line`, the lines as decimal numbers, so that
  one way to filter serves every snapshot.
- **A result of version 3 is `name` and `fields`**, and one of the
  versions before is `path`, `start_line` and `end_line` as it was.
  Rejected: `name` and `fields` printed for every version, which
  changes every line that a caller of 0.2.3 reads.
- **`aildb index` writes the versions 1 and 2 still.** Its records
  are places in files, and its manifest, its kept vectors and
  `aildb-mcp` are made for them. Whether it writes version 3 is
  decided with the providers of data that is no text, when a record
  of it may be an image.

## After the review of `04f7ea9`

2026-12-01, three findings, one commit each.

- **`aildb-mcp -s` refuses a snapshot of version 3.** It took one,
  since `aildb check` accepted it, and gave hits of `name` and
  `fields` under a schema that requires `path` and the two lines.
  The line of `check` and of `build` now has `"named":true` for
  version 3, by which the server ends at its start with status 3;
  the server reads no file of the engine, so the command had to say
  it. A snapshot may take the place of another after the start, so a
  call also fails, as an error of the tool, when a hit has no
  `path`. A search of such a snapshot that finds nothing is an
  empty result, which the schema allows. Rejected: the version read
  from the header by the server, a second reader of the format.
- **`searchnear` keeps its nine arguments.** It had got two more for
  the filters of fields, and a program that called it as
  `docs/library.md` had it no longer compiled (`wrong argument count
  searchnear`). The filters are the two last arguments of a new
  function, `searchby`, and `searchnear` calls it with none;
  `tests/cli_groups.aiw` calls it with nine again.
- **The entry of `-g` in `docs/usage.md` says both versions.** It
  said version 2 for every snapshot with groups, and `build -n -g`
  writes version 3, which a reader of version 2 refuses.

## After the second review, of `6d59623`

2026-12-01, one finding, one commit.

- **The first line of a search says `"named":true`**, as the line
  of `check` does. The server looked for a hit without `path`, so a
  search of a snapshot of version 3 that found no record, an empty
  one or a filter that took none, was a result without an error,
  where `docs/mcp.md` says an error. The server now reads the mark
  from the first line, which is of the file the command opened, and
  no longer looks at the hits for it.

## What is not known

- Whether a filter by a field that few records have is to leave
  groups out. A filter takes records out of the groups that are
  scored, as `-p` and `-l` do, so `-a` with a filter may print fewer
  results than there are (`tests/cli_named.aiw` has such a search
  that prints none).
- What a search costs when every record has other fields, so that no
  run is shared: nothing measures it.
