# SparkVisuals Android: SDL3 renderer and input architecture review (2026-12-23)

## Repository snapshot

Reviewed the current default-branch files:
- `SparkVisualsApp/app/src/main/java/com/sparkvisuals/client/MainActivity.kt`
- `SparkVisualsApp/app/src/main/java/com/sparkvisuals/client/HudOverlayService.kt`
- `SparkVisualsApp/app/build.gradle.kts`
- `SparkVisualsApp/README.md`

The companion remains explicitly external. The marker coordinates are manually entered; the overlay does not observe Minecraft state. No in-game integration is claimed.

## New candidate: SDL 3.4.22

Upstream release page lists SDL 3.4.22 dated 2026-12-01 and an Android development archive. The Android port uses a Java Activity shim plus JNI/native SDL code and packages as a standard APK. Upstream Android README currently states NDK r28c or later and SDK 36 or later; verify the exact build recipe against the tagged release before adoption.

License: SDL's tagged `release-3.4.22/LICENSE.txt` is the zlib-style SDL license, not GPL. The notice permits commercial use and redistribution subject to attribution/origin and modified-source marking requirements. Preserve the license notice and record the exact upstream tag/hash in dependency metadata.

Sources:
- https://github.com/libsdl-org/SDL/releases/tag/release-3.4.22
- https://wiki.libsdl.org/SDL3/README-android
- https://github.com/libsdl-org/SDL/blob/release-3.4.22/LICENSE.txt

## Comparison

| Option | Strength | Cost / concern | Current decision |
|---|---|---|---|
| Android GLSurfaceView + GLES | Smallest native proof; framework owns EGL thread/context lifecycle | Basic rendering and input glue must be written | Keep for first procedural cube |
| AndroidX GameActivity 4.4.2 | Native lifecycle/input integration with AndroidX | Still requires renderer and graphics-resource lifecycle | Revisit if C++ engine becomes central |
| SDL 3.4.22 | Cross-platform input, controller, window/surface and native app abstraction | Additional native dependency and Java/JNI integration; larger build surface | Candidate only if controller/mouse/gamepad support becomes a requirement |
| Filament | Higher-level PBR scene/material/camera facilities | Unnecessary for a minimal diagnostic renderer | Defer |
| Direct Vulkan | Fine-grained GPU control | Swapchain, synchronization and device support complexity | Defer until profiling justifies it |

## Important target-version caveat

Mojang's generated protocol page for 1.26.50 currently labels its metadata `1.26.50-beta.0` while listing protocol 2193 and release date 2026-09-15. The stable changelog separately lists stable 1.26.50 and 1.26.51 at protocol 2193. Protocol equality alone does not prove compatibility with Android hotfix build 1.26.50.4. Keep a packet/build compatibility test matrix and do not infer exact client build support from protocol number alone.

Sources:
- https://mojang.github.io/bedrock-protocol-docs/1.26.50/
- https://mojang.github.io/bedrock-protocol-docs/changelog/

## NetherNet/authentication gate

The current official onboarding guide says the client assertion includes a Minecraft-auth-issued GameServerToken and a detached JWS over SDP fingerprints, tied to the token's `cpk` claim. A generic WebRTC DataChannel loopback is not a NetherNet authenticated session. Do not invent token acquisition or reuse another launcher's credentials.

Source:
- https://mojang.github.io/bedrock-protocol-docs/guides/nether-net-onboarding-guide/

## Validation and next work

- Build #48 for commit `41ad5e8e0d7b01b12941f0e9ad7e6338a90b0625` completed successfully; debug APK verification/checksum and artifact upload steps succeeded. Release job was skipped.
- This document-only commit has not been built; it does not change application code.
- Next implementation milestone remains a separate GLES renderer Activity with a procedural cube/grid, touch camera, pause/resume and EGL context recreation tests.
- Do not add SDL until a concrete input/platform requirement makes its dependency cost worthwhile.

## Hard constraints

No Resource Packs, Behavior Packs, Add-ons, Minecraft asset extraction, process injection, hooking, protection bypass or anti-cheat bypass. No claim of live player coordinates, authenticated session, chunk pipeline or integrated Bedrock client until verified end-to-end.
