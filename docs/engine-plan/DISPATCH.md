# Dispatch six implementation agents

Use these instructions when the engine build is authorized. This planning package starts no processes. Assign six independent sessions with the same base and access to this package. If a runner supports fewer than six simultaneous sessions, keep six distinct ownership records, queue ready packages and preserve independent review. Never report queued agents as running.

## Shared launch message

You are one of six implementation agents for the Aero Dream engine. Use your designated assignment below. Your objective extends through G4. Begin your G0 work immediately. Keep the existing game intact. Check in with A at each integration point, publish a reproducible result, review your assigned colleague and resolve compatibility findings. Read PLAN.md for the gates, CONTRACTS.md for shared semantics and VERIFICATION.md for acceptance. Use templates/receipt.md at every gate. Persist progress before any handoff. A milestone report does not end your assignment. Take the next accepted package without waiting for routine approval. Never advance past a failed required gate, weaken a test to get green, or stop merely because another agent is still working.

## Assign exactly one brief to each session

- [A · Kernel and integration](assignments/A.md)
- [B · Content and asset pipeline](assignments/B.md)
- [C · Rendering, animation and sound](assignments/C.md)
- [D · Simulation, physics and gameplay](assignments/D.md)
- [E · Agent interfaces, supervisor and human review](assignments/E.md)
- [F · Agent play, verification and Godot comparison](assignments/F.md)

## First coordination round

1. A announces the actual engine path, shared base, toolchain, per-seat work area and the first integration time. Each seat confirms its reviewer and the producer it will consume. Read-only evidence gathering and isolated fixtures begin in parallel.
2. B posts a manifest, C a capture receipt, D a mask and timing vector, E a transaction transcript and F a verdict that rejects a false win. A publishes the shared Rust types and ties these six artifacts into a contract test.
3. Each provider and consumer runs the agreed good and bad examples. A merges versioned contracts and pins a candidate. F reruns it clean. A records the six reviews and opens G1 only if the shared checks pass.
4. Repeat using the gate rows in BOARD.csv. Evidence and review history live outside the build hash. Use one writer per file. Keep a compact board summary available to the human with blockers, current evidence and the next decision.

## When concurrency is limited

For true six-way execution use six active sessions, one per seat. With four slots including the coordinator, keep A active and rotate the other three. Start B, D and F on fixture, timing and scorer. Switch to C, E and F for presentation, protocol and harness. Revisit B, C and D together to join imports, rendering and simulation. Finish with E, F and the owner of the highest-priority open defect. Preserve each seat’s context and rotate again until every peer review and the same-build checks have run. In particular schedule B with D, C with B, D with C, E with A, F with E and A with F. This fallback provides six responsibilities with reduced concurrency.

## Package map

- PLAN.md sets direction, responsibilities, gates and scope after the trial.
- CONTRACTS.md supplies interfaces, transactions and a replacement policy.
- VERIFICATION.md contains the case pack, comparison arms and go criteria.
- BOARD.csv and assignments/ are the dispatchable work packages.
- templates/ contains a per-gate compatibility matrix, evidence receipt, trial ledger and decision form. Copy these into the execution workspace at kickoff. Leave original templates immutable.
- evidence/ holds the earlier source audit, historical Godot logs and ABI results. The standalone ABI prototype archive is a separate companion. These artifacts inform the plan. No acceptance status carries over from them.
