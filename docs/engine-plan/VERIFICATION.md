# Evidence, experiments and migration criteria

## Evidence carried forward

Use evidence/source-audit.md as a historical inspection, evidence/logs/ as November traces and evidence/abi/ as the two Rust measurements. The prior research statement that the plugin experiment was still open predates the CPU trial. The full-engine decision remains open. Recheck all local paths after remount. The archived logs lack matching source revisions. Neither those logs nor the ABI fixture measures a current 1080p game route.

Useful checks before porting include game/project.godot, CLAUDE.md, CATALOG.md, docs/art/part_zero.md, rust/dream_core/src/molecules.rs, game/autoload/game_state.gd, game/characters/swordsman/sword_combat.gd, game/zones/dream/, game/zones/aero/water/, game/spritestack/, game/data/quest/main_quest.gd, tools/scripts/review_lullaby.gd and game/tests/e2e/valley_playthrough.gd. Inspect asset licenses, the save and controller conventions, existing helpers and the actual shader path. Avoid assuming a folder means a feature exists.

November references include 1,260,000 reported Dream Lab molecules, 435,000 in Lullaby and a Neighborhood street view with 5,727 draws and 1,620,653 triangles. These are fixture anchors. Do not simulate a rigid body per molecule or optimize draw counts in isolation. Recreate the original selected views and record any mismatches.

## Twenty held comparison tasks

F freezes the specifications for source snapshots, exact field changes, camera/lighting, entry saves, tolerances and expected outcomes at G0. Reconcile fixtures with mounted source before trials and version any necessary corrections. Run paired before and after observations. A designed rejection counts as success only if both the error and preserved state are observed. Each task has one implementation lead. F scores all of them independently.

| ID | Lead | Edit or fault | Required observation |
|---|---|---|---|
| DE1 | D | Move a valve prompt threshold across a marked position | Prompt changes, interaction still rejects outside range and succeeds inside |
| DE2 | D | Change pump order and revisit a valve | Unique count remains three, exactly one drain unlock |
| DE3 | B | Replace the drain reference with an unknown ID | Pointed error, no partial commit, old route still works |
| DE4 | A | Change exit fade length and take the drain | Timed transition, one saved quest flag and Dream Lab control restored |
| DL1 | C | Change scatter duration while a burst is active | Existing effect follows pinned policy and the next burst adopts the edit |
| DL2 | D | Change the desk remake delay while occupied | Collider remains disabled until clear and returns once |
| DL3 | D | Change flip timing during gather | Correct floor after flip, no trapped player or repeated effect |
| DL4 | A | Change a seed, checkpoint mid-effect and replay | Stable authoritative state and equivalent effect at matched times |
| NB1 | D | Move one memory trigger and enter twice | One credit, six unique memories required, save round-trip agrees |
| NB2 | C | Change seat camera offset and stand | Correct seated view, controls and camera restored after standing |
| NB3 | C | Alter TV hum gain after six memories | Measured mixer change, TV cue, objective and sofa transition agree |
| NB4 | B | Adjust distance visibility in the street | Matched frustum, visible IDs, image and draw deltas, unchanged interaction state |
| LU1 | D | Shift the slam warning | Cue and damaging contact stay ordered, no early or duplicate hit |
| LU2 | D | Retry one toy and leave a different toy intact | No opening with four distinct toys. Confirm opening with all five |
| LU3 | D | Shorten the open period during a combo | Old interval remains pinned. Next interval accepts just inside and rejects at close |
| LU4 | A | Change retry delay and restore after player defeat | Recovery, legitimate victory and saved progression each occur exactly once |
| BS1 | C | Change fog with exposure locked | Fresh frame shows intended region changed and protected region remains within tolerance |
| BS2 | C | Adjust chair roughness during camera motion | Matched highlight change, no new objectionable ghosting or pop |
| BS3 | B | Add a chair behind an occluder | Correct count, culling and reveal on motion, existing IDs remain stable |
| BS4 | E | Submit a broken shader | Actionable failure, old scene stays visible and no new-revision success |

## Proof beyond the 20 edits

- **Boss discovery and execution.** First reproduce the historical failure as a negative fixture. The review log shows toy index 3 false, four unmade, zero openings and HP still 30 after combo. The script later sets HP and calls unmake. Keep that visual bench labeled privileged. A fresh play test requires normal movement and aiming, simultaneous five-toy state, OPEN, a legitimate swap to Ren, accepted input, contact and HP reduction. Score all verses and final quest flag separately. On failure record target, aim ray, occluder, cooldown and regather time in the evaluator only. Distinguish a mistaken player action from a bug. No access to diagnostic traces during discovery.
- **Movement and art.** Include grounded movement, jump, slide, glide, swim, dive, gravity reversal and sword interruption. Compare image sequences at fixed time and exposure for the lab portal, Water/Sea and underwater transition, stack sway and rig alignment. Use region masks and tolerances calibrated on repeated unchanged captures. Keep examples of tolerated and rejected differences. Compare actual looped audio and mix changes. Human reviews mood, readability and feel using randomized paired clips without engine labels. A missing human judgment remains pending.
- **Progress and scale.** Complete one minigame with ordinary input, return, save, reload and verify reward, corruption and location. A forced finish is integration-only. Exercise the six-memory loop and an annotated video restore with a clean worker. Keep chapters separately addressable. Never claim a contiguous shipped campaign from independent fixtures.
- **Regression suite.** Include lost focus, stuck controls, stale capture, wrong camera, wrong build, identical image from a stale shader, missing sound, duplicate command, absent collider, schema mismatch, malformed data, replay divergence, cache corruption, timeouts, old-generation results, failed restore, silent reset and worker crash. Pair every negative with a good control. Run a distinct held-out set after fixes. F owns the oracle revision. Any false pass blocks promotion. Publish false negatives too.

