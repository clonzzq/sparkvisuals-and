# NetherNet transport and Android entry-point re-audit — 2026-12-16

## Executive finding

The next standalone-client milestone must not be described as a RakNet join implementation. The repository currently has RakNet offline discovery/open-connection codecs only. The official Mojang NetherNet onboarding guide describes a WebRTC data-channel transport with HTTP SDP signaling, identity assertions, and a per-client opaque NetworkID. Secondary protocol documentation reports NetherNet as the default transport for dedicated servers from Bedrock 26.50; this does not prove every 1.26.50.4 endpoint has dropped RakNet, so transport capability must be discovered and reported rather than assumed.

Sources:
- Mojang NetherNet onboarding: https://mojang.github.io/bedrock-protocol-docs/guides/nether-net-onboarding-guide/
- Mojang guide source: https://github.com/Mojang/bedrock-protocol-docs/blob/main/additional_docs/NetherNetOnboardingGuide.md
- gophertunnel NetherNet transport wrapper: https://github.com/Sandertv/gophertunnel/blob/master/minecraft/nethernet.go
- go-nethernet (MIT, explicitly incomplete): https://github.com/df-mc/go-nethernet
- Bedrock protocol 2193: https://mojang.github.io/bedrock-protocol-docs/1.26.50/

## NetherNet connection facts verified

The current Mojang guide documents:
- HTTPS/HTTP signaling endpoint POST {serverUrl}/v1/join/{networkId}, content type application/sdp, with a complete SDP offer and answer.
- The signaling exchange is one request per connection attempt; non-2xx ends that attempt.
- WebRTC PeerConnection/data-channel negotiation follows the SDP exchange.
- Client identity assertion in offer includes a Minecraft-auth-issued GameServerToken and detached JWS binding the DTLS fingerprint to the authenticated client's public key.
- Server answer must include its own a=identity assertion. HTTPS uses TLS as trust anchor; plaintext HTTP uses TOFU pinning and requires a user trust decision for an unknown operator key.
- NetworkID is an opaque unique string; do not hard-code its current decimal uint64 representation.
- Identity assertion parsing/verification and DTLS fingerprint binding are security-critical. Missing or malformed server identity must fail closed.

This means a generic WebRTC data channel is not sufficient. A production authenticated NetherNet client also needs the supported Minecraft authentication/token flow, key handling, identity/JWS verification, signaling and WebRTC configuration. Do not invent tokens, bypass identity checks, silently accept a changed server key, or downgrade to insecure transport.

## Existing SparkVisuals status and impact

The standalone README currently records:
- RakNet offline ping/pong and Open Connection Request 1/2 codecs only.
- No reliable transport/session, authenticated Login, or working protocol-2193 NetherNet client session.
- A bedrock-rs NetherNet probe is type-level only and performs no socket I/O or authentication.
- Pure no-pack policy helpers exist but are not wired to a live session.
- The current Gophertunnel route was rejected because its pinned resource-pack callback can acknowledge a non-empty pack stack, violating SparkVisuals' absolute no-packs rule.

Therefore:
- Keep RakNet discovery codecs as an explicitly labelled optional legacy/local-network probe, not the primary client transport milestone.
- Build a separate transport capability/session layer with explicit states such as Discovery, Signaling, PeerNegotiation, Authenticated, Login, PackPolicy, WorldReady, Rejected, and Disconnected.
- Do not use Gophertunnel's pack negotiation behavior. Its MIT license does not make its behavior compatible with SparkVisuals policy.
- go-nethernet is MIT but its own README calls it incomplete. Treat it as a reference/prototype candidate only; audit its identity, signaling, Android portability, and interoperability before any adoption.
- Do not claim NetherNet support until a real authenticated connection against a controlled compatible test server is demonstrated.

## Strict pack-free gate

For protocol 2193, ResourcePacksInfo packet 6 exposes Resource Pack Required, Has Addon Packs, Has Scripts, and the resource pack list. ResourcePackStack packet 7 exposes Texture Pack Required and the selected pack list.

SparkVisuals policy remains stricter than a generic client:
- Any required resource pack => reject.
- Any add-on pack or script flag => reject.
- Any non-empty pack list or non-empty stack => reject.
- Any editor/add-on/script content flag detected by supported packet metadata => reject.
- Unknown or malformed pack metadata => reject, not continue.
- Never download, store, parse, apply, or acknowledge non-empty pack stacks.

Sources:
- https://mojang.github.io/bedrock-protocol-docs/1.26.50/packets/resource-packs-info-packet/
- https://mojang.github.io/bedrock-protocol-docs/1.26.50/packets/resource-pack-stack-packet/
- https://mojang.github.io/bedrock-protocol-docs/1.26.50/packets/resource-pack-client-response-packet/

A server that requires any prohibited content is incompatible by design; do not work around it.

## Android native entry point re-check

AndroidX GameActivity is now a credible alternative to the earlier Compose + GLSurfaceView-first design for a future standalone native renderer:
- Official AndroidX release notes list androidx.games:games-activity:4.4.2 (May 6, 2026).
- Android recommends GameActivity over NativeActivity for C/C++-intensive games.
- GameActivity supports the native app glue/input path, text input, and integration with Jetpack; it is distributed through AndroidX/Prefab for CMake/NDK.
- It does not itself provide a renderer or Bedrock networking stack.

Sources:
- https://developer.android.com/jetpack/androidx/releases/games
- https://developer.android.com/games/agdk/game-activity/get-started
- https://developer.android.com/games/agdk/game-activity/migrate-native-activity

Decision:
- Do not migrate the existing companion Activity.
- For a separate standalone-client module, compare two honest proofs: Kotlin Activity + GLSurfaceView (lowest integration cost with current app) versus GameActivity + native renderer (better native game-loop/input foundation).
- Keep UI/settings/waypoints in Android/Kotlin if useful; do not create decorative toggles for absent gameplay features.
- Do not add a GameActivity dependency until a minimal native surface proof is scoped and buildable.

## Next verifiable milestone

1. Specify a transport-neutral session interface and explicit capability reporting.
2. Keep RakNet probe isolated and labelled legacy/optional.
3. Audit go-nethernet v1.0.27 MIT and current gophertunnel NetherNet wrapper as references only; document which parts are safe to reuse and which pack/session behavior is excluded.
4. Implement no-pack validation as a tested state transition at the session boundary, not just free-standing helpers.
5. Establish a controlled compatible test server and test authenticated NetherNet signaling/identity; if auth credentials or server infrastructure are unavailable, stop at a deterministic failure report.
6. Only after transport proof, connect Login, protocol-2193 pack gate, and chunk snapshots.
7. Separately prototype GameActivity or GLSurfaceView with original procedural geometry; no Mojang textures/palette, Resource Packs, Behavior Packs, or Add-ons.

No code for process injection, closed-process modification, anti-cheat bypass, packet tampering, or prohibited packs is permitted. No production client, live login, renderer, or APK is claimed by this research note.
