# Android renderer decision update — 2026-12-19

## Scope

This is a research-only update. No application code, dependency, manifest, renderer, or release artifact was changed in this commit.

## Verified repository state

The current `SparkVisualsApp/README.md` describes an Android companion, not an integrated Bedrock client. It explicitly says that Minecraft state and live coordinates are not read. Waypoints and the external overlay use locally stored/manual coordinates.

The current `client/README.md` says:
- Rust workspace and lifecycle scaffolding exist.
- RakNet code is offline discovery/handshake scaffolding, not a tested join path.
- NetherNet adapter is type-level only and performs no socket I/O or authentication.
- The no-packs helper is not wired into a live session.
- The bounded version-9 SubChunk parser is not a full LevelChunk/world decoder and does not create visible geometry.
- No JNI bridge, GLES renderer, touch controls, or standalone client APK exists.

A workflow lookup for commit `2799714b261b6af840ae2625d301aa544670c6b4` returned no push workflow runs. This does not establish a build result.

## Version and protocol clarification

The official Mojang protocol changelog currently lists stable:
- 1.26.50, released 2026-09-15, protocol 2193.
- 1.26.51, released 2026-09-16, protocol 2193.
- 1.26.70, released 2026-12-08, protocol 2259.
- 1.26.71, released 2026-12-15, protocol 2259.

The generated protocol reference at `/1.26.50/` labels its metadata build `1.26.50-beta.0`, despite documenting protocol 2193. Therefore the project must not treat that page label alone as proof of the exact Android hotfix build 1.26.50.4. Pin the target by the installed app build metadata and validate packet compatibility against the stable 1.26.50 changelog/schema. Protocol 2193 alone does not distinguish 1.26.50 from 1.26.51.

## New renderer option: Vulkan with runtime fallback

Android's current game-development guidance calls Vulkan its primary low-level graphics API and notes that OpenGL ES remains supported but is no longer receiving active feature development. Vulkan can reduce driver CPU overhead, but support/version/features vary by device and driver.

Relevant official guidance:
- https://developer.android.com/games/develop/vulkan/overview
- https://developer.android.com/games/develop/vulkan/native-engine-support
- https://source.android.com/docs/core/graphics/implement-vulkan

For a standalone renderer, evaluate a capability-gated design:
1. Query Vulkan support and physical-device features at runtime.
2. Use Vulkan only when the required API/features and surface support are present.
3. Keep a GLES fallback for broader compatibility and diagnostic bring-up.
4. Never infer Vulkan 1.3/1.4 support solely from Android OS version; check the actual driver.
5. Keep rendering independent from Bedrock transport and world decoding via immutable world/render snapshots.

Android documentation states that devices launching with Android 16+ must support Vulkan 1.4, and Android 13+ launch devices must support Vulkan 1.3, but this is not a guarantee for every device currently running those OS versions. For broad device coverage, runtime detection remains mandatory.

## Native Activity framework update

The AndroidX Games release page currently lists `games-activity:4.4.2` as stable and was updated 2026-12-16:
https://developer.android.com/jetpack/androidx/releases/games

GameActivity is a credible native-loop option if the renderer and input become C/C++-centric. It is not a networking/authentication solution and does not remove the need for a Kotlin Android shell or explicit lifecycle testing. Do not add it until a minimal renderer comparison demonstrates a benefit over the existing proposed GLSurfaceView proof.

## Decision

Do not replace the first GLES proof with Vulkan or GameActivity yet. First make the smallest visible, asset-free procedural scene and test surface lifecycle. Then benchmark a Vulkan path on supported hardware and retain a GLES fallback if device coverage matters.

No vanilla textures, models, registry assets, Resource Packs, Behavior Packs, Add-ons, injection, hooking, closed-process modification, or anti-cheat bypass are permitted.

## Next verifiable milestone

A separate Android renderer proof should:
- render only original procedural geometry;
- handle pause/resume and surface/context recreation;
- report renderer/API/device capability in diagnostics;
- have a real instrumentation or emulator smoke test;
- be clearly separate from the Bedrock session until authenticated no-pack transport and complete world snapshots exist.
