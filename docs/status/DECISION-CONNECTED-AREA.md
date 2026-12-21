# Aero Dream Engine — Connected-Area Decision Record (AD25)

- **Date:** 2026-12-21
- **Verdict:** **Conditional-Go (Revise & Complete Human/Physical Sign-Off Before Connected-Area Expansion)**
- **Source Commit:** `9f30f3a9738cd09980b450a23de9fcbe3c6f2931` (`master`, clean)
- **Shipping Binary (`aero-app` / `aero-dream`):** SHA-256 `74c352b767f6493bd281a2fa8d4d923faa31a9408110e1a63edf12b68d5de95b` (`--features desktop`, `developer` excluded)
- **Authoring Binary (`aero-lab`):** SHA-256 `e3d1d6d49f25defda41903041e67d74895b0a76cbbb09be6a4f7e65917b675c4`
- **Offline Release Package:** `development/release/aero-dream-v0.1.0-linux-x86_64.tar.gz` (1,116,181 bytes, SHA-256 `0955c7bce2d43950311034b7a54ff23b21dc048ed3468596caa3d7556edf1468`)
- **Environment:** Windows host / Debian 13 WSL2, NVIDIA GeForce RTX 4050 Laptop GPU via Mesa 25.0.7 D3D12 (`OpenGL 4.6 Core Profile`), pinned Rust `1.93.0 (254b59607 2026-01-19)`, USB Acer SSD SA100 (`ext4`)

---

## Stage 4 Scorecard

| Scorecard Question | Target | Measured Result (Commit `9f30f3a`) | Status | Evidence |
|---|---|---|---|---|
| **Smooth play** (native 1080p RTX 4050 direct presentation) | Warm p95 <= 16.7 ms, p99 <= 25 ms, 0 warm frames > 50 ms, >= 20% usable GPU memory budget free | 1,328 frames (745 warm after 10 s); tick 0 cold = **217.72 ms**; warm work **p50 9.533 ms**, **p95 15.315 ms**, **p99 17.376 ms**, max **27.338 ms** (tick 1280 `broken-sky`); **0 warm frames > 50 ms**; **0 `discarded_ns`**. Swap return interval warm p95 **21.662 ms**, p99 **24.306 ms**, max **30.085 ms**. Global/per-process VRAM headroom not instrumented beyond RSS. | **PASS** (frame timing; per-process VRAM check open) | `evidence/final-rtx-1080p.csv`, `evidence/final-rtx-1080p.log` |
| **Offscreen readback baseline** (20-min RTX 4050 pair, Stage 0) | Readback off vs on diagnostic pair | `readback-off` (392,194 warm frames): p50 **1.424 ms**, p95 **2.301 ms**, p99 **3.049 ms**, max 24.467 ms, **0 > 50 ms**. `readback-on` (23,944 warm frames): p50 **24.590 ms**, p95 **33.227 ms**, p99 **41.484 ms**, max 107.874 ms, **58 > 50 ms**. 610 NVIDIA samples: peak **61.6 °C**, peak board power **18.84 W**. | **PASS** (diagnostic baseline) | `evidence/rtx-summary.txt`, `evidence/rtx-pair/` |
| **Player trust** (determinism, saves, recovery, shipping isolation) | 0 silent resets, lost saves, dup rewards, or false passes; 100 replays + 100 restores; full-disk & corruption tests | **100 replays + 100 fresh restores** matched baseline (1,331 ticks, 6 areas, 71 ordered events, 1 stamp). **64 KiB tmpfs full-disk test** postponed exit, preserved gen 1 (tick 12), saved gen 2 (tick 95) after freeing space. **All 9 `studio-gates` PASS** (`lab-restart`, `lab-check`, `playtest`, `studio`, `workspace`, `shipped`, `author`, `options-direct`, `options-copy`). Shipping binary: **0 TCP listeners** across 124 samples, refuses `author cli` and `--edits`. | **PASS** (automated) | `evidence/final-validate.log`, `evidence/final-full-disk.log`, `evidence/final-gates.log`, `evidence/release-rehearsal-final/rehearsal.json` |
| **Edit speed** (100 warm observations per category) | Data/material p95 <= 250 ms; rule p95 <= 1,000 ms; placement p95 <= 1,000 ms; native rebuild p95 <= 3,000 ms; restart p95 <= 5,000 ms | `data_fog_png` (RTX D3D12): cold 1,639.791 ms, p50 8.917 ms, **p95 12.916 ms** (**PASS**; `preview_readback` p95 10.438 ms, `stage.validate` p95 0.293 ms, `observe.total` p95 0.717 ms). `rule_to_event`: first 2.415 ms, p50 2.744 ms, **p95 3.989 ms** (**PASS**). `placement_to_scene`: first 2.235 ms, p50 2.593 ms, **p95 3.414 ms** (**PASS**). `project_restart`: first 9.376 ms, p50 8.577 ms, **p95 9.960 ms** (**PASS**). `native_rebuild_192` (`rustc -C opt-level=2` over USB SSD): `abi` p50 2,591.0 ms / **p95 3,182.0 ms**; `worker` p50 3,181.0 ms / **p95 3,747.0 ms**; `static` p50 3,214.5 ms / **p95 3,841.3 ms** (**marginal miss** vs 3,000 ms target — disclosed transparently). | **4/5 PASS; 1 marginal miss** (USB SSD native rebuild) | `evidence/edit-latencies/summary.json` |
| **Longevity / Soak** | Proposed 2-hour (7,200 s) mixed session; 0 crashes, stuck controls, audio loss, or unbounded RSS growth | **30/30 cycles** (39,930 ticks) in **715.52 s** on RTX 4050 1080p direct presentation with periodic mid-run save/restore: worst warm **p95 14.916 ms**, worst warm **p99 20.671 ms**, **0 warm frames > 50 ms**, **0 `discarded_ns`**, RSS flat **190,976 -> 192,572 KiB** (max 192,748 KiB), peak temp **58.8 °C**. Shorter than the proposed 2-hour continuous human-mixed soak. | **PASS (short automated soak)**; 2h physical soak open | `evidence/soak/summary.json`, `evidence/soak/soak-cycles.csv` |
| **Offline delivery** | Clean offline Linux unpack, hashes, licenses, shipping isolation, upgrade & rollback rehearsal | `aero-dream-v0.1.0-linux-x86_64.tar.gz` (1,116,181 B): `verify_release.py --pristine` PASS (12 files, 6 areas, 71 events, 1,331 ticks, 1 stamp, `author_disabled: true`). `rehearse_upgrade.py` on `9f30f3a` PASS (`v0.1.0 -> v0.1.1-rehearsal -> rollback v0.1.0 -> recover gen 1`, generations 1-4 intact, 0 TCP listeners). | **PASS** (automated; second-machine human install open) | `release/aero-dream-v0.1.0-linux-x86_64/RELEASE.json`, `evidence/release-rehearsal-final/rehearsal.json` |

