# aildb in a container

`Containerfile` builds aildb with no Rust on the machine, and an image
of it: Debian 12 with git and the executable.

```
make image                    # localhost/aildb:<version> and :latest
make image-check [MODEL=FILE] # containers of it, without a network
```

podman builds it or, where there is none, docker; `CONTAINER=` names
another command and `TAG=` another name. Nothing is pushed to a
registry.

## Running it

The command of the image is `aildb`, and its directory is `/work`.
The directory that is indexed is mounted there, and the model file
beside it:

```
podman run --rm -v ~/projects/mine:/work -v ~/models:/models:ro \
       localhost/aildb index . -m /models/nomic-embed-text.gguf
podman run --rm -v ~/projects/mine:/work -v ~/models:/models:ro \
       localhost/aildb search . --text "where is the configuration read"
```

The index is the file `.aildb` of the directory, on the host: a
container keeps nothing. It names the model by the path it was given,
so the model is mounted at the same path every time. A container
needs no network.

The files a container writes are its user's. With podman that is not
run by root, the user of a container is the user of the host, and
nothing more is asked: the lines above write files that are the
user's. With docker, which runs as root,
`--user "$(id -u):$(id -g)"` makes them the user's of the host. That
option alone is wrong for such a podman, where the number of the
user of the host is another user in a container, who may not write
what is mounted: `aildb` then ends with `cannot open ./.aildb.lock:
Permission denied`. `--userns=keep-id` beside it keeps the number.
The image lets git read a work tree of any owner.

The MCP server in a container speaks on its standard input and
output, so a client starts it with `-i`:

```
podman run --rm -i -v ~/projects/mine:/work -v ~/models:/models:ro localhost/aildb mcp -d .
```

Each start of a container loads the model; a client keeps the one
container of its session.

## What is not verified

A host with SELinux, where a mounted directory needs `:z`, and a
graphics card given to the container, for which the image would have
to be built with a feature of a card ([embedding.md](embedding.md)):
no machine with either was at hand.

## What was checked

`make image-check` runs containers of the image without a network,
each with a directory of the host at `/work` and the user of the
host. They print the version, build an index of three records, check
it, search it by a vector with a filter and with the data, compact
it, and answer a call of the MCP server, and `aildb` without a
command prints its help. The git of
the image makes a work tree of three files and one that it ignores.
With `MODEL=FILE`, whose directory is mounted to be read, that tree
is indexed, three records with `"git":true`, and a search in words
finds the file it is to find. What the containers print is compared
with lines that are in the script, and every file they left is to be
the user's.

On 2026-12-06, with docker 29.10.1 on Linux, the image was built
under another name than its own (`TAG=`), and `make image-check`
passed without a model and with the GGUF of nomic-embed-text v1.5.

On 2026-12-07, with podman 5.7.0 that is not run by root, on Linux
under WSL 2, at the revision `ba33079`: `make image` built the image,
and `make image-check` failed, each container ending with `cannot
open i.aildb.lock: Permission denied`, since the script gave a
container the number of the user of the host. With
`--userns=keep-id` for such a podman, which the script now gives, it
passed without a model and with the same model file. It passed so
again the same day with the image whose executable is built on
AlmaLinux 8 ([install.md](install.md)).
