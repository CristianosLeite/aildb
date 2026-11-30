#!/bin/sh
# tools/dist.sh REVISION AIL -- the archive of a release (make dist):
# the sources of aildb at REVISION, a tag or a commit, are taken out of
# git into build/dist/src and built there by the command AIL, and
# build/dist/aildb-<version>-x86_64-linux.tar.gz gets the executable,
# LICENSE and NOTICE as that revision has them, and a file BUILD that
# says which revisions of aildb and of AIL made it. The file .sha256
# beside the archive is its checksum, as sha256sum prints and checks it.
# build/dist/src.revision has the commit of the sources in build/dist/src,
# for the checks of an archive (tools/dist-check.sh).
#
# A revision that has the directory adapters/ has the index of a
# directory and the search by text (docs/install.md), and its archive
# has what they need beside aildb: the providers aildb-llama and
# aildb-ollama, aildb-llama-server if the revision has
# adapters/llamaserver.aiw, and aildb-mcp, the package of mcp/. Their packages name
# ail-extensions as a dependency, which the command AIL fetches from
# the network the first time. The archive of an older revision has
# aildb alone, as it had.
#
# A revision that has src/lib/os.aiw is one whose sources are compiled
# for x86-64 Windows too (docs/TODO.md, step 19), and has a second
# archive, build/dist/aildb-<version>-x86_64-windows.tar.gz with its
# .sha256: the same four programs as executables of Windows, each with
# ".exe" after its name, built here by "AIL build --target
# windows-x86_64", which needs an AIL with the compiler for Windows
# (0.2.5 or later), and the same three files. It is a tar.gz, which
# the tar of Windows 10 and later unpacks.
#
# The revision of AIL is the one of the checkout the command is in; for
# an AIL that is installed, which has none, name it: AILREV=<revision>.
set -eu
[ $# -eq 2 ] || { echo "usage: tools/dist.sh REVISION AIL" >&2; exit 2; }
rev=$1
ail=$2
commit=$(git rev-parse --verify --quiet "$rev^{commit}") || {
	echo "dist: $rev is no revision of this repository" >&2; exit 1; }
ailrev=${AILREV:-}
if [ -z "$ailrev" ]; then
	cmd=$(command -v "$ail") || { echo "dist: no command $ail" >&2; exit 1; }
	root=$(dirname "$(dirname "$(readlink -f "$cmd")")")
	if [ -f "$root/Ailfile" ] && git -C "$root" rev-parse --verify --quiet HEAD >/dev/null; then
		[ -z "$(git -C "$root" status --porcelain)" ] || {
			echo "dist: the checkout of AIL at $root has changes" >&2; exit 1; }
		ailrev=$(git -C "$root" rev-parse HEAD)
	else
		echo "dist: $cmd is in no checkout of AIL, name its revision with AILREV=" >&2
		exit 1
	fi
fi
d=build/dist
rm -rf "$d"
mkdir -p "$d/src"
git archive "$commit" | tar -x -C "$d/src"
# Which commit those sources are, in a file beside them: a check of an
# archive reads from the sources which programs it is to have, and
# takes them for the sources of that archive only if this file names
# the commit that the file BUILD of the archive names.
echo "$commit" > "$d/src.revision"
version=$(sed -n 's/^version //p' "$d/src/Ailfile")
[ -n "$version" ] || { echo "dist: $rev has no version in Ailfile" >&2; exit 1; }
case $ail in */*) ail=$(readlink -f "$ail") ;; esac
programs=aildb
if [ -d "$d/src/adapters" ]; then
	programs="aildb aildb-llama aildb-ollama aildb-mcp"
	# the provider that asks a llama-server, since the revision that has it
	[ ! -f "$d/src/adapters/llamaserver.aiw" ] || programs="$programs aildb-llama-server"
	(cd "$d/src" && "$ail" build)
	(cd "$d/src/mcp" && "$ail" build aildb-mcp)
	cp "$d/src/mcp/build/aildb-mcp" "$d/src/build/"
else
	(cd "$d/src" && "$ail" build aildb)
fi
# pack SYSTEM TITLE BUILT ENDING: the archive aildb-<version>-x86_64-SYSTEM
# of the programs in the directory BUILT, each with ENDING after its
# name, whose file BUILD says TITLE
pack() {
	name=aildb-$version-x86_64-$1
	mkdir "$d/$name"
	cp "$d/src/LICENSE" "$d/src/NOTICE" "$d/$name/"
	for p in $programs; do
		cp "$3/$p$4" "$d/$name/"
	done
	{
		echo "aildb $version for x86-64 $2"
		echo "aildb: $commit ($rev)"
		echo "AIL: $ailrev ($("$ail" version))"
	} > "$d/$name/BUILD"
	# the same bytes whoever makes it: the modes, the owner and the times
	chmod 755 "$d/$name"
	for p in $programs; do
		chmod 755 "$d/$name/$p$4"
	done
	chmod 644 "$d/$name/LICENSE" "$d/$name/NOTICE" "$d/$name/BUILD"
	tar -C "$d" --sort=name --owner=0 --group=0 --numeric-owner --mtime=@0 -czf "$d/$name.tar.gz" "$name"
	rm -rf "$d/$name"
	(cd "$d" && sha256sum "$name.tar.gz" > "$name.tar.gz.sha256")
	cat "$d/$name.tar.gz.sha256"
}
pack linux Linux "$d/src/build" ""
if [ -f "$d/src/src/lib/os.aiw" ]; then
	w=windows-x86_64
	(cd "$d/src" && "$ail" build --target $w)
	(cd "$d/src/mcp" && "$ail" build --target $w aildb-mcp)
	cp "$d/src/mcp/build/$w/aildb-mcp.exe" "$d/src/build/$w/"
	pack windows Windows "$d/src/build/$w" .exe
fi