### Final RTX 4050 1080p Per-Area Frame Work (`evidence/final-rtx-1080p.csv`, ticks 1..1331)

| Area | Frames | p50 (ms) | p95 (ms) | Max (ms) | Notes |
|---|---:|---:|---:|---:|---|
| `deep-end` | 136 | 6.208 | 8.892 | 17.006 | First area after tick 0 cold load (217.72 ms) |
| `dream-lab` | 185 | 9.597 | 13.043 | 18.865 | Flip/scatter/solid state transitions |
| `neighborhood` | 202 | 11.263 | 15.109 | 70.761 | Cold entry peak occurs inside first 10 s warm-up window |
| `lullaby` | 613 | 9.324 | 13.351 | 44.929 | Main combat encounter |
| `arcade` | 139 | 10.188 | 15.696 | 23.135 | 3-pip bar & stamp |
| `broken-sky` | 52 | 11.191 | 18.152 | 27.338 | Tick 1280 worst warm frame (27.338 ms); small sample count (n=52) |

*(Prior Stage 2 trace `evidence/stage2-rtx-1080p.csv`: 1,329 frames, 746 warm, p50 8.696 ms, p95 12.161 ms, p99 14.139 ms, 0 > 50 ms, 0 `discarded_ns`.)*

---

## First-Area Scale Limits (AD21)

Measured serially in `evidence/scale/scale-limits.json` and `evidence/scale/scale-limits.md`:

