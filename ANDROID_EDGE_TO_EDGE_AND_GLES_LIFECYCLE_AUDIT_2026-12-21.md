# Android 15/16 UI and renderer lifecycle audit — 2026-12-21

## Repository baseline inspected

Reviewed the current default-branch files:
- `SparkVisualsApp/README.md`
- `SparkVisualsApp/app/src/main/java/com/sparkvisuals/client/MainActivity.kt`
- `SparkVisualsApp/app/src/main/java/com/sparkvisuals/client/HudOverlayService.kt`
- `SparkVisualsApp/app/build.gradle.kts`
- `SparkVisualsApp/app/src/main/AndroidManifest.xml`
- `client/README.md`

The companion remains honest: it launches the installed Minecraft app, stores manual waypoints/coordinates, and draws an external overlay. It does not read live game state. The independent Rust client remains scaffolding: offline RakNet codecs, a bounded single-SubChunk parser and pure no-packs helpers; no authenticated session, complete world pipeline, renderer, JNI bridge or standalone client APK.

## New Android compatibility finding: edge-to-edge is already relevant

The app currently targets SDK 35. Android 15 enforces edge-to-edge for apps targeting 35+, and Android 16 targeting 36 removes the prior opt-out. The current manifest uses a platform no-action-bar theme and the current programmatic root layouts do not visibly install a WindowInsets handler.

This is a concrete UI risk: on Android 15+ the top header and bottom content can be drawn beneath system bars/cutouts unless the Activity handles insets. It is not a Minecraft integration issue.

Official references:
- https://developer.android.com/develop/ui/views/layout/edge-to-edge
- https://developer.android.com/about/versions/16/behavior-changes-16
- https://developer.android.com/develop/ui/compose/system/insets

Recommended implementation before raising targetSdk:
1. Add a single Activity-level WindowInsets policy (platform APIs are sufficient for minSdk 33).
2. Apply system-bar and display-cutout insets to the outer content container without double-padding child scroll content.
3. Handle IME insets for the marker coordinate/name fields.
4. Test gesture navigation, three-button navigation, landscape and display cutouts on Android 15/16.
5. Keep the overlay's WindowContext/WindowMetrics calculations separate; Activity insets and application-overlay bounds are different coordinate spaces.

No UI code was changed in this research commit.

## Renderer lifecycle confirmation

The official `GLSurfaceView.Renderer` reference explicitly states:
- renderer callbacks run on a dedicated thread;
- UI-to-renderer updates should be queued (for example via `queueEvent`);
- `onSurfaceCreated` is called again after EGL context loss, so GPU objects must be recreated there;
- `onSurfaceChanged` is the place to update viewport/projection.

The current renderer choice remains a minimal Kotlin `GLSurfaceView` + GLES 2.0 proof, with original procedural geometry only. Filament and direct Vulkan remain later comparison candidates. Do not add a renderer dependency until a real GLES baseline exists.

Official references:
- https://developer.android.com/reference/android/opengl/GLSurfaceView.Renderer
- https://developer.android.com/reference/kotlin/android/opengl/GLSurfaceView
- https://source.android.com/docs/core/graphics/arch-sv-glsv

## Exact state and claims

| Area | Verified state |
|---|---|
| Android companion | Kotlin app; manual waypoint/position and external overlay |
| Overlay | Separate system window; no live Minecraft data |
| Rust client | Lifecycle and packet scaffolding |
| Protocol 2193 | Bounded parser work only; exact 1.26.50.4 hotfix compatibility unverified |
| No-packs | Pure helper exists but is not wired to a live session |
| Authentication / NetherNet | No authenticated working session |
| Renderer / JNI | Not implemented |
| Standalone Bedrock APK | Does not exist |

The prior renderer research commit `9172444fbf9235a54b9f8927203b09e050902251` was queried for push-triggered workflow runs; none were returned. This is not a build result.

## Next engineering step

Implement and test Activity-level edge-to-edge insets in the existing companion before increasing target SDK. In parallel, create the first isolated GLES Activity only after the insets change has a passing Android build. Keep all rendering independent from Minecraft process memory and use only original procedural geometry. Do not claim gameplay rendering until a verified world-data pipeline exists.

No Resource Packs, Behavior Packs, Add-ons, Minecraft assets, process injection, hooking, patching or anti-cheat bypass are permitted or introduced.
