# aildb in a container

aildb is five static executables and needs no container. An image of
them is for a machine that is to have nothing installed but
[podman](https://podman.io): it is built from a clone with no AIL
there, it has the git that an index of a work tree asks, and a
`llama-server` can run beside it in a pod, so that a directory is
searched in words with no llama.cpp built on the host. The commands are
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
`CONTAINER=docker` another command: docker looks for no
`Containerfile`, so it is `docker build -f Containerfile -t aildb .`
there, and the commands of this page are the same but for what
[With Docker](#with-docker) says). What the build is not given is in
`.dockerignore`, the one such file that both commands read. The image is built from the files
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
  root it is another thing ([With Docker](#with-docker)).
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

## A search in words, with a llama-server in a pod

The containers of a pod share one network, so `aildb-llama-server`
finds at 127.0.0.1:8080 a `llama-server` that runs in another container
of the same pod ([provider.md](provider.md#aildb-llama-server-a-model-that-a-llama-server-holds-loaded)).
The image of the server is the one the authors of llama.cpp publish;
the model is a file of the host, as in [install.md](install.md).

```
podman pod create --name aildb --network none
podman run -d --pod aildb --name aildb-model -v ~/models:/models:ro \
    ghcr.io/ggml-org/llama.cpp:server \
    -m /models/nomic-embed-text-v1.5.f16.gguf --embedding \
    --host 127.0.0.1 --port 8080 -c 2048 -b 2048 -ub 2048
podman run --rm --pod aildb -v ~/src/project:/work -v aildb-config:/config aildb \
    index . -i nomic-embed-text -d 768 -n llama-server \
    -s 'document_prefix=search_document: ' -s 'query_prefix=search_query: ' \
    -- aildb-llama-server
podman run --rm --pod aildb -v ~/src/project:/work -v aildb-config:/config aildb \
    search . --text "what happens when a build is interrupted" -k 5
```

`--network none` leaves the pod its own loopback and nothing else: the
server is reached from the containers of the pod and from nowhere, and
neither it nor aildb reaches the network. The server is the user's to
start and to end, as outside a container: `podman stop aildb-model`
ends it, `podman start aildb-model` starts it again, and `podman pod rm
-f aildb` removes both. A search while it does not run ends with the
status 7 and the line that says so.

Each `podman run` is a new container, whose start is a part of what a
search takes (the figures below). A coding agent has none of that for
its searches if the MCP server ([mcp.md](mcp.md)) is the container, one
for a session:

```
claude mcp add aildb -- podman run --rm -i --pod aildb \
    -v ~/src/project:/work -v aildb-config:/config \
    --entrypoint aildb-mcp aildb -d .
```

### On a graphics card

aildb has nothing to say for a card, in a container as outside one
([provider.md](provider.md#on-a-graphics-card-with-cuda)): the card is
the server's. Two things of the commands above change, both in the
container of the server: its image is the one built with CUDA, and
podman gives it the card.

```
podman run -d --pod aildb --name aildb-model --device nvidia.com/gpu=all \
    -v ~/models:/models:ro ghcr.io/ggml-org/llama.cpp:server-cuda \
    -m /models/nomic-embed-text-v1.5.f16.gguf --embedding \
    --host 127.0.0.1 --port 8080 -c 2048 -b 2048 -ub 2048
```

- `nvidia.com/gpu=all` is a name of CDI, which podman reads from a file
  that the Container Toolkit of NVIDIA writes, once and again after the
  driver changes: `sudo nvidia-ctk cdi generate
  --output=/etc/cdi/nvidia.yaml`. Without that file podman ends with
  `unresolvable CDI devices nvidia.com/gpu=all` and starts nothing. On
  a system with SELinux NVIDIA has `--security-opt=label=disable` added
  for the container.
- The server puts all layers of the model on the card with nothing
  said (`-ngl` is `auto`), and `--device none` among its own arguments
  keeps it on the processor. `podman run --rm --device
  nvidia.com/gpu=all ghcr.io/ggml-org/llama.cpp:server-cuda
  --list-devices` prints the cards it finds, and the image built for
  the processor prints `(none)` there.
- The containers of aildb are the same, with no device: they ask the
  server. The vectors of a card are not those of the processor to the
  last digit ([provider.md](provider.md#on-a-graphics-card-with-cuda)),
  so a directory is indexed and searched with the same server; the
  identity of its configuration does not tell the two apart, since the
  provider and its endpoint are the same.

`make pod-check MODEL=FILE` tries all of this section in one command,
with podman or with Docker
(`tools/pod-check.sh`): the pod, the server, an index of `docs` of the
checkout or of the directory `DIR=`, a search, the times of nine
searches and of nine containers that do nothing, and a search with the
server stopped, which is to end with 7; the pod is removed at the end.
With `DEVICE=nvidia.com/gpu=all` the server is the one built with CUDA
and is given the card, and the check ends with 1 unless the server
lists a device and says, when it logs everything, that it put layers of
the model on one.

## With Docker

Docker runs the same image and takes the same arguments, with three
differences.

- **The user.** With a Docker that runs as root, the user 0 of a
  container is root of the host: `.aildb` and what is in it are root's,
  and git refuses a work tree of another user, so that the directory is
  indexed as one that is in no work tree, with no revision and with the
  files its `.gitignore` names. `--user "$(id -u):$(id -g)"` gives the
  container the user of the host, and `/config` is then a directory of
  that user and not a volume with a name, which is root's:

  ```
  docker run --rm --user "$(id -u):$(id -g)" -v ~/src/project:/work \
      -v ~/.config/aildb-container:/config aildb check .aildb/index
  ```

- **No pod.** One container holds a network that is its loopback
  alone, and the server and aildb are started in it with `--network
  container:NAME`, where podman has `--pod`:

  ```
  docker run -d --name aildb-net --network none --entrypoint sleep aildb 2147483647
  docker run -d --network container:aildb-net --name aildb-model ...
  docker run --rm --network container:aildb-net --user "$(id -u):$(id -g)" ... aildb search ...
  ```

- **The card** has the same name, `--device nvidia.com/gpu=all`, for a
  Docker that reads the files of CDI (`docker info` lists their
  directories), `/etc/cdi` and `/run/cdi`.

`make image`, `make image-check`, `make pod-check` and `make dist-check`
take `CONTAINER=docker`, and the last three take docker by themselves
where there is no podman. The two checks of the image find out whether
a file that a container writes is the user's, and give their containers
`--user` if it is not.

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

The same day and machine, the pod above with the image
`ghcr.io/ggml-org/llama.cpp:server` as it was pulled then (llama.cpp
build 12855, commit `9a278b02b`), on the processor, and the model file
of nomic-embed-text that Ollama keeps: the directory `docs` of this
repository at `62d1f53`, outside a work tree, was indexed in 252
seconds, 13 files and 315 records; the search above printed
`install.md` 91 to 104 first, with the score 0.742579; with the server
stopped the search ended with the status 7 and the line of
`aildb-llama-server` that no `llama-server` answers; with the server
started again it printed the same first result; and the same search
through `aildb-mcp` in the pod printed the same hits. `tools/search-time.sh`
with a script that is the `podman run` above as its `AILDB` printed for
nine searches a median of 2730 milliseconds, and a container of the
image that runs `true` in the pod took 1037 at the median of nine, so
that the start of a container is more than a third of such a search.

`make pod-check` on the processor, on 2026-11-30 on the same machine with
the same model file and image of the server, at the commit `aa052aa`
with `tools/pod-check.sh` added: the server listened after 2.5 seconds; the copy of `docs`, 14 files, was indexed in 152.4 seconds, 324 records; the search printed `install.md` 95 to 108 first, with the score 0.742579; nine searches took a median of 1334 milliseconds and nine containers that do nothing 778 at the middle one, on a machine that was quieter than for the figures above; and the search with the server stopped ended with 7.
The same check with `DEVICE=nvidia.com/gpu=all` ended there with 1
and podman's `unresolvable CDI devices`, and with a device that is no
card and the image for the processor with 1 and the line that the
server finds no device: that machine is a virtual one and has no card.
On a card it was run with Docker, below, and not with podman.

With Docker 29.10.1, which runs as root, on 2026-11-30 on another
machine, Linux 7.0.0-44 itself with the same processor, an Intel Core
i7-12700H, and an NVIDIA GeForce RTX 3050 Laptop GPU of 4096 MiB
(driver 620.70.10, the file of CDI in `/run/cdi`), at the commit
`4dbe90f` with the changes for Docker of this page added: `make image
CONTAINER=docker` built the image with AIL 0.2.5, 33.5 MB of disk as
`docker images` prints it, and `make image-check CONTAINER=docker`
printed that it passed. By hand, a work tree of the host indexed by a
container without `--user` had `"source_revision":null` and an `.aildb`
of root; with `--user` and a volume with a name at `/config` the index
ended with the status 4, `/config/aildb/trusted: cannot write`; with
`--user` and a directory of the host there it named the commit.

`make pod-check CONTAINER=docker DEVICE=nvidia.com/gpu=all` there, with
the model file of nomic-embed-text that Ollama keeps and the image
`server-cuda` as it was pulled then (build 12855, commit `9a278b02b`):
the server listed `CUDA0: NVIDIA GeForce RTX 3050 Laptop GPU (3790 MiB,
3706 MiB free)` and put 26 of the 26 layers of the model on it; it
listened after 1.2 seconds, and `nvidia-smi` in its container printed
418 MiB used; the copy of `docs`, 14 files, was indexed in 5.0 seconds,
328 records; the search printed `install.md` 95 to 108 first, with the
score 0.742613; nine searches took a median of 154 milliseconds and
nine containers that do nothing 155 at the middle one, so that such a
search is the start of its container; and the search with the server
stopped ended with 7. The same command without `DEVICE`, on the
processor with the image `server`: the server listened after 1.1
seconds, the same copy was indexed in 122.0 seconds, the search printed
the same lines first with the score 0.742579, nine searches took a
median of 166 milliseconds and nine containers that do nothing 145, and
the search with the server stopped ended with 7.

`make dist-check` there ran its container with Docker and passed on the
archive of 0.2.1 that `make dist` made that day with the command of the
release of AIL 0.2.5 (`AILREV=7a37295`).

With podman again, after the scripts took Docker: on 2026-11-30 on the
machine with WSL above, podman 5.7.0 without root, at the commit
`a3d40b9`, `make image`, `make image-check` and `make dist-check`
passed, and `make pod-check` passed on the processor, with the build
12855 of the server: the copy of `docs`, 14 files, indexed in 248.5
seconds, 331 records, `install.md` 95 to 108 first with the score
0.742579, nine searches at a median of 969 milliseconds and nine
containers that do nothing 753 at the middle one, and the status 7
with the server stopped. With `DEVICE=nvidia.com/gpu=all` it ended
there with 1 and podman's `unresolvable CDI devices`, as before.

Under WSL podman is slow with the `PATH` that WSL makes, which has the
directories of Windows: podman looks for its runtimes in every one of
them, and `podman version` took 3669 milliseconds so against 49 with a
`PATH` of the directories of Linux alone, which the figures above were
measured with.

Not tried: a system with SELinux, a card given by podman, a Docker
that runs without root,
`aildb-llama` and `aildb-ollama` from the image against a real program
or service, and an agent that starts the MCP server so.
