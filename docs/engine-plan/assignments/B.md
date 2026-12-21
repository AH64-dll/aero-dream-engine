# Seat B · Content and asset pipeline

**Assignment through G4.** Turn authored edits into small reviewable changes. Keep stable source IDs, import settings, licenses and dependencies through every conversion.

Read PLAN.md sections 1–5 and CONTRACTS.md. Use VERIFICATION.md for case IDs and scoring. Your implementation area is `content/, cooker/, fixtures/content/`. Write evidence under `reports/<gate>/B/`. You own K2 semantics. A owns the shared declarations. Submit proposed changes to A with consumer examples.

**Start immediately.** Read CATALOG.md and docs/art/part_zero.md when mounted. Inventory game/assets, data, shaders, spritestack and Valley inputs. Define the smallest lobby manifest and valid and invalid authored examples.

**When blocked.** Use authored test shapes and local generated textures. Build a manifest lint suite, duplicate ID checks, importer error fixtures and an unsupported-asset register.

**Review obligations.** D reviews your work. Independently review C at every gate. Execute both sides of all contract rows where you are listed in templates/compatibility.csv. Record actual builds and observed results.

**Do not stop at local completion.** Finish the package, run a negative test, review your own diff, integrate with real consumers, reproduce your peer’s work, repair disagreements and rerun the merged candidate. A hands you the accepted gate record before you advance. While waiting, work on tests, fixtures, profiling or review. Resume automatically at the next gate. Stop at the G4 decision, an explicit team redirection or a documented external block after all independent work is exhausted. No claim of completion on a mock, a privilege shortcut or a missing test.

## B-G0

Publish resource types for rooms, materials, transforms, colliders, attacks, effects and triggers. Mark units, bounds, stable keys, defaults, provenance and reload policy.

**Acceptance evidence.** Round-trip valid records. Fail missing dependencies, duplicate IDs, cycles, nonfinite numbers and unsupported licenses. Distinguish original sources, staged edits and cooked cache.

**Compatibility review.** D checks clip and trigger references. C checks material and spatial conventions.

## B-G1

Cook the lobby, alternate path, door, valve and target from source. Include a stable camera reference and available source paths for each visible object.

**Acceptance evidence.** Second cook with unchanged inputs is a cache hit. Change one prop and show exactly which resources recook. Collision and rendering agree on the valve transform.

**Compatibility review.** C renders the map. D walks its colliders. E queries the valve’s source file.

## B-G2

Support overlays, source diffs, reverse dependency queries, cook cancellation, conflict checks and explicit promotion. Include linked edits to fog and attacks.

**Acceptance evidence.** Interrupt a cook, inject a missing clip and corrupt a cache entry. Preserve the previous good scene. Rebuild an accepted two-field diff from clean source without manual patching.

**Compatibility review.** E and A run concurrent edits. D checks range errors. C confirms generation disposal.

## B-G3

Import representative licensed meshes, rig clips, material inputs, Valley JSON, PNG stack grids with box metadata and a Neighborhood room. Provide spatial cells, load priorities, eviction telemetry and a source-to-cooked mapping.

**Acceptance evidence.** Check orientation, albedo, scale, clip duration, texture layers, collision bounds and selected POIs against originals. Unload and reload a cell with a live reference. Record conversion exceptions and credits.

**Compatibility review.** C checks images and motion. D checks traversal and rig events. F checks fixture manifests.

## B-G4

Package 1× and 10× installed-content manifests, plus independent visible and simulated scaling sets. Verify a cold rebuild and final export dependencies.

**Acceptance evidence.** Only the intended axis varies. Record content bytes, load times, cache hits and resident budgets. Include licenses and missing-asset decisions. No raw download folder in exports.

**Compatibility review.** F reruns scale tests. Review C’s resource attribution and visually matched captures.

