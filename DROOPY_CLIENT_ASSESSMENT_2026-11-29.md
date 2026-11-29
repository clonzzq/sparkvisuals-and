# Droopy Client assessment — 2026-11-29

## Summary
Droopy Client's current public website describes a from-scratch Minecraft Bedrock engine, rather than a launcher/mod/injection client. Its marketing pages claim an engine-level renderer, world state, RakNet/Bedrock networking, JSON UI, ClickGUI/HUD editor and touch input, with native and WebAssembly targets.

This is an architectural reference only. The site advertises invited early access and future paid plans. I could not verify a public source repository, open-source license, downloadable Android APK, asset provenance/requirements, or exact Minecraft 1.26.50.4 device compatibility. The website itself timed out when opened directly during this scan; claims are based on fresh search-indexed page content and the indexed changelog.

## User constraints check
- Standalone engine: **claimed by site**, not independently verified.
- Android: browser/WASM is claimed to run on Android; no standalone APK verified.
- No Resource Packs: **not verified**. The page claims a custom renderer, but does not document how assets are sourced or whether packs are used.
- No Behavior Packs/Add-ons: no public engine source or integration documentation to audit.
- No injection/hooks: site claims zero injection, hooks, offsets.
- Bedrock 1.26.50.4: website currently labels the engine “Bedrock 1.26”; exact patch compatibility is not independently verified.
- License/source reuse: **unknown / not publicly verified**; do not copy, fork, reverse engineer, or use as a code base without an explicit license and permission.

## Decision
Do not use Droopy as a SparkVisuals source base. It is a useful feasibility/architecture reference showing that a clean-room Bedrock engine with renderer, networking, UI, and touch can be built, but it does not meet the project's reproducible/open-source Android APK requirement. Revisit only if a public source/license, downloadable Android build, and asset policy become available and pass the constraints.

## Other scan results
- **Xelo-Client** (GPL-3.0): public Android Bedrock launcher/client modification project; README lists launcher-based modules, in-game mod menu, shader support and options editor. This is a mod/launcher route, not a clean standalone engine; excluded by the hard constraints.
- **LimerenceMC/client** (GPL-3.0): fork of Selaura; README calls it a Bedrock mod. Android support is listed upstream, but its process-modification architecture is excluded.
- Torch/Starling remain Java Edition clients, not Bedrock candidates.

## Sources
- Droopy website: https://droopyclient.net/
- Engine overview: https://droopyclient.net/engine
- Changelog (search-indexed v1.6.0 dated 2026-10-24): https://droopyclient.net/changelog
- Xelo-Client: https://github.com/Xelo-Client/Xelo-Client
- LimerenceMC/client: https://github.com/LimerenceMC/client

Research only; no source or assets reused.
