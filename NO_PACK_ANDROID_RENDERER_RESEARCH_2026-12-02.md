# No-pack Android renderer path and block-ID limits — 2026-12-02

## Decision

A smaller, more Android-native first renderer path is now preferred for the initial proof over bringing in the full Bevy stack:

- Kotlin Activity / Android Views for the in-client menus and touch controls.
- Android `GLSurfaceView` with OpenGL ES 2.0 as the first 3D surface. It owns a dedicated GL thread; the Activity must forward pause/resume, and input/state can be queued to the GL thread with `queueEvent`.
- Rust client/network core compiled as an Android `cdylib` with cargo-ndk and loaded through JNI (`System.loadLibrary` / Kotlin `external fun`). Keep network work on a separate runtime thread; pass immutable world/mesh snapshots to the renderer.
- This is a separate standalone-client Activity/module, not the existing companion overlay and not a hook into the official Minecraft process.

This is a supported Android API composition, not an implemented renderer or Android client build. Bevy/wgpu remains a viable alternative if GLES performance or feature needs prove insufficient; it is not the shortest first integration path for the existing Kotlin app.

## Strict no-pack world rendering

Mojang's protocol reference for the 1.26.50 family lists protocol 2193:

- `StartGamePacket` field 21 is `BlockNetworkIds Are Hashes`.
- `LevelChunkPacket` field 6 carries serialized chunk data (blocks, biome, heightmap and block entities).
- `SubChunkPacket` carries serialized subchunk payloads and heightmap metadata.

The server's StartGame block-property list is not a complete vanilla registry; gophertunnel documents it as custom blocks. A faithful vanilla block-name/state/model mapping therefore normally needs the version-matched vanilla palette.

### What can be done without any pack or Mojang art

For a deliberately low-fidelity first renderer, hash-mode block network IDs can be treated as opaque IDs:

- The stateless `minecraft:air` hash-mode ID is `-604749536` (0xDBF44120). This value is cross-checked against the Apache-2.0 Chorus block-state hash test vector at commit `3e92ba1dd2529cd432ee2edf65f96318448d7b5c`.
- Any other hash-mode ID can be drawn as a generic opaque cube with a deterministic original colour derived from the ID. No texture, vanilla material, block name, transparency, stair/slab shape or collision semantics are inferred.
- If StartGame says IDs are sequential palette indices, the client must refuse to map them until it has a legally usable matching palette. Do not guess that arbitrary IDs are air or solid.

The new `client/core/src/block_visuals.rs` implements only this conservative classification and deterministic debug colour. It is not a chunk decoder or renderer.

### Data/licensing exclusion

The audited `bedrock-rs` source (Apache-2.0) contains an optional generated palette for the exact Mojang `v1.26.50.4` tag. Its manifest points to `Mojang/bedrock-samples/metadata/vanilladata_modules/mojang-blocks.json`. The upstream `LICENSE.md` says the files are subject to the Minecraft EULA; the bedrock-rs Apache-2.0 license does not relicense that upstream data. We will not bundle, copy, regenerate into the app, or redistribute that palette without a separate legal basis. It is metadata rather than a Resource Pack, but it is still Mojang-controlled data and is not needed for the limited hash-mode fallback.

The separate `BE-Community-Dev/bedrock-render` project is a map renderer for local Bedrock LevelDB worlds, not a live network client or 3D game engine. Its palette notes say its block colours are derived from vanilla resource-pack data. Despite its MIT/Apache-2.0 code license, its palette data is excluded under the strict no-pack rule. No code or assets were copied.

## Implemented in this change

- Added `BlockNetworkIdMode`, `BlockVisual`, the hashed-air constant, deterministic original debug colours, and conservative refusal of sequential palette IDs.
- Added unit tests for air classification, opaque fallback, refusal of sequential IDs, deterministic bounded colours and sample colour differentiation.
- This does not add network decoding, game login, player movement, chunk meshes, OpenGL calls, an Android Activity, an APK, or device/server validation.

## Remaining blockers

1. A version-2193 `LevelChunkPacket` / `SubChunkPacket` network payload decoder and bounds/limits tests are still required.
2. The generic cube renderer only works as a diagnostic view for hash-mode IDs. It is not visually faithful Minecraft and does not model non-cube blocks or fluids.
3. Sequential palette mode remains unsupported without a legally usable palette.
4. NetherNet signaling needs HTTPS and the authenticated-player GameServerToken flow for normal online servers. The inspected bedrock-rs helper's plaintext HTTP/self-signed identity is not a production login path.
5. Microsoft/Xbox sign-in, secure token storage, actual Android Activity/JNI integration, renderer lifecycle, touch controls and a real-server/device test are all missing.
6. Exact 1.26.50.4 hotfix compatibility remains unverified despite protocol 2193.

## Sources checked

- Mojang protocol 1.26.50 StartGame: https://mojang.github.io/bedrock-protocol-docs/1.26.50/packets/start-game-packet/
- Mojang protocol 1.26.50 LevelChunk: https://mojang.github.io/bedrock-protocol-docs/1.26.50/packets/level-chunk-packet/
- Mojang protocol 1.26.50 SubChunk: https://mojang.github.io/bedrock-protocol-docs/1.26.50/packets/sub-chunk-packet/
- Android GLSurfaceView lifecycle/thread API: https://developer.android.com/reference/android/opengl/GLSurfaceView
- Android NDK JNI example: https://developer.android.com/ndk/samples/sample_hellojni
- Bevy Android reference (alternative): https://github.com/bevyengine/bevy/tree/main/examples/mobile
- Chorus hash implementation/test vector (Apache-2.0): https://github.com/bedrock-crustaceans/chorus/blob/3e92ba1dd2529cd432ee2edf65f96318448d7b5c/crates/block/src/hash_utils.rs
- bedrock-rs exact palette provenance manifest: https://github.com/bedrock-crustaceans/bedrock-rs/blob/30c930c6392a8515072c673b59e95184dcf89f1b/xtask/dumps/bedrock-samples/manifest.json
- Mojang bedrock-samples EULA notice at target tag: https://github.com/Mojang/bedrock-samples/blob/v1.26.50.4/LICENSE.md
- bedrock-render (MIT/Apache-2.0 code; resource-pack-derived palette data): https://github.com/BE-Community-Dev/bedrock-render
- NetherNet onboarding/authentication guide: https://mojang.github.io/bedrock-protocol-docs/guides/nether-net-onboarding-guide/

No Resource Packs, Behavior Packs, Add-ons, imported modules, Mojang art/assets, process modification, injection, packet rewriting, or anti-cheat bypass are used.
