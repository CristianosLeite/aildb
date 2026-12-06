#!/bin/sh
# tools/image.sh -- the image of docs/container.md: make image.
#
# podman, or docker where there is none, or the command CONTAINER
# names, builds Containerfile from the files of the checkout into
# localhost/aildb:<version> and :latest; TAG is another name. Nothing
# is pushed to a registry.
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
"$container" build -f Containerfile -t "$tag" -t "${tag%:*}:latest" .
echo "$tag"
