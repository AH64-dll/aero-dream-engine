# Aero Dream
A modular, local Rust 3D game experiment built around the edit → play → verify loop. The playable example is **an original game**, not a conversion of a previous Godot project. Cloud results apply to the recorded Linux software-rendered environment unless specifically labeled otherwise.

## Play
**Linux x86-64:** the graphical player uses SDL2 plus Mesa/vendor EGL/OpenGL. Run a supplied standalone player under an actual desktop or build with Rust 1.93.0:
```sh
cargo run --locked --release -p aero-app --features desktop -- adventure
```
Six small rooms begin at Deep End. Move with **W/A/S/D**, turn **Q/E**, **F** interacts, **J/Space** attacks, **C** jumps, **V** dives, **Shift** dashes, **R** tunes, **Tab** swaps character, **Enter** retries, **Esc** exits. Follow the objective shown in the player view. Clear control, location and repeated interactions matter more than clicking arbitrary objects. This is a purposely compact test game, not a finished commercial campaign.

`aero-app play` opens the calibration lobby. Walk around the pillar, turn the coral valve and strike the target. `aero-app inspect` reports the startup graph. If you only want to try the game, you don't need the developer interface.

## Reproduce a real route without privileged actions
```sh
cargo run --locked -p aero-app -- demo --trace lobby-new.ndjson
cargo run --locked -p aero-app --features pbr -- demo --capture lobby-new.ppm --at 67
cargo run --locked -p aero-app --features pbr -- adventure-demo --render --out fresh-room-captures
cargo run --locked -p aero-app -- adventure-demo --until 640 --save mid-adventure.json
cargo run --locked -p aero-app -- adventure-demo --load mid-adventure.json
```
Existing trace, save and output files are not overwritten. Real offscreen pixel readbacks are labeled as such; they are not a claim that a frame reached a physical monitor. Scripted input and an independently navigating player are different. The six-room route can be replaced with any supported CSV input file via `--input`. A headless build deliberately refuses a render request. The separate Godot control arm is in `baselines/godot-g/`.

## Author & test
- `cargo build --locked -p aero-app --features developer,pbr --bin aero-author` creates the private **local stdio** tool, not a network listener. Start with `aero-author player cli` for restricted player controls, `author cli` for authoring, or swap `cli` for `mcp`. See `dev/PROTOCOL.md` and `adapters/check_live.py`. Never treat privileged evidence as ordinary discovery. The shipping binary does not depend on the dev service.
- `cargo run --locked -p aero-content --bin aero-cook -- cook fixtures/content/src/lobby.aero /tmp/aero-cache` creates a content-addressed room. Use the reported digest via `AERO_CONTENT_CACHE=/tmp/aero-cache AERO_CONTENT_DIGEST=... aero-app demo` or load one authored manifest via `AERO_CONTENT_SOURCE=... aero-app demo`. Declare both cache+digest together. Corrupt artifacts are errors, not silently accepted evidence.
- Detailed source provenance, gate evidence, reproduction commands and constraints are in `integration/`, `docs/engine-plan/`, `fixtures/` and the release reports. The migrated-original, target Victus and blind human study are not implied by ordinary software tests.

### Standalone desktop and reproducible study

Use the native Linux build with system SDL2 and Mesa/GL, not the Godot comparator. Escape quits; W/A/S/D move, Q/E turn, F use, J or Space strike, Shift dash, Left Ctrl slide, C jump/hold to glide, V dive, R tune, Tab switch character, Enter retry. Use a **new** filename for each recording or save.

```sh
cargo run --locked -p aero-app --features desktop -- adventure --record my-run.csv --save my-save.json
cargo run --locked -p aero-app --features desktop -- adventure --load my-save.json --reduced-motion
cargo run --locked -p aero-app --features desktop -- adventure --replay my-run.csv
```

`adventure-demo` accepts a CSV of ordinary controls and can capture offscreen evidence. It is not blind discovery. Privileged author interventions require the explicit developer build and are labeled; the shipping app rejects them. The review protocol has a separate executable, never an open player port. See `integration/GATE-LIMITS.md` for boundaries and `scenarios/frozen-edits.tsv` for the fixed edits.

### Progress and recovery

Use an existing directory for each player. Run these commands from the development source tree with the built player.

```sh
mkdir -p ../saves/player1
../target/release/aero-app adventure --slot ../saves/player1 --size 1920x1080
../target/release/aero-app slot-history ../saves/player1
```

Press P or controller Start to pause. Use F or controller Y while paused to save. Wait for the generation number, then resume with P or Start. The pause panel follows remapped keys. Esc exits and saves when a slot is active. Without a slot, the panel shows that progress saving is unavailable.

