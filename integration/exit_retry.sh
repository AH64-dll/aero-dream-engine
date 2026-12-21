#!/bin/bash
# Run under xvfb-run as a regular user in an isolated 64 KiB tmpfs.
set -eu
export SDL_VIDEODRIVER=x11 SDL_AUDIODRIVER=dummy
app=../target/release/aero-app
dir=$(mktemp -d "${AERO_EMPTY_TMPFS:?}/exit-test.XXXXXX")
"$app" adventure --slot "$dir" --stop 12
"$app" adventure --slot "$dir" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
win=$(timeout 12 xdotool search --sync --name 'Aero Engine' | head -1)
xdotool windowfocus "$win"
sleep 1
if dd if=/dev/zero of="$dir/fill" bs=4096 count=16 2>"$dir/../dd.log"; then
    echo "Expected disk to fill"
    exit 1
fi
xdotool key Escape
timeout 8 xdotool search --sync --name 'SAVE FAILED'
kill -0 "$pid"
"$app" slot-history "$dir" | python3 -c 'import json,sys; s=json.load(sys.stdin); assert len(s)==1 and s[0]["tick"]==12,s'
rm "$dir/fill"
xdotool key f
timeout 8 xdotool search --sync --name PAUSED
xdotool key Escape
wait "$pid"
trap - EXIT
"$app" slot-history "$dir" | python3 -c 'import json,sys; s=json.load(sys.stdin); assert len(s)==2 and s[1]["tick"]==12 and s[0]["tick"]>12,s; print(s)'
echo "Exit failure retained the player session and retry published once"
