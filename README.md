# SparkVisuals Android — development repository

**Target:** Minecraft Bedrock Android 1.26.50.4  
**Hard constraints:** no Resource Packs, Behavior Packs, Creator Add-ons, separately imported native-mod packages, process injection/hooks, patches, or protection bypass.

## Honest status

- `SparkVisualsApp/` is a companion prototype. It launches the official Minecraft app, stores personal waypoints locally, and offers an external Android overlay with manually entered coordinates and nearest-waypoint distance.
- The companion has no in-game module switches. Theme accent and external-HUD refresh interval are real local settings; marker colors affect the marker label and nearest-waypoint line. It still does not render inside Minecraft or read game state.
- **No integrated SparkVisuals client APK exists.** The companion build is separate and is not the standalone game client.
- No feature is represented as working in-game without exact-version/device proof.

## Repository

- Companion prototype: `SparkVisualsApp/`
- Standalone-client Rust core: `client/core/` — lifecycle, RakNet offline discovery/handshake scaffolding, hash-mode block-ID classification, and a bounded protocol-2193 version-9 single-subchunk decoder. It does not yet implement a live session, Login, full LevelChunk/biome parsing, world state, renderer, touch UI or Android Activity.
- The subchunk decoder preserves signed hash IDs and does not bundle a vanilla block registry, textures or assets. CI run #92 passed 38/38 host tests. [Decoder report](client/core/NETWORK_SUBCHUNK_DECODER.md) · [Run #92](https://github.com/clonzzq/sparkvisuals-and/actions/runs/46889106434)
- Android ARM64 core compatibility: `cargo check --target aarch64-linux-android` passed in [run #99](https://github.com/clonzzq/sparkvisuals-and/actions/runs/46889520993). This is a Rust type-check only, not an NDK-linked library, JNI bridge, APK or device test.
- `client/nethernet-probe/` is a compile-only Apache-2.0 bedrock-rs protocol-2193 + NetherNet type/API probe. Its host tests and Android ARM64 check passed in [run #29](https://github.com/clonzzq/sparkvisuals-and/actions/runs/46887960214). It performs no socket I/O, authentication, Login, world decoding, rendering or APK packaging.
- The merged `client/nethernet-probe/src/no_packs.rs` contains pure Cancel/empty-stack policy helpers. It is not connected to a live session, so no successful pack-free server join is claimed.
- The Gophertunnel Android probe was closed in [PR #11](https://github.com/clonzzq/sparkvisuals-and/pull/11): its download callback skipped pack bytes but the library still acknowledged ignored packs in a non-empty stack, violating the strict no-packs policy.
- Android prototype build: `.github/workflows/android-apk.yml` (companion only).
- No native-mod package or native-loader integration workflow remains.

## Research

- [Protocol 2193 tooling research (2026-11-28)](PROTOCOL_2193_TOOLING_RESEARCH_2026-11-28.md)
- [Android Bedrock client candidate re-check (2026-12-02)](ANDROID_BEDROCK_CLIENT_CANDIDATE_RECHECK_2026-12-02.md) — Cinnabar2, Kestrel, Starling and Droopy assessed; none meets the strict no-pack Bedrock/Android/source requirements
- [Standalone client README and milestone status](client/README.md)
- [Android no-pack renderer research (2026-12-02)](NO_PACK_ANDROID_RENDERER_RESEARCH_2026-12-02.md)
- [NetherNet + bedrock-rs Android probe (2026-12-02)](NETHERNET_BEDROCK_RS_ANDROID_PROBE_2026-12-02.md)
- [Droopy Client assessment (2026-11-29)](DROOPY_CLIENT_ASSESSMENT_2026-11-29.md) — clean-room engine claimed, but source/license, APK and asset policy unverified; not a reuse candidate
- [Standalone client without packs (2026-11-30)](STANDALONE_CLIENT_NO_PACKS_RESEARCH_2026-11-30.md) — Acacia + Bevy/procedural renderer is a research path, not implemented
- [Kestrel Bedrock client search-index re-check (2026-12-01)](KESTREL_BEDROCK_RECHECK_2026-12-01.md) — indexed claims only; direct repo 404, license/platform/version unverified
- [Client architecture and feasibility](CLIENT_ARCHITECTURE.md)
- [Standalone-client roadmap](SPARKVISUALS_CLIENT_ROADMAP.md)
- [Companion prototype test checklist](ANDROID_PROTOTYPE_TESTING.md)
- [Android feasibility research](SPARKVISUALS_ANDROID_FEASIBILITY_2026-11-19.md)
- [Research log](SPARKVISUALS_RESEARCH_LOG.md)
- [Cinnabar assessment](CINNABAR_ANDROID_CANDIDATE.md)
- [Zuri assessment](ZURI_ANDROID_CANDIDATE.md)
- [Acacia viewer Android assessment](ACACIA_VIEWER_ANDROID_CANDIDATE.md) — MIT, protocol 2193; Android build unverified; vanilla assets required
- [Limonite + bedrock-rs assessment](LIMONITE_BEDROCK_RS_RESEARCH_2026-11-26.md) — clean-room Bedrock client/protocol toolkit, but no Android port and asset requirement conflicts with the strict no-pack rule

## Safe scope

Continue the independent client only through supported, clean-room networking and rendering: version-pinned protocol parsing, explicit pack refusal, original procedural block geometry/material rules, a native Android surface, and touch controls. Companion UI/configuration and local personal waypoint storage remain separate. No game telemetry from the official process, no item/entity detection or gameplay automation, and no unsupported process modification.

A prototype, companion or external overlay is never labelled as the integrated client.
