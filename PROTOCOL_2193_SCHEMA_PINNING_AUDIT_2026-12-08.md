# Protocol 2193 pinning and schema-selection audit — 2026-12-08

## Purpose

Keep SparkVisuals explicitly targeted at Bedrock Android 1.26.50.4 while avoiding accidental adoption of a preview schema or newer stable protocol.

## Verified official facts

Mojang's versioned protocol reference currently reports:

- Bedrock 1.26.50: protocol 2193.
- Bedrock 1.26.51: protocol 2193, with no packet changes relative to 1.26.50.
- Bedrock 1.26.60: protocol 2225.

Sources:
- https://mojang.github.io/bedrock-protocol-docs/1.26.50/
- https://mojang.github.io/bedrock-protocol-docs/changelog/

## Important generated-schema naming trap

The public bedrock-mc/protocolgen README lists:

- generated/1.26.51 = Minecraft 1.26.50 / 1.26.51, protocol 2193 (current release; matches its Gophertunnel fork)
- generated/1.26.50 = Minecraft 1.26.50 preview, protocol 2187

Do not choose generated schema solely by directory name. For SparkVisuals, the candidate snapshot must be selected by the protocol and manifest/source lock, not the folder label. No generated protocolgen code has been imported in this audit.

Source: https://github.com/bedrock-mc/protocolgen

License note: repository search result and project metadata were not sufficient in this run to verify the license of every generated artifact and upstream source. Treat licensing as **not yet cleared**; inspect root license, generated crate license metadata, manifest provenance and any upstream corrections before copying or vendoring. This document makes no blanket MIT claim.

## Protocol drift that directly affects our parser

Mojang's 1.26.60 protocol reference (2225) changes the SubChunkPacket result enum values compared with protocol 2193:

| Result | 2193 (1.26.50 family) | 2225 (1.26.60 family) |
|---|---:|---:|
| Success | 0 | 1 |
| LevelChunkDoesntExist | 1 | 2 |
| WrongDimension | 2 | 3 |
| PlayerDoesntExist | 3 | 4 |
| IndexOutOfBounds | 4 | 5 |
| SuccessAllAir | 5 | 6 |

This is a concrete reason to keep packet enums and decoders version-pinned. A 2225 enum silently used in the 2193 client would misinterpret valid results.

Sources:
- https://mojang.github.io/bedrock-protocol-docs/1.26.50/packets/sub-chunk-packet/
- https://mojang.github.io/bedrock-protocol-docs/1.26.60/packets/sub-chunk-packet/

## SparkVisuals status observed during audit

The standalone README still describes:
- lifecycle and RakNet offline discovery scaffolding only;
- protocol-2193 bounded version-9 single-subchunk decoder, host-tested 38/38 in run #92;
- Android ARM64 cargo check in run #99;
- no live NetherNet session, authenticated Login, pack-free enforcement on a live session, full LevelChunk assembly, renderer, JNI bridge or standalone APK.

The no-packs helper is not wired into a live connection. It is not evidence that a pack-free join works. No Resource Pack, Behavior Pack, Add-on, asset bundle or pack bytes are introduced by this audit.

## Candidate decision

Protocolgen is a promising source of versioned packet schemas and source provenance, but not approved for vendoring yet. Before adoption:
1. Inspect and record root and generated crate licenses separately.
2. Pin exact commit, manifest and source lock for 2193.
3. Compare packet fields with Mojang 1.26.50 docs and existing local codec.
4. Generate only into a separate experiment crate; do not replace core codecs wholesale.
5. Run deterministic serialization/decode tests against known fixtures.
6. Keep 1.26.60/2225 types isolated.

## Next engineering step

Implement and test a standalone protocol-2193 SubChunk response envelope/result decoder against Mojang's 1.26.50 schema, including unknown-result rejection and no implicit 2225 enum fallback. Then integrate only after actual session packet capture from a self-hosted test server is available.
