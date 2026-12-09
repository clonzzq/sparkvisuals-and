# Android renderer ADR — Compose shell + GLSurfaceView proof (2026-12-09)

Status: proposed, not implemented.

## Decision

For the first asset-free Android renderer proof, use a conventional Android Activity with a `GLSurfaceView` and OpenGL ES 2.0 renderer. Keep Kotlin UI and lifecycle ownership in Android; keep packet parsing/world data in the Rust core behind a narrow JNI boundary only after the renderer proof exists.

Jetpack Compose may be used for menus/settings around the surface through `AndroidView`, but do not make Compose the render loop and do not assume arbitrary compositing over a `SurfaceView` is free of ordering/lifecycle constraints. Start with a dedicated full-screen render screen and explicit controls, then test overlays on real devices.

## Why this first

- Android's official `GLSurfaceView` manages EGL/surface and a dedicated rendering thread.
- It exposes `queueEvent` for serialized renderer-thread work and `requestRender` for demand-driven frames.
- `RENDERMODE_WHEN_DIRTY` avoids a continuous redraw for a static diagnostic scene; switch to continuous only when camera/world animation requires it.
- Activity lifecycle must call `onPause()` / `onResume()`; context loss must recreate GPU resources from CPU-side procedural mesh data.
- This is a smaller proof than adopting Filament or a Vulkan framework before there is a real chunk/session pipeline.

## Proposed boundaries

- `Android UI`: Activity, Compose settings/navigation, touch input and accessibility.
- `RenderSurface`: GLSurfaceView subclass; owns surface lifecycle, not world/network state.
- `Renderer`: GLES calls only on GL thread; consumes immutable render snapshots.
- `WorldModel`: Rust/core decoded opaque hash IDs and bounded chunk structures; no GPU handles.
- `JNI`: later, narrow typed buffers/snapshot API; no callbacks into the official Minecraft process.
- `DiagnosticMesher`: creates original procedural cubes/colors only for known air/non-air diagnostic classification. It must not infer vanilla block names, geometry, transparency or textures from opaque hashes.

## No-pack / no-addon invariant

This renderer must not load, request, cache, parse, compile or apply Minecraft Resource Packs, Behavior Packs, Add-ons, vanilla texture atlases, or extracted game assets. A diagnostic color is explicitly not a faithful material mapping. If server pack negotiation is required or non-empty, the standalone session must fail closed rather than acknowledge/apply it.

## Filament alternative

Google Filament is Apache-2.0 and has Android artifacts; release v1.81.1 was published 2026-12-04. It remains a later option if measured requirements justify its engine/material complexity. Filament's own Android viewer/assets pipeline is not adopted; only the library could be evaluated for original, procedurally generated meshes/materials. No dependency is added in this ADR.

## Acceptance checklist for a future implementation PR

1. A new standalone Android Activity/screen opens a GLES surface without launching or hooking Minecraft.
2. Draws an original, deterministic test cube/ground grid; no game assets or packs.
3. GL calls stay on renderer thread; lifecycle pause/resume and context recreation tested.
4. Input updates camera state through thread-safe queue; no network calls on UI/GL thread.
5. Static scene uses on-demand rendering and reports frame/render errors.
6. Gradle assembleDebug + unit tests + device/emulator smoke test pass; record device/API/GPU.
7. No claim of Bedrock compatibility until a verified protocol-2193 no-pack session supplies actual decoded data.

## Verified references (checked 2026-12-09)

- Android GLSurfaceView API: https://developer.android.com/reference/android/opengl/GLSurfaceView
- Android SurfaceView/GLSurfaceView architecture: https://source.android.com/docs/core/graphics/arch-sv-glsv
- Compose/View interoperability: https://developer.android.com/develop/ui/compose/migrate/interoperability-apis/compose-in-views
- Filament releases (v1.81.1 published 2026-12-04): https://github.com/google/filament/releases
- Filament repository/license: https://github.com/google/filament

## Non-claims

This ADR is not implementation, build, renderer, server join, or APK evidence. At this point SparkVisuals has no standalone client APK, live authenticated session, complete chunk assembly, or integrated renderer.
