#!/bin/sh
# tools/eval-pt.sh MODEL -- the evaluation in Portuguese of
# docs/evaluation.md: make eval-pt MODEL=FILE.
#
# The texts of example/eval-pt/texts, technical notes in Portuguese
# that were written for it, are copied into build/eval-pt/<model>,
# indexed there with the model file MODEL, and searched for the
# queries of example/eval-pt/queries.tsv: a query in the words of its
# text, one in other words, one that is a code of the text, and
# queries that no text answers. examples/eval.rs prints the place and
# the first score of each query, the figures of each kind and what a
# least score would tell apart. Then every query is asked of aildb
# search --text, a process each, which loads the model, and the median
# of their times is printed. The report is
# build/eval-pt/<model>.txt.
#
# DOCUMENT_PREFIX and QUERY_PREFIX are what the model asks for before a
# text; those of nomic-embed-text if they are not set. INDEX_OPTIONS is
# given to aildb index as it is: chunks of 12 lines, so that a text is
# several records and the line of a query tells them apart. FEATURES
# names the feature of a graphics card the commands are built with,
# and AILDB_DEVICE the device. It needs no network.
set -eu

[ $# -eq 1 ] || { echo "usage: tools/eval-pt.sh MODEL" >&2; exit 2; }
model=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
top=$(cd "$(dirname "$0")/.." && pwd)
cd "$top"
: "${DOCUMENT_PREFIX=search_document: }"
: "${QUERY_PREFIX=search_query: }"
: "${INDEX_OPTIONS=--int8 on --lines 12}"

# shellcheck disable=SC2086
cargo build --release ${FEATURES:+--features "$FEATURES"} --example eval --bin aildb
# where cargo put them
bin=${CARGO_TARGET_DIR:-target}/release
name=$(basename "$model")
dir=build/eval-pt/$name
rm -rf "$dir"
mkdir -p "$dir"
cp example/eval-pt/texts/* "$dir/"
report=build/eval-pt/$name.txt
# git is not asked which files are of the directory: it is in the
# work tree of this repository, which ignores it
export GIT_CEILING_DIRECTORIES="$top/build/eval-pt"
{
	echo "model $name, sha256 $(sha256sum "$model" | cut -d' ' -f1)"
	echo "aildb $(git rev-parse HEAD), $(date -u +%Y-%m-%d)${FEATURES:+, built with $FEATURES}${AILDB_DEVICE:+, on $AILDB_DEVICE}"
	echo
	began=$(date +%s.%N)
	# shellcheck disable=SC2086
	"$bin/aildb" index "$dir" -m "$model" \
		--document-prefix "$DOCUMENT_PREFIX" --query-prefix "$QUERY_PREFIX" $INDEX_OPTIONS
	echo "indexed in $(echo "$(date +%s.%N) - $began" | bc | sed 's/^\./0./; s/\(\.[0-9][0-9]\).*/\1/') s"
	echo
	"$bin/examples/eval" "$dir" example/eval-pt/queries.tsv
	# each query once more, by a process that loads the model for it
	times=$dir/.times
	: > "$times"
	while IFS="$(printf '\t')" read -r _ words _ _; do
		began=$(date +%s%N)
		"$bin/aildb" search "$dir" --stale --text "$words" -k 3 > /dev/null
		echo $(( ($(date +%s%N) - began) / 1000000 )) >> "$times"
	done < example/eval-pt/queries.tsv
	count=$(wc -l < "$times")
	echo "aildb search --text, a process for each of $count queries: $(sort -n "$times" | sed -n "$(( (count + 1) / 2 ))p") ms at the median"
	rm -f "$times"
} > "$report.part" || { cat "$report.part"; exit 1; }
mv "$report.part" "$report"
cat "$report"
