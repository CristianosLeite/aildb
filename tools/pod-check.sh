#!/bin/sh
# tools/pod-check.sh MODEL [DIRECTORY] -- try a search in words with a
# llama-server beside aildb in a pod of podman (make pod-check,
# docs/container.md), on the processor or on a graphics card: MODEL is
# a model file in GGUF of the host, and DIRECTORY the directory that is
# indexed, docs of this checkout if none is named, of which a copy is
# made, so that nothing is written in it.
#
# A pod without a network is made, and in it a llama-server of the
# image SERVER holds the model. The copy is indexed with
# aildb-llama-server from a container of the image IMAGE and searched
# for QUERY; tools/search-time.sh times RUNS such searches, each a
# container, and as many containers that do nothing, for what podman
# takes of a search; the server is stopped and a search is to end with
# the status 7; and the pod is removed, which a failed step does too.
# What is printed is for a document: the versions, the line of the
# index with its seconds, the first result, and the times.
#
# With DEVICE the server is given that device of the host, as podman
# names it: nvidia.com/gpu=all is every card of NVIDIA, where the
# Container Toolkit of NVIDIA wrote its file of CDI. The image of the
# server is then the one built with CUDA. The server says where it put
# the layers of the model only when it logs everything, so it is
# started once so before the server that is asked, and the check ends
# with 1 if the image lists no device or if no layer was put on one.
# Without DEVICE the model runs on the processor.
#
# CONTAINER names the command that runs the containers; without it
# podman is taken, and docker where there is no podman. Docker has no
# pod: one container holds a network that is its loopback alone, and
# the server and aildb are started in that network. The device has the
# same name there, for a docker that reads the files of CDI.
#
#   IMAGE    localhost/aildb:latest, the image of make image
#   SERVER   ghcr.io/ggml-org/llama.cpp:server, or :server-cuda with DEVICE
#   DEVICE   none
#   DIMENSION 768, MODEL_NAME nomic-embed-text, and the two prefixes of
#            that model: DOCUMENT_PREFIX, QUERY_PREFIX
#   CONTEXT  2048, the tokens of the longest text, for -c, -b and -ub
#   QUERY    "what happens when a build is interrupted"
#   RUNS     9
#   WAIT     120, the seconds the server has to load the model
set -eu
[ $# -ge 1 ] && [ $# -le 2 ] || { echo "usage: tools/pod-check.sh MODEL [DIRECTORY]" >&2; exit 2; }
model=$1
dir=${2:-docs}
image=${IMAGE:-localhost/aildb:latest}
device=${DEVICE:-}
if [ -n "$device" ]; then
	server=${SERVER:-ghcr.io/ggml-org/llama.cpp:server-cuda}
else
	server=${SERVER:-ghcr.io/ggml-org/llama.cpp:server}
fi
dimension=${DIMENSION:-768}
name=${MODEL_NAME:-nomic-embed-text}
dprefix=${DOCUMENT_PREFIX-search_document: }
qprefix=${QUERY_PREFIX-search_query: }
context=${CONTEXT:-2048}
query=${QUERY:-what happens when a build is interrupted}
runs=${RUNS:-9}
wait=${WAIT:-120}
here=$(cd "$(dirname "$0")/.." && pwd)
run=${CONTAINER:-}
if [ -z "$run" ]; then
	if command -v podman >/dev/null 2>&1; then
		run=podman
	elif command -v docker >/dev/null 2>&1; then
		run=docker
	else
		echo "pod-check: there is no podman and no docker to run the containers with" >&2; exit 1
	fi
fi
[ -f "$model" ] || { echo "pod-check: $model is no file" >&2; exit 1; }
[ -d "$dir" ] || { echo "pod-check: $dir is no directory" >&2; exit 1; }
"$run" image inspect "$image" >/dev/null 2>&1 || { echo "pod-check: there is no image $image: run make image first" >&2; exit 1; }
model=$(readlink -f "$model")
pod=aildb-check-$$
w=$(mktemp -d)
# Podman has the pod. Docker has none: a container of the image of
# aildb that sleeps holds the network, which is none but its loopback,
# and the others are started in the network of that one.
case $(basename "$run") in
podman*)
	kind=pod
	join="--pod $pod" ;;
*)
	kind=net
	join="--network container:$pod" ;;
esac
ended() {
	if [ "$kind" = pod ]; then
		"$run" pod rm -f "$pod" >/dev/null 2>&1 || true
	else
		"$run" rm -f "$pod-probe" "$pod-model" "$pod" >/dev/null 2>&1 || true
	fi
	rm -rf "$w" 2>/dev/null || true
}
trap ended EXIT
trap 'exit 1' INT TERM
mkdir "$w/work" "$w/config"
cp -R "$dir" "$w/work/d"
rm -rf "$w/work/d/.aildb" "$w/work/d/.git"
# Where the user 0 of a container is not the user who runs this, as
# with a docker that runs as root, a file it writes in a mounted
# directory is another user's: the containers of aildb are then given
# the user of the host, whose directory it is.
user=
"$run" run --rm --network none -v "$w/work:/work" --entrypoint touch "$image" /work/.probe
[ -O "$w/work/.probe" ] || user="--user $(id -u):$(id -g)"
rm -f "$w/work/.probe"
# a ARGUMENT...: aildb in a container of the pod, with the copy mounted
a() {
	"$run" run --rm $join $user -v "$w/work:/work" -v "$w/config:/config" "$image" "$@"
}
# since SECONDS.NANOSECONDS: the seconds from then to now, with a tenth
since() {
	now=$(date +%s%N)
	ms=$(( (now - $1) / 100000000 ))
	echo "$((ms / 10)).$((ms % 10))"
}
echo "pod-check: $("$run" --version), $(uname -sr)"
echo "pod-check: the model $(basename "$model"), $(wc -c < "$model") bytes"
if [ "$kind" = pod ]; then
	"$run" pod create --name "$pod" --network none >/dev/null
