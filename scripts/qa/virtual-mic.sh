#!/usr/bin/env bash
set -euo pipefail

SINK=phoenix-qa-src
SOURCE="$SINK.monitor"
MODE=${1:-check}
SECONDS_PLAY=${2:-30}
WORK=$(mktemp -d)
MODULE=""
OWNED=""

usage() {
    echo "usage: $0 check | play [seconds] | down" >&2
    echo "  check  create the $SINK null sink, list it, remove it (no playback)" >&2
    echo "  play   create the null sink, play a 440 Hz tone into it for [seconds] (default 30), remove it" >&2
    echo "  down   remove a $SINK null sink left behind" >&2
    exit 2
}

module_of() {
    pactl list short modules | awk -v s="sink_name=$SINK" '$2 == "module-null-sink" && index($0, s) { print $1 }'
}

end_readers() {
    local src
    src=$(pactl list short sources | awk -v s="$SOURCE" '$2 == s { print $1 }')
    [ -n "$src" ] || return 0
    pactl list short source-outputs | awk -v s="$src" '$2 == s { print $1 }' | while read -r out; do
        pactl kill-source-output "$out" || true
    done
}

down() {
    end_readers
    for m in $(module_of); do
        pactl unload-module "$m" || true
    done
}

cleanup() {
    if [ -n "$OWNED" ] || [ -n "$MODULE" ]; then down; fi
    rm -rf "$WORK"
}

up() {
    if [ -n "$(module_of)" ]; then
        echo "$SINK already exists, run '$0 down' first" >&2
        exit 1
    fi
    trap cleanup EXIT INT TERM
    OWNED=1
    MODULE=$(pactl load-module module-null-sink "sink_name=$SINK" "sink_properties=device.description=Phoenix-QA-virtual-source")
    for _ in $(seq 20); do
        pactl list short sources | awk '{ print $2 }' | grep -qx "$SOURCE" && return 0
        sleep 0.1
    done
    echo "$SOURCE did not appear" >&2
    exit 1
}

tone() {
    python3 -I - "$1" "$2" <<'PY'
import math, struct, sys, wave
path, secs = sys.argv[1], float(sys.argv[2])
rate = 48000
with wave.open(path, "wb") as w:
    w.setnchannels(1)
    w.setsampwidth(2)
    w.setframerate(rate)
    w.writeframes(b"".join(struct.pack("<h", int(8000 * math.sin(2 * math.pi * 440 * i / rate))) for i in range(int(rate * secs))))
PY
}

case "$MODE" in
    check)
        up
        pactl list short sinks | awk -v s="$SINK" '$2 == s'
        pactl list short sources | awk -v s="$SOURCE" '$2 == s'
        ;;
    play)
        up
        tone "$WORK/tone.wav" "$SECONDS_PLAY"
        echo "playing a 440 Hz tone into $SINK for ${SECONDS_PLAY}s; Phoenix reads it with PHX_QA_CAPTURE_NODE=$SOURCE"
        pacat --playback --device="$SINK" --file-format=wav "$WORK/tone.wav"
        ;;
    down)
        down
        rm -rf "$WORK"
        ;;
    *)
        usage
        ;;
esac
