# Post-release experiments
The published research release (20292a96711f312773356d724b56fa08774083e5) and its evidence remain unchanged. This branch improves the tested standalone engine and studies the remaining questions. It is not a migration of the unavailable original Godot game.

## Check the authoring fix
Build the separate local author host. A physical GPU is unnecessary for this check; surfaceless Mesa performs actual software GL rendering.
```sh
cargo build --locked --offline --release -p aero-app --features developer,pbr --bin aero-author
EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 \
  python3 integration/verify_fresh_preview.py target/release/aero-author /tmp/aero-verify-preview-new
```
The test uses Pillow to decode complete player images. A reusable capture is only accepted when the immutable session, executable, shader, content, rule, player camera, tick and generation all match. Preview readback occurs before switching the live world. Reverting creates a new generation with the prior pixels and unchanged tick. Staging errors retain the current committed generation. Set `AERO_EDIT_PHASES=1` only on the separate author host to write per-operation timing details to local stderr.

```sh
cargo build --locked --offline --release -p aero-app --no-default-features --features desktop,shipping --bin aero-app
python3 integration/replay_budget.py target/release/aero-app /tmp/aero-restore-new --rounds 100
```
Each restore starts a new process from the same verified in-flight save and checks the complete state without advancing gameplay. The uninterrupted route, legitimate continuation and corrupted-save rejection are separate tests. No mechanical replay counts as an independent agent or human attempt.

## Evidence boundaries
- The author binary is a local stdio tool and is not in the playable distribution. No listen server or separate model is needed to play.
- Real scripted controls, fresh independent agent editing, physical play/audio, GPU power/thermals and human quality require separate evidence. Different renderer settings confound performance or visual comparison even when the gameplay trace agrees. Scripts don't turn CPU software rendering into a Victus result.
- Read `verification/fresh/FROZEN-STUDY.md` for the new-context preregistration. Parser tests and a neutral model availability probe never count as game-edit trials.
