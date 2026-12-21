# Seat D · Simulation, physics and gameplay

**Assignment through G4.** Preserve how the Scientist and Ren move, fight and progress. Keep authoritative logic separate from render callbacks and inspection privileges.

Read PLAN.md sections 1–5 and CONTRACTS.md. Use VERIFICATION.md for case IDs and scoring. Your implementation area is `simulation/, rules/, fixtures/gameplay/`. Write evidence under `reports/<gate>/D/`. You own K3 semantics. A owns the shared declarations. Submit proposed changes to A with consumer examples.

**Start immediately.** Extract movement and combat expectations from the existing scripts. Encode the five-toy masks, timed openings and hit results as independent vectors. Capture the current game’s behavior before changing semantics.

**When blocked.** Build a deterministic rule fixture and controller tests against a synthetic collision surface. Catalog uncertainty in hitstop, trigger order and gravity changes.

**Review obligations.** C reviews your work. Independently review B at every gate. Execute both sides of all contract rows where you are listed in templates/compatibility.csv. Record actual builds and observed results.

**Do not stop at local completion.** Finish the package, run a negative test, review your own diff, integrate with real consumers, reproduce your peer’s work, repair disagreements and rerun the merged candidate. A hands you the accepted gate record before you advance. While waiting, work on tests, fixtures, profiling or review. Resume automatically at the next gate. Stop at the G4 decision, an explicit team redirection or a documented external block after all independent work is exhausted. No claim of completion on a mock, a privilege shortcut or a missing test.

## D-G0

Define actions, required physics queries, state schema, collision layers, clip timing, component lifetimes and serialized rule inputs. Scope a Jolt comparison and a fallback.

**Acceptance evidence.** Provide positive, missed, interrupted and duplicate cases. Compare the 32 masks, three close-boundary positions and two damage values with the supplied synthetic oracle. Flag differences from actual boss logic.

**Compatibility review.** A checks order and generation. E receives the pure Rust function specification. F independently owns expected outcomes.

## D-G1

Implement normal movement, camera input, blocked path contacts, interaction distance, valve event and a three-stage sword attack with target response. Keep authored tables independent of native code.

**Acceptance evidence.** Prove an out-of-range prompt cannot trigger, a wall cannot be walked through, a miss does no damage and one valid hit counts once. Record real input and contacts.

**Compatibility review.** C matches motion and effects. F verifies ordinary controls without privileged calls.

## D-G2

Pin attacks to rule revisions. Handle buffering, interruption, recovery, cooldown, hitstop and dash hits. Provide a pure batch function for E’s comparison without moving physics across the ABI.

**Acceptance evidence.** Test both edges at 30, 60, 144 and interrupted rendering. A timing edit changes only a new action. Run the same trace through static and candidate adapters. Check missing collision refusal.

**Compatibility review.** A checks restore. E checks command identity. C checks the relationship to hand motion.

## D-G3

Implement three unique valves and the drain, Dream Matter collision clearance and gravity flip, Neighborhood memories and TV transition, Tuner and Ren swap, legitimate Lullaby verses, death and retry. Exercise one minigame return and stamp persistence.

**Acceptance evidence.** Prove an occupied desk stays non-solid until clear, repeated valve or memory gives no credit, five simultaneous toys open the heart, damage requires OPEN, and real actions cross 20 and 10 HP. Record any source discrepancies.

**Compatibility review.** F independently scores player and privileged traces. B and C reconcile animations, assets, quest and sound.

## D-G4

Run representative active-load scaling, controller regression and checkpoint migration suites. Resolve remaining parity gaps and classify which behaviors needed Rust edits.

**Acceptance evidence.** Provide gameplay equivalence and divergence logs, replay hashes and time by system. Identify if any repeated rule exceeds the data vocabulary enough to warrant a scripting trial.

**Compatibility review.** F reproduces the results. Review B’s transforms, collider conversion and cooked rule semantics.

