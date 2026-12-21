#!/bin/bash
# Run inside an isolated Xvfb display with xdotool and the release player.
set -eu
export SDL_VIDEODRIVER=x11 SDL_AUDIODRIVER=dummy
root=$(mktemp -d "${TMPDIR:-/tmp}/aero-options.XXXXXX")
echo "$root"
cfg=$root/preferences.json
echo '{}' > "$cfg"
app=$1
"$app" adventure --slot "$root" --preferences "$cfg" --present "$2" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
win=$(timeout 10 xdotool search --sync --name 'Aero Engine' | head -1)
xdotool windowfocus "$win"
sleep 1
press() {
  for key in "$@"; do
    xdotool key "$key"
    sleep .22
  done
}
press p
timeout 5 xdotool search --sync --name PAUSED
# Cancel the first draft. The second changes captions, contrast and volume.
press Tab f p
grep -qx '{}' "$cfg"
press Tab f e f e e e j Tab
python3 - "$cfg" <<'PY'
import json,sys
c=json.load(open(sys.argv[1]))
assert c["captions"] and c["high_contrast"] and c["effects"]==90,c
PY
# Wrap to retry. F conflicts with interact. Use H instead.
press Tab q f f h Tab
python3 - "$cfg" <<'PY'
import json,sys
assert json.load(open(sys.argv[1]))["bindings"]=={"retry":11}
PY
press f p
sleep .5
press Escape
wait "$pid"
trap - EXIT
"$app" slot-history "$root" | python3 -c 'import json,sys; s=json.load(sys.stdin); assert len(s)==2 and s[0]["tick"]>s[1]["tick"],s; print(s)'
echo "Options apply, cancel, binding conflict, recovery and resume passed"
