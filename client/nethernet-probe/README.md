# NetherNet / Bedrock 2193 compile probe

This isolated crate checks a candidate composition:

- `bedrock-rs` packet/network toolkit pinned to commit `30c930c6392a8515072c673b59e95184dcf89f1b` (Apache-2.0);
- its `NetherNetConnection` transport adapter;
- the generated `V2193` packet type for the 1.26.50 protocol family;
- a pure, explicit no-packs policy that creates only the versioned Cancel/empty-stack responses.

The inspected bedrock-rs manifest follows the `main` branches of its transitive NetherNet and RakNet workspaces. Their audited heads are recorded in the report, but this probe does not yet commit a generated Cargo.lock; full transitive reproducibility is still a follow-up.

Only `network-nethernet-tokio` and `protocol-v2193` are enabled. The optional `addon`, `addon-std`, `form`, and `level` features are not enabled. No Resource Pack, Behavior Pack, Creator Add-on, Mojang asset, or separate module is included or loaded.

## No-packs policy

`src/no_packs.rs` contains policy helpers only; they are not yet wired into a live session:

- Always construct a protocol-2193 `ResourcePackClientResponsePacket::Cancel`; never request or download pack bytes.
- If the server marks packs required, or advertises add-on/script packs, cancel and disconnect.
- A stack is acknowledged only when it is empty and no texture/editor packs are required; any stack entry is rejected.
- The only positive response is `ResourcePackStackFinished` for an empty stack.

The Mojang protocol reference for 1.26.50 identifies protocol 2193 and the `Cancel` response. The enum value changes in 1.26.60/protocol 2225, so the code uses the versioned bedrock-rs type rather than a hard-coded numeric value.

## What this proves

The tests are compile/type-surface and pure-policy tests. They do **not** connect to a server, authenticate a player, complete Bedrock Login, receive a world, render chunks, or build an Android APK. CI for this change is pending.

## Authentication and transport caveats

The inspected upstream `NetherNetConnection::connect_http` helper creates a self-signed `ServerIdentity` and hardcodes an `http://` signaling URL. That is not a Microsoft-issued Minecraft `GameServerToken`. Mojang's current NetherNet partner guide says the client offer's authenticated-player assertion contains a Minecraft-auth-service-issued `GameServerToken`; a server may allow unauthenticated scenarios by policy, but this helper is not proof of Xbox-authenticated online-mode support. Do not use it as a production sign-in path or against third-party servers.

## Build checks

- Host: `cargo test --manifest-path client/nethernet-probe/Cargo.toml`
- Android ARM64 compile-only: `cargo check --manifest-path client/nethernet-probe/Cargo.toml --target aarch64-linux-android`

An Android `cargo check` is not an APK, an Activity integration, a device test, or a playable client.
