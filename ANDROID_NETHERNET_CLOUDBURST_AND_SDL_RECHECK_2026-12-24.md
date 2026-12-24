# NetherNet ecosystem and SDL 3.4.22 re-check — 2026-12-24

## Scope

This is a research-only update. No Resource Packs, Behavior Packs, Add-ons, Minecraft process modification, injection, hooks, or anti-cheat bypass are used. No gameplay capability is claimed.

## SparkVisualsApp repository audit

Read from the default branch on 2026-12-24:

- `SparkVisualsApp/README.md` (blob `d35e74460599490e1b01e7ba2c48ce760eabde37`)
- `SparkVisualsApp/app/src/main/java/com/sparkvisuals/client/MainActivity.kt` (blob `5fa09f5e158836684bad64faac0e961a806552a8`)
- `SparkVisualsApp/app/build.gradle.kts` (blob `933acedc7b7b5674937dd9557c91f59d4eddca56`)
- `SparkVisualsApp/app/src/main/java/com/sparkvisuals/client/HudOverlayService.kt` (blob `d2c6764236136d09fadb928309639ed13c93e72d`)
- `SparkVisualsApp/app/src/main/AndroidManifest.xml` (blob `aabd237aa6d02ca94b2ddf62cb33dab27ab84ffb`)

The README accurately describes the product as a companion: launch installed Minecraft, local waypoints, manual XYZ, distance calculation, and external overlay. It explicitly states there is no live game-state access or in-game integration. MainActivity contains the WindowInsets handling added in commit `41ad5e8e`.

## Build evidence

GitHub Actions run 51042827137 for commit `41ad5e8e0d7b01b12941f0e9ad7e6338a90b0625` was fetched through the GitHub connector.

- Build job: completed / success.
- Steps: Java 17, Gradle setup, Android SDK setup, debug APK build, checksum verification, artifact upload — all completed successfully.
- Publish job: skipped.
- Artifact: `SparkVisuals-0.2.0-debug`, 775176 bytes.
- Artifact digest: `sha256:eeff82a84ec1cc48bf62ca7c626c62c44da8a3829df7f14c8b7579f28327fe6a`.
- Artifact expires 2027-01-05.

This proves CI packaging for the companion build, not runtime testing on Android 15/16 devices and not Minecraft integration.

## New transport research: CloudburstMC/Network

The CloudburstMC Network project documents Apache-2.0 licensing. Its NetherNet implementation is described by the Open Collaboration engineering article (2026-10-15) as a server-side Netty transport with HTTP(S) signaling, NXS support, and libdatachannel-java bindings. The public BedrockConnect issue #723 (opened 2026-10-20) points to the upstream `nethernet` branch and Maven artifact coordinates.

Important caveat: the GitHub connector's branch search did not find a current branch named `nethernet` on 2026-12-24, and fetching files at that ref returned 404. Therefore the historical branch/artifact reference must not be treated as a verified current consumable dependency. The repository's default `develop` branch LICENSE was fetched and contains Apache License 2.0, but that alone does not establish that every historical NetherNet module/ref is currently published or Android-client compatible.

The implementation is primarily a server-side transport and is not a ready-made authenticated Minecraft client. It does not solve GameServerToken acquisition, Mojang identity assertions, client-side session semantics, or Bedrock Login for SparkVisuals.

A recent Cloudburst issue #117 (opened 2026-12-10, updated through 2026-12-13) reports a Bedrock 26.70 LAN discovery/signaling compatibility gap. The report says experimental changes restored a Switch-to-Geyser LAN path, but it illustrates ongoing protocol evolution; it is not evidence that SparkVisuals can connect. Do not copy experimental packet behavior into this project without a legitimate specification and independent compatibility tests.

References:
- https://opencollaboration.dev/articles/nethernet
- https://github.com/CloudburstMC/Network
- https://github.com/Pugmatt/BedrockConnect/issues/723
- https://github.com/CloudburstMC/Network/issues/117
- https://mojang.github.io/bedrock-protocol-docs/guides/nether-net-onboarding-guide/

## SDL 3.4.22 re-check

The official SDL release page reports SDL 3.4.22 as latest, released 2026-12-01. Release notes explicitly mention an updated Android build, improved Android mouse handling (including relative mode), a fix for a 500 ms Android fullscreen transition delay, and several rare Android crash/exception fixes. An Android development archive is published. SDL is zlib-licensed.

This makes SDL3 more credible for a future native input/platform layer than the earlier assessment, especially if SparkVisuals needs touch + mouse/controller input. It still adds a native platform/lifecycle layer and does not provide Minecraft networking, authentication, world decoding, or a Bedrock renderer. For the first minimal 3D proof, Android GLSurfaceView remains the lower-risk baseline; SDL3 should be evaluated only if input/platform requirements justify it.

References:
- https://github.com/libsdl-org/SDL/releases/tag/release-3.4.22
- https://github.com/libsdl-org/SDL/blob/release-3.4.22/LICENSE.txt

## Compatibility and next decision

The target remains Android Bedrock 1.26.50.4, with protocol 2193 as a necessary but insufficient compatibility identifier. Do not infer exact hotfix compatibility from protocol number alone.

Recommended next engineering step:
1. Keep the companion build isolated from any future client runtime.
2. Build a minimal original GLES renderer proof in a separate Activity/module and test lifecycle/context recreation.
3. Separately evaluate a documented, authorized NetherNet client path and official identity requirements; do not treat Cloudburst's server-side transport as a client SDK.
4. Require end-to-end testing against a controlled server before claiming a live session.
5. Keep no-pack policy fail-closed and report pack requests as unsupported rather than accepting or supplying them.

No application source was changed in this research update.