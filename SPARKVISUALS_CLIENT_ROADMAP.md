# SparkVisuals standalone-client roadmap

## Status
No integrated client APK exists. The current Android APK is a companion prototype only. The former native-loader mod scaffold and its build/test workflow were removed on 2026-11-25 to align the repository with the no-packs/no-addons/no-process-modification requirements.

### Standalone Rust client core — early milestone
- [x] Clean-room workspace under `client/core` (MIT declaration; not a game APK)
- [x] Lifecycle state machine and target version/protocol constants
- [x] RakNet offline ping/pong packet codecs and UDP ping exchange
- [x] Offline Open Connection Request 1/Reply 1 and Request 2/Reply 2 codec + UDP exchange
- [x] Host CI: 19/19 tests pass, including IPv4/IPv6 codec coverage, family-aware UDP bind, loopback mock peer tests, and ping timestamp mismatch rejection (GitHub Actions run #20)
- [x] 20th loopback test rejects Pong replies from a different UDP source; GitHub Actions run #31 passed 20/20 (mock-only; not real-server validation)
- [ ] Reliability/retransmission, secure transport and login/authentication
- [ ] Packet registry/version audit, world/chunk state
- [ ] Renderer, asset policy, Android surface/lifecycle, touch controls
- [ ] Android APK and exact-version/device/server validation

This is protocol/transport groundwork only; it does not establish a successful real-server connection or playable client. Secure RakNet is currently rejected. [Test run #20](https://github.com/clonzzq/sparkvisuals-and/actions/runs/46138837835).

## Research gates
- [x] Confirm companion-only behavior and state limitations in README.
- [x] Remove excluded native-mod package source, manifest, packaging script, and native test workflow.
- [x] Research Acacia: full viewer architecture, MIT, protocol 2193; Android packaging unverified; resource-pack assets required.
- [x] Reconfirm Cinnabar (experimental Android, newer protocol, PolyForm NC, vanilla assets) and Zuri (incomplete, Android unverified).
- [x] Review Acacia viewer's winit/wgpu Android portability; upstream viewer itself lacks Android entrypoint/touch/packaging.
- [x] Research Limonite: real Rust Bedrock client, GPL-3.0, playable singleplayer milestone, no Android build/release, reads vanilla assets and Java models; excluded by strict assets ban and singleplayer-only.
- [x] Research bedrock-rs: Apache-2.0 protocol/network toolkit with generated protocol v2193; no renderer or Android app, not an official-client HUD API.
- [x] 2026-12-01 Kestrel search-index re-check: snippet claims a C++20 desktop Bedrock client and 1.26.50 target, but direct web open returned 404 and GitHub connector search returned no repo. License, Android and asset claims remain unverified; not actionable. See KESTREL_BEDROCK_RECHECK_2026-12-01.md.
- [x] Research protocolgen Rust generated codecs and EndstoneMC C++23 codec for protocol 2193; MIT scope and source-data notices require separate audit. Both are protocol libraries only, not Android client/renderers.
- [x] Check BedrockParty 1.26.50/protocol 2193 Android/BDS interoperability validation; bridge/server infrastructure only, not a standalone client.
- [x] Check Torch Android preview: real native Android Java Edition client with touch controls/ClickGUI, but Java Edition 26.1.1/26.2/1.21.11 targets and AGPL-3.0; not a Bedrock base.
- [x] Research Droopy Client: website claims a clean-room Bedrock engine with renderer, protocol, UI, touch and WASM/native targets, but early access is invite-only; no public source/license, APK, asset policy or exact 1.26.50.4 validation found. Architecture reference only, no code reuse.
- [x] Re-check Xelo-Client (GPL-3.0) and LimerenceMC/Selaura (GPL-3.0): launcher/mod or in-process modification route; excluded by constraints.
- [ ] Verify exact 1.26.50.4 protocol/content compatibility (same protocol number alone is insufficient).
- [ ] Audit protocolgen notices/source terms before any generated codec reuse; consider an Android NDK proof-of-build for EndstoneMC C++23 packet library only if its dependency/API audit passes.
- [x] Research a no-pack renderer path: generated original procedural texture atlas/palette inside the app, no Mojang asset download/import; feasibility only, no renderer implemented.
- [x] Document conditional standalone path: Acacia protocol/world data (MIT; 2193; pre-release) + Bevy Android renderer (cargo-ndk/Gradle) + procedural atlas. It is not a ready client and requires source audit; do not use Acacia's vanilla-cadence mimicry or packet-MITM/inject features.
- [x] Add an asset-free block visual policy for hash-mode IDs: recognize the air hash and give other IDs deterministic original diagnostic colours. This is only a renderer input; it does not decode chunks or draw a world.
- [x] Verify the exact 1.26.50.4 Mojang block-palette dump exists in bedrock-rs provenance, but exclude it: upstream bedrock-samples LICENSE.md makes it subject to Minecraft EULA. The Apache-2.0 bedrock-rs code license does not relicense that data.
- [x] Review BE-Community-Dev/bedrock-render: offline LevelDB map renderer, not live 3D client; its palette notes cite vanilla resource-pack-derived colours, so palette data is excluded.
- [x] Research direct Android GLES path: Kotlin Activity + GLSurfaceView + OpenGL ES, with Rust network core via JNI/cargo-ndk. Official Android API documents a dedicated GL thread, queueEvent and Activity pause/resume. This is a smaller first proof path than Bevy; no Android renderer code/build yet.
- [ ] Verify and implement a supported transport path (RakNet may still be available on 1.26.50.4, but is unverified; NetherNet is the default BDS transport). Current core is discovery/offline handshake only, with no reliable session/login/world renderer.
- [ ] Prove protocol/login/chunk handling on a self-owned server for exact 1.26.50.4; family 2193 alone is not exact hotfix validation.
- [x] Companion PR #4 merged (commit `91a4addfa5a110ee9b3705413434107e4fe67f54`); Android run #30 compiled `SparkVisualsApp` and uploaded a debug artifact; release job skipped. This is not a standalone client.
- [ ] Android GLES proof surface, Rust JNI bridge and touch UI for the standalone client; Bevy/wgpu remains fallback if GLES is insufficient.
- [x] Re-check Falcon-MC/Kestrel (2026-12-01): search-index snippet only; direct repo 404, GitHub connector search empty. C++20/1.26.50/LGPL/platform/assets claims are unverified, not actionable.
- [ ] Revisit Droopy only if public source/license, APK, and asset policy become verifiable.

## Next technical gate

The isolated bedrock-rs/NetherNet probe has passed host tests (2/2) and Android ARM64 `cargo check`; this proves dependency/API compilation only. A reproducible Cargo.lock is being added in PR #9; no production dependency pinning is considered complete until the lockfile is committed and host + Android checks pass with `--locked`.

Next implement and test the version-2193 network SubChunk palette decoder with strict bounds/limits. The first renderer can only show generic cubes for hash-mode IDs and must refuse sequential palette mode; it is deliberately not visually faithful Minecraft. Then prove Login and initial world/chunk delivery on a self-owned server configured for unauthenticated LAN testing, hash IDs and packs disabled. Do not broaden to public servers until a supported Microsoft GameServerToken sign-in flow, HTTPS signaling, and server-identity verification are available. Reject injection, session mimicry, protection bypass, and all pack/add-on dependencies.

## If a candidate ever passes
- Establish source/license and dependency audit.
- Confirm Android target and app lifecycle.
- Build a standalone APK (no launcher overlay or separately imported mod).
- Test exact Minecraft target/device and document every verified feature.
- Do not add gameplay-advantage/automation features or unsupported process modification.