else
	"$run" run -d --name "$pod" --network none --entrypoint sleep "$image" 2147483647 >/dev/null
fi
echo "pod-check: the server of $server: $("$run" run --rm --network none "$server" --version 2>&1 | sed -n 's/^version: //p' | head -n 1)"
set -- -m /model.gguf --embedding --host 127.0.0.1 --port 8080 -c "$context" -b "$context" -ub "$context"
# serve NAME ARGUMENT...: the server as the container NAME of the pod,
# with the device if one is named, and the wait until it listens
serve() {
	n=$1
	shift
	if [ -n "$device" ]; then
		"$run" run -d $join --name "$n" --device "$device" -v "$model:/model.gguf:ro" "$server" "$@" >/dev/null || {
			echo "pod-check: $run could not give a container the device $device. For a card of NVIDIA the name is of a file of CDI, which the Container Toolkit of NVIDIA writes: nvidia-ctk cdi generate --output=/etc/cdi/nvidia.yaml" >&2
			exit 1; }
	else
		"$run" run -d $join --name "$n" -v "$model:/model.gguf:ro" "$server" "$@" >/dev/null
	fi
	i=0
	until "$run" logs "$n" 2>&1 | grep -q 'listening on'; do
		i=$((i + 1))
		if [ "$i" -gt "$wait" ] || [ "$("$run" inspect -f '{{.State.Running}}' "$n" 2>/dev/null)" != true ]; then
			echo "pod-check: the server of $server did not come to listen; it said at its end" >&2
			"$run" logs "$n" 2>&1 | tail -n 15 >&2
			exit 1
		fi
		sleep 1
	done
}
if [ -n "$device" ]; then
	devices=$("$run" run --rm --network none --device "$device" "$server" --list-devices 2>&1) || {
		echo "pod-check: $run could not give a container the device $device. For a card of NVIDIA the name is of a file of CDI, which the Container Toolkit of NVIDIA writes: nvidia-ctk cdi generate --output=/etc/cdi/nvidia.yaml" >&2
		echo "$devices" | tail -n 3 >&2
		exit 1; }
	devices=$(echo "$devices" | sed -n '/^Available devices:/,$p' | sed 1d | sed 's/^ *//')
	case $devices in
	''|'(none)')
		echo "pod-check: the server of $server finds no device with $device; is the image one built for the card, as :server-cuda is?" >&2
		exit 1 ;;
	esac
	echo "$devices" | sed 's/^/pod-check: a device of the server: /'
	serve "$pod-probe" "$@" -v
	all=$("$run" logs "$pod-probe" 2>&1 | grep -c 'assigned to device' || true)
	on=$("$run" logs "$pod-probe" 2>&1 | grep 'assigned to device' | grep -vc 'assigned to device CPU' || true)
	where=$("$run" logs "$pod-probe" 2>&1 | sed -n 's/^.*assigned to device \([^ ,]*\).*$/\1/p' | grep -vx CPU | sort -u | tr '\n' ' ')
	"$run" rm -f "$pod-probe" >/dev/null
	[ "$on" -gt 0 ] || { echo "pod-check: the server was given the device $device and put none of the $all layers of the model on it" >&2; exit 1; }
	echo "pod-check: $on of the $all layers of the model are on ${where% }"
fi
t=$(date +%s%N)
serve "$pod-model" "$@"
echo "pod-check: the server listened after $(since "$t") seconds"
if [ -n "$device" ]; then
	"$run" exec "$pod-model" nvidia-smi --query-gpu=name,driver_version,memory.used,memory.total --format=csv,noheader 2>/dev/null | sed 's/^/pod-check: nvidia-smi in the container: /' || true
else
	echo "pod-check: no device: the model is on the processor, $(sed -n 's/^model name[^:]*: //p' /proc/cpuinfo 2>/dev/null | head -n 1)"
fi
t=$(date +%s%N)
a index d -i "$name" -d "$dimension" -n llama-server -s "document_prefix=$dprefix" -s "query_prefix=$qprefix" -- aildb-llama-server
echo "pod-check: indexed in $(since "$t") seconds"
a search d --text "$query" -k 3 | sed -n 2p
cat > "$w/aildb" <<EOF
#!/bin/sh
exec "$run" run --rm $join $user -v "$w/work:/work" -v "$w/config:/config" "$image" "\$@" 2>/dev/null
EOF
chmod +x "$w/aildb"
(cd "$w/work" && AILDB="$w/aildb" "$here/tools/search-time.sh" d "$query" "$runs")
i=0
times=
while [ "$i" -lt "$runs" ]; do
	t=$(date +%s%N)
	"$run" run --rm $join --entrypoint true "$image" >/dev/null 2>&1
	times="$times $(( ($(date +%s%N) - t) / 1000000 ))"
	i=$((i + 1))
done
echo "pod-check: $runs containers that do nothing, milliseconds each:$times; the middle one $(printf '%s\n' $times | sort -n | sed -n "$(( (runs + 1) / 2 ))p")"
"$run" stop -t 5 "$pod-model" >/dev/null
st=0
a search d --text "$query" -k 1 >/dev/null 2>"$w/err" || st=$?
[ "$st" = 7 ] || { echo "pod-check: with the server stopped a search ended with the status $st, not 7:" >&2; cat "$w/err" >&2; exit 1; }
echo "pod-check: with the server stopped a search ended with the status 7"
if [ -n "$device" ]; then
	echo "pod-check: passed, on the device $device"
else
	echo "pod-check: passed, on the processor"
fi
