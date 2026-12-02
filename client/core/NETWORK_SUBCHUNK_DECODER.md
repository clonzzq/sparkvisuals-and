# Protocol-2193 network subchunk decoder

Status: implemented as a bounded parser and host-tested in PR #13. It is not yet connected to a live Login/LevelChunk session or a renderer.

## Versioned facts

The Mojang protocol reference for the 1.26.50 family identifies protocol 2193. Its StartGame packet includes field 21, `BlockNetworkIdsAreHashes`. LevelChunk packet 58 carries a serialized chunk blob, while SubChunk packet 174 carries serialized subchunk data and a result code. The 1.26.50 SubChunk result enum uses Success=0 through SuccessAllAir=5; later 1.26.60 changes those values, so the decoder and future packet codecs must remain version-pinned.

The parser deliberately accepts only hash-mode IDs. It does not guess sequential palette IDs or silently translate them.

## Supported single-subchunk layout

The current parser accepts the protocol-2193 network form used by subchunk format version 9:

1. Version byte (must be 9).
2. Storage-layer count (currently 1 or 2 only).
3. Signed subchunk Y byte.
4. One network paletted storage per layer.

Each storage has a header whose low bit marks network/runtime encoding and whose upper seven bits hold bits-per-index. Supported widths are 0, 1, 2, 3, 4, 5, 6, 8, and 16. Width 0 is a uniform one-entry palette. Widths 3, 5, and 6 use padded 32-bit words: indices-per-word is floor(32 / bits), and word count is ceil(4096 / indices-per-word). Palette size and each signed block-state hash are VarInt32 values; the parser uses ZigZag decoding and preserves raw signed IDs.

The 4096 decoded IDs are flattened in X-Z-Y order, with Y changing fastest. Both block and secondary storage layers are preserved as raw ID arrays. No block registry, textures, models, Mojang assets, or pack data are loaded.

The layout and word-count rules were cross-checked against the MIT-licensed Dragonfly network decoder/encoder at commit `0f9a3a5736267db60bf46e92d408f81be1de9a64`. This code is an independent bounded implementation; it does not copy Dragonfly source.

## Defensive limits

- Only hash-mode IDs are accepted.
- Only version 9 and one/two layers are accepted.
- Only the documented network header widths are accepted.
- Inherited-palette marker 0xFF is rejected for block layers.
- Palette entries are capped at 4096 and every unpacked index is range-checked.
- Truncated words, invalid counts, invalid indices, overlong/overflowing VarInt32 values, and unexpected trailing bytes are errors.
- The streaming API consumes exactly one subchunk and leaves subsequent bytes untouched; the exact API rejects trailing bytes.

## Not implemented yet

This parser does **not** decode a complete LevelChunk blob. It does not parse the LevelChunk header, subchunk count/height mode, biome storages, heightmaps, border blocks, block-entity NBT, blob cache, or SubChunk request batches. It does not map hashed IDs to block names or geometry. The existing diagnostic color mapping is not a real material/shape registry.

The separate `client/nethernet-probe/src/no_packs.rs` contains pure protocol-2193 Cancel/empty-stack policy helpers. It is not wired into a live connection. No pack bytes are requested, downloaded, stored, parsed, or applied by those helpers; a live session must still enforce the policy before this can be claimed as a working no-packs join path.

## Android renderer direction

A Kotlin Activity with `GLSurfaceView` / OpenGL ES 2.0 is a lower-friction Android proof path than porting a desktop window stack first. Android documents that the ES context version must be selected before setting the renderer, that the Activity must forward pause/resume, and that renderer-thread work can be queued with `queueEvent`. A Rust `cdylib`/JNI bridge can later provide decoded chunk buffers, but no Activity, JNI bridge, or renderer is implemented by this parser PR.

## Sources

- [Mojang protocol 1.26.50 StartGamePacket](https://mojang.github.io/bedrock-protocol-docs/1.26.50/packets/start-game-packet/)
- [Mojang protocol 1.26.50 LevelChunkPacket](https://mojang.github.io/bedrock-protocol-docs/1.26.50/packets/level-chunk-packet/)
- [Mojang protocol 1.26.50 SubChunkPacket](https://mojang.github.io/bedrock-protocol-docs/1.26.50/packets/sub-chunk-packet/)
- [Dragonfly network decoder](https://github.com/df-mc/dragonfly/blob/0f9a3a5736267db60bf46e92d408f81be1de9a64/server/world/chunk/decode.go)
- [Dragonfly network palette encoding](https://github.com/df-mc/dragonfly/blob/0f9a3a5736267db60bf46e92d408f81be1de9a64/server/world/chunk/encoding.go)
- [Dragonfly palette word sizing](https://github.com/df-mc/dragonfly/blob/0f9a3a5736267db60bf46e92d408f81be1de9a64/server/world/chunk/palette.go)
- [Dragonfly MIT license](https://github.com/df-mc/dragonfly/blob/0f9a3a5736267db60bf46e92d408f81be1de9a64/LICENSE)
- [Android GLSurfaceView API](https://developer.android.com/reference/android/opengl/GLSurfaceView)
- [bedrock-rs LevelDB/level crate](https://github.com/bedrock-crustaceans/bedrock-rs/tree/30c930c6392a8515072c673b59e95184dcf89f1b/crates/level) — disk-world structures, not this network payload format.
