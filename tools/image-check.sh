#!/bin/sh
# tools/image-check.sh [IMAGE] -- try the image of aildb that make image
# builds (make image-check, docs/container.md): each step is a container
# of its own, run without a network, with a directory of the host
# mounted at /work and another at /config, so that what one container
# leaves is what the next finds, as it is for whoever uses the image.
#
# A snapshot of two records is built, checked and searched, with the
# vectors and the lines of tools/dist-check.sh. A directory of two files
# is indexed with a provider that is a script of four lines in the
# mounted directory, and searched by text in a second container, which
# is to find in /config that the command was allowed in the first; a
# third file is written on the host and the search made again, which is
# to find it; and a container that is given no /config is to refuse the
# command, with the status 2. A work tree is made with the git of the
# image, with a file that its .gitignore names: its index is to name the
# commit and to have no chunk of that file. The same search is made
# through aildb-mcp, and the three providers say their usage.
#
# CONTAINER names the command that runs the containers; without it
# podman is taken, and docker where there is no podman. The containers
# write in the mounted directory as their user 0, which without root is
# the user who runs podman; with a docker that runs as root the files
# would be root's, and git refuses a work tree of another user, so the
# containers are then given the user who runs this.
set -eu
image=${1:-localhost/aildb:latest}
run=${CONTAINER:-}
if [ -z "$run" ]; then
	if command -v podman >/dev/null 2>&1; then
		run=podman
	elif command -v docker >/dev/null 2>&1; then
		run=docker
	else
		echo "image-check: there is no podman and no docker to run the container with" >&2; exit 1
	fi
fi
"$run" image inspect "$image" >/dev/null 2>&1 || { echo "image-check: there is no image $image: run make image first" >&2; exit 1; }
w=$(mktemp -d)
trap 'rm -rf "$w" 2>/dev/null || true' EXIT
mkdir "$w/work" "$w/config" "$w/work/proj" "$w/work/tree"
user=
"$run" run --rm --network none -v "$w/work:/work" --entrypoint touch "$image" /work/.probe
[ -O "$w/work/.probe" ] || user="--user $(id -u):$(id -g)"
rm -f "$w/work/.probe"
# c PROGRAM ARGUMENT...: a container of the image that runs PROGRAM,
# with the two directories mounted and its input that of the script
c() {
	p=$1
	shift
	"$run" run --rm -i --network none $user -v "$w/work:/work" -v "$w/config:/config" --entrypoint "$p" "$image" "$@"
}
cd "$w/work"
printf '\000\000\200\077\000\000\000\000\000\000\000\000\000\000\200\077' > v.bin
printf '\000\000\200\077\000\000\000\000' > q.bin
printf 'a.aiw\t1\t9\tail\nb.md\t2\t3\tmarkdown\n' > m.tsv
printf '#!/bin/sh\nif grep -q alpha; then v=1,0; else v=0,1; fi\nprintf \047{"aildb":1,"embeddings":[{"index":0,"vector":[%%s]}]}\\n\047 "$v"\n' > provider.sh
chmod +x provider.sh
printf 'alpha one\n' > proj/a.txt
printf 'beta two\n' > proj/b.txt
got=$({
	c aildb build -o x.idx -v v.bin -m m.tsv -d 2 -i m -r r </dev/null
	c aildb check x.idx </dev/null
	c aildb search x.idx -k 5 -i m < q.bin
	# the index of a directory, and its search in another container
	c aildb index proj -i m -d 2 -b 1 -- /work/provider.sh </dev/null
	c aildb search proj --text "the alpha" -k 5 </dev/null
	printf 'alpha again\n' > proj/c.txt
	c aildb search proj --text "the alpha" -k 5 </dev/null
	# a container without the /config of the others has no allowed command
	st=0
	"$run" run --rm --network none $user -v "$w/work:/work" "$image" search proj --text "the alpha" -k 5 </dev/null >/dev/null 2>&1 || st=$?
	echo "no /config: status $st"
	# a work tree of git, made by the git of the image
	printf 'alpha in a tree\n' > tree/a.txt
	printf 'alpha that git ignores\n' > tree/ignored.txt
	printf 'ignored.txt\n' > tree/.gitignore
	c git -C tree init -q </dev/null
	c git -C tree add . </dev/null
	c git -C tree -c user.name=check -c user.email=check@example.com commit -q -m one </dev/null
	commit=$(c git -C tree rev-parse HEAD </dev/null)
	c aildb index tree -i m -d 2 -b 1 -- /work/provider.sh </dev/null | sed "s/$commit/COMMIT/"
	c aildb search tree --text "the alpha" -k 5 </dev/null | sed "s/$commit/COMMIT/"
	{
		echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"check","version":"0"}}}'
		echo '{"jsonrpc":"2.0","method":"notifications/initialized"}'
		echo '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"search","arguments":{"query":"the alpha","k":5}}}'
		sleep 2
	} | c aildb-mcp -d proj > mcp.out
	tail -n 1 mcp.out | grep -q '"isError":false' || echo "mcp: the call failed"
	hits=$(tail -n 1 mcp.out | sed 's/structuredContent.*//' | grep -o 'rank' | wc -l)
	second=$(tail -n 1 mcp.out | sed 's/.*structuredContent//' | grep -o '"rank":2[^}]*' | grep -o '[a-z]\.txt')
	echo "mcp: $hits hits, the second $second"
	for p in aildb-llama aildb-ollama aildb-llama-server; do
		st=0
		c $p -x </dev/null 2>/dev/null || st=$?
		echo "$p: status $st"
	done
} 2>"$w/err") || { cat "$w/err" >&2; echo "image-check: a step failed in $image; it had printed" >&2; echo "$got" >&2; exit 1; }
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
no /config: status 2
{"records":2,"dimension":2,"model":"m","source_revision":"COMMIT","files":2,"embedded":2,"published":true}
{"source_revision":"COMMIT","model":"m"}
{"rank":1,"score":1.000000,"score_bits":"3ff0000000000000","path":"a.txt","start_line":1,"end_line":1}
{"rank":2,"score":0.000000,"score_bits":"0000000000000000","path":".gitignore","start_line":1,"end_line":1}
mcp: 3 hits, the second c.txt
aildb-llama: status 2
aildb-ollama: status 2
aildb-llama-server: status 2'
if [ "$got" = "$want" ]; then
	echo "image-check: $image builds, checks and searches, indexes and searches a directory by text and a work tree of git, with the allowed command kept in /config"
	echo "image-check: the containers were run by $("$run" --version)"
else
	echo "image-check: $image printed" >&2
	echo "$got" >&2
	exit 1
fi