| Axis | Measured Range | Largest Passing Point | Key Limit / Finding |
|---|---|---|---|
| **Installed data** | 1x (18,910 B) vs 10x (205,399 B) | 10x (`1.584 ms` vs `1.526 ms` verify median) | Identical active reads: **31 objects, 2,498 index bytes, 11,723 object bytes**. |
| **Cell residency & lease pressure** | 100 reload/evict rounds | Bounded peak | Peak **3,064 B** resident, **3,654 B** staging overlap (storage-level pins only, not GPU streaming). |
| **Active simulation** | 1x vs 10x adventure (240 ticks); 32x vs 320x rules (1,000 ticks) | 10x adventure (**0.148 ms p50**, 0.2572 ms p95) | **1,169 logical bytes/world**; CPU simulation has huge headroom. |
| **RTX 4050 1080p offscreen — visible props** | 1x (50) .. 24x (1,200 props) | **16x = 800 props** (p50 11.742 ms, **p95 14.538 ms**, p99 15.782 ms, RSS 178 MiB) | **Hard cliff at 24x (1,200 props):** p95 **257.341 ms**, RSS **440 MiB** because `OfflineRenderer::models` clears its HashMap when distinct `(mesh, material, color, roughness)` keys reach **1,024**. |
| **RTX 4050 1080p offscreen — visual particles** | 1x (25 motes) .. 64x (1,600 motes) + 50 props | **16x = 400 motes + 50 props** (p50 9.614 ms, **p95 11.052 ms**, p99 11.394 ms) | `32x` (800 motes) fails at **19.334 ms** p95. |

---

## Content Pipeline & Second Encounter Proof (AD18, AD22)

- **Content audit (`evidence/content-audit/content-audit.json`):** 31 `LicenseRef-ProjectFixture` records; cold cook wrote 31, warm hit 31 / wrote 0, single `lobby.fog` edit rewrote 2 / hit 29; independent exports byte-identical; pointed rejections confirmed for unsupported license, missing reference, negative bounds, and tampered cache object.
- **Second encounter (`evidence/second-encounter/result.json`, `ad22-reuse-check.json`):** 1,593-tick staggered route (3 openings, 8 hits, 1 stamp); `old-route`, `no-attack`, and `four-toy` negative controls pass; overlap edit rejected (`bell: footprint overlaps kite`); undo/redo revisions `[2, 3, 4]` persisted; mid-encounter checkpoint at tick 700 (`lullaby`) resumes to 1 stamp. No engine edits were required to build the staggered variant.

---

## Verdict & Remaining Gates Before Connected-Area Expansion

**Decision: Conditional-Go (Revise & Human Sign-Off Before Expanding to the Connected Valley Area).**

All automated Stages 0–4 engineering goals for the standalone six-room Aero Dream engine are implemented, verified, packaged, and rehearsed on commit `9f30f3a`. **Do not interpret automated checks as human certification.** Before committing scope to a new connected Valley area (combining subdued lab, bright portal, and streamed waterfront), complete these remaining items:

1. **Human blind Lullaby playtest** (AD03, AD09, AD10): Run unfamiliar players using `outputs/Try Lullaby.cmd` and `outputs/Playtest/` (without the guide or Studio) and record first misunderstood cues.
2. **Physical display, audio & controller comfort review** (AD07, AD11, AD14, AD16, AD17): Inspect color contrast, Broken Sky shimmer/motion comfort, TV/dialogue mix, spatial panning, and physical gamepad remapping on real monitor and headphones/speakers.
3. **Independent human author trial** (AD22): Have a second author (outside this build session) author, break, reject, undo, save/reload, and replay an encounter using `outputs/Open Aero Studio.cmd`.
4. **Full 2-hour continuous physical-time mixed soak & per-process VRAM budget check** (AD24): Extend beyond the verified 715.52 s (30-cycle) automated soak to a 7,200 s mixed human/focus/retry/audio thermal session while logging usable VRAM headroom.
5. **Recommended pre-expansion engineering revisions** (AD20, AD21):
   - Replace the clear-on-overflow cache in `OfflineRenderer::models` (currently 1,024 keys) with an LRU/bounded eviction policy or shared instancing before exceeding ~800 distinct prop keys in a connected room.
   - Move `native_rebuild_192` scratch builds off the USB SSD (or optimize incremental compilation) to bring `abi`/`worker`/`static` p95 from `3.18–3.84 s` cleanly under `3.0 s`.
   - Investigate the `neighborhood` cold-entry spike (70.761 ms inside first 10 s) and `broken-sky` entry frame (27.338 ms, small n=52 p95 18.152 ms) before scaling visual density.
6. **Second-machine clean offline install** (AD23): Repeat unpack, play, upgrade, rollback, and save recovery on an independent Linux environment.

## Separate Production Adoption Decision (AD26–AD27)

**Deferred — not executed or authorized.** The Godot / Godot+tools / Rust comparator readiness audit (`AD26`) and balanced `20 x 3 x 3` frozen study (`AD27`, DeepSeek 4.1 Flash) remain separate decisions requiring explicit authorization, comparable tasks, isolated contexts, and enforceable usage accounting. Regardless of that future study, keep Rust gameplay/saves and the Studio/verification tools produced in this standalone repository.
