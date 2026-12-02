//! Bounded decoder for a single protocol-2193 network subchunk.
//!
//! The decoder accepts only hash-mode block network IDs. It preserves those
//! IDs as opaque signed integers; it does not resolve block names, models,
//! materials, transparency, collisions, or any Mojang palette/assets.
//!
//! The packed-word layout was cross-checked against the MIT-licensed Dragonfly
//! network decoder at commit 0f9a3a5736267db60bf46e92d408f81be1de9a64.
//! This implementation is independent and intentionally keeps raw IDs.

use crate::block_visuals::BlockNetworkIdMode;

pub const BLOCKS_PER_SUBCHUNK: usize = 16 * 16 * 16;
const MAX_PALETTE_ENTRIES: usize = BLOCKS_PER_SUBCHUNK;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    Truncated,
    UnsupportedBlockNetworkIdMode,
    UnsupportedSubChunkVersion(u8),
    InvalidLayerCount(u8),
    InheritedStorageWithoutPreviousLayer,
    NonNetworkStorage(u8),
    UnsupportedBitsPerIndex(u8),
    InvalidPaletteCount(i32),
    PaletteCountTooLarge { count: usize, bits: u8 },
    InvalidPaletteIndex { index: u32, palette_len: usize },
    VarIntOverflow,
    VarIntTooLong,
    TrailingBytes(usize),
}

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Truncated => write!(f, "truncated subchunk data"),
            Self::UnsupportedBlockNetworkIdMode => {
                write!(f, "sequential block palette IDs are not supported")
            }
            Self::UnsupportedSubChunkVersion(version) => {
                write!(f, "unsupported subchunk format version {version}")
            }
            Self::InvalidLayerCount(count) => {
                write!(f, "unsupported subchunk storage-layer count {count}")
            }
            Self::InheritedStorageWithoutPreviousLayer => {
                write!(f, "inherited storage marker is invalid for a block layer")
            }
            Self::NonNetworkStorage(header) => {
                write!(f, "storage header {header:#04x} is not network encoded")
            }
            Self::UnsupportedBitsPerIndex(bits) => {
                write!(f, "unsupported bits-per-index value {bits}")
            }
            Self::InvalidPaletteCount(count) => {
                write!(f, "invalid signed palette entry count {count}")
            }
            Self::PaletteCountTooLarge { count, bits } => {
                write!(f, "palette count {count} cannot be represented by {bits} bits")
            }
            Self::InvalidPaletteIndex { index, palette_len } => {
                write!(f, "palette index {index} is outside palette length {palette_len}")
            }
            Self::VarIntOverflow => write!(f, "32-bit varint overflow"),
            Self::VarIntTooLong => write!(f, "32-bit varint exceeds five bytes"),
            Self::TrailingBytes(count) => write!(f, "{count} trailing bytes after subchunk"),
        }
    }
}

impl std::error::Error for DecodeError {}

/// One decoded network subchunk. Each layer contains 4096 opaque signed
/// block-network IDs, flattened in X-Z-Y order (Y changes fastest).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkSubChunk {
    pub y_index: i8,
    pub layers: Vec<Vec<i32>>,
}

/// Decode one version-9 network subchunk from the front of `input`.
///
/// The remaining slice is advanced by exactly the bytes consumed, allowing a
/// caller to decode consecutive subchunks from a LevelChunk payload. Only the
/// hash-based ID mode advertised by StartGame is accepted. One or two storage
/// layers are supported; unknown extra layers are rejected rather than ignored.
pub fn decode_network_subchunk(
    input: &mut &[u8],
    mode: BlockNetworkIdMode,
) -> Result<NetworkSubChunk, DecodeError> {
    if mode != BlockNetworkIdMode::Hashed {
        return Err(DecodeError::UnsupportedBlockNetworkIdMode);
    }

    let version = read_u8(input)?;
    if version != 9 {
        return Err(DecodeError::UnsupportedSubChunkVersion(version));
    }

    let layer_count = read_u8(input)?;
    if !(1..=2).contains(&layer_count) {
        return Err(DecodeError::InvalidLayerCount(layer_count));
    }

    let y_index = read_u8(input)? as i8;
    let mut layers = Vec::with_capacity(layer_count as usize);
    for _ in 0..layer_count {
        layers.push(decode_network_storage(input)?);
    }

    Ok(NetworkSubChunk { y_index, layers })
}

