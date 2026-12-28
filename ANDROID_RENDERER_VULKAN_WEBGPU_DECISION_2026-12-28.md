# Android Renderer Decision: GLES Proof, Vulkan and Jetpack WebGPU (2026-12-28)

## Repository snapshot

Audited `SparkVisualsApp` on `main` at commit `832437621c3a566d53ad42356fcb133b13dabd17` (2026-12-27). The repository is public and the connected GitHub integration reports push/admin permission.

The standalone `RendererActivity` is a real Android GLES 2.0 scene (shader compilation/link, procedural cube and grid, perspective camera, drag rotation, pause/resume). It is explicitly independent of Minecraft. It is not a Bedrock renderer and receives no game state.

## New platform finding: Vulkan is Android's strategic low-level API

Android's current graphics guidance calls Vulkan the primary low-level graphics API and says OpenGL ES remains supported but is no longer under active feature development. Vulkan offers lower driver overhead but requires runtime capability checks, swapchain/surface lifecycle, synchronization and device-specific validation.

References:
- https://developer.android.com/games/develop/vulkan/overview
- https://developer.android.com/games/develop/vulkan/native-engine-support
- https://developer.android.com/ndk/guides/stable_apis

Android NDK documentation confirms GLES 2.0 is broadly available, while higher GLES versions need runtime capability checks. This supports retaining GLES 2.0 for the tiny compatibility proof, not selecting it as the long-term high-throughput world renderer by default.

## New candidate: AndroidX Jetpack WebGPU

As checked on 2026-12-28, AndroidX WebGPU is at `androidx.webgpu:webgpu:1.0.0-alpha06`, released 2026-10-07; there is no stable release listed. It offers Kotlin bindings and a higher-level API over modern GPU backends. It is a graphics API, not an engine: SparkVisuals would still own render loop, camera, scene graph, resource lifetime and surface lifecycle.

References:
- https://developer.android.com/jetpack/androidx/releases/webgpu
- https://developer.android.com/develop/ui/views/graphics/webgpu
- https://developer.android.com/reference/androidx/webgpu/helper/WebGpu

License gate: do not ship the alpha dependency until the exact artifact/source license and transitive native Dawn notices are checked for the selected version. No dependency was added in this audit.

## Candidate assessment

| Option | Current role | Decision |
|---|---|---|
| GLES 2.0 / GLSurfaceView | Existing minimal scene and broad fallback | Keep for validation only |
| Vulkan NDK | Low-level native renderer | Preferred long-term baseline candidate, gated by runtime feature checks and device tests |
| AndroidX WebGPU alpha06 | Kotlin-first GPU abstraction | Prototype candidate; alpha and license/transitive-binary review required |
| GameActivity | Native input/lifecycle host | Consider when native game loop exists; not a renderer |
| SDL3 | Cross-platform input/window layer | Not needed for current Android-only proof |

## Required proof before renderer migration

1. Keep the current GLES scene as a known-good reference.
2. Build an isolated WebGPU alpha prototype on a separate branch/module; do not replace GLES.
3. Enumerate adapter/device and present a known-color frame on real ARM64 devices.
4. Test surface replacement, rotation, Activity recreation, background/foreground and repeated start/stop.
5. Capture frame timing, memory, battery and crash data against GLES.
6. Verify exact artifact licenses and native notices before distribution.
7. Only then choose Vulkan directly or WebGPU for the world renderer.

## Bedrock/client boundary

This document does not claim Minecraft integration. A separate, authorized Bedrock session, supported protocol implementation and world/chunk pipeline remain prerequisites. No Resource Packs, Behavior Packs, Add-ons, process injection, anti-cheat bypass or modification of the closed Minecraft process is proposed.

## Verification status

This is a documentation-only decision record. It does not change application dependencies or runtime code. No Android build is claimed for this commit.
