#!/bin/sh
# tools/pdfs.sh DIRECTORY -- what the reader of an index takes of the
# PDF files of a directory, beside pdftotext: make pdfs DIR=DIRECTORY.
#
# examples/pdfs.rs cuts every PDF file under DIRECTORY as `aildb
# index` does and counts the files by what came of them, and gives
# each to pdftotext of poppler, which must be installed. It prints
# counts and no name of a file.
set -eu

[ $# -eq 1 ] || { echo "usage: tools/pdfs.sh DIRECTORY" >&2; exit 2; }
command -v pdftotext >/dev/null 2>&1 || { echo "tools/pdfs.sh: pdftotext is not installed" >&2; exit 2; }
dir=$(cd "$1" && pwd)
top=$(cd "$(dirname "$0")/.." && pwd)
cd "$top"
bin=${CARGO_TARGET_DIR:-target}/release

cargo build --release --example pdfs
"$bin/examples/pdfs" "$dir"
