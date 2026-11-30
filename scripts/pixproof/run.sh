#!/usr/bin/env bash
set -euo pipefail
usage="usage: scripts/pixproof/run.sh <views-binary> <out-dir> [scene...]"
bin=${1:?$usage}; out=${2:?$usage}; shift 2
scenes=("$@")
(( ${#scenes[@]} )) || scenes=(appearance channel-menu dm-profile emoji-pop friends guild-menu inbox login-qr member-menu members mention-top pins search threads unread-bottom voice)
mkdir -p "$out"
for s in "${scenes[@]}"; do
  data=$(mktemp -d "${TMPDIR:-/tmp}/pixproof-XXXXXX")
  mkdir -p "$data/.config"
  for flavor in discord discordcanary discordptb; do
    [[ -d $HOME/.config/$flavor ]] && ln -s "$HOME/.config/$flavor" "$data/.config/$flavor"
  done
  TZ=UTC LANG=en_US.UTF-8 PHOENIX_DATA_DIR="$data" PHX_FIXED_NOW=1764500000 PHX_WAIT_IMAGES=1 \
    PHOENIX_SHOT_W=1280 PHOENIX_SHOT_H=800 PHX_SCALE=1.5 \
    flock /tmp/phoenix-render.lock phoenix-nice "$bin" "$out/views-$s.png" dark "$s" >"$out/views-$s.log" 2>&1 || echo "FAIL $s"
  rm -rf "$data"
done
