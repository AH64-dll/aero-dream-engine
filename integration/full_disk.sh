#!/bin/bash
# Run as root in a private mount namespace from development/source.
# The test and Cargo run as the normal development uid via ../run.
set -eu
dir=$(mktemp -d)
trap 'rmdir "$dir"' EXIT
mount -t tmpfs -o size=64k,uid=1000,gid=1000,mode=700,nodev,nosuid,noexec tmpfs "$dir"
trap 'umount "$dir" && rmdir "$dir"' EXIT
AERO_EMPTY_TMPFS="$dir" ../run cargo test --offline --locked -p aero-app --features desktop --lib -- --ignored --exact persistence::reliability::no_space_preserves_previous_generation
if [[ ${1:-} == --desktop ]]; then
    AERO_EMPTY_TMPFS="$dir" ../run timeout 40 xvfb-run -a bash integration/exit_retry.sh
fi
