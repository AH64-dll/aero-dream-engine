# Aero Dream · Engine decision record, 18 December 2026

## Provisional decision

Evaluate a Rust simulation and typed Luau for infrequent behavior, with validated records for tuning. Keep the existing Godot 4.7.2 project as the control. Compare TypeScript on QuickJS under the same API. Choose C++ if the visual and animation tests favor a predominantly C++ stack enough to offset its manual lifetime work. C17 needs evidence that a simpler host outweighs the adapters and ownership checks it would require. No language has won a benchmark.

## Historical evidence

The five adjacent Godot logs are a snapshot from the user's local Aero Dream app data. See SHA256SUMS. This is historical evidence from the RTX 4050 Laptop GPU and Vulkan Forward+ configuration, not a fresh test. Source, test instrumentation, camera paths, resolution, render scale, vsync, warm-up, build identities and use of privileged controls remain unverified.

| November 21 log | load_ms | build_ms | FRAMES p95 / max as printed | Interpretation |
|---|---:|---:|---:|---|
| 09.34.02 Deep End | 2296 | 324 | 2.4 / 1773.0 | Three valves and a drain, then DreamLab |
| 09.34.33 Dream Lab | 2114 | 217 | 4.8 / 2116.3 | 13 matter objects and 1,260,000 reported molecules |
| 09.35.50 Neighborhood | 2998 | 118 | 6.2 / 3001.5 | 5,727 street draws and 1,620,653 triangles |
| 09.37.17 Lullaby | 2217 | 108 | 3.5 / 2218.8 | 435,000 reported molecules and multi-stage combat |

The unnumbered log records Broken Sky construction in 531 ms with 24 eyes and 10 chairs. The printed frame values have no explicit unit in these lines. Do not convert them to FPS. Maxima near several load values justify a separate transition trace. They do not identify a cause. The molecule count is not evidence of independent rigid bodies or even resident particles.

## Workload split

Keep authoritative object state, interactions, floor contacts and damage in fixed simulation ticks. Prototype a compact object-level state for matter with reproducible visual reconstruction from seeds and effect time. First verify whether individual molecules affect gameplay. If they do, preserve that state and test restoration explicitly. Keep particle dispatch and draw preparation out of scripts. Batch repetitive scenery by material and spatial cell only after measuring submission cost, preserving object selection and culling.

Use strict typed behavior for the TV, memory progression and encounter transitions. Native code owns command validation. Scripts receive coarse events and return bounded command batches. Expose generated engine declarations to both type checkers. Compare scripts on the same tasks with the same agents, model settings, context, examples and retry budget. Record first-pass correctness, fixes, tokens, execution and reload times, memory and failed migrations. A data-only solution wins where it expresses the complete rule more simply.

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

## Open audit

Verify current game/project.godot, Rust sources and bindings, authored scenes, shader dependencies, active test harnesses, existing agent capture tools, art references and actual edit history when the project volume is available. Do not extrapolate November results to December.
