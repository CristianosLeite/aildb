# aildb is a package of AIL (Ailfile), built and tested by the command
# ail: "ail build" compiles build/aildb from src/aildb.aiw, and
# "ail test" runs the tests. The targets all, test and clean are those
# commands, for whoever types make; the others are what the
# command does not do. AIL names the command, if it is not on PATH:
#   make AIL=../ail/build/ail
AIL ?= ail
# the same from another directory: a path is made one from the root
AILCMD := $(if $(findstring /,$(AIL)),$(abspath $(AIL)),$(AIL))
B := build

all:
	$(AIL) build

# Every test, the indentation of every source, and the tests of the two
# packages that are in directories of this one: example/consumer, a
# program that uses aildb as a package (docs/library.md), and mcp, the
# MCP server (docs/mcp.md), which is started with the build/aildb that
# the first line made. Or with T the tests named there:
# make test T="name name". The tests are run as a user that the kernel
# refuses what the modes of a file refuse: two of them,
# cli_build_publish_linux and cli_index_path, make a directory that may not
# be read and show nothing as root, so make test refuses to start so.
test:
	@[ "$$(id -u)" != 0 ] || { echo "make test: not as root: the tests of a directory that may not be read show nothing then; run it as another user" >&2; exit 1; }
ifeq ($(T),)
	$(AIL) test
	$(AIL) fmt --check
	cd example/consumer && $(AILCMD) test
	cd mcp && $(AILCMD) test && $(AILCMD) fmt --check
else
	$(AIL) test $(T)
endif

# The tests for Windows: every test of tests/ but those that
# tests/windows-x86_64.skip names, compiled by the compiler for Windows
# of AIL into build/windows-x86_64/ and started by a program named wine,
# which must be on PATH: Wine, or on a machine with Windows a script
# that starts its first argument, from WSL with the tree on NTFS
# (.agents/knowledge/testing/windows-target.md). No part of make test.
test-windows:
	$(AIL) test --target windows-x86_64 $(T)

# The example, acceptance check 1 (docs/example.md): the files of the
# repository and revision in example/corpus.pin are cut into chunks
# (build/chunk -c, the sources of AIL and Markdown as they were cut then),
# build/embed asks a running Ollama for the embeddings of the
# chunks and of the queries, build makes the snapshot, and
# build/example-check searches it and a copy of it at another path for
# the lines each query is to find.
E := $(B)/example
URL := $(shell awk '!/^\#/ && NF {print $$1}' example/corpus.pin)
PIN := $(shell awk '!/^\#/ && NF {print $$2}' example/corpus.pin)

example:
	$(AIL) build
	$(AIL) build chunk
	$(AIL) build example-check
	$(AIL) build embed
	rm -rf $(E)
	mkdir -p $(E)/src $(E)/copy
	git clone -q --no-checkout $(URL) $(E)/repo
	git -C $(E)/repo archive $(PIN) | tar -x -C $(E)/src
	git -C $(E)/repo ls-tree -r --name-only $(PIN) > $(E)/list
	$(B)/chunk -c $(E)/src $(E)/meta.tsv $(E)/text.jsonl < $(E)/list
	$(B)/embed document $(E)/text.jsonl $(E)/vectors.bin
	$(B)/embed query example/queries.tsv $(E)/queries.bin
	$(B)/aildb build -o $(E)/ail.idx -v $(E)/vectors.bin -m $(E)/meta.tsv -d 768 -i nomic-embed-text -r $(PIN)
	$(B)/aildb check $(E)/ail.idx
	cp $(E)/ail.idx $(E)/copy/moved.idx
	$(B)/example-check $(B)/aildb $(E)/ail.idx $(E)/copy/moved.idx example/queries.tsv $(E)/queries.bin

# The retrieval evaluation (docs/evaluation.md): for each corpus of
# CORPORA, a repository and revision in example/eval/<corpus>.pin with
# the queries of example/eval/<corpus>.tsv, the place at which each query
# finds its lines, how many are among the first 1, 5 and 10, and the mean
# reciprocal rank. It needs a running Ollama, as the example does, and
# writes build/eval/report.txt.
CORPORA ?= ail aildb hiredis
eval:
	$(AIL) build
	$(AIL) build chunk
	$(AIL) build example-eval
	$(AIL) build embed
	tools/eval.sh $(AIL) $(CORPORA)

# The same evaluation for several ways to cut and to embed
# (docs/evaluation.md): smaller and larger chunks, lines in common, the
# path before the text, and the model mxbai-embed-large, which Ollama
# must have too. build/eval/variants.txt has a line for each variant
# and corpus.
eval-variants:
	$(AIL) build
	$(AIL) build chunk
	$(AIL) build example-eval
	$(AIL) build embed
	tools/eval-variants.sh $(AIL) $(CORPORA)

