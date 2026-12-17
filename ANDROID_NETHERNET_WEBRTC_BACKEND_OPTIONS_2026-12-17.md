# Android NetherNet WebRTC backend options — 2026-12-17

## Executive decision

Do not adopt Helix NetherNet as a dependency for SparkVisuals. The current Helix repository states PolyForm Noncommercial 1.0.0 with extra permissions for the Helix project; this is not a generally permissive license for a distributable commercial-capable client. Its NOTICE also describes re-engineered Bedrock Dedicated Server behavior. The repository's initial go-nethernet import retains MIT attribution, but that does not relicense the whole Helix project. Audit individual files and licenses before any reuse.

Sources:
- https://github.com/helix-bedrock/nethernet
- https://github.com/df-mc/go-nethernet

## Newly checked Android-capable WebRTC candidates

### libdatachannel

- Upstream: https://github.com/paullouisageneau/libdatachannel
- Project site: https://libdatachannel.org/
- License: MPL-2.0.
- C++17 implementation with C bindings.
- Data Channels, SDP/JSEP offer-answer, ICE, DTLS, SCTP.
- Upstream documentation explicitly lists Android among supported POSIX platforms.
- A current packaging index reports v0.24.6 for Android ABIs including arm64-v8a; another package index reports v0.25.0 dated 2026-12-15. Treat 0.25.0 as a packaging-index observation until upstream tag/release and Android build are independently confirmed.

Assessment: strongest concrete Android-native candidate for a small transport adapter. It solves only WebRTC mechanics, not Mojang signaling, Minecraft GameServerToken issuance, identity assertions/JWS verification, DTLS fingerprint binding, NetherNet packet framing, Bedrock Login, or pack policy. MPL-2.0 file-level copyleft and native-library redistribution obligations require review. Do not vendor until an Android arm64 build and license audit pass.

### webrtc-rs

- Upstream: https://github.com/webrtc-rs/webrtc
- License: MIT OR Apache-2.0 (workspace describes dual MIT/Apache-2.0).
- Rust implementation includes ICE, DTLS, SCTP, DataChannel and SDP.
- Current workspace README describes an async-friendly implementation and Sans-I/O RTC core; current package metadata shows version 0.21.1 and edition 2024.

Assessment: architecturally attractive for Rust core and deterministic tests, but Android NDK/arm64 integration, TLS/crypto backend support, and runtime dependencies have not been proven in this repository. Do not assume Android compatibility merely because the source is Rust. Build a minimal cross-target proof before selection.

Sources:
- https://github.com/webrtc-rs/webrtc
- https://github.com/webrtc-rs/webrtc/blob/master/Cargo.toml

## Recommended experiment order

1. Build a tiny arm64-v8a Android JNI/CMake proof using upstream libdatachannel, no Minecraft protocol code. Verify ABI, TLS backend, DTLS/SCTP data channel loopback, and APK packaging.
2. In parallel, attempt cargo check/build of the pinned webrtc-rs version for aarch64-linux-android; record exact failures and feature set. Do not introduce it into the app until a device/loopback test succeeds.
3. Keep Mojang signaling and identity verification in a separate adapter boundary. Never fabricate tokens, skip detached-JWS verification, accept an untrusted key silently, or downgrade HTTPS.
4. Only after authenticated transport is independently demonstrated against a controlled compatible test server, connect the protocol-2193 session state machine.
5. The no-packs gate must reject required packs, add-on/script flags, editor packs, unknown/malformed metadata, and every non-empty pack stack. It must not download, acknowledge, parse, or apply prohibited content.
6. No process injection, closed-process modification, anti-cheat bypass, Resource Packs, Behavior Packs, or Add-ons.

## Current repository status (read-only audit)

The companion README still correctly describes SparkVisualsApp as an external companion/overlay with manual coordinates, not live game integration. The standalone client README still says:
- RakNet codecs are offline discovery/handshake scaffolding only.
- NetherNet adapter is type-level, with no socket I/O or authentication.
- pure no-pack helpers are not wired into a live session.
- no full chunk assembly or renderer exists.
- no standalone client APK exists.

The latest inspected HudOverlayService uses display-scoped WindowContext, WindowMetrics clamping, and stores both pixel and fractional coordinates. Its waypoint distance remains based on manually entered coordinates; it explicitly labels data external to Minecraft.

## Next verifiable milestone

A separate Android arm64 libdatachannel loopback proof is the most concrete transport-library experiment. This is not a Minecraft connection and must be labelled as such. If the controlled server/authentication prerequisites are absent, stop at a deterministic capability/error report rather than claiming NetherNet support.
