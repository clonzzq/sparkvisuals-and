# SparkVisuals Android — development repository

**Target:** Minecraft Bedrock Android 1.26.50.4  
**Hard constraints:** no Resource Packs, Behavior Packs, Creator Add-ons, separately imported native-mod packages, process injection/hooks, patches, or protection bypass.

## Honest status
- `SparkVisualsApp/` is a companion prototype. It launches the official Minecraft app, stores personal waypoints locally, and offers an external Android overlay with manually entered coordinates and nearest-waypoint distance.
- The companion has no in-game module switches. Theme accent and external-HUD refresh interval are real local settings; marker colors now affect the marker label and nearest-waypoint line. It still does not render inside Minecraft or read game state.
- **No integrated SparkVisuals client APK exists.** The companion PR Android run #26 successfully compiled and uploaded the debug artifact (release job skipped); no device runtime test. The previous in-process native-mod scaffold and its package/test workflow were removed on 2026-11-25 because they violated the project constraints and were not a standalone client.
- No feature is represented as working in-game without exact-version/device proof.

## Repository
- Companion prototype: `SparkVisualsApp/`
- Standalone-client early Rust core: `client/core/` — lifecycle, RakNet ping/pong and offline open-connection handshake only; no authentication, world renderer, touch UI or Android APK. The 1.26.50 transport finding (NetherNet default) means this is not a join path yet.
- `client/nethernet-probe/` is a compile-only dependency/API probe for bedrock-rs protocol 2193 + its NetherNet transport adapter. The bedrock-rs commit is pinned; its upstream manifest still follows transitive NetherNet/RakNet main branches, so a committed Cargo.lock remains a reproducibility follow-up. Host tests (2/2) and Android ARM64 `cargo check` passed in [run #49](https://github.com/clonzzq/sparkvisuals-and/actions/runs/46877367747). It does not connect, log in, render, or build an APK.
- Android prototype build: `.github/workflows/android-apk.yml` (companion only)
- No native-mod package or native-loader integration workflow remains.
- Standalone core CI: run #31 passed 20/20 host tests, including the UDP source-validation test (IPv4/IPv6 codecs, local mock peers, and timestamp/source rejection). Run #20/#21 tested the earlier 19-test state. This is not real-server or Android/device validation. [Run #20](https://github.com/clonzzq/sparkvisuals-and/actions/runs/46138837835) · [Source-test commit](https://github.com/clonzzq/sparkvisuals-and/commit/6b95200605660f8e140c222cfd691a7c00f7c98b) · [Client status](client/README.md)
- [Protocol 2193 tooling research (2026-11-28)](PROTOCOL_2193_TOOLING_RESEARCH_2026-11-28.md)
- [Droopy Client assessment (2026-11-29)](DROOPY_CLIENT_ASSESSMENT_2026-11-29.md) — clean-room engine claimed, but source/license, APK and asset policy unverified; not a reuse candidate
- [Standalone client without packs (2026-11-30)](STANDALONE_CLIENT_NO_PACKS_RESEARCH_2026-11-30.md) — Acacia + Bevy/procedural renderer is a research path, not implemented; transport nuance documented
- [NetherNet + bedrock-rs Android probe (2026-12-02)](NETHERNET_BEDROCK_RS_ANDROID_PROBE_2026-12-02.md) — Apache-2.0 protocol 2193/network building blocks and compile-only probe; authentication, TLS and runtime remain unverified
- [Kestrel Bedrock client search-index re-check (2026-12-01)](KESTREL_BEDROCK_RECHECK_2026-12-01.md) — indexed claims only; direct repo 404, license/platform/version unverified

## Research
- [Client architecture and feasibility](CLIENT_ARCHITECTURE.md)
- [Excluded in-process integration research](NATIVE_INTEGRATION_RESEARCH.md)
- [Standalone-client roadmap](SPARKVISUALS_CLIENT_ROADMAP.md)
- [Companion prototype test checklist](ANDROID_PROTOTYPE_TESTING.md)
- [Android feasibility research](SPARKVISUALS_ANDROID_FEASIBILITY_2026-11-19.md)
- [Research log](SPARKVISUALS_RESEARCH_LOG.md)
- [Cinnabar assessment](CINNABAR_ANDROID_CANDIDATE.md)
- [Zuri assessment](ZURI_ANDROID_CANDIDATE.md)
- [Acacia viewer Android assessment](ACACIA_VIEWER_ANDROID_CANDIDATE.md) — MIT, protocol 2193; Android build unverified; vanilla assets required
- [Limonite + bedrock-rs assessment](LIMONITE_BEDROCK_RS_RESEARCH_2026-11-26.md) — real clean-room Bedrock client/protocol toolkit, but no Android port and asset requirement conflicts with the strict no-pack rule

## Safe scope
Only companion UI/configuration, local personal waypoint storage, backups and harmless standalone UI. No live game telemetry, item/entity detection, projectile prediction, gameplay automation, or client integration via unsupported process modification.

A prototype/companion/external overlay is never labelled as the integrated client.
