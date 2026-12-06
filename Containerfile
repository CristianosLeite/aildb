# The executable built in a container, and an image of it.
#
#   make image   the last stage: aildb without its window, with git,
#                for docs/container.md
#   make dist    the stage `export`, whose one file is the executable
#                of the archive for Linux, with the window
#
# The first stage is Debian 12, so the executable needs no newer C
# library than that one has; the C++ library is linked in.

FROM docker.io/library/rust:1-bookworm AS build
RUN apt-get update \
 && apt-get install -y --no-install-recommends cmake clang libclang-dev \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY . .
# which parts the executable has: the engine, and for an archive the
# window too
ARG FEATURES=llama
RUN cargo build --release --locked --no-default-features \
      --features "$FEATURES,static-stdcxx" \
 && cp target/release/aildb /aildb

FROM scratch AS export
COPY --from=build /aildb /aildb

FROM docker.io/library/debian:12-slim
# git lists the files of a work tree that is indexed
RUN apt-get update \
 && apt-get install -y --no-install-recommends git \
 && rm -rf /var/lib/apt/lists/* \
 && git config --system --add safe.directory '*'
COPY --from=build /aildb /usr/local/bin/aildb
COPY LICENSE NOTICE /usr/share/doc/aildb/
WORKDIR /work
ENTRYPOINT ["aildb"]
CMD ["--help"]