# The evaluation with snapshots that have groups too
# (docs/evaluation.md): for each number of GROUPS, the most records of
# a group, how many of the ten best records of a search "search -a"
# prints, for each number of groups in NEAR.
GROUPS ?= 16 64 256
NEAR ?= 1 2 4 8 16 32 64
eval-groups:
	$(AIL) build
	$(AIL) build chunk
	$(AIL) build example-eval
	$(AIL) build example-recall
	$(AIL) build embed
	EVAL_GROUPS="$(GROUPS)" EVAL_NEAR="$(NEAR)" tools/eval.sh $(AIL) $(CORPORA)

# The index of a repository, which the MCP server is given to search
# (docs/mcp.md): the files that the git repository in the directory REPO
# has at the revision AT, cut and embedded as the example does it, in
# the snapshot IDX, or build/index/<the name of the directory>.idx.
# Without REPO it is this repository, so that a clone has an index to
# try: build/index/aildb.idx. It needs a running Ollama with
# nomic-embed-text, as the example does. The three are given to the
# shell between double quotes, so a path may have spaces in it; the
# name of the directory is found by the shell for the same reason,
# since a function of make would take such a path for several.
REPO ?= .
AT ?= HEAD
index:
	$(AIL) build
	$(AIL) build chunk
	$(AIL) build embed
	@repo="$(REPO)"; idx="$(IDX)"; \
	[ -n "$$idx" ] || idx="$(B)/index/$$(basename "$$(cd "$$repo" 2>/dev/null && pwd)").idx"; \
	echo "tools/index.sh $$repo $$idx $(AT)"; \
	tools/index.sh "$$repo" "$$idx" "$(AT)"

# The MCP server alone, mcp/ (docs/mcp.md), a package of its own: its
# test and its indentation, which make test runs too.
mcp-test:
	$(AIL) build
	cd mcp && $(AILCMD) test && $(AILCMD) fmt --check

# The archive of a release (README.md, "The executable"): the
# executable of the revision REV, by default the tag of the version in
# Ailfile, built by this command of AIL from the sources that git has at
# that revision, with LICENSE, NOTICE and a file BUILD that names the
# two revisions: build/dist/aildb-<version>-x86_64-linux.tar.gz and its
# .sha256, and for a revision that is compiled for Windows too the
# same with "windows" in the name, the executables of Windows.
# dist-check unpacks the first in a container that has no AIL, of the
# image IMAGE, and runs build, check and search there; the container
# is run by podman, or by docker where there is no podman, or by the
# command that CONTAINER names.
# dist-check-windows unpacks the second where its programs can be
# started, on a machine with Windows from WSL or with Wine (RUN=wine),
# in a new directory below WORK or below the temporary files, and has
# them do the same (tools/dist-check-windows.sh).
REV ?= v$(shell sed -n 's/^version //p' Ailfile)
IMAGE ?= docker.io/library/debian:stable-slim
dist:
	tools/dist.sh $(REV) $(AIL)

dist-check:
	tools/dist-check.sh $(IMAGE)

dist-check-windows:
	tools/dist-check-windows.sh "$(WORK)"

# The image of aildb (docs/container.md): podman, or the command that
# CONTAINER names, builds Containerfile from the files of the checkout
# as they are, with no AIL on the machine, into the image TAG with the
# version of Ailfile, and "latest". Its labels name that version and
# the commit of the checkout, which is not all if the checkout has
# changes. image-check runs build, check, search and index in
# containers of it, on a directory that is mounted
# (tools/image-check.sh).
TAG ?= localhost/aildb
VERSION := $(shell sed -n 's/^version //p' Ailfile)
image:
	$(or $(CONTAINER),podman) build -f Containerfile -t $(TAG):$(VERSION) -t $(TAG):latest \
		--label org.opencontainers.image.version=$(VERSION) \
		--label org.opencontainers.image.revision=$$(git rev-parse HEAD) \
		--label org.opencontainers.image.source=https://github.com/CristianosLeite/aildb \
		--label org.opencontainers.image.licenses=Apache-2.0 .

image-check:
	CONTAINER="$(CONTAINER)" tools/image-check.sh $(TAG):$(VERSION)

# A search in words in a pod of podman, with a llama-server of
# llama.cpp beside aildb (tools/pod-check.sh, docs/container.md): the
# model file MODEL, of the host, and the directory DIR, docs if none
# is named, of which a copy is indexed. DEVICE names a device that the
# server is given, nvidia.com/gpu=all for the cards of NVIDIA, and the
# check then fails unless layers of the model are on one. It needs the
# image of make image and that of the server, which podman pulls.
pod-check:
	CONTAINER="$(CONTAINER)" IMAGE=$(TAG):$(VERSION) DEVICE="$(DEVICE)" tools/pod-check.sh "$(MODEL)" $(DIR)

clean:
	$(AIL) clean

.PHONY: all test test-windows example eval eval-groups eval-variants index mcp-test dist dist-check dist-check-windows image image-check pod-check clean
