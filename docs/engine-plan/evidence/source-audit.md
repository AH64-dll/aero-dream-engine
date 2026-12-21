# Aero Dream engine research · 18 December 2026

## Recommendation after inspecting the game

For a new standalone engine, start with Rust for simulation, asset preparation and verification. Start gameplay authoring with validated data and a narrow event API. Keep typed GDScript as the working baseline during evaluation. Defer a mandatory script VM. Compare strict Luau and TypeScript compiled to JavaScript on QuickJS only on behaviors that exceed simple tables. My first scripting trial would be Luau because the existing behaviors use small typed functions, signals and tables. Similar syntax does not port Godot nodes, resources, signals, tweens, timers or coroutines. The cost of replacing those facilities could dominate any language benefit.

This review inspected source, asset definitions, test harnesses and historical logs. It did not run the game, import assets, profile hardware or benchmark a prototype. All paths below are relative to the project root. The November logs have no source revision to prove an exact match with today's scripts.

## What the game requires

| Evidence | Consequence for the custom engine |
|---|---|
| `game/project.godot` starts Part Zero, selects Jolt and registers GameState, cameras, dialogue, SoundBank and an MCP helper. `docs/art/part_zero.md` specifies worn, subdued lab materials with a bright cyan portal. | Preserve a third reference look alongside bright Aero and Dreamcore. Test exposure and material response through the portal transition. Budget replacements for editor tools, input, camera, audio, UI, dialogue and save support. |
| `game/autoload/game_state.gd` and `game/data/quest/main_quest.gd` connect stamps, currencies, unlocks, minigames, quest flags and corruption. Corruption affects rendering and sound. | Version save data separately from complete replay checkpoints. Replay an old save, acquire a stamp, reload, and compare the quest, shader and audio results. |
| `game/zones/aero/map/valley_map.gd` queries the existing JSON map of districts, roads, POIs and lots. `game/spritestack/sprite_stack.gd` uses PNG slices, JSON dimensions and collision boxes with a shared 3D texture. | Keep source formats and authored coordinates. Build an agent query for district, POI and collision ownership. Test a stack from multiple angles with collision and sway. GLB alone cannot represent the entire pipeline. |
| `game/zones/aero/water/ocean_surface.gd` and `game/shaders/own/valley/sea_surface.gdshader` implement a moving polar grid, planar reflection, screen/depth sampling, underwater optics and audio changes. | Require a camera crossing the waterline with a moving character, ripples and underwater sound before selecting a renderer. A glossy static demo is insufficient. |
| `rust/dream_core/src/molecules.rs` uses Godot types, seeded surface sampling and area weighting. `game/zones/dream/molecules/molecule_cloud.gd` uploads two data textures and uses GPU particles. `game/zones/dream/dream_matter.gd` toggles body collision and waits for clearance on restoration. | Extract a portable sampler behind a Godot adapter if pursuing Rust. Compare geometry transforms, colors and seeded output against fixtures. Preserve solid, gathering and waiting-for-clearance states. Reconstruct particle visuals separately and test the result. There is no reason here to create a physics entity per molecule. |
| `game/zones/dream/neighborhood/dream_neighborhood.gd` preloads third-party scene, beacon and post-process resources. Memory, TV and sofa interactions tie into progression. | Use this as the scripting trial. Test six unique memories, the TV cue, seat camera release and scene transition across a reload. Require explicit state for pending events and avoid duplicating rewards. Audit redistribution rights before converting third-party assets. |

## A real false-pass risk

The November 21 Lullaby log at 09.37.17 reports toy index 3 returning false, four toys unmade, zero openings, and HP still 30 after the combo. The later win is consistent with the review's shortcuts. It cannot certify the normal route.

- `game/zones/dream/lullaby/lullaby_boss.gd:745–764` opens the heart when all toys are unmade during SING. Lines 810–822 reject damage outside OPEN and calculate verse changes from HP.
- `tools/scripts/review_lullaby.gd:148–185` aims at known positions, logs failed attempts, positions the player and calls attacks directly. Lines 187–218 set HP to 20.5, call slimes, unmake remaining toys, set HP to 1 and capture the ending. This is useful privileged visual coverage. The cause of the missed toy remains unknown.
- `game/tests/e2e/valley_playthrough.gd:158–226` also positions actors and calls a minigame finish directly. Preserve its integration coverage and label it separately from a player completing the minigame.

