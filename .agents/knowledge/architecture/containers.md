---
title: aildb in containers of podman
last-verified: 2026-11-30
sources: [conversation 2026-11-30, tools/dist-check.sh, tools/pod-check.sh, Makefile, docs/install.md, docs/TODO.md step 20, podman 5.7.0 on Ubuntu under WSL 2, Docker 29.10.1 on Linux with an RTX 3050]
status: current
---
# aildb in containers of podman

**Summary.** After the release of 0.2.1 the user asked for the application in
containers of podman, before the measurements of step 13 go on. Podman was on the
machine neither on Windows nor in WSL. The user chose where it is installed and what
the work covers; the rest is the agent's and waits for review.

## What the user decided (2026-11-30)
- "Antes de darmos sequencia na parte 4, vamos conteinizar a nossa aplicação com
  podman."
- Podman is installed in the Ubuntu of WSL by the agent, as root (`wsl -u root`,
  `apt-get install -y podman`), since `sudo` there asks for a password. It is podman
  5.7.0 of Ubuntu, without a daemon, and containers run without root. Nothing was
  changed on Windows.
- Of four things offered, three: the check of the archive with podman, an image of the
  programs, and a `llama-server` beside it. The fourth, the image published to
  ghcr.io at each version, was not chosen, so nothing is pushed to a registry.

## The check of the archive (agent, for review)
- `tools/dist-check.sh` runs the container with podman if there is one, else with
  docker, and `CONTAINER=` names another command. Podman is first because it is what
  the user asked for and what the machine of the releases has; the arguments the
  script gives are the same for both.
- The image is named with its registry, `docker.io/library/debian:stable-slim`:
  podman of Ubuntu has no registry for a short name and refuses one. Docker takes the
  long name too.
- Rejected: to keep the stand-in of bubblewrap that the release of 0.2.1 was checked
  with. It was never in the repository, and a container is what the documents promise.
- The check prints which command ran the container and its version, so that a note
  of a release can say it.
- 2026-11-30: `make dist-check` passed with podman 5.7.0 on the archive of 0.2.1
  (`986121a`, AIL `7a37295`). The notes of the release still say that the check was
  not run in a container of Docker, which stays true; they are the user's to change.

## The image (agent, for review)
- `Containerfile`, the name podman looks for first, at the top of the repository, with
  `.dockerignore`. `podman build -t aildb .` is all a clone needs; `make image`
  adds the names and the labels.
- Built from the sources in the image, by the release of AIL that `Ailfile` asks for,
  checked against its `.sha256` as the workflow of the tests does. Rejected: an image
  that copies the archive of `make dist`, which is the released bytes but needs AIL on
  the machine that builds it, the thing the image is to spare. The image is so not
  the bytes of a release, and its label names the commit of the checkout.
- The image that runs is Alpine with git, 22.5 MB. Rejected: `scratch`, which the
  static programs would run in, since an index of a work tree asks git for the files
  and for the revision, and without git a `.gitignore` is not followed. Rejected:
  Debian as in `make dist-check`, 81 MB before git, for nothing the programs need.
  The tag is `alpine:3`, not a digest: what is run is what the day of the build has.
- `XDG_CONFIG_HOME=/config` and `VOLUME /config`: the allowed commands are outside the
  indexed directory by the rule of `trust.aiw`, so they are in a volume of their own,
  and a container without it refuses a search by text (status 2), which the check
  shows. The note names the path in the container, `/work/...`: one volume is for one
  directory mounted there. Not done: a wrapper that mounts a directory at its own
  path.
- No `safe.directory` is set for git in the image. Without root the user 0 of the
  container is the user of the host and git takes the work tree; with a Docker that
  runs as root git refuses it and the directory is indexed as outside a work tree.
  Setting `safe.directory *` would have git read the configuration of any mounted
  repository; it is left as git has it.
- `tools/image-check.sh` is the lines of `tools/dist-check.sh` with each step a
  container of its own, so that the index, the snapshot and the allowed command are
  shown to stay between containers, and a work tree made by the git of the image.
  It is no part of `make test` and is not run on GitHub.
- Under WSL the `PATH` has the directories of Windows and podman looks for its
  runtimes in each: `podman version` 3669 ms against 49 with a `PATH` of Linux
  alone (2026-11-30). Nothing in the repository changes `PATH` for it.

## A llama-server beside it (agent, for review)
- A pod, which is podman's own way to give containers one network, and commands in
  `docs/container.md`. Rejected: a file for `podman kube play` or for compose, one
  more format to keep right for four commands; and a script of the repository that
  starts the pod, since the server is the user's to start and to end (user,
  2026-11-29, `provider-server.md`).
- `--network none` for the pod: its containers reach each other at 127.0.0.1 and
  nothing else, so the server is published nowhere and no option of aildb changes.
- The image of the server is `ghcr.io/ggml-org/llama.cpp:server`, of the authors of
  llama.cpp, by its tag: the tag `server-b12676`, the build the other figures of the
  documents are of, is not there. What ran on 2026-11-30 was build 12855, commit
  `9a278b02b`, 839 MB. aildb ships no image of llama.cpp.
