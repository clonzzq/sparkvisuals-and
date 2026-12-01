# Kestrel Bedrock client re-check and companion input validation — 2026-12-01

## Kestrel/Falcon-MC is now directly verifiable

- Primary repository: https://github.com/Falcon-MC/Kestrel (the earlier direct lookup returned 404; the repository page is now indexed and reachable through current search).
- Kestrel is a C++20 standalone **Bedrock** client, not the similarly named Java Android client.
- Upstream README advertises a release target `1.0.1+1.26.50`, with desktop builds for Windows, Linux and macOS. Its renderer/world system includes chunk streaming, multithreaded greedy meshing, block models, animated/translucent blocks and Vulkan on Linux (D3D12 Windows, Metal macOS).
- License: LGPL-3.0. This was read from the upstream README; before any reuse, inspect the LICENSE and dependency/asset notices at the exact commit.
- Asset sourcing: Kestrel reads textures from an installed Minecraft Bedrock copy or a vanilla resource pack. This conflicts with SparkVisuals' strict ban on resource packs/assets. It also has no Android build documented in the checked README.
- It supports native mods and exposes an agent-control port; those features are not part of SparkVisuals' allowed scope and were not explored for reuse.
- **Decision:** architecture reference only; no source, binaries, assets, mods or agent API reused. It fails the no-pack, Android and safe-scope gates.

## Protocol/tooling cross-check

- EndstoneMC/bedrock-protocol: https://github.com/EndstoneMC/bedrock-protocol — MIT, protocol codec for C++23 with Python/Java interfaces; README's stable table maps 2193 to 1.26.50–1.26.52. This is a packet codec, not a game client, renderer, Android app or transport/login implementation.
- Acacia: https://github.com/acacia-rs/acacia — MIT, pre-release, target 1.26.51/protocol 2193, advertises RakNet/NetherNet and client/world data APIs. No Android APK or renderer in the reviewed repository. Do not use its MITM/inject or vanilla-cadence mimicry features; no code was adopted.
- Mojang's stable reference: https://mojang.github.io/bedrock-protocol-docs/1.26.50/ lists protocol 2193. The exact Android hotfix 1.26.50.4 was not separately validated.
- Mojang 1.26.50 notes: https://learn.microsoft.com/en-us/minecraft/creator/documents/update1.26.50 say NetherNet is the default transport used by dedicated servers. This does **not** by itself prove the official client has no RakNet path in 1.26.50.4; the 26.60 RakNet removal is later. The current SparkVisuals core still cannot join: it only has offline RakNet discovery/open-connection exchanges, with no reliability, login/authentication, world decoding, or renderer. A default NetherNet server path is also absent. Transport availability is not a playable connection.

## Repository/companion verification

- PR #4 is merged. Standalone core run #39 passed 20/20 host tests (mock/codec only), Android companion run #30 passed Gradle `clean assembleDebug`, APK checksum and artifact upload; release job skipped. Artifact is a companion, not integrated client: https://github.com/clonzzq/sparkvisuals-and/actions/runs/46415585699
- PR #5 is merged. It adds waypoint color selection at creation; the diff was inspected. The Android run was reported successful earlier, but this scan did not independently fetch its run jobs.
- MainActivity and HudOverlayService were read from current main. Coordinates are manual, marker storage is local, the overlay is external and nearest distance is horizontal X/Z. Theme accent and refresh interval are real companion settings. No live Minecraft data is read.
- A small companion bugfix is proposed in a separate PR: reject NaN/Infinity coordinates and guard overflow/non-finite distance calculations in waypoint UI and HUD. This is local input robustness only; it is not game integration. Android CI must pass before merge.
- No standalone APK, device test, or Minecraft integration test was produced in this research run.

## Decision / next gate

Kestrel is a genuine Bedrock client and confirms a desktop C++ renderer/client architecture, but it is not a compliant base. The conditional clean-room route remains protocol/world-data research + an original procedural renderer (no Mojang assets) + supported Android packaging, and still has major unimplemented milestones. No client code was copied or adopted.

Sources:
- https://github.com/Falcon-MC/Kestrel
- https://github.com/EndstoneMC/bedrock-protocol
- https://github.com/acacia-rs/acacia
- https://mojang.github.io/bedrock-protocol-docs/1.26.50/
- https://learn.microsoft.com/en-us/minecraft/creator/documents/update1.26.50
- https://github.com/clonzzq/sparkvisuals-and
