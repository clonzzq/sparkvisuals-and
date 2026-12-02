# SparkVisuals standalone client (active development)

Independent client source, separate from the companion app.

## Milestone 0.1 — core and RakNet offline handshake
- [x] Dedicated Rust workspace and core crate
- [x] Target Bedrock build 1.26.50.4; protocol family 2193 (hotfix unverified)
- [x] Lifecycle state machine
- [x] RakNet offline ping/pong codecs
- [x] Open Connection Request 1 / Reply 1 and Request 2 / Reply 2 packet codecs
- [x] UDP transport for ping and two-stage offline RakNet connection exchange
- [x] CI host tests: 19/19 passed, including IPv4/IPv6 codecs, loopback mock UDP peers, and rejection of a pong with an unmatched timestamp (no real server/device test)
- [x] 20th test rejects a valid-format Pong from a different UDP source address; GitHub Actions run #31 passed 20/20 host tests
- [ ] RakNet reliability layer and retransmission/recovery
- [ ] Bedrock login/authentication
- [ ] Packet codecs/version audit
- [ ] World state/chunk decoding
- [ ] Renderer and Android surface
- [ ] Touch controls, lifecycle integration
- [ ] APK build and real server/device test

## Current limitation
Handshake source and local mock tests are implemented. GitHub Actions run #20 passed 19/19 host tests, including IPv4/IPv6 codec checks, family-aware socket binding, mock two-stage RakNet exchange, and mismatched-pong timestamp rejection; run #21 also checked an earlier 19-test commit. Run #31 passed all 20 host tests, including the source-address rejection test. These are local mock/codec tests, not validation against a real server or device. This is not validation against a real server. The client is not playable. Secure RakNet is explicitly rejected; reliability, login/authentication, world decoding, rendering, touch controls, Android packaging and APK are missing. Mojang's 1.26.50 notes say NetherNet became the default transport, so the current RakNet-only core is not a join path for the requested version. No packs, add-ons, imported mods, process modification, or injection. Exact hotfix compatibility and renderer asset sourcing remain unverified.

CI result: https://github.com/clonzzq/sparkvisuals-and/actions/runs/46138837835

Ping replies are accepted only when the echoed timestamp matches the request. This is mock-tested, not real-server validation.

New protocol tooling research: [Protocol 2193 report](../PROTOCOL_2193_TOOLING_RESEARCH_2026-11-28.md).

No-pack architecture research: [Acacia + Bevy/procedural renderer](../STANDALONE_CLIENT_NO_PACKS_RESEARCH_2026-11-30.md).

New no-pack renderer research: [Android GLSurfaceView + procedural block-ID fallback](../NO_PACK_ANDROID_RENDERER_RESEARCH_2026-12-02.md).

## Asset-free block visual policy (merged; CI passed 25/25 in run #75)
- Added `block_visuals.rs`: hash-mode air recognition and deterministic diagnostic cube colours.
- Sequential palette IDs deliberately return `None`; no vanilla palette is bundled or guessed.
- Merge commit: https://github.com/clonzzq/sparkvisuals-and/commit/034fd47806ca65debe3ec6cd0b20f868eb7469ef\n- This is renderer input only. It is not a chunk decoder, renderer, or playable feature.

## NetherNet dependency probe — compile-only, not a client

An isolated crate at `client/nethernet-probe/` checks that the pinned Apache-2.0 bedrock-rs source exposes protocol 2193 and a NetherNet transport type that can be wrapped by its versioned packet connection. It enables only `network-nethernet-tokio` and `protocol-v2193`; no add-on features or packs are enabled.

The probe performs no socket I/O, authentication, Login, world/chunk decoding, rendering, or Android APK packaging. Host tests (2/2) and Android ARM64 `cargo check` passed in [run #8](https://github.com/clonzzq/sparkvisuals-and/actions/runs/46877367747). The inspected upstream `connect_http` helper creates a self-signed identity and uses plaintext HTTP; it is not an authenticated Xbox sign-in path and is not suitable for public/online-mode servers.

Full audit: [NetherNet + bedrock-rs Android probe](../NETHERNET_BEDROCK_RS_ANDROID_PROBE_2026-12-02.md).