/// Decode a single subchunk and require the input to contain no trailing data.
pub fn decode_network_subchunk_exact(
    bytes: &[u8],
    mode: BlockNetworkIdMode,
) -> Result<NetworkSubChunk, DecodeError> {
    let mut input = bytes;
    let subchunk = decode_network_subchunk(&mut input, mode)?;
    if !input.is_empty() {
        return Err(DecodeError::TrailingBytes(input.len()));
    }
    Ok(subchunk)
}

fn decode_network_storage(input: &mut &[u8]) -> Result<Vec<i32>, DecodeError> {
    let header = read_u8(input)?;
    if header == 0xff {
        return Err(DecodeError::InheritedStorageWithoutPreviousLayer);
    }
    if header & 1 == 0 {
        return Err(DecodeError::NonNetworkStorage(header));
    }

    let bits = header >> 1;
    if !matches!(bits, 0 | 1 | 2 | 3 | 4 | 5 | 6 | 8 | 16) {
        return Err(DecodeError::UnsupportedBitsPerIndex(bits));
    }

    if bits == 0 {
        // A uniform storage has no packed words and an implicit one-entry
        // palette. NetworkEncoding writes that sole value directly as VarInt32.
        let only_value = read_varint32(input)?;
        return Ok(vec![only_value; BLOCKS_PER_SUBCHUNK]);
    }

    let indices_per_word = 32 / bits as usize;
    let word_count = BLOCKS_PER_SUBCHUNK.div_ceil(indices_per_word);
    let mut words = Vec::with_capacity(word_count);
    for _ in 0..word_count {
        words.push(read_u32_le(input)?);
    }

    // Bedrock VarInt32 is ZigZag encoded. Runtime block-state hashes are signed.
    let signed_count = read_varint32(input)?;
    if signed_count <= 0 {
        return Err(DecodeError::InvalidPaletteCount(signed_count));
    }
    let palette_len = signed_count as usize;
    let max_for_width = 1usize << bits;
    if palette_len > MAX_PALETTE_ENTRIES || palette_len > max_for_width {
        return Err(DecodeError::PaletteCountTooLarge {
            count: palette_len,
            bits,
        });
    }

    let mut palette = Vec::with_capacity(palette_len);
    for _ in 0..palette_len {
        palette.push(read_varint32(input)?);
    }

    let mask = (1u32 << bits) - 1;
    let mut runtime_ids = Vec::with_capacity(BLOCKS_PER_SUBCHUNK);
    for block_index in 0..BLOCKS_PER_SUBCHUNK {
        let word_index = block_index / indices_per_word;
        let bit_offset = (block_index % indices_per_word) * bits as usize;
        let palette_index = (words[word_index] >> bit_offset) & mask;
        let palette_index_usize = palette_index as usize;
        let Some(&runtime_id) = palette.get(palette_index_usize) else {
            return Err(DecodeError::InvalidPaletteIndex {
                index: palette_index,
                palette_len,
            });
        };
        runtime_ids.push(runtime_id);
    }

    Ok(runtime_ids)
}

fn read_u8(input: &mut &[u8]) -> Result<u8, DecodeError> {
    let Some((&value, rest)) = input.split_first() else {
        return Err(DecodeError::Truncated);
    };
    *input = rest;
    Ok(value)
}

fn read_u32_le(input: &mut &[u8]) -> Result<u32, DecodeError> {
    if input.len() < 4 {
        return Err(DecodeError::Truncated);
    }
    let value = u32::from_le_bytes([input[0], input[1], input[2], input[3]]);
    *input = &input[4..];
    Ok(value)
}

