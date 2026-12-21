# Aero Dream development

The working source directory is the Git repository at `/mnt/acer/engine/development/source` (`master`, clean at commit `9f30f3a9738cd09980b450a23de9fcbe3c6f2931`). Original reviewed files remain untouched under `../aero-engine`, alongside the root reference specs (`ENGINE-PLAN.md`, `ENGINE-BACKLOG.csv`, `DECISION.md`). Offline builds use the pinned Rust `1.93.0 (254b59607 2026-01-19)` toolchain on E under Debian 13 WSL2.

## Commit History (`04f34ca` -> `9f30f3a`)

- `04f34ca` — Snapshot of Acer working source before changes.
- `c9af1b8` — Paused progress saves, inspectable recovery history, and first-frame clock isolation.
- `3636ee3` — Movement tap buffering and accessible pause options with persistent key bindings.
- `3b71860` — Staged save verification and session preservation when saving on exit fails.
- `3699f39` — Persistent room Studio with replay playtests, staggered encounter, and Lullaby cues.
- `0f0e0bf` — **Stage 1 (AD05–AD07):** `OfflineRenderer::warm_up()`, cached checker texture, cached scene SHA-256 digests, presentation-only `CameraRig` (roll flip, damped shake, obstruction clamping, cross-area reset), multi-fps determinism tests, and extended accessible Settings (music/dialogue/flash/stick sensitivity/gamepad remapping).
- `1a1e97d` — **Stage 2 (AD11–AD17):** Zone lighting presets (`BrightAero`, `WornLab`, `Dreamlike`), Deep End water optics & progressive beacons, Dream Lab footprint/gravity cues, Neighborhood benches & mounted 6-memory pips, Lullaby 5-toy pips, Arcade 3-pip bar, Broken Sky mist & hollow halo ring, Scientist tuning-fork rig, Ren hitstop, spatial panning, 4-bus phase-continuous crossfading audio, and AD12–AD16 acceptance tests.
- `45b900b` — **Stage 3 (AD18–AD20, AD22):** `aero-cook audit` license/dependency inventory, Studio `Deps` op / `DEPENDENCIES` panel / `affected_objects` receipts, 4-category + native edit latency profiler, and AD22 overlap/undo/checkpoint checks.
- `65e888c` — **Stage 3/4 (AD21, AD23, AD24):** `render-scale` benchmark and `build_release.py`, `rehearse_upgrade.py`, and `soak_test.py` scripts.
- `9f30f3a` — Release rehearsal script hardening (`safe.directory` and `tarfile` `filter="data"`).

## Verified Release Artifact (`9f30f3a`)

- Package tarball: `../release/aero-dream-v0.1.0-linux-x86_64.tar.gz` (1,116,181 bytes, SHA-256 `0955c7bce2d43950311034b7a54ff23b21dc048ed3468596caa3d7556edf1468`)
- Shipping `aero-app` / `aero-dream`: SHA-256 `74c352b767f6493bd281a2fa8d4d923faa31a9408110e1a63edf12b68d5de95b` (`--features desktop`, `developer` excluded)
- Authoring `aero-lab`: SHA-256 `e3d1d6d49f25defda41903041e67d74895b0a76cbbb09be6a4f7e65917b675c4`
- Pristine audit (`verify_release.py --pristine`): **PASS** (12 files, 6 areas, 71 events, 1,331 ticks, 1 stamp, `author_disabled: true`)
- Upgrade/rollback/recover rehearsal (`evidence/release-rehearsal-final/rehearsal.json`): **PASS** (`v0.1.0 -> v0.1.1-rehearsal -> rollback v0.1.0 -> recover gen 1`, generations 1–4 intact, 0 TCP listeners)

## Key Verification Highlights

- **Formatting & Lint:** `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked --offline --features aero-app/desktop -- -D warnings` pass cleanly.
- **Trust & Recovery:** 100 replays + 100 fresh restores match baseline (`evidence/final-validate.log`); 64 KiB tmpfs full-disk test passes (`evidence/final-full-disk.log`); all 9 `studio-gates` pass (`evidence/final-gates.log`).
- **RTX 4050 1080p Direct (`evidence/final-rtx-1080p.csv`):** 1,328 frames (745 warm), tick 0 = 217.72 ms, warm p50 9.533 ms, **p95 15.315 ms**, **p99 17.376 ms**, max 27.338 ms, **0 > 50 ms**, **0 `discarded_ns`**.
- **20-min RTX Offscreen Pair (`evidence/rtx-summary.txt`):** `readback-off` p95 2.301 ms (0 > 50 ms) vs `readback-on` p95 33.227 ms (58 > 50 ms), peak 61.6 °C / 18.84 W.
- **30-Cycle RTX Soak (`evidence/soak/summary.json`):** 39,930 ticks / 715.52 s, worst warm p95 14.916 ms, p99 20.671 ms, 0 > 50 ms, 0 `discarded_ns`, RSS 190,976 -> 192,572 KiB (max 192,748 KiB), peak 58.8 °C.
- **Edit Latencies (`evidence/edit-latencies/summary.json`):** `data_fog_png` RTX p95 12.916 ms, `rule_to_event` p95 3.989 ms, `placement_to_scene` p95 3.414 ms, `project_restart` p95 9.960 ms (all PASS); `native_rebuild_192` on USB SSD p95 `abi` 3,182 ms / `worker` 3,747 ms / `static` 3,841 ms (marginal miss vs 3,000 ms budget).
- **AD21 Scale (`evidence/scale/scale-limits.json`):** Largest passing RTX 1080p offscreen room = 800 visible props (p95 14.538 ms) and 400 motes + 50 props (p95 11.052 ms). `OfflineRenderer::models` clears at 1,024 distinct keys (`24x` = 1,200 props -> p95 257.341 ms).

See [BACKLOG-STATUS.csv](BACKLOG-STATUS.csv) for item-by-item `AD00`–`AD27` tracking and [DECISION-CONNECTED-AREA.md](DECISION-CONNECTED-AREA.md) for the Stage 4 scorecard and AD25 Conditional-Go verdict.

## Reproduction Commands (from `/mnt/acer/engine/development/source`)

```sh
../run cargo build --release --locked --offline -p aero-app --features desktop
../run cargo clippy --workspace --all-targets --locked --offline --features aero-app/desktop -- -D warnings
../run python3 -B integration/validate.py
../run env SDL_VIDEODRIVER=x11 xvfb-run -a cargo test --workspace --locked --offline --features aero-app/desktop -- --include-ignored --test-threads=1
python3 -B integration/rehearse_upgrade.py . ../release ../evidence/release-rehearsal-new
../run python3 -B integration/soak_test.py . ../evidence/soak-new 30
```

## Pending Non-Automated & Separate Items

- Unfamiliar human blind Lullaby playtest (`outputs/Try Lullaby.cmd`, `outputs/Playtest/`).
- Physical display, headphone/speaker A/V comfort, and physical controller accessibility review.
- Independent human author trial in Studio (`outputs/Open Aero Studio.cmd`).
- Full 2-hour (7,200 s) continuous physical-time mixed thermal soak and per-process VRAM budget telemetry.
- Second-machine clean offline Linux install/upgrade/rollback confirmation.
- Separate `AD26`–`AD27` Godot comparator readiness and conditional adoption study (deferred; not authorized here).
