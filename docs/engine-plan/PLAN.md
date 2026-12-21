# Aero Dream · Engine build plan

18 December 2026 · Planning edition 1 · Six concurrent owners · No implementation gate has passed

## 1. The decision

Build the smallest original Rust engine that can settle one expensive question. Can an agent take a creative instruction, change a running Aero Dream scene, play it honestly and deliver reliable evidence substantially faster and with fewer tokens than the best version of our Godot workflow?

Keep the existing game playable. Use a separate workspace named `aero-engine/` beside the game, or an independent local repository if the volume is unavailable. Keep source assets read-only and use separate saves and caches. Do not authorize a wholesale port on the strength of a prototype. The first investment buys reusable agent tools even if Godot wins.

**First user-visible proof.** In a small flooded lobby, approach a blocked route, find the alternate path, turn a valve and attack a target. Change fog while moving. Show a new frame with the changed fog, the same camera and uninterrupted movement. Change Ren’s timing during an attack. The current swing finishes under the old timing. The next one changes a boundary hit into a miss. A bad edit leaves the good world running. Reproduce both outcomes from the input trace. This is a constructed diagnostic route, separate from the real Chapter Two encounters.

**First serious product milestone.** Take the Scientist through the Deep End transition and Dream Lab, and independently exercise the actual five-toy Lullaby encounter with the Scientist and Ren. Demonstrate the lab-to-Aero visual shift, the waterline, a Neighborhood interaction and Broken Sky under motion. Deliver a reviewable recording linked to a checkpoint. Measure the same edits in Godot. A room with a dummy is insufficient for this decision.

## 2. Six seats, one build

| Seat | Sole write area under aero-engine | Owns | Reviewer |
|---|---|---|---|
| A | root manifests, contracts/, kernel/, app/, integration/ | Kernel, shared types, scheduling, integration chair | F |
| B | content/, cooker/, fixtures/content/ | Inventory, authored data, importer, dependency graph, streaming | D |
| C | presentation/, shaders/, fixtures/visual/ | GPU, art, animation presentation, audio mixer, capture | B |
| D | simulation/, rules/, fixtures/gameplay/ | Movement, physics, combat, quests, authoritative commands | C |
| E | dev/, adapters/, review/ | Supervisor, agent protocol, worker trials, recording and review UI | A |
| F | verification/, scenarios/, baselines/ | Ordinary play, evidence scoring, faults, Godot adapter and benchmarks | E |

A writes code and integrates. F runs independent acceptance. E reviews F’s harness while A witnesses E-related privileged-access tests. Each seat additionally owns its evidence and proposals in `reports/<gate>/<seat>/`. Consumers sign their own compatibility results. A cannot approve A. No seventh coordinator is required.

