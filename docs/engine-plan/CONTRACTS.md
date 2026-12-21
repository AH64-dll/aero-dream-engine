# Contracts for parallel work

This is a proposed version 1 design. A publishes the executable types and examples at G0. Keep contracts small enough to test independently. Implementation names can change through a reviewed proposal.

## Build graph and authority

Every runtime crate depends on shared contracts. Implementations do not import each other cyclically. A’s app composes concrete implementations at startup. Only commands enter the authoritative world, and only a completed tick publishes a snapshot. E and F use a separate development transport. They cannot write arbitrary memory. Provide a static shipping composition with no control listeners or plugin loader. A no-render build may validate simulation. It cannot attest to visibility or audibility.

| ID | Provider → consumers | Contract and first incompatible input |
|---|---|---|
| K1 | A → B C D E F | Stable authored ID, runtime handle with generation, tick, units, schema, transaction and error envelope. Reuse a deleted handle and require a stale-handle error. |
| K2 | B → A C D E | Content manifest with dependencies, bounds, digests, cooked payloads, source locations, effect of a change and import license. Reject an unresolved clip and a dependency cycle. |
| K3 | D → A C E F | Action map, pure rule input, commands, contacts, animation and audio cues, quest events, authoritative hash fields. Duplicate hit IDs must have no second effect. |
| K4 | C → A E F | Immutable snapshot intake, render-ready fence, presented frame, capture, sound cue and mix evidence. Reject an image from the old generation even if the scene name matches. |
| K5 | E → A B C D F | Local control envelope, mode authorization, staged transaction, review bookmark and typed receipt. Reject a command with a stale base or a privileged verb in player mode. |
| K6 | F → A B C D E | Scenario, expected event order, mode, allowed observations, tolerances, verdict and reproduction recipe. A forced win and a missing setup event cannot pass the ordinary route. |

Every listed consumer contributes a positive and a negative vector or independently runs the provider’s vectors. At G0 these can be contract examples. By G2 they must exercise the implemented path for the slice. A records the producer hash, consumer hash, vectors, observed outcomes and reviewer under the same candidate. See templates/compatibility.csv.

## Common semantics

- World space uses metres and seconds, Y up, right-handed, local forward along negative Z. XY screen coordinates start at top left. Quaternions serialize x,y,z,w. State transforms declare local or world and units. Normalize imported rotations, handedness and scale in B. Compare a one-metre oriented box across physics, rendering and picking.
- Proposed 60 Hz fixed simulation. Integer tick zero starts a session. Input carries target tick, sequence, source and focus status. Define interval [open,close). Convert authored seconds to ticks once using ceiling on exact decimal durations. For example 0.25 s becomes 15 ticks and 0.27 s becomes 17. Compare against animation and Godot before locking this policy. Presentation interpolates completed ticks. Record hitch debt instead of silently discarding simulation time.
- Tick order is commit eligible transactions, sample authorized input, advance timers and transitions, move and query contacts, resolve actions and damage, apply deferred commands, emit immutable snapshot and trace. Explicitly test a fifth toy and a sword contact on one tick. Proposed rule resolves toy transitions before damage. Freeze whether timers pause under hitstop and verify the choice with D and C.
- Use authored namespaced IDs in source. Use slot plus generation internally. IDs and ticks round-trip through JSON as strings when integer precision is uncertain. Use null for an absent beacon. Reject NaN, infinity, invalid dimensions, stale handles and unknown required capabilities. Store a stable ordered event stream with session, tick and event ordinal. No raw pointers in external messages.
- Each module declares name, interface version, state schema, required and optional capabilities, schedule phase, reload policy, budgets and owner. Reject cycles, conflicting providers, incompatible versions or absent required collision. Audio may select an explicit null sink. A checks startup manifests before registering callbacks.

## Example authoring exchange

Proposed fields below use illustrative identifiers. Generate schema examples for each operation and validate against the same code that handles requests. Bind capability rights to the connection. A caller cannot promote itself by editing the mode field.

```json
{
  "protocol": 1,
  "session": "review-004",
  "request": "q17",
  "mode": "author",
  "base": "r41",
  "op": "stage",
  "edits": [
    {"id": "ren.combo.a", "field": "hit_seconds", "value": 0.27},
    {"id": "lobby.fog", "field": "density", "value": 0.04}
  ]
}
```

Stage returns a transaction ID, validation state, dependencies, proposed diff and relevant tests. Apply references that ID and checks the base again. A successful application is distinct from an accepted task. A verification receipt might contain the following.

```json
{
  "request": "q18",
  "session": "review-004",
  "transaction": "t9",
  "build": "build-7",
  "content": "r42",
  "rules": "rules-3",
  "tick": "851",
  "frame": "1194",
  "camera": "player",
  "input_sequence": "77",
  "mode": "replay",
  "status": "pending",
  "checks": {"fog": "pass", "next_attack": "pending"}
}
```

Use full immutable build, source, content, asset, shader, runtime profile, checkpoint and rule digests in the stored record. The short display IDs resolve to that record. Store the test oracle revision separately. Errors include stable code, source path, field, expected range, received value, retained revision and one reproducible next action. Ask for expanded logs only on demand.

## Transaction lifecycle

