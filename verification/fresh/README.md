# Replayable follow-up preparation

The 180-case order lives in `reports/followup/F/frozen-180.csv`, not in the
operator context. See `FROZEN-STUDY.md` for admission and stop conditions. The
launch qualification is reproducible without spending any model quota:

```sh
cd path/to/frozen-20292a9
cargo build --offline --locked --release -p aero-app --no-default-features --features developer,pbr --bin aero-app
cd path/to/followup
python3 verification/fresh/test_telemetry.py -v
python3 verification/fresh/de1_pilot.py path/to/frozen-20292a9 path/to/aero-app NEW_OUT --dry-run
```

The evaluator deliberately lives outside the isolated operator mount. `--dry-run`
submits an auditor-authored edit solely to prove that the independent scorer and
negative controls work; it cannot be promoted to actual agent evidence. It
checks three arm implementations before launch (ordinary Godot resource, G+
optional deployment adapter, and Rust developer rule transaction). Each then
gets its own process, new output, exact authored room, and ordinary controls.
The public frozen study packet should **not** accompany the independent
operator, who only receives their assigned task and isolated inputs.

Before a live reduced pilot, check exact requested model/admission, provider
counter-collection path, quotas, prompt/window limits and contamination. A
minimal neutral probe emitted zero JSONL events here: a launch fault, not a
worker result. Do not launch an evaluated worker on the original shared project
path using a role/prompt as the only boundary. Don't derive hard quotas from
local proxy logging or let raw tool logs into the player context. No session
history, raw credentials, or hidden runtime instructions are needed.