Read [the execution rules](#execution) and [interface contracts](CONTRACTS.md), then assign one brief per seat from [DISPATCH.md](DISPATCH.md). The six files in assignments/ are ready to give to separate agents. Their 30 work packages are mirrored in [BOARD.csv](BOARD.csv). All rows begin as unstarted. The CSV is an index for A, not a shared file for six writers. The human chooses direction and judges the art. Routine merges, failures and verification are agent work.

## 3. Technology commitments and escape routes

- **One primary programming language.** Use Rust crates and ordinary typed calls inside a build. Keep the non-removable core to lifetime, scheduling, identities, capability resolution, commands, diagnostics and checkpoint orchestration. Startup modules register systems once. No per-entity plugin dispatch required.
- **Author by data first.** Start with versioned, schema-checked records and bounded conditions, actions and timers. Reject unknown commands and invalid references. Keep human-readable source separate from cooked resources and overlays. Emit types, compact help, examples and validators from a single contract. New mechanics that exceed the existing vocabulary can be written in Rust. Do not start by designing a general-purpose language.
- **Native replacement is optional.** Static Rust plus a checkpoint restart is the reference. E tests a generated, versioned C-compatible adapter in a disposable rules worker against the same pure Rust function. Keep it only where measured savings pay for it. No in-process unmapping of active libraries. Ship static by default. See [the replacement decision](CONTRACTS.md).
- **Rendering stays replaceable through one presentation interface.** C starts with a Rust rendering stack with existing PBR support. Test its water, stack, molecule and capture limits before expanding. Compare a focused wgpu path when a feature demands custom passes. Consider Filament through a thin adapter if the PBR stack misses the target. Build one production path. Require a scored decision with comparable images, build times, GPU costs and constraints. Avoid a full renderer rewrite by default.
- **Physics and audio.** D tests a Jolt integration against recorded movement and collision behavior first because the reference uses Jolt. Keep a Rapier fallback if bindings, licensing, portability or timing fail. C owns camera, rig playback and actual audio output. D owns aim, gameplay timing and sound events. Preserve the ability to run with a silent sink and mark audio checks unassessed.
- **Revisit languages only on evidence.** If the TV, encounter or minigame tasks repeatedly force native rebuilds, compare Rust rules with strict Luau and TypeScript on QuickJS using identical capabilities, state and agent tasks. Score correctness, edits, tokens, memory, rollback and pause time. Adopt at most one VM with execution limits and explicit migrations. Consider Wasm for isolated compiled rules if needed. C17 offers little specific benefit here given adapter and ownership work. Reopen C++ if several winning dependencies demand it. SIMD, GPU compute and assembly follow profiles with portable reference tests.
- **Budget by observation.** Start Linux x86-64 on the Victus. Record hardware and driver at test time. Keep one foreground GPU benchmark at a time. Queue CPU builds with measured job limits. Avoid six copies of the assets, concurrent imports into the same cache and six resident renderers. No external inference on the simulation tick.

<a id="execution"></a>

## 4. Execution rules

**Standing order for all six agents.** Own your assignment through G4 or an explicit team decision to stop or redirect. Do not finish at a scaffold, a local green test, a feature demo, a pull request or the end of a checklist. For every gate implement, self-review the diff, exercise the failure path, run the real consumer, review your assigned peer, fix findings and repeat on the merged build. A gate is a synchronization point. Once accepted, take the next package without waiting for human permission. Never volunteer another agent’s implementation as evidence for your own test.

1. **Prepare isolation.** A checks existing repository state, creates a clean engine workspace and records the pinned toolchain, supported target and decision log. Use six branches/worktrees from a common base where supported. Otherwise use six isolated directories and reviewed patches. Preserve user edits. Only A changes the root lockfile, shared contracts and gate index. Owners submit dependency and schema proposals with a failing consumer example. External tools and assets require compatible licenses and recorded provenance. Respect the game catalog and existing asset restrictions.
2. **Start all six immediately.** A publishes a bootstrap snapshot with placeholder crates, a minimal contract fixture and proposed command names. Meanwhile B inventories inputs, C builds camera and render references, D derives timing vectors, E records protocol transcripts, F freezes cases and negative oracles. Use local synthetic input while assets are unavailable. Provisional doubles are labeled. They cannot earn real-consumer or game-parity credit.
3. **Integrate every working increment.** At assignment start, after any contract change and at least every two focused work hours, publish base, change, tests, next dependency and obstacles. A assembles a candidate from exact commits. Merge shared types first, then independent providers and consumers in dependency order. F runs the gate from a clean checkout. All six rerun affected boundaries on that same candidate. Store results outside the hashed candidate to avoid changing its identity.
4. **Resolve incompatibility at its source.** Freeze the affected interface only. Provider and failing consumer produce the smallest reproducer, agree expected behavior, add the regression first and update all dependents. A arbitrates contract semantics with both parties. F challenges any weakening of a check. A breaking change needs a version, migration or explicit rejection and a negative compatibility case. No silent fallback or private fork. Revalidate changed artifacts and downstream results. For a new integrated candidate, refresh all six receipts.
5. **Work through waits.** When a dependency is missing, publish a blocked receipt with exact command, error and owner. Continue fixture work, test generation, documentation, performance attribution or assigned peer review. If two integration cycles fail for the same reason, A pairs provider and consumer and chooses a smaller reversible repair. Escalate to the human only for an actual external dependency, product decision, irreversible action or access issue. Never poll forever or hide a blocker behind synthetic success.
6. **Resume after context loss.** Persist current revision, last passing command, reproduction, unfinished tests and next action in the seat’s report. A replacement agent reads the gate index and its receipt, verifies the checkout and reruns the last test. An interrupted job needs a live-handle check before restart. The assignment survives handoff.
7. **Exit condition.** Each gate needs six owner receipts, six independent reviews, both ends of each affected contract verified, F’s integrated verdict and A’s recorded decision. Required missing evidence blocks acceptance. For G4, a reproducible negative result can close the investigation as a no-go. It cannot be labeled engine success. Stop at G4 with an explicit decision and next backlog. An early stop needs a documented scope change or a genuine inability to continue safely.

## 5. Integrated gates

All commands below describe the tools the agents must build. They are not installed today. A supplies the common runner `cargo run --locked -p xtask -- gate G1` with an equivalent selector for every gate. It accepts an immutable input manifest, creates a new evidence directory, writes machine-readable results and exits nonzero on any required failure or missing check. Use `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked` as the default fast checks, with explicit dev, headless and shipping profiles tested separately. Preserve raw commands, flags and logs.

### G0 · Agree on the executable contract

Deliver a buildable workspace, typed schemas, fixtures, sample messages and an inventory of what is available. Compile consumers against shared types. All six independently decode the same reference fixture and reject wrong versions. Verify each producer against at least one consumer. Freeze the 20 cases, machine profile, start states, acceptance policy and known unknowns before measuring. Historical logs can inform the plan. Recheck files before claiming current parity. Missing external assets may be deferred here with an owner and a deadline at G3.

### G1 · Make one complete loop run

Boot the synthetic lobby on a visible display and in headless simulation. Connect an ordinary controller, attempt the blocked route, detour, turn a valve, attack and record a replay. Replay must reproduce the contact and health change. Present a real frame linked to the correct tick, camera, session and content. A second agent must reproduce the test from a clean build. Headless must explicitly skip visual checks. No generated screenshot, direct damage call or forced position qualifies as player evidence.

### G2 · Make edits trustworthy

Run the full user-visible proof in section 1, including mid-action edits, a rejected reference, malformed data, stale frame, duplicate command, focus loss, schema mismatch, reset detection, process failure and recovery. Compare a statically rebuilt rule against the candidate worker using the same inputs. Rejection must leave the old behavior provably usable. Show a persisted source diff, restart and reproduce the accepted outcome. A failed optional plugin experiment may be closed by removing it and demonstrating the static fallback. No required functional failure may be waived.

### G3 · Earn game-specific parity

Use accessible, licensed, versioned game content and documented equivalents of required behavior. Run the Deep End and Dream Lab route, Lullaby input-only proof, Neighborhood memory/TV sequence and Broken Sky edits. Capture supporting reference shots from Part Zero and the Valley. Verify rig alignment, ocean crossing, stacks, corruption, sound, minigame return and save migration. Demonstrate a human walking, recording a short annotated clip, and a different agent restoring that moment locally. Score independent discovery separately from scripted input. F runs the full 20-case matrix and publishes failures. Missing game sources, target GPU, sound or review evidence leave the corresponding requirements open.

### G4 · Decide whether to migrate

From clean pinned builds run the [comparison protocol](VERIFICATION.md) across the original workflow, improved Godot workflow and custom engine. Include shipping isolation, memory, scale, maintenance and independent reruns. Deliver evidence for a go, revise or retain-Godot decision. If the targets fail, preserve the common agent protocol, assets, recordings and test suite. Do not declare Godot beaten based on one native timing result.

## 6. After the decision

A go authorizes planning the migration sequence. It is not permission to replace the working project. Keep each route playable on the reference until equivalent behavior and an asset/save migration report are accepted.

| Wave | Scope and lead | Release condition |
|---|---|---|
| M1 | B and C · Part Zero, portal, Valley streaming, water, housing, tower, transport and lighting | Compare look, traversal, collision, audio, rig and memory on moving cameras. Inventory every unsupported material or importer. |
| M2 | D and F · Scientist tools and movement, Ren mobility and combo, enemies, dialogue, stamps, currencies, minigames and rewards | Enter, play, exit and resume without forced wins. Compare old-save progression and controls. |
| M3 | D and C · Dream progression through Poolrooms, Deep End, Dream Lab, Neighborhood, Lullaby, Clock Square, Broken Sky and Bliss | Chapter routes pass in order. Preserve strange scale, dream loops, gravity, mood and sight/sound cues. Separate planned Dark Aero content from verified current assets. |
| M4 | A and E · Packaging, platform support, crash recovery, review workflows and maintenance | Independently reproduce installation, offline gameplay, release configuration, input remapping, reduced motion, upgrade and rollback. No development privileges in exports. |

All six continue to own their boundaries in each approved wave. Reconcile the wave list with a fresh project inventory, including unlisted systems. A failed or inconclusive G4 triggers a written redesign or a Godot tooling plan before resuming engine work.
