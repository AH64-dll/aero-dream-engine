# C G0: choose a small existing Rust PBR stack, provisionally
Research / architecture comparison; measured results belong in the per-build optics-probe receipts.

| Path | Smallest useful path | Tradeoff for this slice | Evidence level |
|---|---|---|---|
| three-d 0.19.0 (Rust, MIT), OpenGL 3.3 | Textured physically based solids, real depth buffer, directional+ambient light, completed RGB readback; Linux Mesa EGL pbuffer; optional SDL2 display | Small Rust composition; OpenGL-only integration used here; currently no temporal GI, reflection, skeletal animation, true underwater optics or measured VRAM telemetry. The historical aquatic art is not present. | Actual implementation; see probes; no hardware claim |
| Direct wgpu | Portable backend abstraction, shader validation, render pipelines and explicit texture-to-buffer readback | Requires owning material model, fog, visibility, animation and asset glue; substantial opportunity cost relative to proving the edit/play loop. | Documentation-only, no matched speed number |
| Filament | Existing PBR and IBL engine with optional advanced materials/post-processing | Adds C++ build, binding/lifetime and cooked-material pipeline into this small Rust test. Worth revisiting for required visual features that this path cannot match. | Documentation-only, not benchmarked |

Primary references: [three-d repository](https://github.com/asny/three-d), [pinned material API](https://docs.rs/three-d/0.19.0/three_d/struct.PhysicalMaterial.html), [wgpu](https://wgpu.rs/), [Filament](https://google.github.io/filament/Filament.html). No language/performance winner inferred. Pinned Cargo.lock records actual upstream transitive versions. SDL2 runtime is a separately installed system library; assets are locally authored. A no-graphics build has no visible output. Pbuffer is not a window or an eye on a monitor. Mixer writes testable mono PCM, not evidence a human heard a physical loudspeaker.