## Compare fairly

1. **G** is the existing Godot workflow, including current tools and review scripts with accurate privilege labels. **G+** is the same game with the common local command, capture and test interface, built in a separate copy. **R** is the Rust candidate. Preserve equivalent starting assets, play restrictions, acceptance and visual quality. Attempt the same tasks. If one path cannot perform a task, report the failure or missing coverage. Never silently drop it.
2. Record model and version, prompt, allowed tools, context policy, machine power, CPU and GPU, driver, build flags, input sequence, seed, resolution, render scale, quality, camera, cache, audio and capture settings. Separate external-volume and memory-backed filesystem timings. Pin engine and content revisions. Run GPU trials serially with thermal checks. Freeze the sample plan before looking at comparative results.
3. Separate deterministic engine timings from agent work. For warm engine measurements use at least 100 trials per supported category per workflow, covering data/material, behavior, native, replay and cooking separately. Balance edit order and report first use, polling, readback, shader compilation and retries. Include the time waiting for failed preconditions. A data edit ends at the first fresh affected presentation and verified state. A native change ends after restored verified behavior. Time diagnosis and model latency separately too.
4. For actual agent tasks start with three independent repetitions of each of 20 tasks per arm, 180 total attempts, using fresh contexts, balanced order, the same model and budgets. Start with a local dry run, then use only authorized model access within a recorded budget. Do not spend external credits automatically. A smaller sample is exploratory. Keep inference outside the game loop. Compare reduced observations against a bounded fixed-interval screenshot control on identical replay tasks. Never sacrifice task success to reduce tokens.
5. Measure instruction-to-verified time including agent reasoning, tools, failures and corrections. Also record engine-only time, cached and uncached input separately, output tokens, number of calls, images and bytes, timeouts, human interventions and implementation and upkeep hours. Unknown usage stays unknown. Use provider-reported totals consistently without counting cached input twice. Report total tokens across attempts divided by verified successes alongside absolute success counts. Do not derive subscription usage from tokens.
6. Report paired per-task medians, overall paired speed ratios with equal task weight, p50/p95, raw counts, confidence intervals resampled by task and the worst regressions. For the timed comparison assign failed attempts the predeclared time cap, also publish successes-only timing and failures separately. Unresolved missing evidence prevents a go. For fresh discovery include unfamiliar layouts, held-out objectives and independent model contexts. F records input success, reachability and discovery as different metrics.
7. On the powered Victus dGPU run a ten-minute warm 1080p route at the matched quality, separate CPU/GPU traces, then repeat with first-load transitions identified. Report capture on and off. Compare 1× and 10× installed data with identical loaded scene. Change active simulation and visible objects separately. Measure disk, resident CPU memory, process-tree overlap, visible materials and GPU budget. Missing memory-budget telemetry is unknown. Do not substitute nominal VRAM.

## Proposed decision thresholds

These are planning defaults for G0 ratification, not established capabilities. Lock them before testing. Record any changes and rerun affected comparisons.

| Decision | Proposed policy |
|---|---|
| Trust | All required proof present. Zero false passes in the agreed seeded suite, zero silent resets, 100 same-build replays agree on scoped hashes. No lower verified success count than either baseline. |
| Adoption | At least 2× faster median paired instruction-to-verified time than both G and G+ on the matched suite. No rise in tokens per verified success. Quality and controllability approved by the human. Report uncertainty. If plausible results straddle the threshold, extend trials or report inconclusive. |
| Responsiveness | Warm p95 at most 250 ms for data/material, 1 s for supported rule edits, 3 s for small native edits, 5 s for checkpoint replay overhead excluding intentional play and inference. Report misses individually. |
| Runtime | At matched 1080p, p95 at most 16.7 ms, p99 at most 25 ms, no warm hitch over 50 ms and at least 20% usable GPU memory budget free. Include transition costs separately. |
| Maintenance | Measure build, integration, adapter, migration and defect work. Show break-even in edits using incremental human and compute cost divided by measured savings per verified edit. Use consistent units and disclose the assumed workload. No positive savings means no break-even. Agree the cost horizon before testing. |
| Stretch goals | 90–95% of representative ordinary edits avoid native recompilation, 75–90% fewer tokens and 90–99% fewer model calls versus the declared controls. Test a representative edit history to estimate the mix. The 20 selected cases alone do not establish ordinary edit frequency. |

**Go** only with trust, adoption, responsiveness, runtime and maintenance gates met. **Revise** if a bounded, evidenced bottleneck has a credible fix or evidence is inconclusive. Keep the working game intact. **Retain Godot** if G+ supplies comparable gains or necessary quality, reliability or cost cannot be met. In all cases preserve the independently useful agent protocol, case pack and review recordings.
