#!/bin/sh
# tools/eval-large.sh -- the evaluation of a large collection of
# docs/evaluation.md: make eval-large.
#
# The collection of example/eval-large/collection.pin, a line with the
# address of a zip archive, its SHA-256 and the name of the text file
# in it, is fetched into build/eval-large and checked. It is word
# vectors that were published, so no model embeds anything.
# examples/eval_large.rs cuts the text into the records, the vectors
# and the queries of a build, every thousandth word a query and no
# record; aildb build makes an index of them with the integers of 8
# bits and groups; and the example searches it for each query, exactly
# and with recall. The report is build/eval-large/report.txt.
#
# It needs curl, unzip, the network the first time, and about four
# times the bytes of the archive on the disk. What is fetched and what
# is cut are kept, and a second run starts at the build.
set -eu

top=$(cd "$(dirname "$0")/.." && pwd)
cd "$top"
read -r url sum member < example/eval-large/collection.pin
dir=build/eval-large
mkdir -p "$dir"
archive=$dir/$(basename "$url")
bin=${CARGO_TARGET_DIR:-target}/release

if [ ! -f "$archive" ]; then
	curl -L --fail --retry 3 -o "$archive.part" "$url"
	mv "$archive.part" "$archive"
fi
echo "$sum  $archive" | sha256sum -c - >/dev/null || {
	echo "eval-large: $archive is not the archive of collection.pin" >&2
	exit 1
}

cargo build --release --example eval_large --bin aildb
report=$dir/report.txt
{
	echo "collection $(basename "$url"), sha256 $sum"
	echo "aildb $(git rev-parse HEAD), $(date -u +%Y-%m-%d)"
} > "$report"
part=$dir/part.txt
{
	if [ ! -f "$dir/dimension" ]; then
		unzip -p "$archive" "$member" | "$bin/examples/eval_large" cut "$dir"
	fi
	started=$(date +%s)
	"$bin/aildb" build "$dir/index.aildb" -r "$dir/records.jsonl" -v "$dir/vectors.f32" \
		-d "$(cat "$dir/dimension")" --int8 -g
	echo "built in $(($(date +%s) - started)) s"
	"$bin/examples/eval_large" search "$dir/index.aildb" "$dir/queries.f32"
} > "$part" 2>&1 || { cat "$part"; exit 1; }
tee -a "$report" < "$part"
