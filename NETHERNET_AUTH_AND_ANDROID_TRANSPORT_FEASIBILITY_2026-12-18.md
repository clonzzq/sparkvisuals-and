# SparkVisuals NetherNet feasibility gate — 2026-12-18

## Scope

Target client build: Bedrock Android 1.26.50.4 (arm64-v8a).
Protocol schema target: 2193.
This is a research/design record, not a claim of a working client.

## Fresh compatibility checks

- Mojang's versioned protocol changelog lists stable 1.26.50 as protocol 2193 (released 2026-09-15) and 1.26.51 as 2193.
- Mojang's current onboarding guide documents NetherNet HTTP signaling:
  - GET /v1/join capability/metadata
  - POST /v1/join/{networkId} with application/sdp offer and complete ICE candidates
  - SDP answer with server identity assertion
- Microsoft's 1.26.50 update notes say NetherNet is now the default transport used by dedicated servers.
- Mojang's onboarding guide requires a client identity assertion in the offer. It contains a GameServerToken JWT and a detached JWS over SDP DTLS fingerprints. The server validates the JWT signature and the fingerprint signature against the cpk public key.
- The server answer also needs an identity assertion; the client validates its self-signed operator key and fingerprint binding. HTTPS signaling is the preferred trust anchor; plaintext requires TOFU key pinning.

## Authentication is the current hard gate

A WebRTC DataChannel is not a NetherNet client. libdatachannel can supply WebRTC primitives, but it does not mint a Minecraft GameServerToken, perform Microsoft/Xbox/Minecraft account authentication, construct the NetherNet identity assertion, or implement Bedrock Login.

Before implementing a real session, SparkVisuals needs a documented, authorized way to obtain the target player's GameServerToken and associated client public key (cpk), without borrowing another app's credentials, extracting tokens from the official Minecraft process, or bypassing access controls.

Microsoft's general mobile OAuth guidance supports authorization-code + PKCE for public native clients. That fact alone does not establish that a newly registered client ID is authorized to call Minecraft Services or obtain a Bedrock GameServerToken. Do not treat successful Microsoft or Xbox sign-in as proof that the Minecraft service exchange is authorized.

No token, credential, app registration approval, or live server interoperability test was available during this audit. Therefore no authenticated NetherNet session is claimed.

## Transport candidate: libdatachannel

- Upstream: https://github.com/paullouisageneau/libdatachannel
- License: MPL-2.0; review source and distribution obligations before vendoring.
- Current package index lists 0.24.6 and Android ABIs including arm64-v8a. This is package-index evidence, not a verified SparkVisuals build.
- Android integration should use the official NDK CMake toolchain and explicitly target arm64-v8a. Do not link host Linux artifacts.
- Candidate proof is limited to a local test DataChannel loopback. A passing loopback proves only WebRTC plumbing, not NetherNet compatibility.

## Fail-closed session gates

1. Confirm exact game/server protocol compatibility (2193 only for this target).
2. Query NetherNet capability endpoint; reject non-2xx and malformed metadata.
3. Obtain GameServerToken and cpk through an authorized, documented authentication route.
4. Create SDP offer and bind its DTLS fingerprints with the required detached JWS.
5. POST the complete SDP offer once to the documented signaling endpoint.
6. Validate the server identity assertion and fingerprint binding; pin the operator key for non-HTTPS TOFU.
7. Establish DTLS/SCTP DataChannel.
8. Only then begin Bedrock packet Login.
9. Reject required Resource Packs, Add-on packs, scripts, or any non-empty/unknown pack stack state. Never request, download, install, or activate packs.
10. Unknown protocol fields, enum values, identity claims, or incomplete negotiation fail closed.

A no-pack server policy is not proof that arbitrary public servers will accept a third-party client. Test only against a controlled server configured without required packs.

## Android architecture decision

Keep the existing Kotlin companion separate. If the transport proof is pursued, use a small native CMake/JNI module for libdatachannel and expose a narrow typed interface to Kotlin/Rust. Use Android NDK's CMake toolchain and build each ABI explicitly. Do not add the dependency to the production app until the arm64 build, local DataChannel tests, license review, and lifecycle tests pass.

The first renderer remains a separate proof (Compose + GLSurfaceView or GameActivity). It must not be presented as a Bedrock world renderer until actual decoded world snapshots exist.

## Current repository facts

SparkVisualsApp remains a companion: waypoints and coordinates are locally stored/manual; HUD distance is calculated from manual coordinates. It does not read live game state. No Resource Packs, Behavior Packs, Add-ons, process injection, hooking, patching, or anti-cheat bypass are used.

## Sources checked 2026-12-18

- Mojang protocol changelog: https://mojang.github.io/bedrock-protocol-docs/changelog/
- Mojang NetherNet onboarding: https://mojang.github.io/bedrock-protocol-docs/guides/nether-net-onboarding-guide/
- Microsoft Bedrock 1.26.50 update notes: https://learn.microsoft.com/en-us/minecraft/creator/documents/update1.26.50?view=minecraft-bedrock-stable
- Microsoft OAuth authorization code + PKCE: https://learn.microsoft.com/en-us/entra/identity-platform/v2-oauth2-auth-code-flow
- Android NDK CMake: https://developer.android.com/ndk/guides/cmake
- libdatachannel: https://github.com/paullouisageneau/libdatachannel
- libdatachannel package metadata (0.24.6, MPL-2.0, Android ABIs): https://packages.xmake.io/packages/libdatachannel/
- Mojang Bedrock samples version metadata: https://github.com/Mojang/bedrock-samples/blob/main/version.json
