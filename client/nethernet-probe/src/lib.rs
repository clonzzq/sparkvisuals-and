//! Compile-time compatibility probe only; this is not a playable client.
//!
//! The probe checks that bedrock-rs exposes protocol 2193 and that its
//! NetherNet transport can be wrapped by the versioned packet connection.
//! It deliberately performs no network I/O and does not implement login.

pub mod no_packs;

use bedrock::network::tokio::transport::{NetherNetConnection, TransportLayerConnection};
use bedrock::network::tokio::Connection;
use bedrock::protocol::{ProtoVersion, V2193};

pub const TARGET_PROTOCOL: i32 = V2193::PROTOCOL_VERSION as i32;

/// Type-level adapter between the upstream NetherNet transport and Bedrock
/// 1.26.50-family packet codec. The caller still owns login and session flow.
pub fn wrap_nethernet_transport(transport: NetherNetConnection) -> Connection<V2193> {
    Connection::from_transport_conn(TransportLayerConnection::NetherNet(transport))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_packet_codec_is_protocol_2193() {
        assert_eq!(TARGET_PROTOCOL, 2193);
    }

    #[test]
    fn nethernet_transport_can_be_wrapped_by_the_2193_connection_type() {
        let _: fn(NetherNetConnection) -> Connection<V2193> = wrap_nethernet_transport;
    }
}
