# SparkVisuals Android and Bedrock compatibility review — 2026-12-15

## Verified repository state

- HUD proportional-position change: commit `2019372e930486b822e1233b0240f7a47a8a729f`.
- Android workflow run #47 for that exact SHA completed successfully.
- Artifact `SparkVisuals-0.2.0-debug` (ID 16748098774) is not expired; GitHub reports SHA-256 `c27c444039d62a8648019c529b83a311c1220592618cf2664c7c0f2694359afc`.
- This is the companion APK, not a standalone Bedrock client.

## Android overlay review

The current service uses the documented sequence: display context -> `createWindowContext(TYPE_APPLICATION_OVERLAY, null)` -> WindowManager from that context. Android documentation recommends this for non-activity windows and warns that a window context has display/configuration affinity. Keep the context rather than recreating it unnecessarily.

The current app targets SDK 35. Android 15 enforces edge-to-edge for target 35; main-activity layouts must handle insets. Overlay placement must not assume activity content bounds and display bounds are interchangeable. Device validation remains required for rotation, multi-window, and foldables.

References:
- https://developer.android.com/reference/android/content/Context#createWindowContext(int,android.os.Bundle)
- https://developer.android.com/about/versions/16/behavior-changes-16
- https://developer.android.com/develop/ui/compose/system/insets

## Bedrock protocol risk

Microsoft's official creator documentation explicitly says the Bedrock network protocol is not a supported end-user API and may change significantly between releases without backwards-compatibility guarantees. An unofficial implementation therefore needs pinned protocol snapshots, explicit version gates, regression fixtures, and fail-closed behavior on unknown fields/flags.

For protocol 2193, ResourcePacksInfo exposes required-pack, addon-pack, and scripts flags. A strict no-pack policy must refuse sessions that require or advertise disallowed content; it must not pretend to negotiate a compatible stack.

References:
- https://learn.microsoft.com/en-us/minecraft/creator/documents/moreinfosources?view=minecraft-bedrock-stable
- https://mojang.github.io/bedrock-protocol-docs/1.26.51/packets/resource-packs-info-packet/

## Architectural decision

No renderer or session dependency is added in this review. Keep the existing companion separate from any future clean-room standalone client. Next meaningful milestone remains an isolated original-geometry GLES proof, followed by a protocol-2193 test harness against a locally controlled server. Do not claim authenticated login, live world state, or pack-free interoperability until observed and tested.

## Explicit non-goals

No resource packs, behavior packs, add-ons, closed-process injection, protection bypass, or anti-cheat evasion.
