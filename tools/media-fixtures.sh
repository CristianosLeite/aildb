#!/bin/sh
# The recordings and the videos of tests/media, written again. The
# recordings: four seconds of one
# channel in which, after a second of silence, a tone of 300 Hz and
# one of 700 Hz are heard for half a second each, which the engine
# of speech of the tests hears as the words "lantern" and "signal"
# (src/transcribe/fake.rs), in each container and codec that is
# read, and in Opus, which is not. It needs ffmpeg with libmp3lame,
# libvorbis and libopus, which no test does: the files are kept. A
# file of Ogg has another number of its stream each time it is
# written, and so other bytes with the same sound.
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
# and in Matroska with FLAC, where the file says that its sound
# begins three hours into it, and 25 hours, which is not read
run -c:a flac -output_ts_offset 10800 "$out/late.mkv"
run -c:a flac -output_ts_offset 90000 "$out/day.mkv"

# The videos: six seconds of 64 by 48 points at ten frames a second,
# two seconds red, two green and two blue, with the sound above in
# those that have one. H.264 of the main profile, in which a frame
# is made of one that is shown after it, in MP4 and Matroska, and of
# the baseline profile and without a sound in QuickTime; VP9 in
# WebM; and VP8, which is not read. It needs libx264 and libvpx too.
shown="color=c=red:s=64x48:r=10:d=2[r];color=c=lime:s=64x48:r=10:d=2[g];color=c=blue:s=64x48:r=10:d=2[b];[r][g][b]concat=n=3:v=1:a=0[out0]"
film() {
	ffmpeg -hide_banner -loglevel error -y -bitexact -threads 1 -f lavfi -i "$shown" "$@"
}
heard="-f lavfi -i ${sound%:d=4}:d=6 -ac 1"
h264="-c:v libx264 -pix_fmt yuv420p -g 30 -x264-params threads=1"
# shellcheck disable=SC2086
film $heard $h264 -profile:v main -bf 2 -c:a aac -b:a 32k -movflags +faststart -map_metadata -1 "$out/scenes.mp4"
# shellcheck disable=SC2086
film $heard $h264 -profile:v main -bf 2 -c:a libvorbis -q:a 0 -map_metadata -1 "$out/scenes.mkv"
# shellcheck disable=SC2086
film $h264 -profile:v baseline -map_metadata -1 "$out/silent.mov"
# shellcheck disable=SC2086
film $heard -c:v libvpx-vp9 -pix_fmt yuv420p -b:v 0 -crf 40 -g 30 -c:a libvorbis -q:a 0 -map_metadata -1 "$out/scenes.webm"
film -t 1 -c:v libvpx -b:v 100k -map_metadata -1 "$out/vp8.webm"
# and VP9 with a sound of Opus: pictures that are read beside a
# sound that is not
# shellcheck disable=SC2086
film $heard -c:v libvpx-vp9 -pix_fmt yuv420p -b:v 0 -crf 40 -g 30 -c:a libopus -b:a 16k -map_metadata -1 "$out/unheard.webm"
# and a picture that stands still for 65 seconds, two frames a second
ffmpeg -hide_banner -loglevel error -y -bitexact -threads 1 -f lavfi -i "color=c=yellow:s=64x48:r=2:d=65" \
	-c:v libvpx-vp9 -pix_fmt yuv420p -b:v 0 -crf 40 -g 60 -map_metadata -1 "$out/still.webm"
ls -l "$out"
