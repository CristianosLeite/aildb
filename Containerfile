# Containerfile -- an image of aildb (docs/container.md), which podman
# builds from a clone that has nothing installed but podman:
#   podman build -t aildb .
# or make image, which names the version and the commit too.
#
# The first stage has the command ail of the release of AIL that the
# line "ail" of Ailfile asks for, its archive checked against its
# .sha256 as the workflow of the tests does it, and builds the programs
# of the two packages with it, as tools/dist.sh does. The build fetches
# the package ail-extensions from the network.
#
# The second stage is what is run: the five programs, which are static,
# in /usr/local/bin, and git, which aildb asks for the files of a work
# tree and for its revision (docs/index.md). The configuration of the
# user, where the allowed commands of a provider are noted
# (docs/provider.md), is in /config, which is to be a volume that stays
# from one run to the next.
FROM docker.io/library/alpine:3 AS build
RUN apk add --no-cache ca-certificates curl git
WORKDIR /src
COPY Ailfile /src/Ailfile
RUN v=$(sed -n 's/^ail //p' Ailfile) \
	&& a=ail-$v-x86_64-linux \
	&& cd /opt \
	&& curl -fsSLO "https://github.com/CristianosLeite/ail/releases/download/v$v/$a.tar.gz" \
	&& curl -fsSLO "https://github.com/CristianosLeite/ail/releases/download/v$v/$a.tar.gz.sha256" \
	&& sha256sum -c "$a.tar.gz.sha256" \
	&& tar -xzf "$a.tar.gz" \
	&& ln -s "/opt/$a" /opt/ail
ENV PATH=/opt/ail/bin:$PATH
COPY . /src
RUN ail build \
	&& (cd mcp && ail build aildb-mcp) \
	&& mkdir /out \
	&& cp build/aildb build/aildb-llama build/aildb-ollama build/aildb-llama-server mcp/build/aildb-mcp /out/

FROM docker.io/library/alpine:3
RUN apk add --no-cache git
COPY --from=build /out/ /usr/local/bin/
COPY LICENSE NOTICE /usr/share/licenses/aildb/
ENV XDG_CONFIG_HOME=/config
VOLUME /config
WORKDIR /work
ENTRYPOINT ["aildb"]
