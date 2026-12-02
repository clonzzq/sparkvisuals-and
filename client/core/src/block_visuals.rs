//! Asset-free fallback classification for hash-based Bedrock block network IDs.
//!
//! This is deliberately not a vanilla block registry or a renderer. It can
//! identify air and assign deterministic diagnostic colours to other hashed
//! IDs, allowing a future procedural cube renderer without bundling game art.
//! Sequential palette IDs are refused because they require a matching palette.

/// Bedrock's StartGame flag selects whether subchunk palette entries are
/// hashed block-state IDs or indices into the client's vanilla block palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockNetworkIdMode {
    Hashed,
    SequentialPalette,
}

/// Minimal no-asset appearance understood by the first renderer milestone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockVisual {
    Air,
    /// An original, deterministic diagnostic colour; not a vanilla texture.
    OpaqueCube { rgb: [u8; 3] },
}

/// Hash-mode network ID for the stateless minecraft:air block state.
///
/// Cross-checked against the published Bedrock FNV-1a block-state hash
/// implementation/test vector in Chorus (Apache-2.0), commit
/// 3e92ba1dd2529cd432ee2edf65f96318448d7b5c.
pub const HASHED_AIR_RUNTIME_ID: i32 = -604_749_536;

/// Resolve only the subset that can be rendered without a vanilla palette.
///
/// None means the negotiated ID mode needs a registry we intentionally do
/// not bundle. The caller must not guess sequential IDs or silently draw air.
pub fn resolve_block_visual(
    runtime_id: i32,
    mode: BlockNetworkIdMode,
) -> Option<BlockVisual> {
    match mode {
        BlockNetworkIdMode::Hashed if runtime_id == HASHED_AIR_RUNTIME_ID => {
            Some(BlockVisual::Air)
        }
        BlockNetworkIdMode::Hashed => Some(BlockVisual::OpaqueCube {
            rgb: procedural_debug_colour(runtime_id),
        }),
        BlockNetworkIdMode::SequentialPalette => None,
    }
}

/// Produce a stable, original debug colour from a network ID.
///
/// The output is intentionally a flat colour only. It does not claim to
/// represent the block's vanilla material, transparency, shape or texture.
pub fn procedural_debug_colour(runtime_id: i32) -> [u8; 3] {
    let mut value = (runtime_id as u32).wrapping_add(0x9E37_79B9);
    value ^= value >> 16;
    value = value.wrapping_mul(0x7FEB_352D);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846C_A68B);
    value ^= value >> 16;

    [
        64 + ((value >> 16) & 0x7f) as u8,
        64 + ((value >> 8) & 0x7f) as u8,
        64 + (value & 0x7f) as u8,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashed_air_is_transparent() {
        assert_eq!(
            resolve_block_visual(HASHED_AIR_RUNTIME_ID, BlockNetworkIdMode::Hashed),
            Some(BlockVisual::Air)
        );
    }

    #[test]
    fn other_hashed_ids_get_diagnostic_cubes() {
        let visual = resolve_block_visual(123_456, BlockNetworkIdMode::Hashed);
        assert!(matches!(visual, Some(BlockVisual::OpaqueCube { .. })));
    }

    #[test]
    fn sequential_palette_mode_is_not_guessed() {
        assert_eq!(
            resolve_block_visual(0, BlockNetworkIdMode::SequentialPalette),
            None
        );
        assert_eq!(
            resolve_block_visual(1, BlockNetworkIdMode::SequentialPalette),
            None
        );
    }

    #[test]
    fn procedural_colour_is_deterministic_and_bounded() {
        let first = procedural_debug_colour(-123_456_789);
        assert_eq!(first, procedural_debug_colour(-123_456_789));
        assert!(first.into_iter().all(|channel| (64..=191).contains(&channel)));
    }

    #[test]
    fn different_sample_ids_have_different_diagnostic_colours() {
        assert_ne!(procedural_debug_colour(1), procedural_debug_colour(2));
        assert_ne!(procedural_debug_colour(2), procedural_debug_colour(3));
    }
}
