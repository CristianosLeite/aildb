#!/bin/sh
# tools/eval.sh MODEL [CORPUS]... -- the retrieval evaluation of
# docs/evaluation.md: make eval MODEL=FILE.
#
# For each corpus of example/eval (all of them if none is named) the
# repository of <corpus>.pin is cloned at its revision into
# build/eval/<corpus>, indexed with the model file MODEL, and searched
# for the queries of <corpus>.tsv; examples/eval.rs prints the place of
# each query and the figures of the corpus. The report is
# build/eval/report.txt.
#
# DOCUMENT_PREFIX and QUERY_PREFIX are what the model asks for before a
# text; those of nomic-embed-text if they are not set. INDEX_OPTIONS is
# given to aildb index as it is. FEATURES names the feature of a
# graphics card the commands are built with, and AILDB_DEVICE the
# device. It needs git and the network the first time, and takes the
# time of embedding every file of each corpus, which it prints: an
# index that is there and is of this model and these prefixes is
# refreshed and not made, in no time that says anything.
set -eu

[ $# -ge 1 ] || { echo "usage: tools/eval.sh MODEL [CORPUS]..." >&2; exit 2; }
model=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
shift
top=$(cd "$(dirname "$0")/.." && pwd)
cd "$top"
[ $# -ge 1 ] || set -- $(ls example/eval/*.pin | sed 's|.*/||; s|\.pin$||')
: "${DOCUMENT_PREFIX=search_document: }"
: "${QUERY_PREFIX=search_query: }"
: "${INDEX_OPTIONS=--int8 on}"

# shellcheck disable=SC2086
cargo build --release ${FEATURES:+--features "$FEATURES"} --example eval --bin aildb
# where cargo put them
bin=${CARGO_TARGET_DIR:-target}/release
mkdir -p build/eval
report=build/eval/report.txt
{
	echo "model $(basename "$model"), sha256 $(sha256sum "$model" | cut -d' ' -f1)"
	echo "aildb $(git rev-parse HEAD), $(date -u +%Y-%m-%d)${FEATURES:+, built with $FEATURES}${AILDB_DEVICE:+, on $AILDB_DEVICE}"
} > "$report"

for corpus in "$@"; do
	read -r url revision < "example/eval/$corpus.pin"
	dir=build/eval/$corpus
	if [ ! -d "$dir/.git" ]; then
		git init -q "$dir"
		git -C "$dir" remote add origin "$url"
	fi
	if [ "$(git -C "$dir" rev-parse -q --verify HEAD 2>/dev/null || true)" != "$revision" ]; then
		git -C "$dir" fetch -q --depth 1 origin "$revision"
		git -C "$dir" checkout -q --detach FETCH_HEAD
	fi
	# what a corpus printed goes to the report when all of it is
	# there: a step that fails ends the run with what it said
	part=build/eval/$corpus.txt
	{
		echo
		echo "== $corpus, $url at $revision"
		began=$(date +%s.%N)
		# shellcheck disable=SC2086
		"$bin/aildb" index "$dir" -m "$model" \
			--document-prefix "$DOCUMENT_PREFIX" --query-prefix "$QUERY_PREFIX" $INDEX_OPTIONS
		echo "indexed in $(echo "$(date +%s.%N) - $began" | bc | sed 's/^\./0./; s/\(\.[0-9][0-9]\).*/\1/') s"
		"$bin/examples/eval" "$dir" "example/eval/$corpus.tsv"
	} > "$part" || { cat "$part"; exit 1; }
	tee -a "$report" < "$part"
done