Record the target, aim ray, occluder, cooldown, toy state and time remaining for each failed interaction in the diagnostic stream. Require five distinct successful targets simultaneously unmade, an observed OPEN transition, accepted attack inputs and resulting damage before awarding combo coverage. Score legitimate verse changes and victory independently. If setup fails, report the missed interaction and mark dependent checks unassessed. Keep direct state setters out of the player channel.

## Combat and edit policy

`game/characters/swordsman/sword_combat.gd:10–17,172–208` already contains authored A/B/C clip timings and advances attacks in physics updates. The boss's VERSES table sets 8, 7 and 6.5 second openings and its main loop uses _process at line 481. This suggests an edge case to test, not a proven timing defect. In the custom engine schedule authoritative damage and vulnerability on one tick clock. Define opening as inclusive and closing as exclusive. Test one tick before, on and after both edges with rendering at 30, 60 and 144 Hz plus a dropped frame. Preserve clip alignment, hitstop, buffering, interruption and dash behavior.

Validate attack records against clip IDs, duration, hit timing and allowable ranges. Represent a finisher's disabled chain explicitly when migrating the current 9.0 sentinel. Pin current attacks and open windows to their starting revision. Use updated values for the next action. Commit compatible material edits after GPU readiness, migrate compatible behavior in a fresh environment, and restart incompatible native services from a compatible checkpoint. Reject stale base revisions, missing providers, cycles and incompatible schemas before activation. Do not unload live owners.

## Engine and agent choice

Rust has a concrete reuse opportunity in the sampler, though it currently depends on Godot. Ownership checks are valuable around asynchronous content, queued commands and retained resources. Pure C17 would carry manual lifetime obligations and adapters for several proposed C++ dependencies. Prefer modern C++ if Filament, Jolt and ozz together win the integration trials. Compare Jolt first for existing behavior and Rapier as the Rust alternative. Compare wgpu with a reusable Rust rendering layer and Filament against water, sprite stacks, molecular effects and lab lighting. wgpu alone supplies a graphics API. No renderer has established parity.

Generate script declarations, agent help and runtime validators from one capability description. Luau requires an analyzer in addition to its VM. TypeScript requires a checker, compilation step and JS host. Both need explicit CPU, memory and host-call budgets, command validation and transactional state. Plain Lua favors minimal C embedding, Rhai favors Rust integration, Wasm favors isolated compiled modules. None has an established benefit for these table edits. Keep native swapping out of the first engine.

Borrow Talos's verified artifact identity, offscreen scenarios and scoped tools. Its documented managed delivery restarts the build. State-preserving edits need independent proof. Expose the existing map and a compact event trace to diagnostics. In discovery tests isolate the agent from coordinates, hidden state, privileged tools and prior solution traces. Record audio cue playback and mix as well as images. A fixed camera capture cannot establish that the TV is audible.

## Measurement and experiment design
## Historical evidence

Source logs were inspected in ~/.local/share/godot/app_userdata/Aero Dream/logs. This is historical evidence from the RTX 4050 Laptop GPU and Vulkan Forward+ configuration, not a fresh test. Resolution, render scale, warm-up and build identity remain unverified.

| November 21 log | load_ms | build_ms | FRAMES p95 / max as printed | Interpretation |
|---|---:|---:|---:|---|
| 09.34.02 Deep End | 2296 | 324 | 2.4 / 1773.0 | Three valves and a drain, then DreamLab |
| 09.34.33 Dream Lab | 2114 | 217 | 4.8 / 2116.3 | 13 matter objects and 1,260,000 reported molecules |
| 09.35.50 Neighborhood | 2998 | 118 | 6.2 / 3001.5 | 5,727 street draws and 1,620,653 triangles |
| 09.37.17 Lullaby | 2217 | 108 | 3.5 / 2218.8 | 435,000 reported molecules and multi-stage combat |

