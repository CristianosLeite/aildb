#!/bin/sh
# tools/answer.sh MODEL GENERATOR LLAMA -- from a search to an answer,
# of docs/evaluation.md: make answer MODEL=FILE GENERATOR=FILE
# LLAMA=PROGRAM.
#
# aildb finds passages; a model that generates text writes the answer,
# and is no part of aildb. The texts of example/eval-pt/texts are
# copied into a directory made for the run in build/answer and
# taken away at its end, and indexed there with the embedding
# model MODEL. examples/answer.rs then searches them for each question
# of example/answer/questions.tsv and gives the passages it found,
# each under its name, which is its file and its lines, to LLAMA, the
# program llama-completion of llama.cpp, with the model file GENERATOR
# and the instructions of SYSTEM, example/answer/system.txt if it is
# not set. It prints the
# passages and the answer of each question, whether the answer names a
# passage of the text that has it, or says that it does not know where
# no text has one, and the time of the search and of the generation
# apart. The report is build/answer/report.txt, and the status is 1 if
# a question was not as expected.
#
# DOCUMENT_PREFIX and QUERY_PREFIX are what the embedding model asks
# for before a text; those of nomic-embed-text if they are not set.
# PASSAGES is how many passages a question is given, 4 if it is not
# set. example/answer/system-no-think.txt is the same instructions
# with the word by which a model of Qwen3 is told to write no thought
# before its answer. FEATURES names the feature of a graphics card aildb is built
# with. It needs the two model files, a llama.cpp that is built, and
# no network.
set -eu

[ $# -eq 3 ] || { echo "usage: tools/answer.sh MODEL GENERATOR LLAMA" >&2; exit 2; }
absolute() { echo "$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"; }
model=$(absolute "$1")
generator=$(absolute "$2")
llama=$(absolute "$3")
top=$(cd "$(dirname "$0")/.." && pwd)
cd "$top"
: "${DOCUMENT_PREFIX=search_document: }"
: "${QUERY_PREFIX=search_query: }"
: "${PASSAGES=4}"
: "${SYSTEM=example/answer/system.txt}"

# shellcheck disable=SC2086
cargo build --release ${FEATURES:+--features "$FEATURES"} --example answer --bin aildb
bin=${CARGO_TARGET_DIR:-target}/release
report=build/answer/report.txt
# a link is no report, whether what it names is there or not: a
# link to nothing would be replaced by the report, and not followed
if [ -L "$report" ] || { [ -e "$report" ] && [ ! -f "$report" ]; }; then
	echo "tools/answer.sh: $report is no file of a report: it was left as it is" >&2
	exit 2
fi
# what the run writes beside its report is in a directory of its own,
# which is all that is taken away: the texts, their index and the
# lines of the report, which take the name of the report only when
# they are whole. The report of a run before this one is left as it is
# unless this one has every step done but the last, whose status 1
# says that an answer was not as expected and whose lines are the
# report all the same; two runs at a time write a report each
work=
ended() {
	status=$?
	if [ "$status" -gt 1 ] && [ -n "$work" ] && [ -f "$work/report.part" ]; then
		cat "$work/report.part" >&2
	fi
	[ -n "$work" ] && rm -rf "$work"
	exit "$status"
}
trap ended EXIT
mkdir -p build/answer
work=$(mktemp -d "$top/build/answer/run.XXXXXX")
dir=$work/texts
mkdir "$dir"
cp example/eval-pt/texts/* "$dir/"
# git is not asked which files are of the directory: it is in the
# work tree of this repository, which ignores it
export GIT_CEILING_DIRECTORIES="$top/build/answer"
status=0
{
	echo "embedding model $(basename "$model"), sha256 $(sha256sum "$model" | cut -d' ' -f1)"
	echo "generator $(basename "$generator"), sha256 $(sha256sum "$generator" | cut -d' ' -f1)"
	echo "$("$llama" --version 2>&1 | grep '^version' || echo "$llama")"
	echo "aildb $(git rev-parse HEAD), $(date -u +%Y-%m-%d)${FEATURES:+, built with $FEATURES}"
	echo "instructions $SYSTEM, $PASSAGES passages for a question"
	echo
	"$bin/aildb" index "$dir" -m "$model" \
		--document-prefix "$DOCUMENT_PREFIX" --query-prefix "$QUERY_PREFIX" --lines 12
	echo
	"$bin/examples/answer" "$dir" example/answer/questions.tsv "$SYSTEM" \
		"$llama" "$generator" "$PASSAGES" || status=$?
	# 1 is an answer that was not as expected; another status is a
	# question that was not asked to the end
	[ "$status" -le 1 ] || exit "$status"
} > "$work/report.part"
cat "$work/report.part"
mv "$work/report.part" "$report"
exit "$status"
