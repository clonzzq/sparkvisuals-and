# Standalone Android client feasibility without packs — 2026-11-30

## Decision update

A **clean-room standalone Bedrock client without any Resource Packs, Behavior Packs, Creator Add-ons, injected modules, or official-process modification is technically possible in principle**, but no ready-made open-source APK was found that meets all constraints and is verified for 1.26.50.4.

The most plausible research architecture is:

- **Protocol/world-data reference:** Acacia (MIT; currently targets Bedrock 1.26.51 / protocol 2193; pre-release).
- **Android renderer/UI:** Bevy on Android through `cargo-ndk` + Gradle, or a smaller direct `wgpu` surface if Bevy overhead proves too large. Bevy's official Android example documents the packaging path; this is platform support, not a SparkVisuals build result.
- **No-pack rendering:** generate a small original procedural texture atlas/palette inside the app from block identifiers/state data. Do not download, import, bake, or bundle Mojang vanilla resource-pack assets. This would be a deliberately low-fidelity renderer (simple cubes, generated colors/patterns, limited transparency/geometry) until original assets are created.
- **Built-in UI:** touch controls, inventory/chat/form surfaces, and SparkVisuals settings compiled into the standalone client. No separately imported module/add-on package.
- **Waypoints:** local app storage; calculate distance from the standalone client's own player position and draw markers in its renderer. This is not telemetry from the official Minecraft app.
- **Scope boundary:** no ESP/X-ray/automation, no packet rewriting or injection, no anti-cheat evasion, and no use of Acacia's vanilla-cadence/reaction-time mimicry or MITM/inject capabilities. If a candidate requires those features, discard it.

This is a research path, not an adopted dependency or implemented client. The Android port, exact target compatibility, login, world decoding, renderer, controls and APK remain untested.

## Transport finding: RakNet alone is insufficient

Mojang's 1.26.50 creator update notes state that NetherNet became the default transport for dedicated servers in 1.26.50. The current clean-room core only implements RakNet offline ping and Open Connection 1/2 mock exchanges. It cannot join a modern default 1.26.50 server as-is. The transport milestone must add a supported NetherNet/WebRTC path or use a reviewed library that supports it; don't present the existing RakNet handshake as a real join path.

Mojang's stable protocol reference lists **1.26.50 = 2193** and 1.26.51 also uses 2193. This is encouraging for packet compatibility, but it does not prove exact hotfix 1.26.50.4 compatibility or matching block/item registries. A newer 1.26.60 server uses protocol 2225.

## Candidate scan

### Acacia — conditional protocol/world-data reference
- Upstream: https://github.com/acacia-rs/acacia
- License: MIT (third-party notices still require review).
- Current target: 1.26.51, protocol 2193; pre-release API changes without notice.
- Supports RakNet and NetherNet, online/offline login, packet decoding, physics, chunks/block states and typed events. It has no graphics/Android APK in the reviewed repository.
- **Do not adopt** its packet-MITM/injection toolkit or vanilla-session mimicry features (input cadence/reaction timing). Use only ordinary client compatibility/network/world APIs after a source/dependency audit; if that audit cannot isolate the safe parts, reject it.
- Exact 1.26.50.4 compatibility and Android build are not verified.

### Bevy Android — renderer packaging option
- Upstream: https://github.com/bevyengine/bevy
- Official examples document cross-compiling Rust for `arm64-v8a` with `cargo-ndk`, placing the native library under Android `jniLibs`, and packaging via Gradle.
- Bevy/wgpu Android support is not proof of a SparkVisuals renderer, Vulkan device support, or acceptable phone performance.
- MIT/Apache-2.0 licensing; dependency/license audit required before use.

### bedrock-rs — protocol/network toolkit
- Upstream: https://github.com/bedrock-crustaceans/bedrock-rs
- Apache-2.0; exposes protocol, network batching/compression/encryption/login helpers, Xbox authentication, world and forms APIs.
- No renderer or Android app; exact protocol 2193 and NetherNet support are not verified in this scan. The pack/add-on feature is not needed for this project and must not be enabled.

### bedboo — compatibility reference only
- Upstream: https://github.com/LiteLDev/bedboo
- LGPL-3.0 and GPL-3.0 components.
- A headless Mineflayer-style Bedrock bot library, not a graphics client or Android app. Its documented protocol family 2193 covers BDS 1.26.50.5, 1.26.51.1 and 1.26.52.3; its transports include RakNet and NetherNet.
- This is protocol-family/server evidence, not proof for client build 1.26.50.4. No bot automation or code reuse.

### Cinnabar — still excluded, status refreshed
- Upstream: https://github.com/cinnabar-mc/cinnabar
- Latest checked nightly: 2026-11-29, commit 9c6f99655; official Android docs confirm tagged Beta/nightly releases include an experimental ARM64 APK.
- Current target family remains 1.26.60 / protocol 2225, not 2193.
- First launch downloads Mojang's sample vanilla resource pack after EULA acceptance. License is PolyForm Noncommercial 1.0.0.
- Android package exists, but target mismatch, strict no-pack rule, license and lack of SparkVisuals device testing disqualify it. Do not copy code/assets or claim its APK is ours.

