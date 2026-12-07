# Bedrock Android candidate recheck — 2026-12-07

Target: Bedrock Android 1.26.50.4 / protocol family 2193. Hard exclusions: Resource Packs, Behavior Packs, Creator Add-ons, unsupported process modification, injection, hooks, patches and protection bypass.

## Findings

### Cinnabar — newly confirmed experimental Android build, but incompatible with no-packs
- Repository: https://github.com/cinnabar-mc/cinnabar
- Android documentation: https://github.com/cinnabar-mc/cinnabar/blob/dev/docs/android.md
- Current release page reports nightly 2026-12-06 and tagged v0.2.1; Android arm64-v8a APK is experimental, Vulkan, Android 8+.
- APK includes client library, Go core, asset compiler, shader-pack compiler and prep kit. First launch obtains Mojang's sample resource pack after EULA consent and compiles asset carriers in private app storage.
- This confirms a real independent Bedrock Android architecture (Vulkan + Go core + asset preparation), but it violates SparkVisuals' absolute Resource Pack prohibition. Do not fork renderer or prep kit for this project. Potentially use only generic architectural observations, not Mojang-derived assets/code absent a separate license review.
- The Cinnabar client is non-vanilla and warns that movement/combat may trigger server anti-cheat. SparkVisuals will not implement evasion or mimicry.

Sources checked 2026-12-07:
- https://github.com/cinnabar-mc/cinnabar
- https://github.com/cinnabar-mc/cinnabar/blob/dev/docs/android.md
- https://github.com/cinnabar-mc/cinnabar/releases

### Limonite — independent Rust Bedrock client, but not a suitable Android/no-pack base
- Repository: https://github.com/LimoniteMC/limonite-client
- Organization overview identifies GPL-3.0.
- README describes a from-scratch Rust Bedrock client with embedded Pumpkin fork, intended for own worlds/LAN; under heavy construction, no releases, and explicitly not for public servers/Realms.
- It reads vanilla assets at runtime from user's own installation and Java models; no assets bundled. Runtime use of those pack/assets is still outside SparkVisuals' no-Resource-Pack requirement. GPL-3.0 also requires careful whole-derivative compliance if code is reused.
- No Android target/build was confirmed in reviewed sources.

Sources checked 2026-12-07:
- https://github.com/LimoniteMC/limonite-client
- https://github.com/LimoniteMC/

### Torch — Android native but Java Edition, not Bedrock
- Repository: https://github.com/torch-client/torch-client
- F-Droid lists v0.1.11 (added 2026-12-02), AGPL-3.0-or-later, arm64-v8a, Android 9+; Rust client, downloads Mojang game assets on first launch.
- Upstream supported versions are Java 26.2, 26.1.1 and 1.21.11. This is not a Bedrock protocol implementation and its asset policy conflicts with no-packs.
- Do not use as a Bedrock base.

Sources:
- https://f-droid.org/en/packages/com.torchclient.game/
- https://github.com/torch-client/torch-client/releases
- https://github.com/torch-client/torch-client

### Filament — viable generic Android rendering library, not game integration
- Repository: https://github.com/google/filament
- Apache-2.0; Android Java/JNI and native APIs; OpenGL ES 3.0+ and Vulkan 1.0+ backends listed upstream.
- It can render original procedural meshes/materials without importing Minecraft assets. No Bedrock protocol, block registry or world semantics included.
- Still a candidate only; no dependency added and no proof APK built.

Source: https://github.com/google/filament

## Decision

No candidate found that simultaneously provides (a) Bedrock 2193 client, (b) Android native build, (c) no packs/assets, (d) source and acceptable license, and (e) proven 1.26.50.4 compatibility.

Current safest architecture remains clean-room protocol/session + explicit pack refusal + original procedural geometry + native Android surface. Cinnabar proves Android Bedrock clients are technically possible, but its documented asset preparation violates the project's absolute pack restriction. Limonite offers a Rust codebase but relies on runtime vanilla assets and is GPL-3.0/LAN-focused. Torch is Java Edition.

## Honest status

This research note is documentation only. No source was copied, no dependency was added, no build/test was run, no APK was produced, and no server/device compatibility is claimed. Next engineering milestone remains a pinned protocol-2193 live session with fail-closed pack refusal on a private test server, followed by a minimal original-geometry GLES/Filament proof.