1. E receives a request with expected revision and idempotency key. Duplicate identical requests reuse the receipt. Reusing the same key for different payloads fails. Validate affected records and permissions. Concurrent writers on one base must see one commit and an explicit conflict.
2. B resolves and cooks changed dependencies in staging. C prepares dependent GPU resources and D checks gameplay preconditions. A rejects the entire group if either fails. Keep the previous world running. Distinguish authored source, proposed overlay and active runtime.
3. A commits at one tick boundary. Pin in-flight swings, timers and contacts to the starting rules until they finish. C keeps the old resources alive through their final fences. New gameplay uses the committed revision. Multi-edit evidence waits for both effects.
4. C reports frame submission, completion and display or offscreen origin separately. E checks hashes and timestamps. F compares the actual outcome, including baseline and negative controls. No screenshot alone certifies a combat event. A presentation timeout marks evidence incomplete.
5. Promote an accepted overlay only through an explicit source diff and base check. Rebuild from clean source and replay to prove persistence. On post-commit failure, restore a compatible checkpoint and replay inputs under the old generation, or halt promotion and declare restart required. Never silently reset progress. Isolate external effects and test saves until confirmation. Preserve rejected evidence.
6. Separate durable player saves from high-frequency checkpoints. Checkpoints contain logical IDs, RNG state, timers, queued effects, animation phase, flags, action generation, pending input and content compatibility. Reconstruct GPU, audio and solver internals through owners. Declare unsupported restoration rather than silently dropping fields.

## Where each kind of edit goes

| Change | Policy | Required evidence |
|---|---|---|
| Fog, water tint, existing material, authored prop | Data or resource transaction | Fresh affected pixels at fixed camera plus scene continuity |
| Sword, Lullaby open duration, quest condition | Validated records | Current action preserved, next action correct, rollback replay |
| Shader, mesh, rig or texture | Recompile or recook affected resources off the active path | Dependency list, old resource retained until ready, load and first-use times |
| Novel Rust rule | Static candidate first, optional isolated rules worker | Full trace parity, failure isolation, crossing cost and maintenance |
| Core, graphics device, solver, incompatible schema | Candidate restart from supported checkpoint or explicit migration | Restore hash and continuity checks, otherwise a clear refusal |

## The replacement decision

The earlier standalone Rust experiment used 100 paired warm edits twice. Static medians were 120.28 and 118.56 ms. Plugin medians were 75.40 and 73.65 ms. The roughly 45 ms savings apply to a CPU fixture with health and damage state. There was no full renderer, live world, model or Godot comparator. Run 1 retained mappings grew active RSS from 3,372 to 27,280 KiB. A separate eight-load rotation trial peaked at 4,520 KiB sampled active RSS. It excluded overlapping workers. Do not hard-code eight or claim whole-game performance.

E must compare three methods before adding a second native boundary. Use the same independently authored input corpus, matched optimization profiles, both edit orders for each revision and representative checkpoint sizes.

1. Static candidate with a restored checkpoint.
2. Small statically linked rules process with a versioned message protocol.
3. Optional Rust cdylib with a frozen C-compatible entry point inside a disposable worker. IPC between supervisor and worker is distinct from the ABI inside the worker.

Generated adapters validate target, symbol, ABI version, layout expectations, schema, feature set, revision and buffer bounds. Fixed-width records, caller-owned buffers, no retained borrows, no unwinding, no callbacks into unloaded code. An incompatible function signature can fail before metadata is available. Do not treat handshake checks as process isolation. Keep generated native code in a disposable process with minimal rights. Abort, time out or quarantine a bad candidate. Revalidate state catch-up at cutover. Tag outputs by generation, reject late messages and keep the previous compatible worker until tests pass. Measure process-tree peak memory, transport cost, missed ticks, recovery and delayed failure. If the extra boundary adds little full-task benefit, remove it from the default path and keep the comparison evidence.

## Agent and human surfaces

One local service, compact CLI first, MCP adapter over the same authorization and schema. Discover capabilities by topic. Return summaries and change cursors by default. Expand into source references, contact traces, cropped frames, object IDs, depth, material or audio diagnostics only when authorized. Cap each response by bytes, report truncation and provide continuation. Do not expose hidden diagnostic facts to discovery through error text, timing labels or metadata.

An ordinary player sees rendered pixels, visible UI and audible cues and uses the normal input path. A local controller handles bounded action sequences, releases held input on lost focus and returns on novelty, blockage, user interruption, timeout or uncertainty. No per-frame remote inference. An assisted player may query POIs and navigation with normal actions. A privileged session may place actors and force test states. Use distinct processes or capability-restricted sessions and fresh model context. The evaluator observes the diagnostic channel after a run and cannot steer discovery. Author, player and verifier credentials never share an unrestricted session.

The human can play, pause, annotate a frame or voice note, record a local clip, compare versions and accept or reject a diff. Attach the pre-event checkpoint, input span, camera, revisions and selected render and audio metadata. Link annotations to simulation ticks, including pause and seek. The agent gets a short summary and selected keyframes before requesting the full recording. No automatic uploads. Author camera or timeline manipulation marks the run privileged. Reproduce from the bundle on a second clean worker.
