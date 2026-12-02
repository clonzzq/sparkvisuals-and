//! Explicit policy for a standalone client that refuses every server pack.
//!
//! This module only constructs protocol responses and decisions. It never
//! downloads, stores, parses, or applies pack data, and it is not wired into a
//! live login/session loop yet.

use bedrock::protocol::codec::ProtoCodec;
use bedrock::protocol::{ProtoVersionPackets, V2193};

type ResourcePackResponse = <V2193 as ProtoVersionPackets>::ResourcePackClientResponsePacket;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PackOfferDecision {
    /// Send Cancel and continue only if the server accepts a pack-free join.
    CancelAndContinue,
    /// Send Cancel, then close; a required pack/add-on/script is incompatible.
    CancelAndDisconnect,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PackStackDecision {
    /// The stack is empty and no pack/editor content is required.
    AcknowledgeEmptyStack,
    /// Do not apply any stack entry; close the session.
    DisconnectNonEmptyStack,
}

/// Decide what to do with ResourcePacksInfo fields before any download request.
///
/// The client always sends Cancel. A required pack, add-on pack, or script pack
/// means the server cannot be joined under SparkVisuals' no-pack policy.
pub fn decide_pack_offer(
    resource_pack_required: bool,
    has_addon_packs: bool,
    has_scripts: bool,
) -> PackOfferDecision {
    if resource_pack_required || has_addon_packs || has_scripts {
        PackOfferDecision::CancelAndDisconnect
    } else {
        PackOfferDecision::CancelAndContinue
    }
}

/// Only acknowledge a completely empty ResourcePackStack.
///
/// `entry_count` is the stack's pack-entry count. Texture-required or editor
/// packs are rejected even if the entry list is unexpectedly empty.
pub fn decide_pack_stack(
    texture_pack_required: bool,
    entry_count: usize,
    include_editor_packs: bool,
) -> PackStackDecision {
    if texture_pack_required || entry_count != 0 || include_editor_packs {
        PackStackDecision::DisconnectNonEmptyStack
    } else {
        PackStackDecision::AcknowledgeEmptyStack
    }
}

/// Versioned protocol-2193 Cancel response. No pack identifiers or payloads
/// are included.
pub fn cancel_all_packs_packet() -> V2193 {
    V2193::ResourcePackClientResponsePacket(Box::new(
        ResourcePackResponse::Cancel,
    ))
}

/// Acknowledge only an empty pack stack; callers must first check
/// `decide_pack_stack` and disconnect on every non-empty/required stack.
pub fn empty_stack_finished_packet() -> V2193 {
    V2193::ResourcePackClientResponsePacket(Box::new(
        ResourcePackResponse::ResourcePackStackFinished,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_2193_cancel_payload_contains_no_pack_ids() {
        let mut bytes = Vec::new();
        ResourcePackResponse::Cancel
            .serialize(&mut bytes)
            .unwrap();

        assert_eq!(bytes, [0, 6, b'c', b'a', b'n', b'c', b'e', b'l']);
    }

    #[test]
    fn cancel_response_is_a_v2193_packet() {
        assert!(matches!(
            cancel_all_packs_packet(),
            V2193::ResourcePackClientResponsePacket(_)
        ));
    }

    #[test]
    fn optional_pack_offer_is_cancelled_without_downloading() {
        assert_eq!(
            decide_pack_offer(false, false, false),
            PackOfferDecision::CancelAndContinue
        );
    }

    #[test]
    fn required_pack_addon_or_script_offer_is_cancelled_and_disconnected() {
        assert_eq!(
            decide_pack_offer(true, false, false),
            PackOfferDecision::CancelAndDisconnect
        );
        assert_eq!(
            decide_pack_offer(false, true, false),
            PackOfferDecision::CancelAndDisconnect
        );
        assert_eq!(
            decide_pack_offer(false, false, true),
            PackOfferDecision::CancelAndDisconnect
        );
    }

    #[test]
    fn only_a_completely_empty_stack_is_acknowledged() {
        assert_eq!(
            decide_pack_stack(false, 0, false),
            PackStackDecision::AcknowledgeEmptyStack
        );
        assert_eq!(
            decide_pack_stack(false, 1, false),
            PackStackDecision::DisconnectNonEmptyStack
        );
        assert_eq!(
            decide_pack_stack(true, 0, false),
            PackStackDecision::DisconnectNonEmptyStack
        );
        assert_eq!(
            decide_pack_stack(false, 0, true),
            PackStackDecision::DisconnectNonEmptyStack
        );
    }

    #[test]
    fn empty_stack_acknowledgement_is_versioned() {
        assert!(matches!(
            empty_stack_finished_packet(),
            V2193::ResourcePackClientResponsePacket(_)
        ));
    }
}
