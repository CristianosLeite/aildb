# TODO

Work remaining after version 1. Completed steps and items are in
`BACKLOG.md`. Version 1 was stated in `REQUIREMENTS.md`, which left the
repository on 2026-11-21 (its last form is at commit `ddc2b4d`). Its four
acceptance checks are met. `BACKLOG.md` quotes the first and fourth under
their steps. The decisions behind the steps are in
`.agents/knowledge/architecture/`, and the questions still to be
decided in `.agents/knowledge/status/open-items.md`.

An item is a checkbox under the section of its step. One item is one
commit, with its tests and its documents. When it is completed it is moved
to `BACKLOG.md`, under the same section. A step of which nothing is left
has no section here: the steps 0 to 10, 12, 14, 15 and 17 are in
`BACKLOG.md` alone.

## 11. Release

Versions 0.1.0, 0.1.1, 0.1.2, 0.2.0, 0.2.1, 0.2.2 and 0.2.3 are tagged,
and each
release has its archive, those since 0.2.0 one for Windows too
(`BACKLOG.md`). The
release of `v0.1.0` is a draft: to publish it is the user's.

## 13. The measurements in a repository of their own

The programs are in the repository
[aildb-bench](https://github.com/CristianosLeite/aildb-bench) (`BACKLOG.md`).

- [ ] The measurements of filters, of a process that stays and of
  1,000,000 records are made, and made again on 2026-11-30 for aildb
  0.2.1 on a machine that was left alone (`BACKLOG.md`; the figures
  are in `docs/performance.md` of aildb-bench). Left: state a latency
  target, and decide with it and those figures whether to prototype a
  parallel scan; the measurements were made with no latency target
  and with nothing changed in the engine. A snapshot with groups and an
  approximate search of it are written since 2026-12-01
  (`BACKLOG.md`), and their items are below.
- [ ] The measurements of a snapshot with groups, in aildb-bench:
  `build -g` and `check` against those without groups, a search
  without `-a` and with it, warm and cold, and for `-a` how many of
  the records of the exact result it prints. Its generator draws
  vectors that have no groups in them, of which a tree leaves nothing
  out; it needs vectors that lie about centres, and queries near them
  and far from them. The figures in `BACKLOG.md` are of a program
  that is in no repository.
- [ ] How many records `search -a` finds on the corpora of
  `make eval`, for the sizes of a group and the numbers of groups
  that are worth it, before `-a` is recommended for anything. On the
  3,266 records of the corpus `ail` an exact search left no group
  out, and the figures of `-a` in `BACKLOG.md` are of ten queries.
- [ ] Groups in the index of a directory: `aildb index` writes its
  snapshot without them, so `search --text` and `aildb-mcp -d` score
  every record. It has its records in the order of their languages
  ([index.md](index.md)), and the groups of `build -g` are another
  order, so the two are to be weighed, or the groups made within a
  language.
- [ ] `build -g` in less memory and time. It holds every vector in
  memory beside the mapping of its input, and it reads the vectors
  about eighteen times for each level of the tree, on one thread:
  the two means could be taken of a sample of a large node, and the
  nodes of a level cut on several threads.
- [ ] The measurement of a language filter on records in the order of
  their languages, in aildb-bench: its generator gives every fourth
  record the language `markdown`, the order that made a cold search
  with the filter slower than one without (`BACKLOG.md`), and `aildb
  index` writes no such snapshot any more. The figures of the two
  orders in `BACKLOG.md` are of one run by hand, with a snapshot put
  in order by a script that is in no repository.
- [ ] A filter by a prefix of the path reads one run of the snapshot
  for each language now, where it read one. Not measured.

A proof of concept of 2026-11-29, in the AIL repository's session and
not kept, searched 3,000,000 vectors of 14 dimensions for the five
nearest by Euclidean distance. The items below are not planned yet.

- [ ] Vectors kept as integers of 8 or 16 bits for the scan, with the
  score of the best computed again from binary32. The proof of
  concept kept 16 bits a coordinate, 96 MB with its tree against 270
  MB, and its distances were exact since its data had four decimal
  places; embeddings have no such grid, so the loss is to be measured
  with `make eval`. The gain would be in the cold search, where the
  process waits for the file (65 of 182 ms at 100,000 records,
  [performance.md](performance.md)).
- [ ] The Euclidean distance as a measure of an index. The two
  dimensions added in that proof of concept are a way round that the
  groups of `build -g` do not help: the query then lies far from
  every vector, on the other side of the sphere from where its
  nearest are near, and the bound of a mean and a radius leaves no
  group out, so a search of those vectors is as slow with groups as
  without (`BACKLOG.md`). A k-d tree with a box for each node,
  leaves of 64 points, took 13 microseconds at the median and 98 at
  the 99th percentile there. What that use needs is the distance
  itself as the score of a snapshot, vectors that are stored as they
  are given, and a bound of a box for it.

## 16. MCP server for coding agents

The server is written (`BACKLOG.md`, [mcp.md](mcp.md)).

- [ ] If the measurements of aildb-bench justify keeping a mapping open,
  an AIL worker on `src/lib/search.aiw` in place of a command a query,
  with a test of its reload across atomic replacements.
  A proof of concept of 2026-11-29 had such a process: one thread
  that sleeps in `epoll_wait` with the index mapped and answers over a
  socket of the Unix domain, 0.3 ms at the 99th percentile for a
  request and its search at 1,200 a second. Its sources were not
  kept; AIL's `docs/TODO.md` has what the library lacked for it.

## 18. A provider for searches

A provider is a process a request, so a search by text loads the model
before it embeds the one text of its query, and on a graphics card that
load is most of the search
([provider.md](provider.md#on-a-graphics-card-with-cuda)). The user asked
for a provider that serves searches (2026-11-26): the model stays
loaded between two of them. Step 17 has no daemon and no watcher of
files, and that stays so for the index: this is of the provider alone,
and whoever wants nothing running keeps `aildb-llama` as it is.

What it is was decided by the user on 2026-11-29 (`BACKLOG.md`,
`.agents/knowledge/architecture/provider-server.md`): an adapter that
asks `llama-server` of llama.cpp over HTTP, a server the user starts
and ends, and a search that finds none fails and says how one is
started.

- [ ] A search with `aildb-llama` on Windows that failed twice for no
  cause that was found (2026-11-29, while the server was checked):
  `aildb: d1: the provider ended with the status 1: aildb-llama: what
  the program printed has no embeddings`, each time the first search
  of that directory after an `aildb index` of another directory in
  the same run of a shell, with `llama-embedding` of `b12676` built
  with MinGW. Some 75 other searches of the same directory, with and
  without a server running, 45 of them one after another, all
  answered. To be found: what the program printed and what its file
  of the texts held then; the adapter says neither.
- [ ] `aildb-llama-server` on Linux and on a card with a real
  server, and a text longer than the model reads, which the server
  is sent as it is: what it answers was not tried.

## 19. The runtime of AIL, and Windows

The user wants aildb on the version 0.2.1 of AIL and on Windows (user,
2026-11-26). AIL 0.2 has a runtime, the statement `rt`, whose services
have the same names on x86-64 Linux and on x86-64 Windows, and a
compiler that writes executables of Windows; the statement `sys` is no
statement there, so a source with one is not compiled for Windows. The
first part is done: `Ailfile` asks for 0.2.1 and what the runtime has
is asked of it (`BACKLOG.md`). The decisions are in
`.agents/knowledge/architecture/runtime-and-windows.md`.

The runtime has every service that was missing since AIL 0.2.4 (user,
2026-11-28), and the command `ail` a target for Windows since AIL
0.2.5. `Ailfile` and `mcp/Ailfile` ask for AIL 0.2.7 since 2026-11-30
(`BACKLOG.md`). The
tests of AIL for Windows run on Windows itself since 2026-11-27, from
WSL 2 (`BACKLOG.md`). No source of `src/`, `adapters/` and `mcp/src/`
has a statement `sys` any more, the four programs are compiled for
Windows, and the version 0.2.0 has an archive for it (`BACKLOG.md`).
`ail test --target windows-x86_64` runs the tests since 2026-11-29,
37 of them with 25 in the list of those that are not for Windows
(`BACKLOG.md`, `make test-windows`).

In the AIL repository:

- [ ] The name of the file system a descriptor is open on, a service
  of the runtime, for a reader on Windows (user, 2026-11-28). A
  reader there reads the snapshot into memory (`BACKLOG.md`). It is
  to map it, as on Linux, on the pairs of a Windows and a file system
  where the test with two processes shows that a snapshot is
  replaced while a reader has it mapped, and to choose them by that
  name. Known: Windows 11 at build 26300 on NTFS lets it be, the
  first such pair; on the share that the file system of WSL is to a
  program of Windows the rename fails, and it stays read. Not asked:
  Wine, an older Windows, FAT and exFAT, ReFS, a share of another
  machine. `docs/performance.md` is to say what the reading costs,
  from a measurement on Windows.

Here, on that version of AIL, one commit each:

- [ ] The tests that are whole in `tests/windows-x86_64.skip` and
  have cases that Windows could run (`BACKLOG.md` has the list and
  what was converted): the allowed commands (`cli_index_trust`,
  `lib_trust`, `cli_index_path`), an index in a work tree of git
  (`cli_index`, `lib_tree`), `lib_below`, `adapter_llama` and
  `cli_index_cache`, each with its cases that need no link, mode or
  script written apart; and the tests of `mcp/` and of
  `example/consumer` for the target, the first of which needs its
  testbin `nofile`, a limit of descriptors, kept out of a build for
  Windows.
- [ ] `llama-embedding` given its texts on Windows without a file
  that has a name: it opens the path after `-f` and has no other way
  in (`BACKLOG.md`, the run of 2026-11-28), so that needs a path
  that is no file on a disk, a named pipe, which the runtime of AIL
  has no service for. Not asked for by anybody yet.
- [ ] The names of files on Windows as Windows keeps them: the
  runtime of AIL lists a directory in the code page of the process
  (`docs/runtime.md` of AIL), so `aildb index` there passes over a
  file whose name has a letter beyond ASCII, with a line, and does
  not find one whose name the code page cannot write, with no line
  ([usage.md](usage.md#on-windows), seen on 2026-11-29). It needs the
  runtime to read and to take names as UTF-8 there, a change in AIL;
  until then the documents say that an indexed directory has names
  of ASCII.
- [ ] A path of 260 bytes or more below an indexed directory on
  Windows ends the run with status 4 (`cannot list the files: path
  too long`, seen on 2026-11-29), where one file that cannot be read
  is passed over. Either the walk passes over what is below such a
  directory, with a line, or the runtime takes long paths; not
  decided.

## 20. Containers

The user asked for aildb in containers of podman (2026-11-30) and chose
three things, done (`BACKLOG.md`): the check of the archive of a
release run by podman, an image of the programs, and a `llama-server`
beside it in a pod. The image is not published to a registry: the user
was asked and did not choose it.

- [ ] Seen on the way, and nobody asked: the image is checked on no
  pull request (`make image-check` needs an image, whose build needs
  the network); nothing was tried on a system with SELinux, nor
  a card given by podman; and a search in a container of
  its own waits a second for the container, which a wrapper that keeps
  one running would spare.

## 21. A vector database of general use

aildb is to be a vector database of general use (2026-12-01): it
turns data into embeddings, stores them and gives them back for a
query, and the data are documents, image files and whatever else has
an embedding, not the files of a source repository alone. What is
written serves that first use. The items are in the order they are to
be taken, and none is begun; each is to be cut into items of one
commit when it is.

- [ ] An approximate search that can be relied on. A collection of
  general use has more records than a search of every one of them
  serves, and at 768 dimensions the tree of `build -g` leaves no
  group out, so the gain is that of `search -a`. Step 13 has the two
  items it starts with: its measurements in aildb-bench, and how many
  records it finds on the corpora of `make eval`. After them, the
  groups made better where it finds too few: more than two means at a
  cut, or groups that are not a tree.
- [ ] Groups in the index of a directory, the item of step 13, so that
  `search --text` and `aildb-mcp -d` use them.
- [ ] A record that is no place in a source file. A record is a path,
  two line numbers and a language, and the two filters are of those.
  An image or a document needs a name of the producer's choosing and
  fields of its own to filter by; what stays of the path, which is
  validated as one that does not leave a repository, is to be
  decided, and it is a version of the format.
- [ ] The data of a record given back. A snapshot has the vector of a
  record and where its source is, and a result names that place: the
  text or the file is read by whoever asked. To be decided: whether
  aildb keeps the data, in the snapshot or beside it, or keeps naming
  it.
- [ ] Providers for data that is no text. A request of the protocol
  has texts ([provider.md](provider.md)), and the chunker cuts files
  into lines or pages. An image is given to a provider as a file or
  as bytes, and a query in words is embedded by the same model, which
  the protocol is to say.
- [ ] A change of a large collection without writing all of it. A
  snapshot is written whole and replaced, and `aildb index` embeds
  only what changed but writes every vector again. At millions of
  records that is the whole file for one record. It touches what a
  snapshot is, a file that nothing changes, and
  [durability.md](durability.md).
- [ ] Other measures than the cosine: the Euclidean distance, the
  item of step 13, and the product of vectors that are not
  normalized. Embeddings of text and of images are compared by the
  cosine, so this serves vectors that are no embeddings, and is last.
