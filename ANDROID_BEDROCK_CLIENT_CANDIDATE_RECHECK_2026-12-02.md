# Android Bedrock client candidate re-check — 2026-12-02

This re-check focuses on standalone Android engines, source availability, licenses and the strict no-pack rule. Search-index claims are not treated as source verification.

## Cinnabar2 — real Bedrock engine, but excluded

Repository: https://github.com/xNatsuri/cinnabar2

- Describes a clean-room Bedrock client written in Rust, with a Rust Bevy/wgpu client and a separate Go networking core.
- The Go core is described as owning Xbox sign-in, encryption, RakNet and NetherNet; the Rust client owns rendering and gameplay.
- The repository lists Gophertunnel for Login/encryption/resource-pack handling, go-raknet, go-nethernet and go-xsapi.
- License is PolyForm Noncommercial 1.0.0, with third-party licenses retained separately.
- The README says first launch downloads the vanilla resource pack and explicitly advertises live resource-pack support.
- The checked README describes desktop platforms, not an Android APK/Activity.

This is a useful split-process architecture reference, but it violates the no-Resource-Pack rule and has a non-commercial license. Do not copy its assets or use it as a base.

## Kestrel — Android native engine, wrong edition and feature model

Repository: https://github.com/NepThunder/Kestrel

- Public Android client using a native Rust engine, Vulkan and touch controls.
- MIT license for the repository's original code.
- Explicitly targets Minecraft Java Edition 26.3, not Bedrock.
- It supports resource packs and a .kmod WASM mod SDK/catalog.

Useful only as an Android Rust/Vulkan UX reference. It is not a Bedrock protocol implementation and its resource-pack/mod features are outside SparkVisuals' constraints.

## Starling — Android Java Edition port, wrong edition and content model

Repository: https://github.com/starling-client/starling

- Native Rust Android port of Minecraft Java Edition 26.3 with Vulkan and editable touch controls.
- Current repository license is PolyForm Shield with Starling Additional Terms; code published before the license change, including Horizon's, remains MIT.
- The project prepares game resources from the user's Java Edition files and exposes resource-pack/shader-pack/mod catalogs.

Not a Bedrock client, and the resource/mod workflow conflicts with the SparkVisuals scope. Do not use as a code base.

## Droopy Client — claims only, not auditable

Website: https://droopyclient.net/engine

The website claims a from-scratch Bedrock engine with native and WebAssembly targets, renderer, world and network subsystems, and no injection. The public source repository, exact license, Android APK and pack/asset policy could not be verified in this run. The website itself was not accessible to the browser fetcher. Treat all claims as unverified and do not reuse code.

## Other false positives

- UGN-Bedrock is a Java browser-client deployment site, not a Bedrock client.
- Browsercraft is a Java Edition WebAssembly/WebGPU research project and includes Java resource-pack support.

## SparkVisuals decision

No newly checked candidate satisfies all requirements: Android, Bedrock 1.26.50.4/protocol 2193, auditable source and license, no Resource Packs/Behavior Packs/Add-ons, and no modification of the official Minecraft process.

Continue with the clean-room Rust core plus a native Android renderer. The current bounded network subchunk decoder and Android ARM64 type-check are incremental proofs only; there is still no Login, full world pipeline, renderer, Activity/JNI bridge or playable APK.
