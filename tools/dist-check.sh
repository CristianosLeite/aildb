#!/bin/sh
# tools/dist-check.sh [IMAGE] -- try the archive of make dist where
# there is no AIL (make dist-check): in a container of IMAGE, which
# podman runs without a network, or docker where there is no podman,
# the checksum is verified, the archive unpacked, and the executable
# builds a snapshot of two records, checks it and searches it. What the three commands print is compared with
# the lines below, which are what docs/usage.md says of these inputs:
# the vectors (1,0) and (0,1) and the query (1,0), whose cosines are
# exactly 1 and 0.
#
# The archive of a revision that has adapters/ has the index of a
# directory and the search by text (docs/install.md), which are tried
# too, with a
# provider that is a script of four lines written in the container, no
# model and no network: its vector is (1,0) for a text with "alpha" in
# it and (0,1) for any other. A directory of two files is indexed and
# searched by text; a third file is written and the search made again,
# which is to find it with no command between; the same search is made
# through aildb-mcp; and the providers that are shipped say their
# usage. The container has no git, so the directory is one that is in
# no work tree.
#
# Which programs the archive is to have is read from the sources it was
# made of, build/dist/src as tools/dist.sh leaves them, and not from the
# archive: aildb alone for a revision without adapters/, and else the
# two providers, aildb-mcp and, for a revision that has
# adapters/llamaserver.aiw, the provider for a llama-server. An archive
# without a program its revision has fails the check. The sources are
# taken for those of the archive only if build/dist/src.revision, which
# tools/dist.sh writes when it takes them out of git, names the commit
# that the file BUILD of the archive names: an archive put beside the
# sources of another revision fails the check before anything is run.
#
# CONTAINER names the command that runs the container, for a machine
# that has both or one of another name that takes the same arguments.
# The image is named with its registry, since podman asks which one a
# short name is of.
set -eu
image=${1:-docker.io/library/debian:stable-slim}
run=${CONTAINER:-}
if [ -z "$run" ]; then
	if command -v podman >/dev/null 2>&1; then
		run=podman
	elif command -v docker >/dev/null 2>&1; then
		run=docker
	else
		echo "dist-check: there is no podman and no docker to run the container with" >&2; exit 1
	fi
fi
d=build/dist
set -- "$d"/aildb-*-x86_64-linux.tar.gz
[ -f "$1" ] && [ $# -eq 1 ] || { echo "dist-check: run make dist first" >&2; exit 1; }
archive=$(basename "$1")
src=$d/src
[ -f "$src/Ailfile" ] || { echo "dist-check: $src has not the sources the archive was made of: run make dist" >&2; exit 1; }
built=$(tar -xzOf "$d/$archive" "${archive%.tar.gz}/BUILD" 2>/dev/null | sed -n 's/^aildb: \([0-9a-f][0-9a-f]*\) .*/\1/p')
staged=$(cat "$d/src.revision" 2>/dev/null) || staged=
[ -n "$built" ] && [ "$built" = "$staged" ] || {
	echo "dist-check: $src is not the sources of $archive, whose BUILD names ${built:-no commit}, where $d/src.revision names ${staged:-none}: run make dist" >&2; exit 1; }
providers=
[ ! -d "$src/adapters" ] || providers='aildb-llama aildb-ollama'
[ ! -f "$src/adapters/llamaserver.aiw" ] || providers="$providers aildb-llama-server"
want='{"records":2,"dimension":2,"model":"m","source_revision":"r"}
{"records":2,"dimension":2,"model":"m","source_revision":"r"}
{"source_revision":"r","model":"m"}
{"rank":1,"score":1.000000,"score_bits":"3ff0000000000000","path":"a.aiw","start_line":1,"end_line":9}
{"rank":2,"score":0.000000,"score_bits":"0000000000000000","path":"b.md","start_line":2,"end_line":3}'
managed='{"records":2,"dimension":2,"model":"m","source_revision":null,"files":2,"embedded":2,"published":true}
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
got=$("$run" run --rm --network none -v "$(readlink -f "$d"):/dist:ro" "$image" sh -euc '
	providers="'"$providers"'"
	cd /dist
	sha256sum -c --quiet '"$archive"'.sha256
	mkdir /work
	cd /work
	tar -xzf /dist/'"$archive"'
	cd aildb-*
	test -s LICENSE
	test -s NOTICE
	test -s BUILD
	printf "\000\000\200\077\000\000\000\000\000\000\000\000\000\000\200\077" > v.bin
	printf "\000\000\200\077\000\000\000\000" > q.bin
	printf "a.aiw\t1\t9\tail\nb.md\t2\t3\tmarkdown\n" > m.tsv
	./aildb build -o x.idx -v v.bin -m m.tsv -d 2 -i m -r r
	./aildb check x.idx
	./aildb search x.idx -k 5 -i m < q.bin
	test -n "$providers" || exit 0
	for p in $providers aildb-mcp; do
		test -x $p || { echo "dist-check: the archive has no $p, which its revision has" >&2; exit 1; }
	done
	# the index of a directory and the search by text
	here=$PWD
	printf "#!/bin/sh\nif grep -q alpha; then v=1,0; else v=0,1; fi\nprintf \047{\"aildb\":1,\"embeddings\":[{\"index\":0,\"vector\":[%%s]}]}\\n\047 \"\$v\"\n" > provider.sh
	chmod +x provider.sh
	mkdir proj
	printf "alpha one\n" > proj/a.txt
	printf "beta two\n" > proj/b.txt
	./aildb index proj -i m -d 2 -b 1 -- "$here/provider.sh"
	./aildb search proj --text "the alpha" -k 5
	printf "alpha again\n" > proj/c.txt
	./aildb search proj --text "the alpha" -k 5
	{
		echo "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-11-25\",\"capabilities\":{},\"clientInfo\":{\"name\":\"check\",\"version\":\"0\"}}}"
		echo "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}"
		echo "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{\"name\":\"search\",\"arguments\":{\"query\":\"the alpha\",\"k\":5}}}"
		sleep 2
	} | ./aildb-mcp -d proj -a "$here/aildb" > mcp.out
	tail -n 1 mcp.out | grep -q "\"isError\":false"
	hits=$(tail -n 1 mcp.out | sed "s/structuredContent.*//" | grep -o "rank" | wc -l)
	second=$(tail -n 1 mcp.out | sed "s/.*structuredContent//" | grep -o "\"rank\":2[^}]*" | grep -o "[a-z]\.txt")
	echo "mcp: $hits hits, the second $second"
	for p in $providers; do
		st=0
		./$p -x </dev/null 2>/dev/null || st=$?
		echo "$p: status $st"
	done
')
[ -z "$providers" ] || want="$want
$managed"
# and the provider for a llama-server, for a revision that has it
case $providers in *aildb-llama-server) want="$want
aildb-llama-server: status 2" ;; esac
if [ "$got" = "$want" ]; then
	case $providers in
	?*) echo "dist-check: $archive builds, checks and searches, and indexes and searches a directory by text, in $image" ;;
	*) echo "dist-check: $archive builds, checks and searches in $image" ;;
	esac
	echo "dist-check: the container was run by $("$run" --version)"
else
	echo "dist-check: $archive printed in $image" >&2
	echo "$got" >&2
	exit 1
fi
