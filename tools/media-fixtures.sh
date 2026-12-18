#!/bin/sh
# The recordings of tests/media, written again: four seconds of one
# channel in which, after a second of silence, a tone of 300 Hz and
# one of 700 Hz are heard for half a second each, which the engine
# of speech of the tests hears as the words "lantern" and "signal"
# (src/transcribe/fake.rs), in each container and codec that is
# read, and in Opus, which is not. It needs ffmpeg with libmp3lame,
# libvorbis and libopus, which no test does: the files are kept.
#
#   tools/media-fixtures.sh
set -eu
cd "$(dirname "$0")/.."
out=tests/media
mkdir -p "$out"
sound="aevalsrc=0.5*sin(2*PI*300*t)*between(t\,1\,1.5)+0.5*sin(2*PI*700*t)*between(t\,1.5\,2):s=22050:d=4"
run() {
	ffmpeg -hide_banner -loglevel error -y -bitexact -f lavfi -i "$sound" -ac 1 -map_metadata -1 "$@"
}
run -c:a libmp3lame -b:a 32k "$out/words.mp3"
run -c:a flac "$out/words.flac"
run -c:a aac -b:a 32k "$out/words.m4a"
run -c:a libvorbis -q:a 0 "$out/words.ogg"
run -c:a libopus -b:a 16k "$out/opus.ogg"
ls -l "$out"
