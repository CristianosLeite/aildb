---
title: aildb in containers of podman
last-verified: 2026-11-30
sources: [conversation 2026-11-30, tools/dist-check.sh, Makefile, docs/install.md, docs/TODO.md step 20, podman 5.7.0 on Ubuntu under WSL 2]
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