- Measured on 2026-11-30 (`docs/container.md`): 252 seconds for the 315 records of
  `docs` on the processor; a search a median of 2730 ms by `tools/search-time.sh`,
  where a container that runs `true` took 1037. Outside a container the same provider
  took about 700 ms on Windows itself (`docs/provider.md`); the two are not the same
  build of llama.cpp nor the same system, and what the rest of the difference is was
  not looked for.
- For an agent the document names `aildb-mcp` as the container, one for a session,
  which has no start of a container for a search. That command was run by hand with
  the lines of a session on its input, not by an agent.

## A graphics card (user, 2026-11-30: "Vamos adicionar suporte e validar GPU")
- The machine with Windows is a virtual one of QEMU whose one display adapter is the
  basic one of Microsoft; WSL has `/dev/dxg` and no library of NVIDIA. The card of the
  earlier figures, an RTX 3050 Laptop GPU, is of the user's machine with Linux
  (`llama-cuda.md`). So the support is written and the check on a card is not run
  here (agent): it is an item of `docs/TODO.md`.
- The support is in the container of the server alone (agent, for review): the image
  `server-cuda` of llama.cpp and `--device nvidia.com/gpu=all`, a name of CDI.
  Nothing changes in the image of aildb or in `aildb-llama-server`, as `llama-cuda.md`
  decided for `aildb-llama`. Rejected: an image of aildb with CUDA in it, since aildb
  computes no embedding.
- `tools/pod-check.sh` and `make pod-check` (agent): the trial of the pod as a command,
  so that the user runs one line on the machine with the card and its output is what
  the document gets. It replaces nothing: `make image-check` stays the check without
  a model.
- How it knows that the card is used: llama.cpp build 12855 says nothing of devices
  in its usual log (15 lines), and with `-v` a line `layer N assigned to device X`
  for each layer. The check starts the server once with `-v`, counts the layers that
  are not on `CPU`, ends it, and starts the server that is asked without `-v`, so that
  the times are not those of a server that logs every request. Before that
  `--list-devices` must print a device. Both were run here where there is no card:
  `(none)`, and none of the 26 lines of layers on another device than `CPU`, which the
  check refuses. The line of a card
  (`CUDA0`) was not seen; the check takes any name but `CPU`.
- The same index serves the processor and the card, by its identity, though the
  vectors differ in their last digits: the document says to keep one server for a
  directory. Not done: a setting of the index that names the device.

## Docker, and the run on the card (user, 2026-11-30)
- "Aqui não temos podman, então faremos a validação no docker, que já fecha dois
  itens abertos": the machine with the card has Docker 29.10.1, which runs as root,
  and no podman. The two items are Docker and the card of what was not tried.
- What kept Docker from the checks, and what the agent chose for each, for review:
  - `make image` builds with `-f Containerfile`, which podman takes too. Rejected: a
    file `Dockerfile`, a second name for the same lines.
  - `.containerignore` is `.dockerignore`: docker reads the second alone and podman
    both. Without it `COPY .` took `build/` and `deps/` of the checkout into the
    first stage.
  - The user: `tools/image-check.sh` and `tools/pod-check.sh` have a container touch
    a file in the mounted directory and, if it is not the user's (`[ -O ]`), give
    the containers of aildb `--user uid:gid`. It asks no command what it is, so a
    Docker without root and podman as root are taken right too, neither of which was
    tried. Rejected: `safe.directory` in the image, for the reason above, and a user
    in the image, whose number is not that of the host. Seen: with `--user` a volume
    with a name at `/config` is root's and the index ends with 4, so the document
    has a directory of the host there.
  - The pod: with docker a container of the image of aildb that sleeps
    (`--network none`) holds the network, and the others join it with `--network
    container:`. It is one of its own and not the server, since the check stops the
    server and searches again, and docker starts nothing in the network of a
    container that is stopped. The script takes the command for podman by its name
    and any other for one that has no pod.
- The card under Docker is the same `--device nvidia.com/gpu=all`: Docker 29 reads
  CDI, and the file was in `/run/cdi`, written by the service of the toolkit, not in
  `/etc/cdi`. `--gpus all` was not tried.
- The line of the card was seen: `CUDA0`, 26 of 26 layers. The figures are in
  `docs/container.md`: 5.0 seconds for 328 records on the card against 122.0 on the
  processor; a search of a container is the start of the container on both (154 and
  166 ms against 155 and 145 for a container that does nothing).
- `make dist-check` passed in Docker on an archive of 0.2.1 made that day with the
  release of AIL 0.2.5, since `../ailang/build/ail` of that machine was an older
  build that has no service `time`. It is not the archive that is attached to the
  release.
- Not run: the scripts with podman after these changes.

## The scripts with podman again (agent, 2026-11-30)
- The commit `a3d40b9`, made on the machine with the card, says that the changed
  scripts were not run with podman nor `make test`. Both were run the same day on the
  machine with WSL at that commit: `make test` 67, 1 and 3 with 0 failed; `make image`,
  `make image-check`, `make dist-check` and `make pod-check` on the processor passed
  with podman 5.7.0 (`docs/container.md` has the figures). A card given by podman
  stays untried: no machine has both.
