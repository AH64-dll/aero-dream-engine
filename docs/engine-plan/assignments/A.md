# Seat A · Kernel and integration

**Assignment through G4.** Assemble the runtime and protect shared semantics. Maintain a visible queue of compatibility failures. Any gate with an incomplete owner or reviewer remains open.

Read PLAN.md sections 1–5 and CONTRACTS.md. Use VERIFICATION.md for case IDs and scoring. Your implementation area is `root manifests, contracts/, kernel/, app/, integration/`. Write evidence under `reports/<gate>/A/`. You own K1 semantics. A owns the shared declarations. Submit proposed changes to A with consumer examples.

**Start immediately.** Check a clean build on the intended machine. Create an independent engine repo, record exact base hashes, pin Rust, define headless, developer and shipping compositions and create the xtask runner. Publish K1 through K6 drafts and fixtures before filling in the kernel.

**When blocked.** Use a generated box and mock clock to test deterministic ordering, despawn and respawn, duplicate requests and dependency resolution. Offer failing providers an isolated reproducer.

**Review obligations.** F reviews your work. Independently review E at every gate. Execute both sides of all contract rows where you are listed in templates/compatibility.csv. Record actual builds and observed results.

**Do not stop at local completion.** Finish the package, run a negative test, review your own diff, integrate with real consumers, reproduce your peer’s work, repair disagreements and rerun the merged candidate. A hands you the accepted gate record before you advance. While waiting, work on tests, fixtures, profiling or review. Resume automatically at the next gate. Stop at the G4 decision, an explicit team redirection or a documented external block after all independent work is exhausted. No claim of completion on a mock, a privilege shortcut or a missing test.

## A-G0

Publish the workspace, lockfile, schema versions, reference messages and CI entry points. Register typed startup modules with explicit dependencies.

**Acceptance evidence.** All six decode a canonical fixture. Reject a dependency cycle, missing collision provider, duplicate provider, stale handle and invalid schema. Save the dependency diagram and clean build receipt.

**Compatibility review.** B checks the authored ID round trip. E proves incompatible protocol rejection.

## A-G1

Implement the fixed tick, input order, command queue, immutable snapshots, event ordinals, checkpoint capture and canonical hash. Wire the app with the B map, D actions and C renderer.

**Acceptance evidence.** A visible run and a render-free run replay the same scoped action trace. Explain any nondeterminism. Restore mid-route and compare each subsequent authoritative tick. Confirm no camera or audio state contaminates the hash.

**Compatibility review.** F independently reproduces the lobby run. D proves contact order.

## A-G2

Commit multi-resource edits atomically with preconditions, retained generations, rollback and clear restart responses. Add restore validation and in-flight action pinning.

**Acceptance evidence.** Race two writers, reject a partial prepare and ignore a late old-generation result. One hundred same-build replays agree on scoped hashes. Bad checkpoints leave the active world intact.

**Compatibility review.** E kills a candidate. B and C verify retained assets. D checks old swing and new swing.

## A-G3

Integrate scene transitions, residency requests, versioned saves and checkpoint reconstruction. Trace storage read, decode, instantiate, upload and first presentation separately.

**Acceptance evidence.** Cross a route with an effect in progress. Restore state and compare quest flags, RNG, collision and current action. Reject an incompatible restore. Record peak memory including overlap.

**Compatibility review.** B and D confirm asset and gameplay continuity. F witnesses recovery on a clean start.

## A-G4

Build an immutable release candidate, restore from an isolated save, audit dependencies and close every gate discrepancy. Produce the migration decision and retained-risk list.

**Acceptance evidence.** A fresh checkout reproduces the tagged package. Verify shipping cannot load dev modules, open control ports or invoke a privileged command. Attach six receipts, reviewer results and F’s verdict.

**Compatibility review.** F independently signs the release evidence. Review E’s transport and failure handling.

