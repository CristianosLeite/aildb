#!/bin/sh
# tools/image.sh -- the image of docs/container.md: make image.
#
# podman, or docker where there is none, or the command CONTAINER
# names, builds Containerfile from the files of the checkout into
# localhost/aildb:<version> and :latest; TAG is another name. Nothing
# is pushed to a registry. FEATURES is the features of the executable
# in the place of `llama`, and BASE the image it is built in, in the
# place of AlmaLinux 8: an image of that system with the toolkit of a
# graphics card, for a feature that needs one.
set -eu

top=$(cd "$(dirname "$0")/.." && pwd)
cd "$top"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
container=${CONTAINER-}
if [ -z "$container" ]; then
	container=docker
	command -v podman >/dev/null 2>&1 && container=podman
fi
tag=${TAG-localhost/aildb:$version}
"$container" build -f Containerfile \
	${FEATURES:+--build-arg "FEATURES=$FEATURES"} ${BASE:+--build-arg "BASE=$BASE"} \
	-t "$tag" -t "${tag%:*}:latest" .
echo "$tag"
