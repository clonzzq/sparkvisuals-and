# NetherNet + bedrock-rs client transport audit — 2026-12-02

## Executive result

A materially better candidate path is now verified at source/API level: combine the Apache-2.0 `bedrock-rs` protocol/network toolkit (including generated protocol 2193 and a public NetherNet transport adapter) with a native Rust/Bevy Android shell. This is a transport/protocol building-block composition, not a finished game client.

A compile-only probe was added under `client/nethernet-probe/`. It pins the bedrock-rs source commit; the upstream manifest follows `main` for its transitive NetherNet/RakNet crates, whose resolved commits are recorded below. The probe enables only `network-nethernet-tokio` and `protocol-v2193`, and deliberately does not enable `addon`, `addon-std`, `form`, or `level`. It performs no network I/O and contains no game assets.

## Sources and verified facts

### bedrock-rs

- Repository: https://github.com/bedrock-crustaceans/bedrock-rs
- Inspected main commit: `30c930c6392a8515072c673b59e95184dcf89f1b` (2026-11-30).
- Repository license: Apache-2.0.
- `bedrock/Cargo.toml` exposes `protocol-v2193`, `network-nethernet`, and `network-nethernet-tokio` features. The probe opts into only `network-nethernet-tokio` and `protocol-v2193`; the optional add-on features are not enabled.
- `crates/network/versions/v2193` contains generated packet definitions and the `V2193` protocol type.
- `crates/network/network/src/tokio/transport/nethernet.rs` exposes `NetherNetConnection` with `connect_http`, `query_http`, `send`, and `recv`.
- `crates/network/network/src/tokio/transport/connection.rs` exposes `TransportLayerConnection::NetherNet`.
- `crates/network/network/src/tokio/connection/mod.rs` provides a generic packet `Connection<V>` that can wrap that transport and handles batching, compression, encryption, and packet decoding.
- `crates/network/network/src/login/client.rs` provides `ClientIdentity::offline` and `ClientIdentity::online`; the online helper requires a pre-existing `AuthData`. The inspected auth crate includes OIDC/JWKS token verification, but no complete interactive Microsoft/Xbox sign-in flow was identified in this audit.
- Upstream example `bedrock/examples/client.rs` demonstrates the RakNet client path, not a complete NetherNet + online-auth client. Do not infer more than the inspected APIs prove.

### NetherNet library / Bevy option

- Repository: https://github.com/bedrock-crustaceans/nethernet
- License: Apache-2.0.
- Inspected main commit: `ed552b0b60dc6f8d54e0d7d42a9c66a9b9bdfb99` (2026-11-07).
- Workspace crates: `nethernet` (Sans-I/O), `nethernet-tokio`, and `bevy-nethernet`.
- `bevy-nethernet` exposes both `NetherClientPlugin` and `NetherHttpClientPlugin`. `NetherHttpClient` supports server-data query, connect, send/receive, and Bevy `PreUpdate` polling. Its HTTP client has an optional `tls` feature and TLS configuration hook; Android compilation and platform certificate verification have not been tested.
- The Bevy adapter uses `std::net::UdpSocket`, `socket2`, `if-addrs`, and a worker thread. These are plausible Android dependencies, not proof of an Android build.
- The Tokio transport adapter in bedrock-rs is easier to type-compose with its generic packet `Connection<V2193>`, while the Bevy plugin may fit a future Bevy game loop more directly. Neither has been integrated into the SparkVisuals app.

### Mojang NetherNet identity requirement

Current official guide: https://mojang.github.io/bedrock-protocol-docs/guides/nether-net-onboarding-guide/

The guide distinguishes:
- the client offer assertion, which contains a Minecraft-auth-service-issued `GameServerToken` and a signed fingerprint binding (sections 5.1, lines 203–238);
- the server answer assertion, which carries the server/operator identity and is verified by the client (section 5.2, lines 307–317);
- servers may allow unauthenticated scenarios by policy, but this is not equivalent to a normal authenticated online-mode join.

The inspected bedrock-rs `NetherNetConnection::connect_http` helper creates a self-signed `ServerIdentity` and hardcodes an `http://` URL. It does not supply the Minecraft-auth-service `GameServerToken` required for an authenticated player assertion, and it is not an acceptable production sign-in path. It may be useful only as a limited test transport against a self-owned server that explicitly permits unauthenticated connections. Do not use it against third-party servers or describe it as Xbox-authenticated.

## SparkVisuals probe added

Files:
- `client/nethernet-probe/Cargo.toml`
- `client/nethernet-probe/src/lib.rs`
- `client/nethernet-probe/README.md`
- `.github/workflows/nethernet-probe.yml`

The probe:
1. Pins bedrock-rs commit `30c930c`.
2. Audits the current transitive NetherNet commit `ed552b0` and RakNet commit `9bd968e`; bedrock-rs itself references those dependencies by `main` branch, so the probe does not yet freeze their resolved revisions in a committed Cargo.lock.
3. Enables only the protocol/network features needed for the type-level adapter.
4. Asserts the selected protocol constant is 2193.
5. Type-checks wrapping `NetherNetConnection` in `Connection<V2193>`.
6. Adds host `cargo test` and Android ARM64 `cargo check` CI jobs.

This is deliberately compile-only. It does not open a socket, perform Login, request a world, decode chunks, render, or build an APK. Host tests passed (2/2) and Android ARM64 `cargo check` passed in GitHub Actions run [#49](https://github.com/clonzzq/sparkvisuals-and/actions/runs/46877367747). The transitive git revisions resolved in that run to NetherNet `ed552b0b` and RakNet `9bd968ed`; a committed Cargo.lock remains a reproducibility follow-up.

## No-pack / no-addon / no-process-modification audit

- No Resource Pack, Behavior Pack, Creator Add-on, Mojang asset, mod package, or process modification is added by the probe.
- `bedrock-rs` has optional add-on crates in its repository, but the probe does not enable or compile the `addon` / `addon-std` features.
- No injection, hooks, memory access, packet rewriting, session mimicry, anti-cheat bypass, or official Minecraft process modification is used.
- A standalone client still needs its own original procedural renderer and touch UI; no renderer exists yet.

## Remaining blockers

1. **Authentication:** no verified supported Microsoft/Xbox client sign-in flow is integrated. The current upstream helper's self-signed identity is not a GameServerToken.
2. **Secure signaling / trust:** the wrapper's `connect_http` is HTTP-only; a production path needs HTTPS/TLS and proper server-identity verification/TOFU.
3. **Runtime compatibility:** host and Android ARM64 compile CI passed. This proves dependency/API compilation only, not runtime network behavior.
4. **Exact version:** protocol 2193 is the target family; the exact Bedrock 1.26.50.4 hotfix and server/client negotiation remain unverified.
5. **Game session:** no real Login, spawn, chunk/subchunk, block-state, player movement, or disconnect lifecycle test.
6. **Rendering:** no original-asset procedural atlas, Bevy renderer, Android surface lifecycle, or touch controls.
7. **No server/device proof:** no self-owned BDS 1.26.50.4 test or physical Android test has been performed.

## Next gate

- Host and Android ARM64 compile CI now pass for the selected bedrock-rs/NetherNet adapter. Treat this only as compile compatibility, not a runtime Android network test.
- Then design a test-only connection path for a self-owned, explicitly unauthenticated LAN server with packs disabled; do not broaden to public servers until a legitimate supported Microsoft sign-in flow and HTTPS identity verification are implemented.
- Only after a real Login + initial world/chunk exchange on protocol 2193 should a procedural, original-asset Bevy renderer be started.
