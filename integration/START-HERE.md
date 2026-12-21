# Aero Dream · engine research release
**Start the native Linux game.** Extract the ZIP, open a terminal in the folder containing this file and run:

```sh
chmod +x aero-dream
./aero-dream
```

For a gentler camera/effects setting: `./aero-dream adventure --reduced-motion`. The binary is for **x86-64 Linux** with a working graphical session, OpenGL/EGL and SDL2; you do not need Rust, Godot, an agent, an account or a network connection to play. On CachyOS, if it fails to start, run `ldd ./aero-dream` and check for missing SDL2/EGL/GL and the matching system graphics driver. No Windows binary is included.

**Controls:** W/A/S/D move, Q/E turn, F interact, J or Space strike, Shift dash, left Ctrl slide, C jump/hold to glide, V dive, R tune a memory, Tab switch character, Enter retry, Esc exit. Walk close to interact. To record your own game and save when you quit:

```sh
./aero-dream adventure --record first-walk.csv --save first-walk.json
./aero-dream adventure --load first-walk.json
```

Use a new name per recording: existing files are not overwritten. For an automatic, legitimate-input walkthrough with a window, run `./aero-dream adventure --replay source/fixtures/gameplay/adventure/scripted-normal.csv --stop 1331`. For a quick text-only smoke test: `./aero-dream adventure-demo`. That scripted route visits six original rooms and earns one stamp; it does not demonstrate that a fresh player discovered the route unaided.

## Why this exists
This is a custom Rust engine slice and a playable original test game, not a port of the unavailable original Aero Dream project and not a replacement for Godot today. It gives an agent ordinary controls, independently checked checkpoints and frames, local authoring with controlled edits, and a shipping binary without the authoring service. It does not establish speedup or token savings versus Godot.

## What's here
- `aero-dream`: native optimized player. `source/`: editable engine, original game/assets, assigned plan, tests, two independent Godot baselines, pinned Cargo.lock, and offline Cargo dependency sources.
- `review/`: build-bound review package if present. Extract it before opening its HTML to view sampled real frames, inspect notes or replay evidence. This is an offline review viewer, not gameplay.
- `evidence/`: selected raw results plus sorted SHA-256 index. The complete regenerating test code is under `source/`. Large repeated raw scratch frame dumps are not included. `decision/` records which gates passed, which did not, and the next experiment.
- `licenses/`: dependency index and notices for the shipped binary; source assets carry their own attribution. `SHA256SUMS` covers every other file. From this directory: `sha256sum -c SHA256SUMS`.
- `source/verification/DEVICE-AND-BLIND-REVIEW.md` and `source/verification/GODOT-COVERAGE.md`: how to collect missing device, human and matched benchmark evidence. Test plans are not results.

## Build and verify
Install Rust 1.93.0 and native C/linker + SDL2/EGL/OpenGL development support. From `source/`:
```sh
cargo test --locked --offline --workspace
cargo run --locked --offline -p xtask -- probe G0
cargo build --locked --offline --release -p aero-app --no-default-features --features desktop,shipping --bin aero-app
./target/release/aero-app adventure-demo
```
Rust dependencies are supplied under `source/vendor/`; the compiler, OS graphics drivers, optional Godot 4.8 comparator and Python tooling are not bundled. The locked crate sources may include code for platforms not used in this player. Sources, outcomes and archive hashes are verified; native binary hashes can depend on build environment and absolute paths.
