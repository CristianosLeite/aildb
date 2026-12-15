#!/bin/sh
# tools/eval-pt.sh MODEL -- the evaluation in Portuguese of
# docs/evaluation.md: make eval-pt MODEL=FILE.
#
# The texts of example/eval-pt/texts, technical notes in Portuguese
# that were written for it, are copied into a directory that is made
# for the run in build/eval-pt and taken away at its end, indexed
# there with the model file MODEL, and searched for the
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
# and AILDB_DEVICE the device. OUT is another directory than
# build/eval-pt, and BIN a directory that has aildb and examples/eval
# built already, in which case nothing is built: the test of this
# script gives both. It needs no network.
#
# The report is written only by a run of which every step was done:
# the index, the evaluation and each search. Nothing that was there
# is taken away or written over but the report of a run before: the
# model may be in OUT, and so may a directory by its name.
set -eu

[ $# -eq 1 ] || { echo "usage: tools/eval-pt.sh MODEL" >&2; exit 2; }
model=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
top=$(cd "$(dirname "$0")/.." && pwd)
cd "$top"
: "${DOCUMENT_PREFIX=search_document: }"
: "${QUERY_PREFIX=search_query: }"
: "${INDEX_OPTIONS=--int8 on --lines 12}"

if [ -z "${BIN-}" ]; then
	# shellcheck disable=SC2086
	cargo build --release ${FEATURES:+--features "$FEATURES"} --example eval --bin aildb
	# where cargo put them
	BIN=${CARGO_TARGET_DIR:-target}/release
fi
bin=$BIN
: "${OUT=build/eval-pt}"
mkdir -p "$OUT"
out=$(cd "$OUT" && pwd)
name=$(basename "$model")
report=$out/$name.txt
# a link is no report, whether what it names is there or not: a
# link to nothing would be replaced by the report, and not followed
if [ -L "$report" ] || { [ -e "$report" ] && [ ! -f "$report" ]; }; then
	echo "tools/eval-pt.sh: $report is no file of a report: it was left as it is" >&2
	exit 2
fi
# what the run writes beside its report: a directory of its own, with
# a name that nothing has, which is all that is taken away. The lines
# of the report are written there too, and only the whole report
# takes the name that two runs of one model share: a run that goes
# on while another ends writes into no report but its own
work=
# A step that fails ends the run with its status, and the report of a
# run before it is left as it is: the lines of this one are shown and
# taken away.
ended() {
	status=$?
	if [ "$status" -ne 0 ] && [ -n "$work" ] && [ -f "$work/report.part" ]; then
		cat "$work/report.part" >&2
	fi
	[ -n "$work" ] && rm -rf "$work"
	exit "$status"
}
trap ended EXIT
work=$(mktemp -d "$out/run.XXXXXX")
dir=$work/texts
mkdir "$dir"
cp example/eval-pt/texts/* "$dir/"
# git is not asked which files are of the directory: it may be in a
# work tree that ignores it, as build/ is in that of this repository
export GIT_CEILING_DIRECTORIES="$out"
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
	times=$work/times
	: > "$times"
	while IFS="$(printf '\t')" read -r _ words _ _; do
		began=$(date +%s%N)
		"$bin/aildb" search "$dir" --stale --text "$words" -k 3 > /dev/null
		echo $(( ($(date +%s%N) - began) / 1000000 )) >> "$times"
	done < example/eval-pt/queries.tsv
	count=$(wc -l < "$times")
	echo "aildb search --text, a process for each of $count queries: $(sort -n "$times" | sed -n "$(( (count + 1) / 2 ))p") ms at the median"
} > "$work/report.part"
# shown as this run wrote it: by the name it then takes, it may be
# the report of a run that ended after this one
cat "$work/report.part"
mv "$work/report.part" "$report"
