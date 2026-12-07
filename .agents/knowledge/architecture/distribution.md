---
title: Distribution
last-verified: 2026-12-06
sources: tools/dist.sh, tools/dist-check.sh, tools/image.sh, Containerfile, docs/install.md, docs/container.md
status: current
---

# Distribution

What was chosen for step 10 on 2026-12-06. It waits for review.

- **The archive for Linux is built in a container.** An executable
  built on the development machine asked for `GLIBC_2.43`, the C
  library of that machine, and would not start on an older system.
  Built on Debian 12 it asks for `GLIBC_2.36`. Rejected: a static
  executable with musl, which llama.cpp was not tried with.
- **The C++ library is linked in** (`static-stdcxx`, a feature of
  the crate of llama.cpp), so the executable needs `libc`, `libm`
  and `libgcc_s`, which every system with that C library has.
- **One archive a system, built on that system.** llama.cpp is not
  cross-compiled. For a tag, `release.yml` runs `tools/dist.sh` on a
  machine of each system and keeps the archives as artifacts
  (2026-12-06); it makes no release, which is made by hand, and it
  was not run.
- **One `Containerfile` for the archive and the image.** The build
  stage takes the features as an argument, and both are built with
  the same ones since the window left the executable (2026-12-06):
  the stage `export` is the archive's executable, the last stage
  the image.
- **The image has git**, which `aildb index` asks for the files of
  a work tree, and lets it read a tree of any owner, since a mounted
  directory is seldom the container's user's.
- **The expected scores of `dist-check` were computed apart**, in
  Python: 0.9 and 0.2 over the square root of 0.86, rounded to
  binary32.
- **The image is checked by `make image-check`** (2026-12-06), which
  is run under another name than `localhost/aildb` (`TAG=`) on the
  development machine, where that name is the image of the engine in
  AIL. Each step is a container of its own, as a user runs the
  image, and git is run by naming it as the entry point.
