# Before accepting these effects: two blinded review pairs

Run from the Aero Dream source directory, using the standard Linux Rust 1.93/GL dependencies plus FFmpeg and Python 3:

```sh
cargo run --release --locked -p aero-app --features pbr --example held-visual -- /path/to/private-raw SENSORY
python3 verification/sensory/prepare.py /path/to/private-raw /path/to/participant /path/to/private-key.json
```

For a local offscreen software rehearsal, set `EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1`. Use the real native build for a full device/playability review. Do not include the raw or private key files in the participant copy. Open **START.html** from the participant copy. These A/B samples are different independently randomized orders and use the same normal input at the same start in both arms. Ask for observations before unsealing the key. The person can decline to answer or choose “cannot judge”; do not turn that into a pass. No information is transmitted by the form. It downloads a local JSON file; send it back only with permission.

Evaluator only: the moving-picture pair comes from 96 ordinary-input fixed ticks and a 30 Hz sample of the actual scene, at 960×540. It examines highlight motion and artifacts without coaching the location. The audio pair is 48 kHz mono PCM from two real input runs, no loudness normalization, fixed play catch around the sixth memory/passage. Hold display scaling, audio volume, and device unchanged across a participant’s A/B. For every observer, retain sample order, device, app binary hash, and raw notes. Participants may notice nothing; record that unchanged. These are short offline tests, not listening calibration, test completion, or the full blind G3 playthrough.

The larger human checklist (portal/color/readability, real controls and camera comfort when seated/standing, swimming and underwater motion, animated lamp and layered sprite readability, unfamiliar discovery) remains in `verification/DEVICE-AND-BLIND-REVIEW.md`. Use normal input without giving away the route. Keep separate benchmark logs for Windows/Linux adapter, physical audio, and native RTX 4050; do not upgrade engineering or perception status from a cloud artifact. Match scene, camera, controls, visual settings, resolution and sound across Rust and Godot before comparing them. Missing Godot matched effects are not a Rust win.
