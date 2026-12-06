# The embedding engine

aildb computes embeddings itself. llama.cpp is compiled from its
sources and linked into the executable, and a model is a file of GGUF
on the disk that a command is given by its path. No server is asked,
no other program is started, and nothing is fetched from a network: the
model file is the user's to get, once.

## A model

A model is a file of GGUF of a model that gives embeddings, such as
nomic-embed-text. A file that does not start with the four bytes
`GGUF`, or that llama.cpp cannot load, ends a command with status 7
and the reason.

The dimension of an index is that of its model. The identity of a
model is the SHA-256 of its file: two files of the same bytes are one
model wherever they are, and a file that was changed is another.

Many models were trained with a prefix before each text, another for a
document than for a query; nomic-embed-text has `search_document: `
and `search_query: `. The engine adds none by itself: a command is
given the prefix.

A text of more tokens than the model takes is embedded by its start.

## aildb embed

```
aildb embed -m MODEL [-p PREFIX] [--query] [-t N] [--gpu-layers N] [TEXT]...
```

prints the embedding of each text, a line of JSON each, in their
order:

```
{"vector":[0.024301,-0.0118,...]}
```

| Option | Is |
|---|---|
| `-m`, `--model FILE` | the model |
| `-p`, `--prefix TEXT` | what is put before each text |
| `--query` | the texts are queries; a model that makes no difference of them gives the same vectors |
| `-t`, `--threads N` | the threads of the processor; 0, the default, is one for each processor |
| `--gpu-layers N` | how many layers of the model go to a graphics card, in an executable built for one; all of them if it is not given |

Without a `TEXT` each line of the standard input is a text. The
vectors are as the model gives them, not divided by their lengths;
`build` does that for the measure `cosine`. A number is written with
the fewest digits that read back as the same binary32, so the lines
can be the `vector` of the records of `aildb build`.

The model is loaded once for a run of the command, and that load is
most of the time of a run with few texts.

Texts that follow each other are embedded in one run of the model, up
to 32 of them and as many as have together no more tokens than the
model takes for one text; a text of more tokens than that is embedded
by its start. The vector of a text among others is not bit for bit
the one of the text alone: for the model nomic-embed-text v1.5 the
elements of 381 chunks differed by 0.00013 at the most and no two
vectors of one chunk had a cosine below 0.999999. On 2026-12-06, on
an Intel Core i7-12700H with 20 threads, `aildb index` of a copy of
`docs` and `src` at `a0d3c3b`, 55 files and 381 chunks, took 1 minute
57 seconds with a run of the model for each text and 1 minute 19
seconds with the texts together, each measured once with `time`.

## A graphics card

The executable is built for the processor. Built with one of the
features `cuda`, `vulkan` and `metal` of the package, llama.cpp puts
the layers of the model on a card:

```
cargo build --release --features cuda
```

Each needs the toolkit of its name where it is built. None of the
three was built or run yet; the processor alone was.

## How it is built

The crate `llama-cpp-2` compiles llama.cpp with CMake and a C++
compiler, and reads its header with libclang. It is the feature
`llama` of the package, which is on unless it is turned off:
`cargo build --no-default-features` gives an executable without the
engine, whose commands that embed end with status 7.

OpenMP is not used, so the executable needs no library of it beside
itself. With the feature `static-stdcxx` the C++ library is linked in
too, as it is in the archive of a release for Linux.

## What was checked

`tests/cli_embed.rs` runs `aildb embed` with the engine of the tests,
which makes a vector from the words of a text and is compiled only
with the feature `fake-embedder`; the executable that is distributed
takes the name `fake:4` for a file. With the engine it checks the two
kinds of file that are no model. One test needs a model file and is
run by hand, `AILDB_TEST_MODEL=FILE cargo test --test cli_embed --
--ignored`.