The unnumbered log records Broken Sky construction in 531 ms with 24 eyes and 10 chairs. The four corresponding review scripts compute elapsed milliseconds between process callbacks using microsecond timestamps. Their maxima are neither isolated GPU timings nor a verified warm traversal. Instrument loading, instantiation, first drawn frame and capture overhead separately.

## Twenty paired edits and checks

| Scene | Four cases |
|---|---|
| Deep End | change valve prompt and check range, alter order and count unique valves, reject a broken drain dependency, verify drain transition and quest state |
| Dream Lab | change unmake duration, restore desk collision on remake, flip gravity during an effect and verify grounding, replay a checkpoint mid-effect |
| Neighborhood | change a memory trigger and prevent double count, check seat camera release, change TV cue and verify audio plus objective, vary visibility distance and compare the same street views |
| Lullaby | vary slam anticipation, reject duplicate toy credit, change vulnerability duration and test both edges, restore after defeat and verify progression |
| Broken Sky | vary fog with locked exposure, vary material roughness under motion, change chair count and inspect occlusion, inject an invalid shader and check previous render plus failure receipt |

These are proposed experiments. Preserve original mechanics after inspecting source. The boss log shows toy 3 returning false, an unchanged HP after combo, and victory later. Establish why before labeling this a bug. Score each expected event and precondition independently. A final win cannot prove an earlier combo. Neighborhood's infinite beacon coordinates should map to an explicit absent target in a JSON interface.

## Agent contract

Use one local command service with thin CLI and MCP clients. Offer inspect, stage, validate, apply, capture, replay, compare and promote operations. Require an expected base revision and reject conflicting edits. Keep source, temporary overlay, loaded artifact and rendered frame identities distinct. Tag every result with runtime, content, session, tick, camera, input context and render frame. Acknowledge a visual edit only after a completed frame using the new resources. Require audio evidence for the TV cue. Disallow preview fallback as proof of success.

Use three distinct sessions for visual discovery, target-guided controller tests and privileged checks. Keep diagnostics outside discovery context. Automatically classify skips, stale captures, invalid setup and lost input separately from game failures. No graphics means visual checks remain unassessed. Preserve old resources until jobs and GPU work complete. Restart native code changes from compatible checkpoints.

## Decision procedure

Pair identical source scenes and quality settings across current Godot, Godot with the proposed verification interface, and custom candidates. This isolates agent tooling gains from engine replacement. Test Rust and C++ integration on the same workload before attributing renderer differences to language. Separate loading, cooking, native build, script check, tick commit, GPU completion, capture and inference. Measure cold transitions and warm travel independently. Use at least 100 warm trials per edit category and 100 replays of one fixed trace. Seed stale frames, invalid migrations, duplicate events and missing capabilities. Require zero false passes in those cases. Report p50, p95, p99 where supported by sample size, maxima, misses and all excluded trials. Compare maintenance effort and visual parity before using the proposed 2x median improvement as a decision threshold.

## Primary sources

- [Talos editor](https://docs.talosengine.ai/0.8/guides/editor) documents verified load acknowledgments and restart semantics.
- [Talos self-test](https://docs.talosengine.ai/0.8/guides/self-test) separates offscreen and headless checks.
- [Talos scripting](https://docs.talosengine.ai/0.8/guides/script-performance) describes QuickJS call costs.
- [Talos SDK](https://docs.talosengine.ai/0.8/guides/sdk) describes the bundled checker.
- [Rust ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html), [Luau analysis](https://github.com/luau-lang/luau), [Luau controls](https://luau.org/sandbox/), [mlua](https://github.com/mlua-rs/mlua), [QuickJS](https://bellard.org/quickjs/quickjs.html).
- [wgpu](https://docs.rs/wgpu/latest/wgpu/), [Filament](https://github.com/google/filament), [Jolt](https://github.com/jrouwe/JoltPhysics), [Rapier](https://rapier.rs/docs/).