History lists newest first. A damaged newest save prevents automatic loading. To play an earlier generation, append `--recover 1` to the adventure command, substituting a valid number from history. Saving after recovery creates a new generation and preserves existing files. Only one process should write to a slot. Use separate runs for recording, tracing and exact replay checkpoints.

### Pause options

Press P / Start, then Tab / Back. Use Q and E or the shoulder buttons to browse. F / Y increases a value or starts keyboard binding. J / X lowers it or resets all keyboard bindings on a key page. A conflict leaves the old mapping intact. Press P / Start to stop capturing a key. Tab / Back applies the draft, P / Start cancels it. The active keys stay in effect until you apply the draft.

Use `--preferences settings.json` with an existing JSON file (initially `{}` is enough) to save applied settings across sessions. With `--settings` or neither option, changes apply only to the current session. The command-line `--reduced-motion` overrides the preference. If another instance has changed the preferences, cancel and reopen the game before editing again.

Run the interactive smoke test under a private display with `xvfb-run -a bash integration/options_smoke.sh ../target/release/aero-app direct`. Repeat with `copy` for the CPU presentation path.

### Interrupted saves

The player reads back staged bytes after syncing, before publishing a generation. If an interactive exit cannot save, the session pauses. Free space or restore access and press F / Y to retry. Resume with P / Start. To discard unsaved changes after a failed exit, hold the slide key and press the quit key. The defaults are Left Ctrl and Esc. A repeated window close attempts to save again.

Standard tests interrupt separate writer processes at eight stages, check rejected readbacks and verify recovery after defeat. To exercise real filesystem exhaustion in the Debian development checkout, run `unshare --mount --propagation private bash integration/full_disk.sh --desktop` as root from the source tree after a release build. It uses a temporary 64 KiB memory filesystem and runs the player and tests as uid 1000 via ../run. When running graphics tests with `--include-ignored`, pass `--skip no_space_preserves_previous_generation` because that test runs separately on the isolated filesystem.

## Aero Dream Studio

Build from the development checkout with Rust 1.93.0. The editor uses Python 3 with Tk, the same offline SDL and EGL runtime as the desktop game, and the separate developer executable.

```sh
../run cargo build --locked --offline --release -p aero-app --no-default-features --features developer,desktop --bin aero-lab
../run python3 -B tools/aero_studio.py --binary ../target/release/aero-lab --project ../rooms
```

A new project starts at tick 560 of the six-room route. Select a room, event, timeline tick or bookmark. The map shows the actor in gold, solid geometry, dashed reach and the forward tuning corridor. Drag a toy, valve, memory or beacon, or type its coordinates in millimetres. The editor checks the snapped footprint against room bounds and other objects, replays the route, then shows event changes for approval. **Require one stamp** protects the supplied route. Clear it only when authoring a different route, then test with **Play here**. **Verify route** compares uninterrupted play with checkpoint replay and requires one stamp and three openings.

**Camera** renders the current player view. **Compare** renders the previous and current rules at the same input tick. A changed route can put the two cameras in different rooms. **Play here** starts a separate process at the selected replay state. Esc closes it. The playtest cannot save into a player's slot. **Export rules** writes a new rules file without replacing existing files. Pass `--input route.csv --rules rules.json` when opening a new Studio project with a different baseline.

### Project storage

The lab accepts `aero-lab --project DIR [INPUT.csv [RULES.json]]` with an existing directory. Each committed transaction writes a new immutable file. The highest revision holds the current rules, up to 32 combined undo and redo entries, named camera ticks, the route and base-layout identities and the resulting checkpoint digest. No state advances on a failed write. A second writer must reload after a competing publication. A damaged head fails explicitly. To recover, copy a known good revision file into a new empty folder with the same name and reopen using the original input and initial rules.

The line protocol reads one JSON object per line. Send `{"op":"help"}` for available requests. A trial always dry-runs unless `commit` is true. Use the returned revision as the next write base. The frame request accepts `before` and `pixels` to return the prior revision or inline hex PPM. The game binary does not expose these requests.

### Verification

From the source folder, run these with fresh output paths. Rendering requires a GL context. For automated software rendering set `EGL_PLATFORM=surfaceless` and `LIBGL_ALWAYS_SOFTWARE=1`.

```sh
lab=../target/release/aero-lab
../run python3 -B integration/verify_lab_project.py "$lab" --frames
../run xvfb-run -a python3 -B integration/verify_studio.py "$lab" --frames
../run xvfb-run -a bash integration/playtest_smoke.sh "$lab"
../run python3 -B integration/verify_alternate.py "$lab" ../other-encounter
../run python3 -B integration/profile_lab.py "$lab" ../lab-timings
```

The alternate layout exercise uses ordinary input. Keep the full witness private during a first-time playtest. The player-facing packet only needs the input prefix through room entry and the alternate rules. Machine completion cannot establish that an unfamiliar player will read the cues.
