# The index of a directory

`aildb index` makes the index of a directory from the files that are in
it, and keeps it in the directory itself. Nothing runs between two
commands: no service, no watcher of the filesystem. The index is as new as
the last command that looked. [usage.md](usage.md#index) has the options,
the line that is printed and the statuses, and [provider.md](provider.md)
the embedding provider that gives the vectors.

```
aildb index ~/src/project -i nomic-embed-text -d 768 \
    -s 'document_prefix=search_document: ' -s 'query_prefix=search_query: ' \
    -- aildb-llama -m ~/models/nomic-embed-text-v1.5.f16.gguf
aildb index ~/src/project
```

The first line is given once, the second whenever the index is to be made
again.

## What is in `.aildb`

Everything of the index of `DIRECTORY` is in `DIRECTORY/.aildb/`, which the
command makes:

| File | Is |
|---|---|
| `index` | the snapshot ([format.md](format.md)): what `aildb search` and `aildb check` are given, and any program that reads a snapshot |
| `index.lock` | the lock of a run, empty, never removed |
| `config` | the configuration of the provider ([provider.md](provider.md#the-configuration-of-an-index)) |
| `config.new` | there only while a change of the configuration is not ended: the configuration that the snapshot being published is of ([below](#runs-that-fail-overlap-or-are-killed)) |
| `manifest` | of which files the snapshot was made, and the chunks of each ([below](#the-manifest)) |
| `scratch/` | on Windows only: the files of the requests to the provider while they are asked, the texts of one request and the lock of the process that asks, for a provider that gives the texts to a program by a path. The directory and its files are the user's alone, whatever the rights of `.aildb`, and a directory that was there and that somebody else may change is not used. aildb removes the files when a request is over, and the next request those of a run that was killed ([provider.md](provider.md#the-file-of-a-request)) |
| `cache/` | the vectors that are kept, in one file named by the identity of the configuration ([below](#the-vectors-that-are-kept)) |
| `.gitignore` | one line, `*`, so that git ignores the directory and everything in it: an index does not make a work tree dirty, and is not committed by `git add .` |

The directory moves with the tree it is in and is removed with it. To
start over, remove it. `manifest` and `cache/` may be removed alone at any
time: what they save is work, and a run makes them again. `.gitignore` is written when it is not there and
left alone when it is, so a line taken out of it stays out.

**The directory is the command's own, and nothing in it is a link.** A
directory that came from somebody else, a checkout, can have a `.aildb`
in it, and a symbolic link at that name or at the name of a file in it
would lead what an index writes to another place, with your rights. So
`.aildb` is opened from the indexed directory with no link followed at
its name and kept open, and every file of the index is reached through
that descriptor (a path in `/proc/self/fd` on Linux; on Windows the
path of the directory, which Windows does not let be removed or renamed
while it is open); before anything is written
or read, each name in it is looked at. The directory `cache` is opened
the same way, from `.aildb` with no link followed, when it is looked at
or made, and kept open until the command ends: the file of kept vectors
is read, written and removed through that descriptor, so a process that
puts a link at the name `cache` while a run goes on changes nothing of
where the run writes. What is there is to be regular
files, a directory `cache` with regular files in it, and a directory
`scratch`, whose files come and go while a provider is asked and are
looked at by the command that asks. A name that is gone when it is
asked what it is, a file that another command just removed or gave
its last name, is no error. Anything else,
a symbolic link, a directory at the name of a file, a pipe, ends `aildb
index` and `aildb search --text` with status 4 and a line that names it,
with nothing written and the provider not asked:

```
aildb: d/.aildb/config.new: not a file of an index: a symbolic link, or something else that an index does not make, is at this name, and nothing was written; remove it
```

The files that take the place of another when they are whole
(`config.new`, `manifest.new`, the new file of kept vectors, the
temporary file of the snapshot) are made new, with whatever is at their
name removed first and never opened, and the lock, `.gitignore` and the
file of kept vectors are opened with no link followed. The look at the
names and the writing are two moments, and both go through the two open
directories: a name that another process changes between them leads to
no other directory, and a link that it puts at the name of a file is not
written through, because that file is made new or opened with no link
followed. The
indexed directory itself is opened by the name you give it, through
whatever links that has. A Linux without `/proc` has no index of a
directory.

## Which files are taken

- **In a work tree of git**: the files git knows and the files it does
  not ignore, which is what `git ls-files --cached --others
  --exclude-standard` prints for the directory. A new file that was never
  added is taken; a file that `.gitignore`, `.git/info/exclude` or the
  user's own exclude file names is not. The rules are git's, asked of
  git, not written again here. `DIRECTORY` may be a directory inside a
  work tree; then the files are those below it.
- **Anywhere else**: every file below the directory, hidden ones too. A
  directory is in a work tree if `git -C DIRECTORY rev-parse
  --is-inside-work-tree` says so; where git is not installed or says
  nothing good, it is not.
- **Never**: anything in a directory named `.aildb` or `.git`, at any
  depth.
- **Regular files only.** A symbolic link is neither followed nor taken,
  whether it leads to a file or to a directory, in the tree or out of it;
  a file that the link leads to is taken where it is, if it is in the
  tree. A pipe, a socket and a device are not taken. A file that git
  knows and that is no longer on disk is not taken.
- **No link on the way to a file either.** Git names a file it knows by
  the path it had, and a directory of that path may since have become a
  symbolic link, to anywhere. So a path is not handed to the kernel
  whole: each part is opened from the one before it, from the indexed
  directory on, and a part that is a link ends it
  (`src/lib/below.aiw`). Such a file is not taken, as one that is gone
  is not. The file that is read is opened the same way and is the one
  the kernel then says is a regular file, so a file that is replaced by
  a link or a pipe between the listing and the reading is not read
  through. The indexed directory itself may be named through links.
- **The bytes are those on disk** when the command reads the file: an
  edit that is not committed, and not even saved to git's index, is what
  is indexed.

The files are taken in the order of the bytes of their paths, and each is
cut as [example.md](example.md#chunks) says for a file without `-c`: a text
file by its lines, with the language its path names, a PDF file page by
page, and a file that is neither passed over, with a line on standard
error if its name says it should be text.

The records of the snapshot are in the order of their languages, not of
the paths: the records of one language are together, the languages in
the order of the bytes of their names and the records of each in the
order of the paths and the lines. A search with a language filter
(`-l`) scores the records of that language alone, and with this order
the vectors it scores are one run of the file, one after another.
That is all the order promises. A search still reads the header, the
strings and every record of the snapshot, whatever it is asked for.

What it spares of reading from a drive is not promised and depends
on the files and on the system. On Linux, where a snapshot is mapped,
the kernel reads the pages around each page that is touched, beyond
the run too; with the records of the languages mixed and one of four
taken, that was the whole file, and with them in order about the
part of the language ([BACKLOG.md](BACKLOG.md), step 13, has that
measurement). A language that few records have, far from each other,
had no such cost before either. On Windows a reader reads the whole
snapshot into memory before it searches
([durability.md](durability.md#on-windows)), so the order spares it
no reading there. Results with the same score come in the order of the
snapshot ([usage.md](usage.md)), so in that of the languages first.
The manifest keeps the order of the paths. `build` writes the records
in the order of its metadata, as it did, so a snapshot made with it
has the order its maker chose.

With `-g RECORDS` (2026-12-01), which the configuration keeps as its
line `groups`, the snapshot is one of version 2
([format.md](format.md#version-2-a-tree-of-groups)): the records are
cut into groups of at most so many, as `build -g` cuts them
([usage.md](usage.md)), but no group has records of two languages.
The languages stay in their order and the records of each one after
the other; within a language the records are in the order of the
groups and no longer of the paths. A search then leaves out the
groups that cannot hold a result, and `search --text -a` scores a
limited number of them. The number is no part of the identity of the
configuration, so no vector is asked for when it changes; it is a
part of the state, so the snapshot is written again.

On Windows a path of 260 bytes or more below the directory ends the
run, and a file whose name is not ASCII is not in the index, with a
line or without one ([usage.md](usage.md#on-windows)).

## The revision

A snapshot can name a source revision ([format.md](format.md)). `index`
records one only when it says what was indexed: the name of the commit
`HEAD`, if the directory is in a work tree of git, `git status --porcelain
-- .` prints nothing for it (no file changed, added, removed or unknown to
git below the directory), and no file has other line ends on disk than in
git (`git ls-files --eol`). In every other case the snapshot names no
revision, and `source_revision` is `null`: the index is of a tree that no
commit is.

What a filter of git other than the one for line ends does to a file on
its way to disk (`ident`, a filter of Git LFS) is not seen: such a tree is
clean to git and its files are not the bytes of the commit.

For an index that is to be made again from a revision, byte for byte,
whatever is on disk, `make index` and `tools/index.sh` stay as they are
([mcp.md](mcp.md)): they take the files out of git at a revision.

## What a run does

A run makes the snapshot what the files are now, and does as little for it
as it can: a file that did not change is not read, a text whose vector is
kept is not sent to the provider, and if nothing of what the snapshot is
made of changed, no snapshot is written.

1. The directory `.aildb` is made, and the lock of `index.lock` taken; a
   run that finds it held ends with status 5. A temporary file that a
   killed run left is removed.
2. The configuration is that of the options, or the file is read. Its identity
   ([provider.md](provider.md#the-identity-of-a-configuration)) names the
   file of kept vectors, which is read.
3. The manifest is read. It counts only if it has the identity of the
   configuration and the size and the two sums of the snapshot that is
   there; else the run goes on as if there were none.
4. The files are listed. For each, the filesystem is asked for its size
   and its two times, without opening it:
   - **the same as in the manifest**, and changed before the run that
     wrote the manifest began: the file is not read. Its chunks are those
     of the manifest.
   - **anything else**: the file is read and the SHA-256 of its bytes is
     compared with the manifest. If it is the same, the file was only
     touched, and its chunks are those of the manifest. If not, or if the
     manifest has no such path, the file is cut again.
   A file that was changed while the run of the manifest was going, or
   after it began, is read once more by the next run: its times may be
   those of bytes that were not the ones indexed.
5. Each chunk has a key (below). The provider is asked for the vectors of
   the keys that are not kept, each text once, `batch` texts a request
   ([provider.md](provider.md#how-a-provider-is-run)), and what it gives
   is added to the file of kept vectors before the next request.
6. If the paths, the lines, the languages and the keys of all chunks, the
   identity and the revision are those of the manifest, the snapshot is
   left as it is; the manifest is written again if a file was touched.
   Else a whole snapshot is written to a temporary file beside `index`,
   flushed, read back, renamed to `index`, and the directory flushed, as
   `build` does it ([durability.md](durability.md)); then the manifest is
   written, to `manifest.new`, which is renamed. A configuration of the
   options is written here, to `config.new`, which is renamed to
   `config`: after the snapshot has its name and before `manifest.new`
   is renamed, or when the snapshot is left as it is.
7. The vectors that no chunk of this run used are taken out of the file
   of kept vectors, and the files of other identities are removed.

The line that is printed says what the run did: `embedded` is the number
of texts the provider was asked for, and `published` whether a snapshot
was given the name `index`. It is `false` too for a run that made a
snapshot of the size and the two sums of the one that is there, when
that one is whole: it is read once and checked as `aildb check` checks
it, the file of the run is removed, and the snapshot that is there
stays the file it is. One that was damaged, in its records, its tree
or its vectors, has those numbers still, in its header; it fails that
check and the file of the run takes its place.

A snapshot of a version that wrote the records in the order of the
paths, 0.2.2 and before, has another state than this version computes
for the same files: the first run writes it again, in the order of the
languages, from the vectors that are kept, and asks the provider for
nothing.

- **A file that was moved or copied asks for nothing**: the key of a
  chunk has neither its path nor its lines, so the records get the new
  path and the vectors that are kept.
- **An edit of one file asks for its changed chunks**: the file is cut
  again, and the chunks whose text is the same have their vectors.
- **Another model, revision, dimension or setting is another identity**,
  and so is another argument of the command of the provider after its
  program: the manifest does not count and no kept vector is used, so
  every text is asked for again, and the vectors of the old identity are
  removed when the run has published. The program of the command, the
  time and the number of texts of a request are no part of the identity.
- **A directory with no file that can be cut** gives a snapshot of no
  records, which is valid; so does the removal of the last file.
- **A file that is passed over** has its line on standard error when it
  is read, not in every run: the manifest remembers that it gave nothing.

## Searching by text

`aildb search DIRECTORY --text QUERY -k LIMIT` ([usage.md](usage.md#search---text))
is the search of a directory: it makes the index what the files are now,
asks the provider of the index for the vector of the query, and ranks.
Nothing has to be run before it but the first `aildb index`, which names
the provider.

First, a search that finds what a run left half done, `config.new` or
`manifest.new`, ends it under the lock
([below](#runs-that-fail-overlap-or-are-killed)), so that the
configuration it then reads is the one of the snapshot.

Whether the index is up to date is found without reading a file and
without the lock: the manifest must be of the configuration and of the
snapshot that is there, and must have every file of the directory with the
size and the two times it has now, older than the run that wrote the
manifest, and no file besides. Then the search maps the snapshot and asks
the provider for the query alone. The listing is the one of a run, so in a
work tree it is two commands of git.

If it is not up to date, the search takes the lock and does what a run of
`aildb index` does, and then searches the snapshot that run left. If
another run holds the lock, it waits for it, looking every 50 ms, for the
time `-w` gives or the time of a request of the provider, and then looks
at the files itself; a run that is still going after that is status 5.
Waiting is what makes a search after an edit see the edit, and a first
search has no older snapshot to fall back on. With the lock it reads the
configuration again and looks once more whether the index is up to date:
the run it waited for may have changed the provider, and has usually made
the snapshot what the files are, so that nothing is left to do but the
query, which is asked of the provider the configuration names then.

- **The revision is not asked of git for an index that is up to date.**
  A snapshot whose files did not change still has the revision it was
  given, or none: a commit of files that were indexed uncommitted does
  not give the snapshot its revision until `aildb index` runs, which
  always asks.
- **A search may write**: the snapshot, the manifest and the kept
  vectors, when the files changed. A directory that cannot be written is
  status 4 once its index is out of date.

## The manifest

`.aildb/manifest` is text. Five lines say of what it is the manifest, and
then each file has a line, followed by a line for each of its chunks:

```
aildb-manifest	1
identity	cee84538ae28a1e6746107edc55553f25ad7e03d2792a177ee9e1fdc986f6a35
snapshot	4156	1653381763	2804466236
started	1795536000123456789
state	6a09e667f3bcc908bb67ae8584caa73b3c6ef372fe94f82ba54ff53a5f1d36f1
file	a.md	30	1795535999000000000	1795535999000000000	8f434346648f6b96df89dda901c5176b10a6d83961dd3c1ac88b59b2dc327aa4	0	2
1	2	markdown	e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855
4	5	markdown	ca978112ca1bbdcafac231b39a23dc4da786eff8147c4e72b9807785afee48bb
```

| Line | Has |
|---|---|
| `identity` | the identity of the configuration whose vectors the snapshot has |
| `snapshot` | the size of the snapshot in bytes, the CRC-32 of its header and metadata and that of its vectors, as its header has them ([format.md](format.md)) |
| `started` | when the run that wrote the manifest began, in nanoseconds since 1970 |
| `state` | the SHA-256 of what the snapshot is made of: for each file its path and the lines of its chunks, then the identity, the revision, and since the records are in the order of their languages a line feed and the word `languages`, and for a snapshot with groups a line feed, the word `groups`, a blank and the number of the configuration |
| `file` | a path, the size of the file, the nanoseconds of its last change of contents and of its last change of anything, the SHA-256 of its bytes or `-` for a file of more bytes than are ever read, 0 or the reason why it gave no chunk, and the number of its chunks |
| a chunk | its first line, its last line, its language and its key |

The numbers and digits above are an example of the layout, not of a run.
A path that `build` would not take, with a control byte in it, has no
line: it is passed over by every run.

A run believes a manifest only when its line `snapshot` is the snapshot
that is there. The manifest of a new snapshot is written to
`manifest.new` when the snapshot is whole in its temporary file, before
it has its name, and gets the name `manifest` after. So a run that ends
between the two, killed, has left what says that its snapshot was
published: the next run that takes the lock gives `manifest.new` its
name and publishes nothing. A `manifest.new` of a snapshot that never
got its name is removed. If no manifest is of the snapshot, a file that
was lost, the next run looks at every file again; it still has the kept
vectors, and asks the provider for nothing it got before.

## The vectors that are kept

`.aildb/cache/` has one file, named by the 64 digits of the identity of
the configuration. It begins with `AILDBVEC`, the number 1 and the
dimension, 16 bytes, and then has a record for each vector: a key of 32
bytes, the vector as the provider gave it, binary32, not divided by its
norm, and the CRC-32 of the two.

The **key** of a chunk is the SHA-256 of the identity, the word
`documents` with a line feed, and the text of the chunk as the chunker
writes it, a string of JSON. It is the exact input of the embedding: two
chunks with the same text have one vector wherever they stand, and a
vector of another identity has another key and another file.

The file may be lost, and is read as far as it is good: a record that is
cut short or does not have its sum ends it, and what follows is written
over. A file that is no such file, or of another dimension, is begun
again. Records are added at the end as the provider answers, so a run that
is stopped keeps what it got; the file is written anew, without the
vectors that no chunk used, when a run ends that had such.

## Runs that fail, overlap or are killed

- **A system that does not say the time** ends the run with status 4
  and a line that says so, before the run does anything: the time a
  run begins at is in the manifest, and a later run compares the
  times of the files with it. The snapshot, its manifest and the
  vectors that are kept stay as they were, and the provider is not
  asked.
- **A provider that fails** ends the run with status 7. `index` and
  `manifest` are as they were; the vectors of the requests before the
  failing one are kept, and the next run asks for the rest.
- **Two runs of one directory**: the second finds the lock held and ends
  with status 5 at once, having changed nothing. Runs of two directories
  do not meet.
- **A run that is killed** leaves, before the rename, the snapshot and
  the manifest that were there, with a temporary file and perhaps a
  `manifest.new` that the next run with the lock removes; that run
  publishes a snapshot of the files as they are then. After the rename it
  leaves the new snapshot with its manifest in `manifest.new`, which the
  next run with the lock gives its name: nothing is published again, and
  the snapshot stays the file it is.
- **A configuration and its snapshot change together.** Options that
  name another provider are a configuration that is not `config` until a
  snapshot of it has its name. When the provider has answered for every
  text, the configuration is written whole to `config.new`, and the
  command is noted as allowed; then the snapshot is written and its
  manifest, to `manifest.new`; then the snapshot gets its name; then
  `config.new` and `manifest.new` get theirs, in that order. A
  snapshot that would have the bytes of the one that is there, by its
  size and its two sums, and that is whole, is not published: its file
  is removed with
  no `manifest.new` written, `config.new` gets its name, and the
  manifest is written after. So a `manifest.new` beside `config.new`
  is of a snapshot that was not there, or not whole, when it was
  written, and it counts for the next run only if the snapshot that is
  there is whole too, which that run checks: the sums of a header
  alone are those of a damaged file as well. While
  `config.new` waits, `manifest.new` is what says whether its snapshot
  was published: it has the size and the sums of that snapshot. The
  file named `manifest` does not say it, since it may name the same
  provider and be of a run before, when the options changed the
  records of a group alone. So:
  - a provider that fails, and a configuration or a manifest that cannot
    be written, end the run before anything is published: `config` and
    `index` are what they were, and a search by text goes on with the
    old provider. The vectors that the new one gave are kept, and the
    same options given again ask for the rest;
  - a run that ends after the snapshot has its name and before the last
    rename, killed or because a rename failed, leaves the new snapshot,
    `manifest.new`, and either the old `config` with `config.new` or
    the new `config`. The next run that takes the lock, a search by
    text among them, ends what was begun: a `manifest.new` that is of
    the snapshot which is there says that the snapshot was published,
    so `config.new` takes the name `config` if that manifest names its
    identity, and then `manifest.new` the name `manifest`. Nothing is
    embedded and nothing is published for it: the snapshot is the file
    the killed run published;
  - a run that ends before the snapshot has its name leaves
    `config.new`, perhaps `manifest.new` and the temporary file, with
    the old snapshot. No `manifest.new` is of the snapshot that is
    there, so the next run that takes the lock removes them: the index
    is what it was before the run, and the options are to be given
    again. That is so with the file `manifest` removed too, and for
    options that change the records of a group and give the snapshot
    that is there again: such a run has no rename, and it is ended
    only when `config.new` has its name.

  The versions up to 0.2.3 gave `manifest.new` its name before
  `config.new`, and one of them that ended between the two left a
  published snapshot, its manifest and `config.new`. That is still
  ended as it was: with no `manifest.new`, `config.new` takes its
  name if the manifest is of the snapshot that is there and names its
  identity, and that identity is not the one of `config`. With the
  same identity as `config` the manifest may be of the run before, and
  `config.new` is removed.

  A search by text that finds `config.new` or `manifest.new` does this
  before it looks at the configuration: it takes the lock if no run
  holds it, ends what was begun, gives the lock back, and only then
  reads `config`, checks that its command is allowed and runs it. So in
  the second case the provider that is asked is the one of the snapshot
  that is there, and a program of the old provider that is gone, or no
  longer allowed, does not end the search with status 2 while the
  configuration of the snapshot waits in `config.new`. If a run holds
  the lock, the two files are its own, and the search goes on with
  `config` as it is. The temporary file of a killed run stays until a
  run of index or a search that is not up to date takes the lock.

  `aildb check` of `.aildb/index` in the second case reports the new
  model while `config` still names the old one, until that next run.

## What was checked

`tests/cli_index.aiw` makes a work tree of git and indexes it with
`build/provider-fake`: the first index and its revision, the tree clean to
git after it, a new file and an edited one that are not committed, a
removal, an ignored path, a symbolic link, `.aildb` absent from the
records, the revision absent while the tree is changed and back after a
commit, options that replace the configuration, wrong usage, a
configuration that cannot be read, and three providers that fail, after
which `check` prints what it printed before. `tests/cli_index_plain.aiw`
does it in a directory that is in no work tree, with hidden files, links,
a pipe and a directory named `.git`; and `tests/cli_index.aiw` ends with
a directory of a file git knows that became a link to a directory
outside, whose file is not taken. `tests/lib_below.aiw` is the opening of
a path part by part. `tests/lib_tree.aiw` is the listing
and the revision alone, with line ends on disk that are not those of git.

`tests/cli_index_links.aiw` puts a symbolic link at `.aildb`, at each
file that is written in it, at `cache` and at a file in it, and a file
and a directory where the other is expected: each ends with status 4,
the provider is not asked, and the file and the directory outside that
the links lead to are as they were (before the fix the configuration
and the manifest were written into the file outside); a search by text
of a directory whose `.aildb` is a link to the index of another is
refused the same way. `tests/cli_index_cache.aiw` has a provider that,
when it is asked for vectors, moves `.aildb/cache` away and puts a link
to a directory outside at its name: the vectors of the run are in the
directory that was moved, the file of the directory outside is as it
was, and the next run refuses the link (before the fix the vectors were
written into the directory outside and its file was removed).

`tests/cli_index_refresh.aiw` counts what the provider is asked, from the
log of `build/provider-fake`: nothing for files that did not change, with
no file of `.aildb` written; nothing for a file that was touched, moved or
copied; one text for one edited section; nothing at all once the last file
is removed; every text for another setting, after which the vectors of the
old identity are gone; and after a provider that fails at its second
request, the snapshot that was there and, in the next run, the texts of
the second request alone. It then removes the kept vectors, the manifest
and the snapshot in turn. `tests/kill_index.aiw` kills a run of
`build/aildb-stops` before its snapshot has its name, before it publishes,
between the snapshot and its manifest and before the directory is flushed,
and runs a second `index` of the directory while the first is stopped.
`tests/lib_cache.aiw` and `tests/lib_manifest.aiw` are the two files alone.
`tests/cli_search_pending.aiw` kills a change of the provider between its
snapshot and its configuration, removes the program of the old provider,
and searches: the search ends the change first and asks the new provider.

`tests/cli_search_text.aiw` searches a directory by text from end to end:
the first search of a directory with a configuration and no snapshot asks
the provider for the documents and then for the query; the search after it
for the query alone; the search right after an edit that is not committed
for the one changed text and the query, and the edited file is the first
result; then a new and a removed file, the filters, the current directory,
wrong usage, a directory never indexed, a query that is not UTF-8, a
provider that fails for the query and for the documents. What a search
does beside a run of `index` is in three tests of their own since
2026-11-30, each a process, so that none is near the ten seconds a test
has: `tests/cli_search_text_wait.aiw` (an index held by a run that is
stopped, and a search that waits for a run which changes the provider),
`tests/cli_search_text_change.aiw` (a change of the provider that fails or
is killed before it publishes) and `tests/cli_search_text_killed.aiw` (one
killed after its snapshot is written). `tests/cli_index_groups_killed.aiw`
(2026-12-01) is a run that changes the records of a group alone, killed
before its snapshot is written, after the snapshot has its name and after
`config.new` has its own; one whose snapshot has the bytes of the one
that is there, killed at three places, with the manifest and without
it; and what a version of the other order left.
`tests/cli_index_damaged.aiw` is a snapshot with a byte of a record or of
a vector changed: the next run that makes it writes it again, and a run
killed before its rename is not taken for a published one.

On 2026-11-24, with the two indexes of the clones above, `aildb search .
--text "compute the CRC-32 of a run of bytes" -k 3` printed from both

```
{"rank":1,"score":0.826291,"score_bits":"3fea70fa2af74f23","path":"src/lib/crc.aiw","start_line":44,"end_line":82}
{"rank":2,"score":0.782079,"score_bits":"3fe906c996b4c515","path":"src/lib/crc.aiw","start_line":1,"end_line":10}
{"rank":3,"score":0.762721,"score_bits":"3fe86835304a5326","path":"tests/lib_crc.aiw","start_line":11,"end_line":50}
```

with the scores of the index made through `aildb-ollama`; those of the
one made through `aildb-llama` were 0.826321, 0.782175 and 0.762959 for
the same three records, the two programs running the same model file. A
function of four lines added to `src/lib/text.aiw` of the second clone,
not committed, was the first result of the next search for what its
comment says, at the lines 235 to 238, and that snapshot named no
revision.

On 2026-11-24, on an Intel Core i7-12700H with Linux 7.0.0, with the
command `ail` of AIL at `d9e069e`, a clone of this repository at `0abc708`
was indexed twice by `build/aildb` of the working tree, with
nomic-embed-text, 768 dimensions, and the two prefixes as settings: once
with `aildb-ollama` against Ollama 0.40.17, and once, in a second clone,
with `aildb-llama` and `llama-embedding` built from llama.cpp `b12676` on
the model file that Ollama keeps. Each printed

```
{"records":1015,"dimension":768,"model":"nomic-embed-text","source_revision":"0abc708d71aa47accfd3c48b54c2c9fd8d649e19","files":165,"embedded":1015}
```

and `aildb check` of the second printed the same records, dimension, model
and revision. The run with llama.cpp, which loads the model for each of
its 32 requests and computed on the processor, took many times as long as
the one with Ollama.
