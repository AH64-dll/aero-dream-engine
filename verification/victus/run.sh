#!/usr/bin/env bash
# Build the standalone instrumented example with the project's pinned offline dependencies.
set -euo pipefail
if (( $# < 1 || $# > 2 )); then echo "usage: run.sh SOURCE [NEW_DIRECTORY]" >&2; exit 2; fi
root=$(cd "$1" && pwd)
if (( $# == 2 )); then mkdir -- "$2"; out=$(cd "$2" && pwd); else out=$(mktemp -d); fi
cd "$root"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target}"
export AERO_EGL="${AERO_EGL:-${AERO_PROFILE_EGL:-default}}"
export AERO_PROFILE_SECONDS="${AERO_PROFILE_SECONDS:-610}" AERO_TARGET_GPU="${AERO_TARGET_GPU:-RTX 4050}"
if [[ ${AERO_SOFTWARE_SANITY:-0} == 1 ]]; then export AERO_EGL=surfaceless; fi
{ date -u; uname -a; rustc --version; echo "seconds=$AERO_PROFILE_SECONDS renderer=$AERO_TARGET_GPU EGL=$AERO_EGL"
  for f in /sys/class/power_supply/*/online /sys/firmware/acpi/platform_profile; do
    if [[ -r $f ]]; then echo "$f $(cat "$f")"; fi
  done
} > "$out/host.txt"
cargo build --offline --locked --release -p aero-app --features profiling --example device-route
exe="$CARGO_TARGET_DIR/release/examples/device-route"
sha256sum "$exe" Cargo.lock verification/victus/*.rs presentation/src/*.rs > "$out/build.sha256"
if command -v nvidia-smi >/dev/null; then
  nvidia-smi --query-gpu=timestamp,pci.bus_id,driver_version,name,pstate,temperature.gpu,power.draw,utilization.gpu,memory.total,memory.used,memory.free,clocks.gr,clocks.mem --format=csv -l 2 >"$out/nvidia.csv" 2>"$out/nvidia-errors.log" &
  monitor=$!
  trap 'kill "$monitor" 2>/dev/null || true' EXIT
fi
python3 - "$CARGO_TARGET_DIR/release/examples/device-route" "$out" <<'PROFILE'
from pathlib import Path
import subprocess,resource,sys,time,json
t=time.monotonic(); rc=subprocess.run([sys.argv[1],sys.argv[2]]).returncode
u=resource.getrusage(resource.RUSAGE_CHILDREN)
Path(sys.argv[2],"process.json").write_text(json.dumps({"exit_code":rc,"elapsed_s":time.monotonic()-t,"user_s":u.ru_utime,"system_s":u.ru_stime,"linux_max_rss_kib":u.ru_maxrss},indent=2))
sys.exit(rc)
PROFILE
python3 verification/victus/profile-summary.py "$out";printf 'Results saved locally to %s\n' "$out"
