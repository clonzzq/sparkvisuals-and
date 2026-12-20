# Android renderer implementation choice — 2026-12-20

## Scope and repository baseline

Research-only commit. No application source, Gradle dependency, manifest, native binary, or release artifact is changed.

The current `SparkVisualsApp` is an Android companion, not an integrated Bedrock client. Its README says it launches the installed official game and exposes local waypoint/manual-coordinate calculations plus an external overlay. It does not read Minecraft state or live coordinates.

The current `client/README.md` records Rust lifecycle and packet-codec scaffolding, a bounded protocol-2193 single-SubChunk parser, and pure no-packs helpers. It explicitly says the no-packs helper is not wired to a live session; no JNI bridge, GLES renderer, touch controls, complete LevelChunk/world pipeline, or standalone client APK exists.

The latest renderer decision commit reviewed for this update is:
`8442c1fafc3bce1ee62fdc4c4f2fc697a5d4296a`.
A push-workflow lookup for that commit returned no workflow runs. This is not a build result.

## New candidate: Google Filament

Official project: https://github.com/google/filament
Documentation: https://google.github.io/filament/
Latest release checked: v1.82.0, published 2026-12-14.
License: Apache-2.0 (repository LICENSE and Maven Central metadata).

The release page lists Android artifacts:
- `filament-android:1.82.0` AAR, 5.01 MB.
- `filament-utils-android:1.82.0` AAR, 1.16 MB.
- `filamat-android:1.82.0` AAR, 12.8 MB.

Maven Central metadata checked for the Android artifact reports Apache License 2.0. Filament supports Android and multiple graphics backends, including OpenGL and Vulkan. It is a mature real-time physically based renderer, but its PBR/material pipeline is likely unnecessary overhead for the first asset-free diagnostic cube/grid scene.

Do not mistake Filament's sample glTF viewer or its asset tooling for permission to use Minecraft assets. SparkVisuals must use only original procedural geometry/materials and must not bundle vanilla models, textures, registries, Resource Packs, Behavior Packs, or Add-ons.

## Compare renderer paths

### A. Android GLSurfaceView + OpenGL ES 2.0

Advantages:
- Built into Android; no third-party renderer dependency.
- Smallest path to an original procedural cube and ground grid.
- Renderer runs on a dedicated thread; UI-to-renderer updates can use queueEvent.
- Android recreates the EGL context through onSurfaceCreated; GL objects must be recreated there.

Risks:
- App must forward Activity pause/resume to GLSurfaceView.
- All GPU resources must be treated as disposable across context loss.
- Thread ownership and immutable render snapshots must be explicit.

Official references:
- https://developer.android.com/reference/android/opengl/GLSurfaceView
- https://developer.android.com/reference/android/opengl/GLSurfaceView.Renderer
- https://source.android.com/docs/core/graphics/arch-sv-glsv

### B. Filament 1.82.0

Advantages:
- Android AAR distribution and Java/Kotlin API.
- Mature scene, camera, material and render abstractions.
- Apache-2.0 license.
- Supports Vulkan and OpenGL backend paths.

Costs:
- Adds several megabytes of runtime and native code before app resources.
- More abstractions and lifecycle integration than required for a single procedural proof.
- Material compiler/runtime version coupling matters if custom Filament materials are introduced.
- Still requires an Android surface lifecycle and does not solve Bedrock networking, authentication, packet decoding, or block-state mapping.

Decision: keep as a benchmark candidate, not an immediate dependency.

### C. Direct Vulkan

Advantages:
- Explicit GPU control and potential CPU overhead reduction.
- Appropriate future option if chunk meshing and draw-call scale justify it.

Costs:
- More setup, synchronization, swapchain, memory and device-feature handling.
- Requires runtime physical-device/feature checks.
- Not justified before a working GLES baseline and performance measurements.

Decision: retain as a later measured optimization, with GLES fallback where device coverage requires it.

## Recommended first implementation

Use a separate Kotlin Activity with GLSurfaceView and a small renderer module:
1. Draw an original untextured procedural cube and grid.
2. Keep camera/input state separate from GL object handles.
3. Recreate shaders, buffers and other GL resources in onSurfaceCreated.
4. Update viewport/projection in onSurfaceChanged.
5. Forward Activity onPause/onResume.
6. Send immutable render snapshots to the GL thread; do not call GL from UI or network threads.
7. Add instrumentation/smoke coverage for launch, background/foreground, rotation and context recreation.
8. Report actual GL vendor, renderer and version in diagnostics.

Do not add Filament, Vulkan or JNI until the GLES proof is measured. The renderer must remain independent of Bedrock transport and consume a future immutable world/render snapshot interface. A procedural cube is a renderer proof only, not a playable Minecraft client.

## Compatibility and protocol caution

Protocol 2193 is shared by stable Bedrock 1.26.50 and 1.26.51 according to Mojang's changelog, so protocol number alone does not uniquely prove exact 1.26.50.4 compatibility. Pin the Android target using actual installed package/build metadata and keep packet schemas versioned.

Mojang protocol changelog: https://mojang.github.io/bedrock-protocol-docs/changelog/

## Current blockers

- No verified official path for this independent app to obtain the required Minecraft GameServerToken/identity assertion.
- No authenticated NetherNet session.
- No live no-packs gate connected to a session.
- No complete LevelChunk/SubChunk request and assembly pipeline.
- The current single-SubChunk decoder does not map opaque block hashes to geometry.
- No renderer Activity, JNI bridge, or standalone client APK.

Do not extract tokens from the Minecraft process, impersonate another launcher, fabricate identity assertions, bypass protections, or claim no-pack server compatibility without an end-to-end controlled-server test.

## Next verifiable milestone

Implement the isolated GLSurfaceView procedural scene first. Verify Activity lifecycle and EGL context recreation on emulator/device. Only after a real baseline exists should Filament or Vulkan be benchmarked against it. Separately, keep authenticated NetherNet feasibility as a blocking network milestone.

No Resource Packs, Behavior Packs, Add-ons, imported Minecraft assets, process injection, hooking, closed-process modification, or anti-cheat bypass are permitted.
