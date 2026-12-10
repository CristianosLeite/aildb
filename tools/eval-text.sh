#!/bin/sh
# tools/eval-text.sh MODEL -- the evaluation of a large collection of
# texts of docs/evaluation.md: make eval-text MODEL=FILE.
#
# The collection of example/eval-text/collection.pin, a line with the
# address of a tar archive and its SHA-256, is fetched into
# build/eval-text and checked: passages of text, queries in words and
# for each query the passages that answer it. examples/eval_text.rs has
# the model MODEL, a file of GGUF, embed the first N passages
# (1000000) and the queries that one of them answers; aildb build
# makes an index of the vectors with the integers of 8 bits and
# groups; and the example searches it for each query, exactly and with
# recall. The report is build/eval-text/report.txt.
#
# The embedding takes hours on a processor. FEATURES names the feature
# of a graphics card the commands are built with, and AILDB_DEVICE the
# device; DOCUMENT_PREFIX and QUERY_PREFIX are put before a text, as
# the model asks. What is fetched and what is embedded are kept, and a
# run that was ended goes on with the passage after the last whose
# vector it has, if those vectors are of this collection, model and
# prefix of a document, each file by its SHA-256; otherwise it embeds
# every passage again.
#
# It needs curl, tar, the network the first time, and about 8 GB of
# the disk for a million passages of 768 dimensions.
set -eu

[ $# -eq 1 ] || { echo "usage: tools/eval-text.sh MODEL" >&2; exit 2; }
model=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
top=$(cd "$(dirname "$0")/.." && pwd)
cd "$top"
read -r url sum < example/eval-text/collection.pin
count=${N-1000000}
dir=build/eval-text
mkdir -p "$dir"
archive=$dir/$(basename "$url")
bin=${CARGO_TARGET_DIR:-target}/release

if [ ! -f "$archive" ]; then
	curl -L --fail --retry 3 -o "$archive.part" "$url"
	mv "$archive.part" "$archive"
fi
echo "$sum  $archive" | sha256sum -c - >/dev/null || {
	echo "eval-text: $archive is not the archive of collection.pin" >&2
	exit 1
}
if [ ! -f "$dir/collection.tsv" ]; then
	tar -xzf "$archive" -C "$dir" collection.tsv queries.dev.small.tsv qrels.dev.small.tsv
fi

# shellcheck disable=SC2086
cargo build --release ${FEATURES:+--features "$FEATURES"} --example eval_text --bin aildb
report=$dir/report.txt
{
	echo "collection $(basename "$url"), sha256 $sum"
	echo "model $(basename "$model"), sha256 $(sha256sum "$model" | cut -d' ' -f1)"
	echo "aildb $(git rev-parse HEAD), $(date -u +%Y-%m-%d)"
} > "$report"
part=$dir/part.txt
{
	"$bin/examples/eval_text" embed "$dir" "$model" "$count"
	started=$(date +%s)
	"$bin/aildb" build "$dir/index.aildb" -r "$dir/records.jsonl" -v "$dir/vectors.f32" \
		-d "$(cat "$dir/dimension")" --int8 -g
	echo "built in $(($(date +%s) - started)) s"
	"$bin/examples/eval_text" search "$dir/index.aildb" "$dir"
} > "$part" || { cat "$part"; exit 1; }
tee -a "$report" < "$part"