fn read_varint32(input: &mut &[u8]) -> Result<i32, DecodeError> {
    let mut encoded = 0u32;
    for byte_index in 0..5 {
        let byte = read_u8(input)?;
        if byte_index == 4 && byte & 0xf0 != 0 {
            return Err(DecodeError::VarIntOverflow);
        }
        encoded |= ((byte & 0x7f) as u32) << (byte_index * 7);
        if byte & 0x80 == 0 {
            return Ok(((encoded >> 1) as i32) ^ (-((encoded & 1) as i32)));
        }
    }
    Err(DecodeError::VarIntTooLong)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block_visuals::HASHED_AIR_RUNTIME_ID;

    fn write_varint32(value: i32, out: &mut Vec<u8>) {
        let mut encoded = ((value as u32) << 1) ^ ((value >> 31) as u32);
        while encoded >= 0x80 {
            out.push((encoded as u8 & 0x7f) | 0x80);
            encoded >>= 7;
        }
        out.push(encoded as u8);
    }

    fn write_storage(bits: u8, palette: &[i32], indices: &[u16], out: &mut Vec<u8>) {
        out.push((bits << 1) | 1);
        if bits == 0 {
            write_varint32(palette[0], out);
            return;
        }

        let indices_per_word = 32 / bits as usize;
        let word_count = BLOCKS_PER_SUBCHUNK.div_ceil(indices_per_word);
        let mask = (1u32 << bits) - 1;
        let mut words = vec![0u32; word_count];
        for (block_index, &palette_index) in indices.iter().enumerate() {
            let word_index = block_index / indices_per_word;
            let bit_offset = (block_index % indices_per_word) * bits as usize;
            words[word_index] |= ((palette_index as u32) & mask) << bit_offset;
        }
        for word in words {
            out.extend_from_slice(&word.to_le_bytes());
        }
        write_varint32(palette.len() as i32, out);
        for &runtime_id in palette {
            write_varint32(runtime_id, out);
        }
    }

    fn one_layer_subchunk(bits: u8, palette: &[i32], indices: &[u16]) -> Vec<u8> {
        let mut bytes = vec![9, 1, 0];
        write_storage(bits, palette, indices, &mut bytes);
        bytes
    }

    #[test]
    fn decodes_uniform_negative_hashed_air_id() {
        let bytes = one_layer_subchunk(0, &[HASHED_AIR_RUNTIME_ID], &[]);
        let decoded = decode_network_subchunk_exact(&bytes, BlockNetworkIdMode::Hashed).unwrap();
        assert_eq!(decoded.y_index, 0);
        assert_eq!(decoded.layers.len(), 1);
        assert_eq!(decoded.layers[0].len(), BLOCKS_PER_SUBCHUNK);
        assert!(decoded.layers[0].iter().all(|&id| id == HASHED_AIR_RUNTIME_ID));
    }

    #[test]
    fn decodes_signed_palette_entries_and_low_bit_order() {
        let mut indices = vec![0u16; BLOCKS_PER_SUBCHUNK];
        indices[0] = 1;
        indices[31] = 1;
        indices[32] = 0;
        let bytes = one_layer_subchunk(1, &[HASHED_AIR_RUNTIME_ID, -123_456], &indices);
        let decoded = decode_network_subchunk_exact(&bytes, BlockNetworkIdMode::Hashed).unwrap();
        assert_eq!(decoded.layers[0][0], -123_456);
        assert_eq!(decoded.layers[0][31], -123_456);
        assert_eq!(decoded.layers[0][32], HASHED_AIR_RUNTIME_ID);
    }

    #[test]
    fn decodes_padded_three_bit_words_without_crossing_word_boundaries() {
        let mut indices = vec![0u16; BLOCKS_PER_SUBCHUNK];
        indices[9] = 1;
        indices[10] = 2;
        indices[BLOCKS_PER_SUBCHUNK - 1] = 1;
        let bytes = one_layer_subchunk(3, &[10, 20, 30], &indices);
        let decoded = decode_network_subchunk_exact(&bytes, BlockNetworkIdMode::Hashed).unwrap();
        assert_eq!(decoded.layers[0][9], 20);
        assert_eq!(decoded.layers[0][10], 30);
        assert_eq!(decoded.layers[0][BLOCKS_PER_SUBCHUNK - 1], 20);
    }

    #[test]
    fn decodes_every_supported_bit_width_including_padded_tails() {
        for bits in [1u8, 2, 3, 4, 5, 6, 8, 16] {
            let indices_per_word = 32 / bits as usize;
            let mut indices = vec![0u16; BLOCKS_PER_SUBCHUNK];
            indices[0] = 1;
            indices[indices_per_word - 1] = 1;
            indices[indices_per_word] = 0;
            indices[BLOCKS_PER_SUBCHUNK - 1] = 1;

            let bytes = one_layer_subchunk(bits, &[HASHED_AIR_RUNTIME_ID, -901], &indices);
            let decoded =
                decode_network_subchunk_exact(&bytes, BlockNetworkIdMode::Hashed).unwrap();
            assert_eq!(decoded.layers[0][0], -901, "bits={bits}");
            assert_eq!(decoded.layers[0][indices_per_word - 1], -901, "bits={bits}");
            assert_eq!(decoded.layers[0][indices_per_word], HASHED_AIR_RUNTIME_ID, "bits={bits}");
            assert_eq!(decoded.layers[0][BLOCKS_PER_SUBCHUNK - 1], -901, "bits={bits}");
        }
    }

    #[test]
    fn decodes_two_layers_and_preserves_signed_subchunk_y() {
        let mut bytes = vec![9, 2, (-4i8) as u8];
        write_storage(0, &[HASHED_AIR_RUNTIME_ID], &[], &mut bytes);
        write_storage(0, &[-77], &[], &mut bytes);
        let decoded = decode_network_subchunk_exact(&bytes, BlockNetworkIdMode::Hashed).unwrap();
        assert_eq!(decoded.y_index, -4);
        assert_eq!(decoded.layers.len(), 2);
        assert_eq!(decoded.layers[0][0], HASHED_AIR_RUNTIME_ID);
        assert_eq!(decoded.layers[1][4095], -77);
    }

    #[test]
    fn sequential_palette_mode_is_refused_without_consuming_input() {
        let bytes = one_layer_subchunk(0, &[HASHED_AIR_RUNTIME_ID], &[]);
        let mut remaining = bytes.as_slice();
        assert_eq!(
            decode_network_subchunk(&mut remaining, BlockNetworkIdMode::SequentialPalette),
            Err(DecodeError::UnsupportedBlockNetworkIdMode)
        );
        assert_eq!(remaining, bytes.as_slice());
    }

    #[test]
    fn rejects_invalid_palette_index() {
        let mut indices = vec![0u16; BLOCKS_PER_SUBCHUNK];
        indices[0] = 1;
        let bytes = one_layer_subchunk(1, &[42], &indices);
        assert!(matches!(
            decode_network_subchunk_exact(&bytes, BlockNetworkIdMode::Hashed),
            Err(DecodeError::InvalidPaletteIndex { index: 1, palette_len: 1 })
        ));
    }

    #[test]
    fn rejects_disk_encoding_and_unsupported_widths() {
        assert_eq!(
            decode_network_subchunk_exact(&[9, 1, 0, 0], BlockNetworkIdMode::Hashed),
            Err(DecodeError::NonNetworkStorage(0))
        );
        assert_eq!(
            decode_network_subchunk_exact(&[9, 1, 0, 15], BlockNetworkIdMode::Hashed),
            Err(DecodeError::UnsupportedBitsPerIndex(7))
        );
    }

    #[test]
    fn rejects_inherited_palette_marker_for_block_layers() {
        assert_eq!(
            decode_network_subchunk_exact(&[9, 1, 0, 0xff], BlockNetworkIdMode::Hashed),
            Err(DecodeError::InheritedStorageWithoutPreviousLayer)
        );
    }

    #[test]
    fn rejects_truncated_words_and_invalid_subchunk_headers() {
        assert_eq!(
            decode_network_subchunk_exact(&[9, 1, 0, 3], BlockNetworkIdMode::Hashed),
            Err(DecodeError::Truncated)
        );
        assert_eq!(
            decode_network_subchunk_exact(&[8, 1, 0], BlockNetworkIdMode::Hashed),
            Err(DecodeError::UnsupportedSubChunkVersion(8))
        );
        assert_eq!(
            decode_network_subchunk_exact(&[9, 3, 0], BlockNetworkIdMode::Hashed),
            Err(DecodeError::InvalidLayerCount(3))
        );
    }

    #[test]
    fn rejects_overflowing_signed_varint() {
        assert_eq!(
            decode_network_subchunk_exact(&[9, 1, 0, 1, 0x80, 0x80, 0x80, 0x80, 0x10], BlockNetworkIdMode::Hashed),
            Err(DecodeError::VarIntOverflow)
        );
    }

    #[test]
    fn streaming_decoder_leaves_next_subchunk_untouched() {
        let first = one_layer_subchunk(0, &[11], &[]);
        let second = one_layer_subchunk(0, &[22], &[]);
        let mut bytes = first.clone();
        bytes.extend_from_slice(&second);
        let mut remaining = bytes.as_slice();
        let a = decode_network_subchunk(&mut remaining, BlockNetworkIdMode::Hashed).unwrap();
        let b = decode_network_subchunk(&mut remaining, BlockNetworkIdMode::Hashed).unwrap();
        assert_eq!(a.layers[0][0], 11);
        assert_eq!(b.layers[0][0], 22);
        assert!(remaining.is_empty());
    }

    #[test]
    fn exact_decoder_rejects_trailing_bytes() {
        let mut bytes = one_layer_subchunk(0, &[1], &[]);
        bytes.push(0xaa);
        assert_eq!(
            decode_network_subchunk_exact(&bytes, BlockNetworkIdMode::Hashed),
            Err(DecodeError::TrailingBytes(1))
        );
    }
}