### Excluded Android/proxy routes
- LuaClient Mobile: Apache-2.0 launcher/import/native-mod route, not a standalone engine; separate mod-loader/package path excluded.
- CaramelClient: Apache-2.0 launcher importing the official Bedrock APK and loading .AntEgg mod packages; not an independent renderer.
- Gato Client Mobile: AGPL-3.0 MITM packet relay, not an integrated standalone client; README's protocol 2192 claim conflicts with Mojang stable 1.26.50 protocol 2193. No code reused.

## Repository audit: SparkVisualsApp

Reviewed the current Kotlin source and Gradle configuration:
- `MainActivity.kt`: launches the official game, local manual waypoints, local settings, companion pages.
- `HudOverlayService.kt`: external Android system overlay; manual coordinates and nearest waypoint only.
- `app/build.gradle.kts`: Android/Kotlin Gradle project, min SDK 33, target SDK 35, version 0.2.0.
- The former module switches were saved preferences and did not affect Minecraft. They were removed from the companion UI in this proposed branch; the page now explains the integration is unavailable.
- Waypoint color metadata was previously saved but not shown visually; this branch colors marker labels and the nearest-waypoint line. Accent and external-HUD refresh interval settings now have observable effects.
- None of these companion changes creates an in-game client or reads live Minecraft state.

## Staged implementation path (only after the research gates)

1. **Network proof:** audited protocol library with NetherNet + protocol 2193; connect to a self-owned test server using the normal account/auth path. Refuse server resource packs and document that pack-required servers may fail.
2. **World proof:** receive/decode StartGame and chunks; render simple original procedural block geometry/colors on desktop first. No Mojang texture/model assets.
3. **Android proof:** cargo-ndk + Bevy/Gradle app; lifecycle, Vulkan/GLES fallback decision, input and touch controls. Build and install only on a test device after CI.
4. **Playability proof:** player movement/input, collision, block interaction and basic UI. Keep the implementation vanilla-compatible; no stealth, exploit or automation features.
5. **SparkVisuals integration:** built-in module/settings UI, persistent waypoints, distance/compass and harmless renderer toggles compiled into the client. Verify every function against a self-owned server and exact version.

## Evidence and limits

- Mojang protocol reference: https://mojang.github.io/bedrock-protocol-docs/1.26.50/ (2193)
- Mojang stable changelog: https://mojang.github.io/bedrock-protocol-docs/changelog/
- 1.26.50 update notes / NetherNet default: https://learn.microsoft.com/en-us/minecraft/creator/documents/update1.26.50
- Acacia: https://github.com/acacia-rs/acacia
- Bevy Android examples: https://docs.rs/crate/bevy/latest/source/examples/README.md
- Rust Android targets: https://doc.rust-lang.org/rustc/platform-support/android.html
- bedrock-rs: https://github.com/bedrock-crustaceans/bedrock-rs
- bedboo: https://github.com/LiteLDev/bedboo
- Cinnabar latest nightly: https://github.com/cinnabar-mc/cinnabar/releases/tag/nightly ; Android docs: https://github.com/cinnabar-mc/cinnabar/blob/dev/docs/android.md
- Gato: https://github.com/elgatolinux/Gato-Client-Mobile
- LuaClient: https://github.com/KauanGitpy/LuaClient-Android
- CaramelClient: https://github.com/ChimeraAnt-DEV/CaramelClient

## Status on 2026-11-30

- No SparkVisuals integrated APK.
- GitHub Actions run #31 passed 20/20 core tests, including the 20th UDP source-validation test. This is mock/codec coverage, not a real-server or Android test.
- GitHub Actions run #31 passed 20/20 core tests; Android PR run #26 passed `gradle clean assembleDebug`, APK checksum and artifact upload. The release job was skipped. No local Rust/Gradle toolchain and no device runtime test. Earlier branch push runs before the release guard cannot be enumerated; status is unknown.
- PR Android run #26 uploaded a companion debug artifact; its release job was skipped. Earlier branch push runs before the release guard cannot be enumerated, so their release status is unknown.


## Additional NetherNet transport scan

### node-nethernet (MIT) — client and server, Node.js only
- https://github.com/PrismarineJS/node-nethernet
- Current README requires Node.js 24+; the API exposes a NetherNet `Client`, direct HTTP signaling, WebRTC (Werift default), and client identity signing. Authentication is intentionally external; the caller must supply the token/private key.
- It is not a Bedrock packet/game library and no Android/embedded Node runtime path is documented. Potential transport reference only; no code reuse or Android integration.

### MCBRS-NetherNet (MIT) — server-side only
- https://github.com/MCB-RS/MCBRS-NetherNet
- Rust + webrtc-rs, signaling/framing/identity, but README explicitly says it is server-side and does not implement Bedrock packets, world data, blocks, entities, or collisions. Tests use a fake client; it has not yet been tested with the real Minecraft client. Not suitable as SparkVisuals' client transport.

### Helix NetherNet (PolyForm Noncommercial) — server-side only
- https://github.com/helix-bedrock/nethernet
- Go implementation of NetherNet for server listeners/dialers; development status and noncommercial license. Not a client library or Android renderer. Excluded from adoption.

Conclusion: these projects help map NetherNet framing/signaling but don't provide a verified Android client transport. Acacia remains the only scanned Rust Bedrock client/world toolkit advertising protocol 2193 and both transports; its source audit and no-mimicry scope gate remain mandatory.
