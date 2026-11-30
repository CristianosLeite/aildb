#!/bin/sh
# tools/dist-check-windows.sh [DIRECTORY] -- try the archive for Windows
# of make dist (make dist-check-windows) where its programs can be
# started: on a machine with Windows, from WSL, which starts a program
# of Windows by its path, or from a shell of Windows (Git Bash); or
# with Wine, by RUN=wine. The checksum is verified, the archive
# unpacked in DIRECTORY, which must be on a file system of Windows
# (from WSL a directory below /mnt/c, since on the file system of WSL a
# program of Windows cannot lock and rename), and the programs do what
# tools/dist-check.sh has those of the archive for Linux do, with the
# same inputs: aildb.exe builds a snapshot of two records, checks it
# and searches it; a directory of two files is indexed and searched by
# text; a third file is written and the search made again, which is to
# find it with no command between; the same search is made through
# aildb-mcp.exe; and the providers that are shipped say their usage,
# the one for a llama-server too if the archive has it. What they print is compared with the lines below, which are
# those of tools/dist-check.sh.
#
# The provider is a file of two lines for cmd.exe, since the archive
# has no program that answers without a model: its vector is (1,0) for
# a request with "alpha" in it and (0,1) for any other. Nothing asks a
# network. Without DIRECTORY the archive is unpacked in a new directory
# of the temporary files of Windows.
set -eu
d=build/dist
set -- "${1:-}" "$d"/aildb-*-x86_64-windows.tar.gz
[ -f "$2" ] && [ $# -eq 2 ] || { echo "dist-check-windows: run make dist first, with an AIL that has the compiler for Windows" >&2; exit 1; }
work=$1
archive=$(readlink -f "$2")
run=${RUN:-}
# the path Windows has for a path of this shell
winpath() {
	if command -v wslpath >/dev/null 2>&1; then wslpath -w "$1"
	elif command -v cygpath >/dev/null 2>&1; then cygpath -w "$1"
	elif command -v winepath >/dev/null 2>&1; then winepath -w "$1"
	else echo "dist-check-windows: no wslpath, cygpath or winepath to name a path for Windows" >&2; exit 1
	fi
}
if [ -z "$work" ]; then
	if command -v wslpath >/dev/null 2>&1; then
		t=$(cd /mnt/c && cmd.exe /c 'echo %TEMP%' 2>/dev/null | tr -d '\r')
		work=$(wslpath -u "$t")/aildb-dist-check.$$
	else
		work=${TMPDIR:-/tmp}/aildb-dist-check.$$
	fi
fi
want='{"records":2,"dimension":2,"model":"m","source_revision":"r"}
{"records":2,"dimension":2,"model":"m","source_revision":"r"}
{"source_revision":"r","model":"m"}
{"rank":1,"score":1.000000,"score_bits":"3ff0000000000000","path":"a.aiw","start_line":1,"end_line":9}
{"rank":2,"score":0.000000,"score_bits":"0000000000000000","path":"b.md","start_line":2,"end_line":3}
{"records":2,"dimension":2,"model":"m","source_revision":null,"files":2,"embedded":2,"published":true}
{"source_revision":null,"model":"m"}
{"rank":1,"score":1.000000,"score_bits":"3ff0000000000000","path":"a.txt","start_line":1,"end_line":1}
{"rank":2,"score":0.000000,"score_bits":"0000000000000000","path":"b.txt","start_line":1,"end_line":1}
{"source_revision":null,"model":"m"}
{"rank":1,"score":1.000000,"score_bits":"3ff0000000000000","path":"a.txt","start_line":1,"end_line":1}
{"rank":2,"score":1.000000,"score_bits":"3ff0000000000000","path":"c.txt","start_line":1,"end_line":1}
{"rank":3,"score":0.000000,"score_bits":"0000000000000000","path":"b.txt","start_line":1,"end_line":1}
mcp: 3 hits, the second c.txt
aildb-llama: status 2
aildb-ollama: status 2'
# an archive that has the provider for a llama-server, by its list
if tar -tzf "$archive" | grep -q '/aildb-llama-server\.exe$'; then want="$want
aildb-llama-server: status 2"; fi
rm -rf "$work"
mkdir -p "$work"
( cd "$(dirname "$archive")" && sha256sum -c --quiet "$(basename "$archive").sha256" )
got=$(
	cd "$work"
	tar -xzf "$archive"
	cd aildb-*
	test -s LICENSE
	test -s NOTICE
	test -s BUILD
	chmod +x ./*.exe 2>/dev/null || true
	printf '\000\000\200\077\000\000\000\000\000\000\000\000\000\000\200\077' > v.bin
	printf '\000\000\200\077\000\000\000\000' > q.bin
	printf 'a.aiw\t1\t9\tail\nb.md\t2\t3\tmarkdown\n' > m.tsv
	$run ./aildb.exe build -o x.idx -v v.bin -m m.tsv -d 2 -i m -r r
	$run ./aildb.exe check x.idx
	$run ./aildb.exe search x.idx -k 5 -i m < q.bin
	# the index of a directory and the search by text, with the
	# allowed commands noted in this directory and not in the user's
	here=$(winpath "$PWD")
	APPDATA=$here\\config
	export APPDATA
	WSLENV=APPDATA${WSLENV:+:$WSLENV}
	export WSLENV
	mkdir config
	printf '@echo off\r\nfindstr alpha >nul && (echo {"aildb":1,"embeddings":[{"index":0,"vector":[1,0]}]}) || (echo {"aildb":1,"embeddings":[{"index":0,"vector":[0,1]}]})\r\n' > provider.cmd
	mkdir proj
	printf 'alpha one\n' > proj/a.txt
	printf 'beta two\n' > proj/b.txt
	$run ./aildb.exe index proj -i m -d 2 -b 1 -f "$here\\provider.cmd" -- 'C:\Windows\System32\cmd.exe' /c "$here\\provider.cmd"
	$run ./aildb.exe search proj --text "the alpha" -k 5
	printf 'alpha again\n' > proj/c.txt
	$run ./aildb.exe search proj --text "the alpha" -k 5
	{
		echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"check","version":"0"}}}'
		echo '{"jsonrpc":"2.0","method":"notifications/initialized"}'
		echo '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"search","arguments":{"query":"the alpha","k":5}}}'
		sleep 5
	} | $run ./aildb-mcp.exe -d proj -a "$here\\aildb.exe" > mcp.out
	tail -n 1 mcp.out | grep -q '"isError":false'
	hits=$(tail -n 1 mcp.out | sed 's/structuredContent.*//' | grep -o 'rank' | wc -l)
	second=$(tail -n 1 mcp.out | sed 's/.*structuredContent//' | grep -o '"rank":2[^}]*' | grep -o '[a-z]\.txt')
	echo "mcp: $hits hits, the second $second"
	for p in aildb-llama aildb-ollama aildb-llama-server; do
		test -f ./$p.exe || continue
		st=0
		$run ./$p.exe -x </dev/null 2>/dev/null || st=$?
		echo "$p: status $st"
	done
) || { echo "dist-check-windows: a step failed in $work" >&2; exit 1; }
got=$(printf '%s\n' "$got" | tr -d '\r')
if [ "$got" = "$want" ]; then
	echo "dist-check-windows: $(basename "$archive") builds, checks and searches, and indexes and searches a directory by text, on Windows"
	rm -rf "$work"
else
	echo "dist-check-windows: $(basename "$archive") printed, in $work" >&2
	echo "$got" >&2
	exit 1
fi
