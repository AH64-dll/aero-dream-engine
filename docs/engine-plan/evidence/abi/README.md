# Aero Dream · Native Rust module experiment

## Decision

Keep the kernel, live world, GPU objects, collision, scheduling and animation bindings in statically composed Rust crates. Store Ren's attack timings and the Lullaby verse table as validated data. Give changing native rules a separate Rust crate with one safe slice-based implementation. Build that crate normally for shipping. Consider a development-only C ABI adapter for a few expensive-to-relink modules, especially if preserving a warmed world saves substantial time. This fixture alone does not justify maintaining an ABI everywhere.

## What ran

On Linux x86-64, Ryzen 5 8645HS, rustc 1.97.1, Cargo 1.97.1, /tmp tmpfs. No network dependencies. Based on the earlier inspection of game/zones/dream/lullaby/lullaby_boss.gd and tools/scripts/review_lullaby.gd. The actual game drive was unavailable during this experiment. The fixture models the five-toy gate, with a synthetic exclusive closing tick and a heavy-hit bonus introduced in revision two. It does not simulate the full encounter. For each revision the independent host checks all 32 toy masks, three tick positions and two damage values (192 combinations). A host-owned checkpoint only carries HP and damage. Each run checks a hit from HP 26. The host retains its own HP across plugin replacements.

- A uses the Cargo host with the default rules dependency. Rebuild the Rust library and linked host, start a fresh executable, restore the fixture and verify. This measures time to a verified candidate. It omits actual window/input handover and world recreation.
- B builds only the same rules source as a cdylib, copies to a unique artifact path, starts a disposable checker, restores and verifies, then switches a persistent single-thread host to the new table and repeats the checks. It retains old mappings until exit. The static and dynamic builds have separate target directories.
- The same data command varied hit damage over 1,000 calls to a resident host. The response includes the expected next hit. This is a small round trip over local pipes with no compile, render, agent inference or full replay.
- Four warm-up pairs precede 100 alternating pairs. Each pair writes the same change to each mode. The order reverses between pairs, so order correlates with revision. Build includes writing the short source file and invoking Cargo. The primary measurement uses dev builds. Optimized dispatch measurements use release builds, one warm-up and 20 samples with 4,194,304 events each. Input buffers repeat and stay hot. No claim of a universal ABI cost.
- Rotation reuses already compiled artifacts. The active worker is replaced every eight loads during a separate 100-load run. The old worker remains available until the standby passes. RSS snapshots cover only the active process after retiring its predecessor. Eight is an experiment parameter, not a proposed fixed limit.

## Run 1

| Warm edit | Median ms | p95 ms |
|---|---:|---:|
| A build | 119.14 | 136.59 |
| B build | 71.99 | 79.29 |
| A verified candidate | 120.28 | 137.61 |
| B verified and switched | 75.40 | 82.98 |

B won 100 of 100 pairs, saving a median 45.22 ms per pair. The switch after preflight took a median 0.162 ms including IPC. Data command median 8.94 microseconds and p95 17.70 microseconds. None is a visible frame time. In optimized builds, median ns per event for static vs dynamic measured 2.11 vs 2.58 at batch 1, 0.576 vs 0.611 at 256, and 0.603 vs 0.610 at 4096. Prefer one call per coherent batch.

Keeping old libraries mapped took active RSS from 3,372 to 27,280 KiB over the measured run. Rotation held observed active RSS at 2,476–4,520 KiB. Twelve standby starts and checks had median 1.03 ms and maximum 1.19 ms, excluding retirement and compilation. This does not estimate a GPU game's memory footprint or warm-up time.

## Negative checks and limits

The fixture rejected a missing file, missing v1 symbol, wrong ABI version, wrong reported table size, incompatible schema, stale revision, incorrect hit logic and invalid damage. The prior rule remained callable. Reverting to the old code retained HP. An intentionally aborted disposable checker left the active process able to apply the expected hit from 26 to 23. Preflight protects against that particular failure. A crash in an already active library still takes its host down. No graphics, concurrent jobs, callbacks, delayed faults, real state migration or token measurements were tested.

Only load trusted, matching local artifacts. The v1 function signature and returned structure are frozen by construction. Returning the wrong physical layout under the same symbol can already violate the ABI before version checks run. The size test lies about metadata with an otherwise valid layout. A returned function pointer must be valid. The loader is experimental, not a sandbox or a general-purpose validator. No pointers survive a synchronous call except the function pointer into the retained library. No native unload is attempted.

## Production boundary to investigate

1. Prefer plain Rust between statically linked modules. Use a single generated adapter only for selected stateless batch functions. Compare both modes on identical recorded inputs. Keep the ABI limited to fixed-width fields, explicit buffer bounds, stable IDs and an error code. Declare the platform target. Freeze the bootstrap signature and use a new symbol for incompatible layouts. Generate layout checks on both sides.
2. Keep the supervisor independent. Stage a uniquely named, digest-verified build in a new worker. For infrequent code changes, promote the verified worker itself where possible. Keep long-lived GPU and physics ownership out of a rules-only worker. Process separation introduces IPC, so measure tick deadlines before moving a hot loop there. For trusted in-process modules, drain old jobs and pin generations at tick boundaries. Rotate on a measured memory budget. Keep the last checkpoint and trace for recovery.
3. Validate outputs before committing commands. Record content hash, rule revision, schema, tick and first presented frame. Separate ordinary play evidence from privileged fixtures. Require all five toys out, an OPEN event, input and a verified hit before declaring combo coverage. A later forced win is insufficient.
4. Measure actual Ren and Lullaby edits, add a real scene checkpoint and compare warm static restart against B plus maintenance and memory costs. Reject the added ABI complexity if the real workflow gains little. No language or plugin interface can eliminate compilation of arbitrary new native Rust logic.

## Reproduce

Extract into an empty writable directory on Linux x86-64 with Python 3, stable Cargo and a native linker. Run python3 measure.py followed by python3 rotate.py, without Python optimization flags. The first rewrites rules/src/lib.rs from template.rs, builds into target and writes timing.csv and batch.csv. The second requires the first run's target files, intentionally aborts a checker with core dumps disabled, and writes rotate.csv. Use a temporary directory with several hundred MB free. Run 1 summaries are in results.txt and rotation.txt. In the summary A3/B3 are build times, 4 staging/preflight, 5 promotion, 6 total, 7 internal load and test in microseconds. A has no separate promotion. Quantiles use nearest rank. Repeated timings will vary.

## References

[Rust linkage](https://doc.rust-lang.org/reference/linkage.html), [Rust layout guarantees](https://doc.rust-lang.org/reference/type-layout.html), [FFI ownership and unwinding](https://doc.rust-lang.org/nomicon/ffi.html), [Cargo profiles](https://doc.rust-lang.org/cargo/reference/profiles.html), [Linux loader](https://man7.org/linux/man-pages/man3/dlopen.3.html).

## Run 2

A clean copy of the formatted sources in validation used independent build directories. Static median 118.56 ms (p95 126.13), hybrid 73.65 ms (p95 78.54). Data command median 8.56 microseconds. The same rejection, rollback and controlled-abort checks passed. RSS rose from 3,380 to 29,176 KiB without rotation. Sampled active RSS with rotation peaked at 4,640 KiB. See validation for raw CSVs and summaries.
