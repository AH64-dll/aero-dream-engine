# Local content pipeline
From repository root after enabling the pinned Rust toolchain:
- cargo run --locked -p aero-content --bin aero-cook -- cook fixtures/content/src/lobby.aero /tmp/aero-cache
- cargo run --locked -p aero-content --bin aero-cook -- verify /tmp/aero-cache FULL_DIGEST
- cargo run --locked -p aero-content --bin aero-cook -- inspect fixtures/content/src/lobby.aero lobby.valve

The index and object filenames are 64-character SHA-256 values. An index lists the sorted transitive recipe digests. Cache payloads carry the normalized versioned recipe, its typed binary representation, and a checksum. Load verifies every record and transitive edge, recompares typed values, verifies the whole graph's identity and returns the runtime Manifest. Source files are never overwritten; verification is possible with only the cooked folder. A changed dependency changes its dependents' recipe keys. Every invocation computes recipe digests and checks existing bytes; **cache hits skip typed compilation and disk writes, not all parsing or hashing**. For the lobby, cooked records include actual numeric geometry, rotations, dimensions, linear/sRGB albedo, roughness, B/D animation windows, camera and fog values.

Store objects use atomic rename on Linux and an index is only published after ALL validated objects exist. An interrupted cook can leave immutable objects that a resumed cook can reuse, but never updates an active world or publishes a partial candidate. A local user with write access to source and cache isn't an authenticity authority; expected trusted content digests remain separate. Use fresh directories you control. The cache does not claim portable power-loss/fsync guarantees for every filesystem. Record.source plus stable ID identifies the original resource; Record.line refers to the currently decoded buffer, which may be canonicalized after cooking.

A cache hit requires both the canonical recipe and the current typed payload. A self-consistent stale compiler payload is repaired, not reported as a usable hit.
