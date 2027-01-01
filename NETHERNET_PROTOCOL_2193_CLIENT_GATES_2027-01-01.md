# NetherNet protocol-2193 client integration gates (2027-01-01)

Status: research note only. No live transport, authentication, or session code is added by this document.

## Verified target version

The versioned Mojang protocol reference for the 1.26.50 family reports protocol 2193. The 1.26.50 changelog records packet/schema changes, while 1.26.51 reports zero packet changes and retains protocol 2193. This supports a protocol-family target, not a claim that every Android hotfix build (including 1.26.50.4) has been tested byte-for-byte.

The current protocol reference also contains later stable versions. In particular, 1.26.70 uses protocol 2259 and changes TransferPacket metadata. Keep packet codecs and enums pinned to the selected protocol version; do not silently reuse later schemas.

## NetherNet is more than an HTTP POST

The current Mojang Partner Onboarding Guide describes:

1. GET /v1/join capability/metadata check.
2. A WebRTC offer with complete ICE gathering (trickle ICE disabled).
3. POST /v1/join/{networkId} with application/sdp.
4. Validation of the authenticated client identity assertion.
5. Validation of the server identity assertion in the SDP answer.
6. WebRTC ICE, DTLS and SCTP setup.
7. Two data channels: ReliableDataChannel and UnreliableDataChannel.

The guide says the client assertion contains a GameServerToken JWT issued by the Minecraft auth service and a detached JWS over the SDP fingerprint, signed by the client private key represented by the token's cpk claim. Missing or malformed server identity assertions are a client-side refusal condition. Therefore, a type-only transport adapter or an SDP exchange without identity handling is not a usable authenticated Minecraft session.

The public onboarding guide documents the token's expected claims and validation, but it does not provide a complete supported end-user procedure for obtaining GameServerToken on behalf of an arbitrary third-party client. Do not invent an endpoint, scrape credentials, reuse private game tokens, or claim authentication works until a legitimate supported acquisition path is established.

## Data-channel requirements

- ReliableDataChannel is ordered/reliable and supports NetherNet fragmentation.
- UnreliableDataChannel is unordered, configured with zero retransmits, and does not support fragmentation.
- Both channels use a one-byte framing header. Reliable fragmented messages use a descending remaining-fragment count; zero marks the final fragment or an unfragmented message.
- The guide specifies full ICE gathering before signaling and describes no configured STUN/TURN URLs in the client profile.

These details require explicit framing/reassembly tests and channel policy tests before any adapter can be considered interoperable.

## Strict no-packs gate

Keep the existing policy: cancel ResourcePacksInfo, proceed only when the server permits a pack-free join, acknowledge only an empty ResourcePackStack, and disconnect on required packs, add-on/script flags, editor packs, or any non-empty stack.

This gate must be connected to the actual session state machine before the project can claim no-packs joining. No pack bytes may be requested, downloaded, cached, parsed, or applied.

## Milestones required before claiming a real client

1. Establish a documented, supported GameServerToken acquisition path and key handling.
2. Implement and test WebRTC signaling, identity assertions, DTLS/SCTP and both NetherNet data-channel framing modes.
3. Wire the strict no-packs gate into live packet flow and test rejection cases.
4. Implement protocol-2193 login and reliable transport/session state.
5. Decode complete LevelChunk/SubChunk orchestration and world state.
6. Convert decoded data to owned mesh snapshots and pass them through a tested Android JNI boundary.
7. Verify on a physical Android ARM64 device and a controlled compatible server that permits joining without packs.

Until these gates pass, SparkVisuals remains a companion prototype plus an in-development standalone client core; it is not a playable Bedrock client.

## Sources checked 2027-01-01

- Mojang protocol 1.26.50: https://mojang.github.io/bedrock-protocol-docs/1.26.50/
- Mojang protocol changelog: https://mojang.github.io/bedrock-protocol-docs/changelog/
- Mojang NetherNet HTTP Signaling — Partner Onboarding Guide: https://mojang.github.io/bedrock-protocol-docs/guides/nether-net-onboarding-guide/
- Android GLSurfaceView API: https://developer.android.com/reference/android/opengl/GLSurfaceView
