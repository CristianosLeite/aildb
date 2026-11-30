# aildb in a container

aildb is five static executables and needs no container. An image of
them is for a machine that is to have nothing installed but
[podman](https://podman.io): it is built from a clone with no AIL
there, and it has the git that an index of a work tree asks. The commands are
those of [usage.md](usage.md); this page says what is another thing in
a container. No image is published to a registry: it is built where it
is used.

## The image

```
git clone https://github.com/CristianosLeite/aildb.git
cd aildb
podman build -t aildb .
```

or `make image`, which names the image `localhost/aildb:<version>` and
`localhost/aildb:latest` and gives it labels with the version of
`Ailfile` and the commit of the checkout (`TAG=` is another name, and
`CONTAINER=docker` another command). The image is built from the files
of the checkout as they are, so the commit of its label is not all of it
if the checkout has changes.

`Containerfile` has two stages. The first takes the release of AIL that
the line `ail` of `Ailfile` asks for from GitHub, checks its archive
against its `.sha256`, and builds the programs of the two packages with
it; that build fetches the package ail-extensions too, so the build of
the image needs the network. The second is what runs: Alpine with git,
and in `/usr/local/bin` the programs `aildb`, `aildb-llama`,
`aildb-ollama`, `aildb-llama-server` and `aildb-mcp`. `LICENSE` and
`NOTICE` are in `/usr/share/licenses/aildb`. The command of the image is
`aildb`, and its directory is `/work`.

## A directory, mounted

A container sees the directory it is given and nothing else of the
host. Two things are mounted: the directory that is indexed, at `/work`,
and a volume at `/config` that stays from one container to the next.

```
podman run --rm -v ~/src/project:/work -v aildb-config:/config aildb check .aildb/index
```

- **`/work`** is written to: an index is the directory `.aildb` in the
  directory it is of ([index.md](index.md)), and a search by text
  refreshes it. Without root, the user 0 of the container is the user
  who runs podman, so what aildb writes is that user's on the host, and
  git takes the work tree for the user's own. With a Docker that runs as
  root the files of `.aildb` are root's, and git refuses a work tree of
  another user, so that the directory is indexed as one that is in no
  work tree; that was not tried.
- **`/config`** is where aildb notes which command of a provider the
  user allowed for which directory ([provider.md](provider.md#which-commands-are-run)):
  the image sets `XDG_CONFIG_HOME` to it. A container without the
  volume of the container that indexed the directory refuses the search
  by text, with the status 2 and the line that says how the command is
  allowed. The note names the directory by its path in the container, so
  a volume of `/config` is for one directory mounted at `/work`, or each
  directory is mounted at a path of its own.
- A snapshot that `build` writes, and the files it reads, are named by
  paths below a mounted directory. `search` of a snapshot reads the query
  from its input, which podman passes on with `-i`.
- The provider of an index is a program in the container: one of the
  three that are there, or one of a mounted directory. `aildb-llama`
  needs the program `llama-embedding`, which the image has not.
- On a system with SELinux a mounted directory is given `:Z` after its
  path in the container, as podman documents it.

## What was checked

`make image-check` runs `tools/image-check.sh` on the image of `make
image`: every step is a container of its own without a network, with a
directory of the host at `/work` and another at `/config`. A snapshot
of two records is built, checked and searched; a directory of two files
is indexed with a provider that is a script of four lines, and searched
by text in a second container; a third file written on the host is found
by the next search; a container without that `/config` ends with the
status 2; a work tree made with the git of the image, with a file its
`.gitignore` names, has an index that names its commit and has nothing
of that file; the same search is made through `aildb-mcp`; and the three
providers say their usage. It needs the image and no network, and is no
part of `make test`.

On 2026-11-30, on Ubuntu under WSL 2 (Linux 6.18.33.2, an Intel Core
i7-12700H) with podman 5.7.0 without root, at the commit `62d1f53` with
the files of this page added: `make image` built the image with AIL
0.2.5, 22.5 MB as `podman images` prints it, and `make image-check`
printed that it passed.

Under WSL podman is slow with the `PATH` that WSL makes, which has the
directories of Windows: podman looks for its runtimes in every one of
them, and `podman version` took 3669 milliseconds so against 49 with a
`PATH` of the directories of Linux alone.

Not tried: Docker, a system with SELinux,
`aildb-llama` and `aildb-ollama` from the image against a real program
or service.
