# NetherNet / Bedrock 2193 compile probe

This isolated crate checks a candidate composition:

- `bedrock-rs` packet/network toolkit pinned to commit `30c930c6392a8515072c673b59e95184dcf89f1b` (Apache-2.0);
- its `NetherNetConnection` transport adapter;
- the generated `V2193` packet type for the stable 1.26.50 protocol family.

The inspected bedrock-rs manifest follows the `main` branches of its transitive NetherNet and RakNet workspaces. Their audited heads are recorded in the report, but this probe does not yet commit a generated Cargo.lock; full transitive reproducibility is still a follow-up.

Only `network-nethernet-tokio` and `protocol-v2193` are enabled. The optional `addon`, `addon-std`, `form`, and `level` features are not enabled. No Resource Pack, Behavior Pack, Creator Add-on, Mojang asset, or separate module is included or loaded.

## What this proves

The tests are compile/type-surface checks: the upstream crate exposes protocol 2193 and a NetherNet transport type that can be wrapped by its versioned packet connection. They do **not** connect to a server, authenticate a player, complete Bedrock Login, receive a world, render chunks, or build an Android APK. Host tests (2/2) and Android ARM64 `cargo check` passed in [GitHub Actions run #49](https://github.com/clonzzq/sparkvisuals-and/actions/runs/46877367747).

## Authentication and transport caveats

The inspected upstream `NetherNetConnection::connect_http` helper creates a self-signed `ServerIdentity` and hardcodes an `http://` signaling URL. That is not a Microsoft-issued Minecraft `GameServerToken`. Mojang's current NetherNet partner guide says the client offer's authenticated-player assertion contains a Minecraft-auth-service-issued `GameServerToken`; a server may allow unauthenticated scenarios by policy, but this helper is not proof of Xbox-authenticated online-mode support. Do not use it as a production sign-in path or against third-party servers.

The next gate is a safe, self-owned test server configured for an explicitly unauthenticated LAN test, followed by a separate audit/design for a supported Microsoft sign-in flow and HTTPS signaling. No credentials are embedded or collected by this probe.

## Build checks

- Host: `cargo test --manifest-path client/nethernet-probe/Cargo.toml`
- Android ARM64 compile-only: `cargo check --manifest-path client/nethernet-probe/Cargo.toml --target aarch64-linux-android`

An Android `cargo check` is not an APK, an Activity integration, a device test, or a playable client.
