# SparkVisuals standalone client (active development)

Independent game-client source, separate from `SparkVisualsApp` (the companion/overlay prototype).

## Milestone 0.1 — transport and lifecycle scaffolding

- [x] Dedicated Rust workspace and core crate.
- [x] Target build recorded as Bedrock 1.26.50.4; protocol family 2193. Exact hotfix compatibility remains unverified.
- [x] Client lifecycle state machine.
- [x] RakNet offline ping/pong and Open Connection Request 1/2 packet codecs.
- [x] IPv4/IPv6 address codecs and UDP mock transport tests.
- [x] Pong validation for matching timestamp and expected UDP source.
- [ ] Reliable transport, retransmission, ordering and recovery.
- [ ] A working protocol-2193 NetherNet client session.
- [ ] Bedrock Login and Microsoft/Xbox authentication.
- [ ] Complete packet/version audit against 1.26.50.4.
- [ ] LevelChunk/SubChunk request orchestration and world state.

## Milestone 0.2 — asset-free network subchunk decoding

- [x] Hash-mode gate based on StartGame field 21, `BlockNetworkIdsAreHashes`.
- [x] Bounded version-9 single-subchunk decoder.
- [x] Signed ZigZag VarInt32 palette IDs preserved as opaque hashes.
- [x] One/two storage layers; supported widths 0, 1, 2, 3, 4, 5, 6, 8 and 16.
- [x] Padded 3/5/6-bit word layouts and palette index bounds checks.
- [x] Host CI run #92: **38/38 tests passed**, including malformed/truncated input, varint overflow, streaming slice consumption and every supported bit width.
- [x] Android ARM64 core target check: `cargo check --target aarch64-linux-android` passed in [run #99](https://github.com/clonzzq/sparkvisuals-and/actions/runs/46889520993).

Decoder design and limits: [Network subchunk decoder](core/NETWORK_SUBCHUNK_DECODER.md).

This is only a single-subchunk parser. It is not a full LevelChunk/biome/heightmap/block-entity decoder and does not create visible geometry.

## Strict no-packs policy

The merged `client/nethernet-probe/src/no_packs.rs` contains pure protocol-2193 helpers:

- send a versioned Cancel response to ResourcePacksInfo;
- continue only when the server permits a pack-free join;
- acknowledge only an empty ResourcePackStack;
- disconnect on required packs, add-on/script flags, editor packs or any non-empty stack.

The helper is **not wired into a live connection/session**. Therefore the project cannot yet claim to join a server under the no-packs policy. It never requests, downloads, stores, parses or applies pack bytes.

The isolated bedrock-rs NetherNet probe confirms only a type-level transport adapter for protocol 2193. Host tests and Android ARM64 `cargo check` passed in [run #29](https://github.com/clonzzq/sparkvisuals-and/actions/runs/46887960214). It performs no socket I/O, authentication, Login, world decoding, rendering or APK packaging. The upstream `connect_http` helper is not an authenticated public-server path.

The Gophertunnel alternative was rejected and [PR #11 closed](https://github.com/clonzzq/sparkvisuals-and/pull/11): its `DownloadResourcePack: false` callback skips downloading but the pinned library still acknowledges ignored packs in a non-empty stack. That violates the hard no-packs rule.

## Asset-free block visual policy

- `block_visuals.rs` recognises the hash-mode air ID and assigns deterministic diagnostic colours to other opaque IDs.
- Sequential palette IDs deliberately return no visual; no vanilla block registry is guessed or bundled.
- These colours are a diagnostic renderer input, not actual block materials, models, transparency or collision data.
- No Mojang textures, vanilla resource assets, Resource Packs, Behavior Packs or Add-ons are included.

## Android renderer direction

The separate `SparkVisualsApp` companion now contains a Kotlin `RendererActivity` using Android `GLSurfaceView` / OpenGL ES 2.0 for a procedural cube-and-grid validation scene. This is an Android graphics preview only: it is not the standalone client's world renderer and is not connected to Rust, Minecraft, or live world data. The standalone client still has no JNI bridge or game Activity. A future native boundary should pass owned mesh-buffer snapshots from Rust to the Android renderer, with explicit buffer lifetime and render-thread rules.

The new CI job proves only that the current Rust core type-checks for `aarch64-linux-android`. It does **not** link an NDK native library, build an APK, create a JNI bridge, or exercise a graphics surface. The companion's GLES preview and touch rotation do not change this: no standalone-client game Activity, JNI bridge, world renderer, or standalone client APK exists yet.

See [Android no-pack renderer research](../NO_PACK_ANDROID_RENDERER_RESEARCH_2026-12-02.md).

## Current limitations

The client is not playable. Missing pieces include reliable transport/session establishment, authenticated Login, pack-free session enforcement, full LevelChunk and biome decoding, chunk assembly/cache, player/entity state, original procedural geometry/material rules, a 3D renderer, Android Activity/JNI integration, touch controls, and a standalone client APK.

Mojang's protocol notes describe NetherNet as the default transport for dedicated servers; that does not by itself prove RakNet is removed from every 1.26.50.4 endpoint. The current RakNet code is only offline discovery/handshake scaffolding and is not a tested join path. No real server or device test has been performed.

No Resource Packs, Behavior Packs, Add-ons, imported modules, process injection, closed-process modification, anti-cheat bypass or fake feature toggles.

## Research

- [Protocol 2193 tooling report](../PROTOCOL_2193_TOOLING_RESEARCH_2026-11-28.md)
- [Standalone no-packs client architecture](../STANDALONE_CLIENT_NO_PACKS_RESEARCH_2026-11-30.md)
- [Android no-pack renderer research](../NO_PACK_ANDROID_RENDERER_RESEARCH_2026-12-02.md)
- [NetherNet + bedrock-rs Android probe](../NETHERNET_BEDROCK_RS_ANDROID_PROBE_2026-12-02.md)
