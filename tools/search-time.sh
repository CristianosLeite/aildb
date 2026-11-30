#!/bin/sh
# tools/search-time.sh DIRECTORY QUERY [RUNS] -- how long a search by
# text of an indexed directory takes, from the start of the command to
# its end: "aildb search DIRECTORY --text QUERY -k 1" is run RUNS times,
# 5 if not said, and the milliseconds of each run and their median are
# printed on one line; the median of an even number of runs is the mean
# of the two in the middle, with ".5" where that is no whole number. It
# is the time a user waits: the start of aildb, the provider asked for
# the vector of the query, which with a provider that is a process a
# request is the loading of the model, and the search of the snapshot.
# docs/provider.md has figures of it for the providers that come with
# aildb.
#
# AILDB names the command, build/aildb if it is not set. The directory
# has an index already, and nothing in it changes between the runs, so
# no run embeds a document. It needs a date that prints nanoseconds
# (date +%s%N), as that of Linux and of Git for Windows does.
set -eu
[ $# -ge 2 ] && [ $# -le 3 ] || { echo "usage: tools/search-time.sh DIRECTORY QUERY [RUNS]" >&2; exit 2; }
dir=$1
query=$2
runs=${3:-5}
aildb=${AILDB:-build/aildb}
# zeros before the number are no part of it: 02 is two runs, and 010 ten
case $runs in *[!0-9]*) said=$runs; runs= ;; *) said=$runs; runs=${runs#"${runs%%[!0]*}"} ;; esac
[ -n "$runs" ] || { echo "search-time: RUNS is to be a number of runs, 1 or more: $said" >&2; exit 2; }
case $(date +%N) in *N*|'') echo "search-time: this date prints no nanoseconds" >&2; exit 1 ;; esac
i=0
times=
while [ "$i" -lt "$runs" ]; do
	a=$(date +%s%N)
	"$aildb" search "$dir" --text "$query" -k 1 > /dev/null
	b=$(date +%s%N)
	times="$times $(( (b - a) / 1000000 ))"
	i=$((i + 1))
done
sorted=$(printf '%s\n' $times | sort -n)
median=$(printf '%s\n' "$sorted" | sed -n "$(( (runs + 1) / 2 ))p")
if [ $((runs % 2)) -eq 0 ]; then
	# the mean of the two in the middle, of which median is the lower
	sum=$(( median + $(printf '%s\n' "$sorted" | sed -n "$(( runs / 2 + 1 ))p") ))
	median=$((sum / 2))
	[ $((sum % 2)) -eq 0 ] || median=$median.5
fi
echo "search-time: $runs searches of $dir, milliseconds each:$times; the median $median"
