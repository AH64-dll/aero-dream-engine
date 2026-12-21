#!/bin/bash
# Run in an isolated Xvfb display using the desktop developer build.
set -eu
export SDL_VIDEODRIVER=x11 SDL_AUDIODRIVER=dummy
lab=$1
project=$(mktemp -d)
echo "$project"
printf '%s\n' '{"op":"trial","base":1,"moves":[{"id":"bell","x_mm":-2000,"z_mm":-2600}],"commit":true}' '{"op":"scene","at":562}' | "$lab" --project "$project" > "$project/scene"
expected=$(python3 -c 'import json,sys; r=json.load(sys.stdin); assert r["revision"]==2; print(r["result"]["checkpoint"])' < <(tail -1 "$project/scene"))
if "$lab" --playtest 1 562 --project "$project" > "$project/stale" 2>&1; then exit 1; fi
grep -q stale-base "$project/stale"
"$lab" --playtest 2 562 --project "$project" > "$project/log" 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
win=$(timeout 15 xdotool search --sync --name 'Playtest r2' | head -1)
xdotool windowfocus "$win"
sleep .8
xdotool key r
sleep .4
xdotool key Escape
wait "$pid"
trap - EXIT
grep -F "tick 562 / state $expected" "$project/log"
grep -F "area lullaby" "$project/log"
test "$(find "$project" -name 'revision-*.json' | wc -l)" = 2
test "$(find "$project" -name 'progress-*.json' | wc -l)" = 0
echo "PASS correct project, replay state, stale revision refusal and isolated playtest"
