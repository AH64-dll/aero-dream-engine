# Aero Dream engine improvement plan

**Status — proposal only.** This document assigns future work to six agents. It does not authorize execution. The baseline is the source in Aero-Engine-Fixed.zip from the original audit. No game development is in scope.

## Goal and constraints

Make it easier to create small, atmospheric 3D worlds, reduce the cost of dense scenes, and separate reusable tools from the existing campaign. Preserve save compatibility, deterministic simulation, reduced motion and headless operation.

Verification is limited to reading source code, configuration and diffs. Exclude builds, tests, benchmarks, shader compilation, engine launches and hardware probes. Record runtime behavior and performance as unknown wherever reading alone cannot establish them.

## Six proposed assignments

### Agent 1 — Geometry and rendering cost

**Own** renderer/src/world_gpu.rt and renderer/src/gl.rt.

- Identify work repeated per object. Move camera-dependent calculations to frame setup and cache uniform locations per linked program.
- Add instanced drawing for compatible meshes. Keep individual draws available. Preserve ordering where equal depth, blending or material state affects the result.
- Define the batch interface with Agent 2. Specify matrix ordering, material fields, maximum instance count, buffer lifetime and fallback behavior.
- Plan a second stage for spatial grouping and static geometry, with separate CPU and GPU memory budgets.

**Review by reading** the path from mesh selection through visibility, instance packing, shader indexing and resource destruction. Document why each index stays inside its corresponding allocation.

### Agent 2 — Particles and scene scaling

**Own** renderer/src/lib.rt, presentation/src/meshes.rt and particle generation.

- Group compatible adjacent submissions through Agent 1's interface. Keep the original order for transparent or overlapping surfaces.
- Choose particle detail using projected size. Add separate thresholds for increasing and decreasing detail to prevent flicker. Keep authored glowing objects distinct from disposable particles.
- Use lightweight geometry for small motes and reserve full meshes for close views. Bound per-frame work without changing simulation events or gameplay cues.
- Define how visible cells acquire and release GPU resources. Keep live references valid during eviction and account for old and staged assets together.

**Review by reading** near-camera behavior, object identity, cache invalidation, frame ordering and resource ownership across cell transitions.

### Agent 3 — Dreamy lighting, depth and image quality

**Own** renderer/src/sky.rt, renderer/src/overlay.rt and atmospheric shader sources. Agree on the render-pass hook with Agent 2.

- Add subtle contact shadows with explicit limits on eligible surfaces and draw count. Preserve foreground depth, destination alpha and subsequent HUD rendering.
- Provide scene-specific haze, light color, fog and water controls. Suppress distant shimmer and preserve readable silhouettes and interaction cues.
- Keep reduced motion independent of elapsed time. Provide a low-cost quality setting and an optional path for directional shadows and reflection probes.
- Coordinate edge smoothing with Agent 6. Keep the original rendering path available when optional capabilities are absent.

**Review by reading** pass order, depth writes, blending, shader inputs, zero roughness, degenerate camera directions and reduced-motion branches.

### Agent 4 — Reusable scene authoring and Studio

**Own** scene/, aero_lab/ and distribution/tools/aero_studio.py. Request build-rule edits through Agent 5.

- Separate scene loading and preview from campaign startup. Define a versioned scene document with stable IDs, transforms, materials, lights, camera and environment settings.
- Add blank, open, save, edit, undo and preview operations. Preserve the current document after invalid input, failed rendering or interrupted publication.
- Keep visual layouts separate from gameplay rules and saves. Resolve external assets through the existing content catalog.
- Extend the schema in stages for hierarchy, reusable objects, collision shapes and animated assets. Document migration and unsupported versions.

**Review by reading** the document fields through the editor, protocol, parser, renderer and save path. Trace how duplicates, stale revisions, oversized documents and unknown fields are handled.

### Agent 5 — Native Rattle and packaging

**Own** MODULE.bazel, Bazel configuration, all BUILD.bazel files, release_descriptor/ and native setup documentation.

- Compare the external module with the pinned Rattle compiler rules. Identify missing direct dependencies, toolchain declarations, constant evaluation requirements and native library links.
- Keep desktop, offscreen, headless and developer entry points separate. Document Linux filesystem requirements and dependencies on the compiler checkout.
- Include relevant build configuration and shader resources in release identity. Keep earlier binaries, release descriptors and user saves separate.
- Map Linux-specific file locking, executable discovery and publication calls before proposing a Windows abstraction. Treat native Windows support as a separate port.

**Review by reading** each target from its entry point through dependencies, native symbols, resource paths and descriptor generation. Keep compiler acceptance, linking and proof status explicitly unresolved.

### Agent 6 — Display, audio and input resilience

**Own** platform/src/, sound/src/ and session/src/live.rt.

- Add optional desktop multisampling with fallback and cleanup of SDL creation attributes. Keep offscreen and copy paths independent.
- Bound audio queues, clear stale sound on pause and handle disconnected devices with delayed retry. Keep gameplay time and captions independent of output availability.
- Preserve device ownership during controller remapping. Require neutral input after reconnect, focus loss or remapping to prevent accidental actions.
- Document which capabilities depend on the operating system and physical hardware.

**Review by reading** initialization failures, partial cleanup, device loss, focus transitions, held inputs, recovery and shutdown paths.

## Proposed sequence

1. **Agree on interfaces.** Agents 1 and 2 define batch data. Agents 2 and 3 define pass order. Agents 3 and 6 agree on quality controls. Agents 4 and 5 define scene and resource ownership.
2. **Address the current bottlenecks.** Prioritize geometry batching, particle detail, contact shading, independent scene preview, native module wiring and device recovery.
3. **Extend general-purpose features.** Proceed to GPU cell residency, higher-quality lighting, scene hierarchies, animation import and platform abstraction once the underlying ownership rules are documented.
4. **Conduct a source-only cross-review.** Pair Agents 1 and 2, 3 and 6, and 4 and 5. Each pair reads both sides of its interfaces. Record remaining uncertainties and resolve conflicting edits with the file owner.

## Expected future handoff

Each agent should provide a list of changed files, a short explanation of the design, the source locations supporting each conclusion, and unresolved limitations. The integrated report should distinguish changes visible in code from claims that require runtime evidence. No frame-rate, visual-quality, native-build or hardware guarantee can follow from this review alone.
