# Rust-native Android renderer option: winit + wgpu (2026-12-13)

Status: research only; no dependency or code integration performed.

## Finding

A second plausible standalone renderer architecture is a Rust-owned Android event/window loop using stable winit 0.30.x with its Android backend and wgpu for GPU abstraction. This is materially different from the existing proposed Kotlin Activity + GLSurfaceView + later JNI bridge.

References checked 2026-12-13:
- winit Android module (0.30.13): https://docs.rs/winit/0.30.13/winit/platform/android/index.html
- winit repository/license: https://github.com/rust-windowing/winit
- winit Android README: https://github.com/rust-windowing/winit/blob/master/README.md
- wgpu repository/license/backends: https://github.com/gfx-rs/wgpu
- wgpu Cargo backend features: https://github.com/gfx-rs/wgpu/blob/trunk/wgpu/Cargo.toml
- Android Vulkan overview: https://developer.android.com/games/develop/vulkan/overview
- Android native engine requirements: https://developer.android.com/games/develop/vulkan/native-engine-support

## License and compatibility

- winit is Apache-2.0 (the DPI subpackage has its own license note; audit transitive notices before distribution).
- wgpu is dual MIT OR Apache-2.0.
- winit 0.30 Android uses android-activity 0.6 glue; the glue crate version must match exactly because it owns android_main.
- winit documents both NativeActivity and GameActivity feature paths. GameActivity requires Java/Kotlin build integration and Maven/embedded dependency.
- wgpu exposes Vulkan and GLES backends for Android; select features deliberately rather than enabling every desktop backend.
- Vulkan is available from API 24 in principle, but device drivers vary. Android documents Vulkan 1.1 as mandatory for 64-bit devices launched with Android 10+, not a guarantee of identical driver quality or advanced features.

## Comparison

### Kotlin Activity + GLSurfaceView (current first-proof proposal)
Pros:
- Fits the existing companion Android project/build system.
- Low integration risk for a simple original procedural cube.
- Android owns lifecycle and permission/UI flow.
- Renderer proof can be small and isolated.

Cons:
- World/core to renderer crossing eventually needs JNI or shared native buffers.
- Surface lifecycle and native core lifecycle must be coordinated.

### Rust winit + wgpu
Pros:
- Event loop, input, window/surface and renderer can remain in Rust.
- Avoids an early Kotlin-to-Rust renderer snapshot/JNI boundary.
- Portable renderer abstractions and potential desktop diagnostics.
- Vulkan/GLES backend selection is explicit.

Cons:
- Android packaging needs a Rust cdylib, Android manifest/activity glue, native asset-free app setup, and exact android-activity feature alignment.
- More complex than a tiny GLES proof; wgpu does not solve Bedrock networking, authentication, pack negotiation, or block-state interpretation.
- Vulkan support is device/driver-dependent; runtime adapter/backend fallback and device testing are required.

## Decision

Do not replace the Kotlin companion or add winit/wgpu dependencies now. Keep the companion separate. For the standalone client, run a small spike only after protocol/session work has a credible source of render snapshots. Compare:
1. Kotlin Activity + GLSurfaceView drawing a deterministic procedural cube.
2. Rust winit 0.30 + wgpu drawing the same cube on Android arm64.

Measure build reproducibility, APK size, startup, lifecycle/context-loss handling, input latency, and backend availability on at least one emulator and one physical device. No performance claim until measured.

## Hard no-pack invariant

Neither option may load, download, cache, parse, compile, or apply Minecraft Resource Packs, Behavior Packs, Add-ons, vanilla textures, or extracted assets. Use only original procedural geometry/materials and explicitly labeled diagnostic colors. A required/non-empty server pack offer must fail closed.

## Non-claims

This is not implementation, build, APK, device test, protocol-2193 Login, world/chunk integration, or a functioning renderer. SparkVisuals still has no integrated standalone Bedrock client APK.
