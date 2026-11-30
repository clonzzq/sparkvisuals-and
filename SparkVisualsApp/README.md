# SparkVisuals Android companion (0.2.0)

A standalone Android companion app for Minecraft Bedrock. This repository is actively used for the prototype; APKs are built by GitHub Actions.

## Current functionality
- Dark dashboard with a real crimson/cyan accent preference.
- Launch the official installed Minecraft Bedrock app.
- No in-game module switches: the companion explicitly shows that game integration is unavailable.
- Waypoints: add/edit/delete, choose color, toggle enabled, store X/Y/Z locally; colors are visible in marker labels and the nearest-waypoint line.
- Enter a current position manually and calculate horizontal X/Z distance to saved waypoints.
- Android floating overlay: draggable panel shows manually entered coordinates and distance to the nearest enabled waypoint; refresh interval is configurable (1/2/5 seconds).
- Android 13 (API 33)+.

## Build
Open [GitHub Actions](https://github.com/clonzzq/sparkvisuals-and/actions) and run or wait for **Build SparkVisuals Android companion APK**. Pushes and pull requests touching `SparkVisualsApp/` build the debug APK and upload a 14-day artifact; PR builds do not publish releases. GitHub Release publication is disabled by default and requires a manual workflow run on `main` with `publish_release=true`; it downloads the verified artifact from the build job.

## Important integration note
This is an external companion and system overlay, not an integrated in-game client. It does not read Minecraft memory, game state, or live coordinates. The module page intentionally has no in-game switches; theme accent and external-HUD refresh interval are real companion settings. No injection, hooking, patching, or game-process modification is used.

Target game version noted in research: Bedrock Android 1.26.50.4; exact compatibility/integration is not claimed.
