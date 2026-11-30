# From nothing to a search in words

This page is the way from a machine that has nothing of aildb to a
directory that is searched in words, with the index following the files by
itself and a model that runs on the machine with no service. It is
written for x86-64 Linux; [the last part](#on-windows) is what is
another thing on x86-64 Windows. The commands are those of [usage.md](usage.md); what each
part is and why is in [index.md](index.md) and [provider.md](provider.md).

## 1. aildb

Take the archive of a [release](https://github.com/CristianosLeite/aildb/releases)
that has `aildb-llama` in it, 0.1.2 or later:

```
sha256sum -c aildb-<version>-x86_64-linux.tar.gz.sha256
tar -xzf aildb-<version>-x86_64-linux.tar.gz
export PATH=$PWD/aildb-<version>-x86_64-linux:$PATH
```

It has five static executables that need nothing installed: `aildb`, the
providers `aildb-llama`, `aildb-ollama` and, since the version 0.2.1,
`aildb-llama-server`, and `aildb-mcp`. They are put
where `PATH` finds them, or named by their whole paths below.

From the sources, with [AIL](https://github.com/CristianosLeite/ail)
0.2.5 or later installed: `ail build` in a clone makes `build/aildb`,
`build/aildb-llama` and `build/aildb-ollama`, and `ail build` in `mcp/`
makes `mcp/build/aildb-mcp`. The first build fetches the package
ail-extensions from the network.

Or with nothing installed but podman: [container.md](container.md) has
an image of the five programs, built from a clone, and how a directory
is given to it.

## 2. A model, once

aildb computes no embedding; a provider does
([provider.md](provider.md)). The one that needs no service is
`aildb-llama`, which runs a model file with
[llama.cpp](https://github.com/ggml-org/llama.cpp). It takes two things,
both got once:

- **`llama-embedding`**, a program of llama.cpp. The release archives of
  llama.cpp do not have it, so it is built from its sources:

  ```
  git clone https://github.com/ggml-org/llama.cpp
  cmake -S llama.cpp -B llama.cpp/build -DCMAKE_BUILD_TYPE=Release
  cmake --build llama.cpp/build --target llama-embedding -j
  export PATH=$PWD/llama.cpp/build/bin:$PATH
  ```

  With a card of NVIDIA and its CUDA Toolkit, `-DGGML_CUDA=ON` on the
  first of the two `cmake` lines builds a program that runs the model
  on the card, with nothing else to say to aildb
  ([provider.md](provider.md#on-a-graphics-card-with-cuda)). aildb
  itself has no such option: it computes no embedding.

- **A model file**, a GGUF of an embedding model, such as
  nomic-embed-text v1.5, of 768 dimensions. Whoever has Ollama has one
  already: the file under `~/.ollama/models/blobs/` that the manifest of
  the model names ([provider.md](provider.md#aildb-llama-a-model-file-run-by-llamacpp)).

Whoever runs Ollama anyway may use `aildb-ollama` in the place of
`aildb-llama -m FILE` below, and needs neither of the two.

## 3. Index a directory, once with its provider

```
aildb index ~/src/project -i nomic-embed-text -d 768 \
    -s 'document_prefix=search_document: ' -s 'query_prefix=search_query: ' \
    -x llama-embedding \
    -- aildb-llama -m ~/models/nomic-embed-text-v1.5.f16.gguf -x llama-embedding
```

`-i` is the name of the model and `-d` the elements of its vectors; the
two settings are what nomic-embed-text wants before a document and before
a query, and another model has others or none; after `--` is the command
of the provider. `-x llama-embedding` has aildb find that program now, in
your `PATH`, and give `aildb-llama` its path from the root in the place
of the name: the adapter itself looks for no program, so that every later
search, from whatever directory and with whatever `PATH`, runs the one
found here ([provider.md](provider.md#which-commands-are-run)). This is said once: it is written to
`~/src/project/.aildb/config`. The command prints a line when it is done:

```
{"records":181,"dimension":768,"model":"nomic-embed-text","source_revision":"c144bb1fa5aae10891e6389d94b5587c6d5eda17","files":12,"embedded":181,"published":true}
```

The first index embeds every chunk, which with a model on the processor is
the long part, and the part a graphics card shortens; `-b` gives the texts
of one run of the model, 32 without it.

## 4. Search it in words

```
aildb search ~/src/project --text "what happens when a build is interrupted" -k 5
```

```
{"source_revision":"c144bb1fa5aae10891e6389d94b5587c6d5eda17","model":"nomic-embed-text"}
{"rank":1,"score":0.736972,"score_bits":"3fe79545cb3807ff","path":"durability.md","start_line":43,"end_line":64}
{"rank":2,"score":0.701401,"score_bits":"3fe671e146a8d847","path":"durability.md","start_line":1,"end_line":7}
```

The paths are relative to the directory. `-p` keeps the paths that start
with a prefix and `-l` the records of a language.

## 5. Nothing to do after an edit

There is no step. A search looks at the files first, and if one changed,
was added or was removed, committed or not, it makes the index what the
files are before it searches: the changed files are cut again and the
provider is asked for the texts that are new. So the search that follows
an edit finds the edit, and a search with nothing changed costs one run of
the model, for the query.

`aildb index ~/src/project`, with no option, does the same without a
search, and prints what it did.

## Where things are

Everything of the index is in `~/src/project/.aildb/`
([index.md](index.md#what-is-in-aildb)): the snapshot `index`, the
configuration `config`, the `manifest` and the kept vectors in `cache/`.
Git ignores the directory by a file in it. Nothing runs between two
commands, and removing the directory removes the index.

One line is written outside it: `~/.config/aildb/trusted` (or under
`XDG_CONFIG_HOME`) notes that you named this command for this directory.
The command of a configuration is run only with that line
([provider.md](provider.md#which-commands-are-run)), so a directory that
came with a `.aildb/config` of its own, or one that you moved or copied,
is searched by text after you have given `aildb index` its options there
once. The line is of the program as it was found then, by its path from
the root, so a later search runs that program whatever its directory
and its `PATH` are.

## Another model

The options given again are the new configuration:

```
aildb index ~/src/project -i other-model -d 1024 -x llama-embedding \
    -- aildb-llama -m ~/models/other.gguf -x llama-embedding
```

The vectors of the old model are not used for the new one: every text is
embedded again, and the old vectors are removed when the new index is
published. The LLM that asks the questions is no part of any of this; it
can be changed without a word to aildb.

## A search that loads no model

`aildb-llama` loads the model for every search. If that is too long,
on a graphics card above all, have a `llama-server` of llama.cpp hold
the model and index the directory through `aildb-llama-server`, which
asks it ([provider.md](provider.md#aildb-llama-server-a-model-that-a-llama-server-holds-loaded)):

```
cmake --build llama.cpp/build --target llama-server -j
llama-server -m ~/models/nomic-embed-text-v1.5.f16.gguf --embedding --port 8080 -c 2048 -b 2048 -ub 2048
aildb index ~/src/project -i nomic-embed-text -d 768 -n llama-server \
    -s 'document_prefix=search_document: ' -s 'query_prefix=search_query: ' \
    -- aildb-llama-server
aildb search ~/src/project --text "what happens when a build is interrupted" -k 5
```

The server is yours to start and to end: aildb starts none, and a
search while none runs ends with the status 7 and a line that says how
one is started. It is another provider than `aildb-llama`, so a
directory that was indexed with that one is embedded again, once. On a
processor a search took about 0.7 seconds so against about 2.1
(2026-11-29, [provider.md](provider.md#aildb-llama-server-a-model-that-a-llama-server-holds-loaded)).
[container.md](container.md#a-search-in-words-with-a-llama-server-in-a-pod)
has the server and aildb as two containers of a pod of podman, with no
llama.cpp built on the host.

## A coding agent, if wanted

`aildb-mcp` is an adapter for a client of the Model Context Protocol
([mcp.md](mcp.md)); it runs the search above for each call. Whole paths,
since the client starts it from where it likes:

```
claude mcp add aildb -- /path/of/aildb-mcp -d /path/of/project -a /path/of/aildb
```

The provider needs nothing of the `PATH` the client gives its servers:
step 3 found `aildb-llama` and, with `-x llama-embedding`,
`llama-embedding` once, and the configuration has both by their paths
from the root.

## What was checked

`make dist` packs the executables, five with `aildb-llama-server` since the revision that has it, and `make dist-check` unpacks the
archive in a container of `debian:stable-slim` that has no AIL, no git
and no network, run by podman or, where there is none, by docker, and there indexes a directory of two files, searches it
by text, writes a third file and searches again, which finds it, makes
the same search through `aildb-mcp`, and starts the two providers. The
provider of that check is a script of four lines, since the container has
no model. On 2026-11-24 the archive of the commit `c144bb1` printed there
what `tools/dist-check.sh` expects.

On the same day, on an Intel Core i7-12700H with Linux 7.0.0, the four
executables of that archive, built by AIL at `d9e069e`, were unpacked and
put on `PATH`, with `llama-embedding` built from llama.cpp `b12676` and
the model file of nomic-embed-text that Ollama 0.40.17 keeps. The
directory `docs` of a clone of this repository was indexed by the command
of step 3, which printed the line shown there; the search of step 4
printed the lines shown there; a section of three lines added to
`usage.md` without a commit was the first result of the next search, at
its lines 321 to 323 and with no revision named; and `aildb index` after
it printed `"embedded":0,"published":false`. Steps 1 and 2 as they are
written, with an archive of a release and a model file that is
downloaded, were not run: no release has the archive yet.

On 2026-11-30 `make dist-check` ran the container with podman 5.7.0,
without root, on Ubuntu under WSL 2 (Linux 6.18.33.2, an Intel Core
i7-12700H), on the archive of the version 0.2.1, aildb `986121a` built
by AIL `7a37295`, and printed that the archive builds, checks and
searches, and indexes and searches a directory by text. It is the first
run of that check in a container on the machine the releases are made
on, where Docker does not run.

## On Windows

Since the version 0.2.0 a release has a second archive,
`aildb-<version>-x86_64-windows.tar.gz`, with `aildb.exe`,
`aildb-llama.exe`, `aildb-ollama.exe` and `aildb-mcp.exe` for x86-64
Windows. The `tar` of Windows 10 and later unpacks it:

```
tar -xzf aildb-<version>-x86_64-windows.tar.gz
aildb-<version>-x86_64-windows\aildb check an.idx
```

The commands and their options are the same. What is another thing
there:

- The file of the allowed commands is `%APPDATA%\aildb\trusted`.
- `aildb-llama` gives `llama-embedding` its texts in a file of
  `.aildb\scratch`, which aildb makes and removes
  ([provider.md](provider.md#the-file-of-a-request)); `aildb-ollama`
  needs none.
- A reader reads a snapshot into memory where on Linux it maps it.

The archive was run once on Windows itself (2026-11-28, Windows 11
Pro build 26300, NTFS, the archive of `3b907aa` built by AIL 0.2.5):
unpacked by that `tar`, `build`, `check` and `search` of a snapshot
of two records printed what they print on Linux, the two providers
and `aildb-mcp` said their usage, and with an Ollama on that machine
a directory of two files was indexed with `aildb-ollama` and searched
in words twice, the second time with a third file that the search
found with no command between.

Not run from the archive: `aildb-llama` with a real `llama-embedding`
of Windows. What a build assumes of NTFS for a loss of power is in
[durability.md](durability.md#on-windows), and the limits of a path
and of the names of files there in [usage.md](usage.md#on-windows): a
path of at most 259 bytes, and names of ASCII in an indexed
directory. The executables are not signed.

Since 2026-11-29 the archive is checked by `make dist-check-windows`,
which has its programs do what `make dist-check` has those of Linux
do, a session of `aildb-mcp` among it, and 42 of the 67 tests of
`make test` run for Windows (`make test-windows`), on that machine
and for a pull request on GitHub; the others are of things that only
Linux has, and the tests of the allowed commands and of a work tree
of git are among them (`TODO.md`).
