#!/bin/sh
# tools/dist-check-windows.sh [DIRECTORY] -- try the archive for Windows
# of make dist (make dist-check-windows) where its programs can be
# started: on a machine with Windows, from WSL, which starts a program
# of Windows by its path, or from a shell of Windows (Git Bash); or
# with Wine, by RUN=wine. The checksum is verified, the archive
# unpacked in a new directory below DIRECTORY, which must be on a file
# system of Windows (from WSL a directory below /mnt/c, since on the
# file system of WSL a program of Windows cannot lock and rename) and
# of which nothing else is touched, and the programs do what
# tools/dist-check.sh has those of the archive for Linux do, with the
# same inputs: aildb.exe builds a snapshot of two records, checks it
# and searches it; a directory of two files is indexed and searched by
# text; a third file is written and the search made again, which is to
# find it with no command between; the same search is made through
# aildb-mcp.exe; and the providers that are shipped say their usage.
# What they print is compared with the lines below, which are those of
# tools/dist-check.sh.
#
# Which programs the archive is to have is read from the sources it was
# made of, build/dist/src as tools/dist.sh leaves them, and not from the
# archive: the provider for a llama-server is asked of every archive of
# a revision that has adapters/llamaserver.aiw, and an archive without
# a program its revision has fails the check. The sources are taken for
# those of the archive only if build/dist/src.revision, which
# tools/dist.sh writes when it takes them out of git, names the commit
# that the file BUILD of the archive names: an archive put beside the
# sources of another revision fails the check before anything is run.
#
# The provider is a file of two lines for cmd.exe, since the archive
# has no program that answers without a model: its vector is (1,0) for
# a request with "alpha" in it and (0,1) for any other. Nothing asks a
# network, and git is told not to look for a work tree above what was
# unpacked, so that the directory is indexed as one outside a work tree
# wherever DIRECTORY is. Without DIRECTORY the new directory is made among the
# temporary files of Windows. It is removed after a check that passed
# and left, with its name said, after one that did not.
set -eu
[ $# -le 1 ] || { echo "usage: tools/dist-check-windows.sh [DIRECTORY]" >&2; exit 2; }
d=build/dist
set -- "${1:-}" "$d"/aildb-*-x86_64-windows.tar.gz
[ -f "$2" ] && [ $# -eq 2 ] || { echo "dist-check-windows: run make dist first, with an AIL that has the compiler for Windows" >&2; exit 1; }
work=$1
archive=$(readlink -f "$2")
( cd "$(dirname "$archive")" && sha256sum -c --quiet "$(basename "$archive").sha256" )
src=$d/src
[ -f "$src/Ailfile" ] || { echo "dist-check-windows: $src has not the sources the archive was made of: run make dist" >&2; exit 1; }
name=$(basename "$archive" .tar.gz)
built=$(tar -xzOf "$archive" "$name/BUILD" 2>/dev/null | sed -n 's/^aildb: \([0-9a-f][0-9a-f]*\) .*/\1/p')
staged=$(cat "$d/src.revision" 2>/dev/null) || staged=
[ -n "$built" ] && [ "$built" = "$staged" ] || {
	echo "dist-check-windows: $src is not the sources of $name.tar.gz, whose BUILD names ${built:-no commit}, where $d/src.revision names ${staged:-none}: run make dist" >&2; exit 1; }
providers='aildb-llama aildb-ollama'
[ ! -f "$src/adapters/llamaserver.aiw" ] || providers="$providers aildb-llama-server"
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
		work=$(wslpath -u "$t")
	else
		work=${TMPDIR:-/tmp}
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
# and the provider for a llama-server, for a revision that has it
case $providers in *aildb-llama-server) want="$want
aildb-llama-server: status 2" ;; esac
# a directory of this run alone: what was in the one that was named is
# not looked at, and only what is made here is removed
mkdir -p "$work"
work=$(mktemp -d "$work/aildb-dist-check.XXXXXX")
# The steps run in a shell of their own that is no part of a list with
# || or &&: in such a list the shell does not end at a command that
# failed, and only what the last one printed would say so. Each step
# has its name, for the line of a failure, and what it prints is kept
# in a file beside what was unpacked.
log=$work/steps.out
(
	step='the archive unpacked'
	trap 'st=$?; [ "$st" -eq 0 ] || echo "dist-check-windows: failed with the status $st at: $step, in $work" >&2' EXIT
	cd "$work"
	tar -xzf "$archive"
	cd aildb-*
	step='LICENSE, NOTICE and BUILD, each with something in it'
	test -s LICENSE
	test -s NOTICE
	test -s BUILD
	chmod +x ./*.exe 2>/dev/null || true
	printf '\000\000\200\077\000\000\000\000\000\000\000\000\000\000\200\077' > v.bin
	printf '\000\000\200\077\000\000\000\000' > q.bin
	printf 'a.aiw\t1\t9\tail\nb.md\t2\t3\tmarkdown\n' > m.tsv
	step='aildb.exe build'
	$run ./aildb.exe build -o x.idx -v v.bin -m m.tsv -d 2 -i m -r r
	step='aildb.exe check'
	$run ./aildb.exe check x.idx
	step='aildb.exe search of the snapshot'
	$run ./aildb.exe search x.idx -k 5 -i m < q.bin
	# the index of a directory and the search by text, with the
	# allowed commands noted in this directory and not in the user's
	here=$(winpath "$PWD")
	APPDATA=$here\\config
	export APPDATA
	WSLENV=APPDATA${WSLENV:+:$WSLENV}
	export WSLENV
	mkdir config
	# DIRECTORY may be in a work tree of git, build/ of a checkout for
	# one, and aildb would then index what git lists there: nothing,
	# where the directory is ignored. git is not to look above this
	# directory, as the tests of an indexed directory have it
	# (tests/lib/dir.aiw), so that the three files are indexed as
	# files outside a work tree.
	GIT_CEILING_DIRECTORIES=$here
	export GIT_CEILING_DIRECTORIES
	WSLENV=GIT_CEILING_DIRECTORIES:$WSLENV
	printf '@echo off\r\nfindstr alpha >nul && (echo {"aildb":1,"embeddings":[{"index":0,"vector":[1,0]}]}) || (echo {"aildb":1,"embeddings":[{"index":0,"vector":[0,1]}]})\r\n' > provider.cmd
	mkdir proj
	printf 'alpha one\n' > proj/a.txt
	printf 'beta two\n' > proj/b.txt
	# A shell of Windows (Git Bash, MSYS2) takes an argument that
	# starts with a slash for a path of its own and gives a program of
	# Windows the path Windows has for it: /c would reach aildb.exe as
	# C:/, be kept so in the configuration, and cmd.exe would read the
	# request as its commands. The variable names what is left as it
	# is; another shell does nothing with it.
	MSYS2_ARG_CONV_EXCL=/c
	export MSYS2_ARG_CONV_EXCL
	step='aildb.exe index of a directory'
	$run ./aildb.exe index proj -i m -d 2 -b 1 -f "$here\\provider.cmd" -- 'C:\Windows\System32\cmd.exe' /c "$here\\provider.cmd"
	step='aildb.exe search by text'
	$run ./aildb.exe search proj --text "the alpha" -k 5
	printf 'alpha again\n' > proj/c.txt
	step='aildb.exe search by text after a third file'
	$run ./aildb.exe search proj --text "the alpha" -k 5
	# the server is to end with 0 when its input ends, and the last
	# line it printed is to be the result of a call that succeeded
	step='the search through aildb-mcp.exe'
	st=0
	{
		echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"check","version":"0"}}}'
		echo '{"jsonrpc":"2.0","method":"notifications/initialized"}'
		echo '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"search","arguments":{"query":"the alpha","k":5}}}'
		sleep 5
	} | $run ./aildb-mcp.exe -d proj -a "$here\\aildb.exe" > mcp.out || st=$?
	[ "$st" -eq 0 ] || { echo "dist-check-windows: aildb-mcp.exe ended with the status $st" >&2; exit 1; }
	last=$(tail -n 1 mcp.out)
	case $last in
	*'"isError":false'*) ;;
	*) echo "dist-check-windows: the call of aildb-mcp.exe did not succeed: $last" >&2; exit 1 ;;
	esac
	hits=$(printf '%s\n' "$last" | sed 's/structuredContent.*//' | grep -o 'rank' | wc -l)
	second=$(printf '%s\n' "$last" | sed 's/.*structuredContent//' | grep -o '"rank":2[^}]*' | grep -o '[a-z]\.txt')
	echo "mcp: $hits hits, the second $second"
	step='the usage of a provider'
	for p in $providers; do
		test -f ./$p.exe || { echo "dist-check-windows: the archive has no $p.exe, which its revision has" >&2; exit 1; }
		st=0
		$run ./$p.exe -x </dev/null 2>/dev/null || st=$?
		echo "$p: status $st"
	done
) > "$log"
got=$(tr -d '\r' < "$log")
if [ "$got" = "$want" ]; then
	echo "dist-check-windows: $(basename "$archive") builds, checks and searches, and indexes and searches a directory by text, on Windows"
	rm -rf "$work"
else
	echo "dist-check-windows: $(basename "$archive") printed, in $work" >&2
	echo "$got" >&2
	exit 1
fi
