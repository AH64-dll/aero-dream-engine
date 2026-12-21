# Which comparisons can you actually run?

**All commands are local.** The frozen Rust release ships an ordinary playable game, not its developer endpoint. Use the separate developer binary for a trusted author intervention. The Godot comparator uses a newly authored project and a distinct G+ tool; it never needs a pre-existing user project. Different keyboard bindings in the two desktop games are a usability confound for future human tests. Prescribed comparisons use the same *action* mapping, not blindly the same physical keys.

```sh
# From a matching checkout with Rust 1.93 and Godot 4.8. All output paths must be new.
cargo build --locked -p aero-app --features developer,pbr --bin aero-app
python3 verification/tools/paired_controls.py target/debug/aero-app /tmp/aero-paired-new
# This supplemental script can be passed the frozen release source as a separate argument:
python3 verification/tools/paired_branches.py . target/debug/aero-app /tmp/aero-branches-new
python3 baselines/tooling/plus_check.py --out /tmp/aero-lobby-new
```

The first two commands with Python run **8+7 standalone scenarios × three arms = 45 actual processes**. The scripts collect actions, ordinary keyboard events, result and trace for every attempt, compare entire ordered events, and check separate numeric expectations. No process is an independent coding-model attempt. The G arm is an ordinary project replay from a clean copy using the native game loop, not a person manually editing a level. G+ has a real optional author adapter, but an empty edit schedule on an unchanged gameplay case is not evidence its tools saved anyone time. G permits prior-to-launch edits in isolated resource files; a baseline that has to restart has not demonstrated mid-action replacement. Read logs and limits before comparing.

| Frozen case | Actual G/G+ evidence compared to R | What is still missing for the full matched task |
|---|---|---|
| DE1 | Original and expanded radius; exact 950/1450mm inner/outer refused/accepted at matched ticks | Cross-arm verified prompt pixels, matched independent coding operators |
| DE2 | Different input order and duplicate; matched 1,2,3 with one unlock | Independent task-time and token data |
| DE3 | No equivalent old-session invalid drain-target/rejected group in Godot | Implement validated references, retain live source and evidence in both baselines |
| DE4 | Base vs +12 fade and repeated use; three-arm enter/fade events | Equivalent mid-fade re-open/save pilot for both Godot arms |
| DL1 | No matching Godot particle/effect lifetime capture | Implement pinned effect phase, matched particle system and unaltered ROI |
| DL2 | Delay 50→44 while occupied; matched scatter/solid times | Godot externally read post-remake collider and collision boundary in the same route |
| DL3 | Gathering +5: matched gather and one flip at t250 | Complete per-tick Godot post-flip pose/ceiling trace and user control ratings |
| DL4 | No matching seeded effect-restoration state in the comparator | Compatible per-tick save schema and effect-phase oracle in Godot |
| NB1 | Same first trigger moved +1m in actual Godot room resource; old-only fails, duplicate ignored, six unique trigger TV | Godot mutations were authored before launch; mid-run save/restore and moved-tracer image need validation |
| NB2 | Normal accepted sit, input lock, stand and recovered x/z match | Paired +0.20m lens projection, complete on-device screenshots and human visibility |
| NB3 | Baselines match gameplay TV cue only, not a calibrated audible gain change | Implement comparable TV loop/mix windows and calibrated physical listening |
| NB4 | No shared equivalent mutable authored distance-cutoff visibility policy in Godot | Matching renderer, camera, ROI and before/after ID captures |
| LU1 | Same normal slam/damage behavior exercised in default retry scenario | Live/staged +4 timing and positive/negative independent hit windows in both Godot arms |
| LU2 | Duplicate toy, actual missing-3 mask23, completion31, post-regather mask8 all match | New unscripted players; no route hints or outcome leak |
| LU3 | Default opening exercised; Godot has no equivalent live shortened/pinned open interval | Eligible matched edit and close-1/close boundary event histories |
| LU4 | Real defeat after three hits, normal retry/+HP/spawn, no forced victory | Godot +9-delay persistence and one post-retry victory on copy/restore |
| BS1 | No three-arm calibrated fog readback | Matched depth/optics/color, fixed exposures, stable GPU and 30 null captures per arm |
| BS2 | No three-arm paired highlight captures | Matched assets/material pipeline, blur/temporal settings, blinded human observer |
| BS3 | No equivalent staged content/chair material set and occlusion evidence in Godot | Matched cooked assets, fixed camera route, calibrated visibility and alpha |
| BS4 | Godot default materials work; no matching runtime-invalid-fragment staging/history | Matched shader resource, same candidate rejection, old visible surface, unchanged revision |
   
**Not a turnkey economic benchmark.** `verification/tools/study.py plan NEW.csv` creates 180 predeclared slots and `report populated.csv` calculates admitted comparisons. Neither launches models, collects per-call provider tokens nor supplies a previously unbriefed operator, matched engine editor access, sealed saves or three-way visual equivalence for missing rows. Provide an authorized external study harness, separate contexts, per-call token records, comparable budgets, trace attachments, blind operator, calibrated matches and actual device capture before executing missing slots. Previously briefed operators cannot be counted as fresh by clearing a directory. See DEVICE-AND-BLIND-REVIEW.md. A shorter scripted verification suite is offered now instead of guessed figures. 
