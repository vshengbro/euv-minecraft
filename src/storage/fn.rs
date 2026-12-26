use super::*;

/// Computes the standard IEEE 802.3 CRC32 checksum over `bytes`.
///
/// # Arguments
///
/// - `&[u8]` - Input byte slice to checksum.
///
/// # Returns
///
/// - `u32` - Computed IEEE CRC32 checksum.
pub(crate) fn crc32_ieee(bytes: &[u8]) -> u32 {
    let mut crc: u32 = u32::MAX;
    for &byte in bytes {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask: u32 = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (CRC32_IEEE_POLY & mask);
        }
    }
    !crc
}

/// Appends an unsigned 32-bit integer in base 10 to `out` without temporary allocations.
///
/// # Arguments
///
/// - `&mut String` - Destination string buffer.
/// - `u32` - Unsigned integer to format.
pub(crate) fn push_u32_dec(out: &mut String, mut val: u32) {
    if val == 0 {
        out.push(HEX_CHARS[0]);
        return;
    }
    let mut digits: [char; 10] = [HEX_CHARS[0]; 10];
    let mut len: usize = 0;
    while val > 0 {
        let d: usize = (val % 10) as usize;
        digits[len] = HEX_CHARS[d];
        len += 1;
        val /= 10;
    }
    while len > 0 {
        len -= 1;
        out.push(digits[len]);
    }
}

/// Appends an unsigned 64-bit integer in base 10 to `out` without temporary allocations.
///
/// # Arguments
///
/// - `&mut String` - Destination string buffer.
/// - `u64` - Unsigned integer to format.
pub(crate) fn push_u64_dec(out: &mut String, mut val: u64) {
    if val == 0 {
        out.push(HEX_CHARS[0]);
        return;
    }
    let mut digits: [char; 20] = [HEX_CHARS[0]; 20];
    let mut len: usize = 0;
    while val > 0 {
        let d: usize = (val % 10) as usize;
        digits[len] = HEX_CHARS[d];
        len += 1;
        val /= 10;
    }
    while len > 0 {
        len -= 1;
        out.push(digits[len]);
    }
}

/// Appends a signed 32-bit integer in base 10 to `out`, handling `i32::MIN` safely.
///
/// # Arguments
///
/// - `&mut String` - Destination string buffer.
/// - `i32` - Signed integer to format.
pub(crate) fn push_i32_dec(out: &mut String, val: i32) {
    if val < 0 {
        out.push(MINUS_CHAR);
    }
    push_u32_dec(out, val.unsigned_abs());
}

/// Appends a fixed 8-digit lowercase hexadecimal representation of `val` to `out`.
///
/// # Arguments
///
/// - `&mut String` - Destination string buffer.
/// - `u32` - Unsigned 32-bit value to format as 8 hex characters.
pub(crate) fn push_u32_hex(out: &mut String, val: u32) {
    for shift in (0..HEX_U32_LEN).rev() {
        let nibble: usize = ((val >> (shift * 4)) & 0xF) as usize;
        out.push(HEX_CHARS[nibble]);
    }
}

/// Wraps a payload body inside a versioned, CRC32-authenticated envelope (`v2|<crc_hex>|<body>`).
///
/// # Arguments
///
/// - `&str` - Serialized payload body.
///
/// # Returns
///
/// - `String` - Versioned envelope string ready for persistence.
pub(crate) fn wrap_envelope(body: &str) -> String {
    let crc: u32 = crc32_ieee(body.as_bytes());
    let mut out: String = String::with_capacity(body.len() + 16);
    out.push(VERSION_PREFIX);
    push_u32_dec(&mut out, STORAGE_SCHEMA_VERSION);
    out.push(PIPE_SEP);
    push_u32_hex(&mut out, crc);
    out.push(PIPE_SEP);
    out.push_str(body);
    out
}

/// Validates envelope schema version (`v1` or `v2`) and IEEE CRC32 checksum, returning `(version, body)`.
///
/// # Arguments
///
/// - `&str` - Raw envelope payload read from storage.
///
/// # Returns
///
/// - `Result<(u32, &str), StorageError>` - Verified schema version and payload body slice.
pub(crate) fn unwrap_envelope_versioned(raw: &str) -> Result<(u32, &str), StorageError> {
    let Some(rest) = raw.strip_prefix(VERSION_PREFIX) else {
        return Err(StorageError::MalformedData);
    };
    let Some((ver_str, after_ver)) = rest.split_once(PIPE_SEP) else {
        return Err(StorageError::MalformedData);
    };
    let Ok(version) = ver_str.parse::<u32>() else {
        return Err(StorageError::MalformedData);
    };
    if !(MIN_SUPPORTED_SCHEMA_VERSION..=STORAGE_SCHEMA_VERSION).contains(&version) {
        return Err(StorageError::UnsupportedVersion);
    }
    let Some((crc_hex, body)) = after_ver.split_once(PIPE_SEP) else {
        return Err(StorageError::MalformedData);
    };
    if crc_hex.len() != HEX_U32_LEN {
        return Err(StorageError::MalformedData);
    }
    let Ok(expected_crc) = u32::from_str_radix(crc_hex, 16) else {
        return Err(StorageError::MalformedData);
    };
    let actual_crc: u32 = crc32_ieee(body.as_bytes());
    if actual_crc != expected_crc {
        return Err(StorageError::CorruptedChecksum);
    }
    Ok((version, body))
}

/// Validates envelope schema version (`v1` or `v2`) and IEEE CRC32 checksum, returning the inner body slice.
///
/// # Arguments
///
/// - `&str` - Raw envelope payload read from storage.
///
/// # Returns
///
/// - `Result<&str, StorageError>` - Verified payload body, or a typed corruption/version error.
pub(crate) fn unwrap_envelope(raw: &str) -> Result<&str, StorageError> {
    let (_, body): (u32, &str) = unwrap_envelope_versioned(raw)?;
    Ok(body)
}

/// Encodes arbitrary UTF-8 text into lowercase hexadecimal to eliminate delimiter collisions.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 string.
///
/// # Returns
///
/// - `String` - Hex-encoded byte representation.
pub(crate) fn encode_hex(text: &str) -> String {
    let bytes: &[u8] = text.as_bytes();
    let mut out: String = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(HEX_CHARS[(byte >> 4) as usize]);
        out.push(HEX_CHARS[(byte & 0x0F) as usize]);
    }
    out
}

/// Decodes a lowercase or uppercase hexadecimal byte string back into valid UTF-8.
///
/// # Arguments
///
/// - `&str` - Hex-encoded UTF-8 byte sequence.
///
/// # Returns
///
/// - `Result<String, StorageError>` - Decoded UTF-8 string, or `MalformedData` if invalid.
pub(crate) fn decode_hex(hex: &str) -> Result<String, StorageError> {
    let bytes: &[u8] = hex.as_bytes();
    if !bytes.len().is_multiple_of(2) {
        return Err(StorageError::MalformedData);
    }
    let mut raw: Vec<u8> = Vec::with_capacity(bytes.len() / 2);
    let mut idx: usize = 0;
    while idx < bytes.len() {
        let Some(hi) = hex_nibble(bytes[idx]) else {
            return Err(StorageError::MalformedData);
        };
        let Some(lo) = hex_nibble(bytes[idx + 1]) else {
            return Err(StorageError::MalformedData);
        };
        raw.push((hi << 4) | lo);
        idx += 2;
    }
    String::from_utf8(raw).map_err(|_| StorageError::MalformedData)
}

/// Parses a single ASCII hexadecimal character byte into its `0..16` nibble value.
///
/// # Arguments
///
/// - `u8` - ASCII byte to decode.
///
/// # Returns
///
/// - `Option<u8>` - Decoded nibble in `0..16`, or `None` if not a valid hex digit.
pub(crate) const fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        48..=57 => Some(byte - 48),
        65..=70 => Some(byte - 55),
        97..=102 => Some(byte - 87),
        _ => None,
    }
}

/// Encodes a finite `f32` value losslessly as an 8-character hexadecimal IEEE-754 bit pattern.
///
/// # Arguments
///
/// - `f32` - Floating-point value to encode.
///
/// # Returns
///
/// - `String` - Fixed-width 8-character hex bit representation.
pub(crate) fn encode_f32_hex(val: f32) -> String {
    let safe_val: f32 = if val.is_finite() { val } else { 0.0 };
    let mut out: String = String::with_capacity(HEX_U32_LEN);
    push_u32_hex(&mut out, safe_val.to_bits());
    out
}

/// Decodes an 8-character hexadecimal IEEE-754 bit pattern into a finite `f32`.
///
/// # Arguments
///
/// - `&str` - Fixed-width hex string produced by [`encode_f32_hex`].
///
/// # Returns
///
/// - `Result<f32, StorageError>` - Decoded finite float, or `MalformedData` if invalid or non-finite.
pub(crate) fn decode_f32_hex(raw: &str) -> Result<f32, StorageError> {
    if raw.len() != HEX_U32_LEN {
        return Err(StorageError::MalformedData);
    }
    let Ok(bits) = u32::from_str_radix(raw, 16) else {
        return Err(StorageError::MalformedData);
    };
    let val: f32 = f32::from_bits(bits);
    if !val.is_finite() {
        return Err(StorageError::MalformedData);
    }
    Ok(val)
}

/// Encodes a boolean flag as `1` (`true`) or `0` (`false`).
///
/// # Arguments
///
/// - `bool` - Boolean value.
///
/// # Returns
///
/// - `u8` - `1` for `true`, `0` for `false`.
pub(crate) const fn encode_bool_flag(val: bool) -> u8 {
    if val { 1 } else { 0 }
}

/// Parses a strict `"0"` or `"1"` boolean flag token.
///
/// # Arguments
///
/// - `&str` - Flag token string.
///
/// # Returns
///
/// - `Result<bool, StorageError>` - Decoded boolean value, or `MalformedData`.
pub(crate) fn decode_bool_flag(raw: &str) -> Result<bool, StorageError> {
    match raw {
        "0" => Ok(false),
        "1" => Ok(true),
        _ => Err(StorageError::MalformedData),
    }
}

/// Encodes a [`WorldGenType`] variant into its stable `u8` tag.
///
/// # Arguments
///
/// - `WorldGenType` - Terrain generation preset.
///
/// # Returns
///
/// - `u8` - Numeric preset tag (`0..=2`).
pub(crate) const fn encode_world_gen_u8(gen_type: WorldGenType) -> u8 {
    match gen_type {
        WorldGenType::Normal => 0,
        WorldGenType::Flat => 1,
        WorldGenType::Amplified => 2,
    }
}

/// Decodes a persisted `u8` tag into a [`WorldGenType`], rejecting unknown tags.
///
/// # Arguments
///
/// - `u8` - Numeric preset tag.
///
/// # Returns
///
/// - `Result<WorldGenType, StorageError>` - Decoded terrain preset, or `MalformedData`.
pub(crate) const fn decode_world_gen_u8(raw: u8) -> Result<WorldGenType, StorageError> {
    match raw {
        0 => Ok(WorldGenType::Normal),
        1 => Ok(WorldGenType::Flat),
        2 => Ok(WorldGenType::Amplified),
        _ => Err(StorageError::MalformedData),
    }
}

/// Decodes a persisted `u8` tag into a [`GameMode`], rejecting out-of-range discriminants.
///
/// # Arguments
///
/// - `u8` - Numeric mode tag.
///
/// # Returns
///
/// - `Result<GameMode, StorageError>` - Decoded game mode, or `MalformedData`.
pub(crate) const fn decode_game_mode_strict(raw: u8) -> Result<GameMode, StorageError> {
    if raw > 3 {
        return Err(StorageError::MalformedData);
    }
    Ok(GameMode::decode_u8(raw))
}

/// Decodes a persisted `u8` tag into a [`WeatherKind`], rejecting out-of-range discriminants.
///
/// # Arguments
///
/// - `u8` - Numeric weather tag.
///
/// # Returns
///
/// - `Result<WeatherKind, StorageError>` - Decoded weather variant, or `MalformedData`.
pub(crate) const fn decode_weather_strict(raw: u8) -> Result<WeatherKind, StorageError> {
    if raw > 2 {
        return Err(StorageError::MalformedData);
    }
    Ok(WeatherKind::decode_u8(raw))
}

/// Decodes a persisted `u8` tag into a [`ShaderPreset`], rejecting out-of-range discriminants.
///
/// # Arguments
///
/// - `u8` - Numeric shader preset tag.
///
/// # Returns
///
/// - `Result<ShaderPreset, StorageError>` - Decoded shader preset, or `MalformedData`.
pub(crate) const fn decode_shader_preset_strict(raw: u8) -> Result<ShaderPreset, StorageError> {
    if raw > 2 {
        return Err(StorageError::MalformedData);
    }
    Ok(ShaderPreset::decode_u8(raw))
}

/// Decodes a persisted `u8` tag into a [`DimensionId`], rejecting out-of-range discriminants.
///
/// # Arguments
///
/// - `u8` - Numeric dimension tag (`0..=3`).
///
/// # Returns
///
/// - `Result<DimensionId, StorageError>` - Decoded dimension, or `MalformedData`.
pub(crate) const fn decode_dimension_strict(raw: u8) -> Result<DimensionId, StorageError> {
    if raw > MAX_DIMENSION_RAW {
        return Err(StorageError::MalformedData);
    }
    Ok(DimensionId::decode_u8(raw))
}

/// Decodes a persisted `u8` tag into a [`FurnaceKind`], rejecting out-of-range discriminants.
///
/// # Arguments
///
/// - `u8` - Numeric furnace kind tag (`0..=2`).
///
/// # Returns
///
/// - `Result<FurnaceKind, StorageError>` - Decoded furnace kind, or `MalformedData`.
pub(crate) const fn decode_furnace_kind_strict(raw: u8) -> Result<FurnaceKind, StorageError> {
    if raw > MAX_FURNACE_KIND_RAW {
        return Err(StorageError::MalformedData);
    }
    Ok(FurnaceKind::decode_u8(raw))
}

/// Encodes an [`ItemEnchantments`] set as `<kind>+<lvl>/<kind>+<lvl>` (empty when unenchanted).
///
/// # Arguments
///
/// - `ItemEnchantments` - Enchantment set to encode.
///
/// # Returns
///
/// - `String` - Compact encoded enchantment token.
pub(crate) fn encode_enchants_token(enchants: ItemEnchantments) -> String {
    let mut out: String = String::new();
    for entry in enchants.get_entries().iter().flatten() {
        if !out.is_empty() {
            out.push(ENCH_LIST_SEP);
        }
        push_u32_dec(&mut out, entry.get_kind().encode_u8() as u32);
        out.push(ENCH_PAIR_SEP);
        push_u32_dec(&mut out, entry.get_level() as u32);
    }
    out
}

/// Decodes an enchantment token produced by [`encode_enchants_token`].
///
/// # Arguments
///
/// - `&str` - Encoded enchantment token string.
///
/// # Returns
///
/// - `Result<ItemEnchantments, StorageError>` - Decoded enchantment set, or `MalformedData`.
pub(crate) fn decode_enchants_token(raw: &str) -> Result<ItemEnchantments, StorageError> {
    let mut out: ItemEnchantments = ItemEnchantments::default();
    if raw.is_empty() {
        return Ok(out);
    }
    for pair in raw.split(ENCH_LIST_SEP) {
        let Some((kind_str, lvl_str)) = pair.split_once(ENCH_PAIR_SEP) else {
            return Err(StorageError::MalformedData);
        };
        let Ok(kind_raw) = kind_str.parse::<u8>() else {
            return Err(StorageError::MalformedData);
        };
        let Some(kind) = EnchantmentKind::decode_u8(kind_raw) else {
            return Err(StorageError::MalformedData);
        };
        let Ok(level) = lvl_str.parse::<u8>() else {
            return Err(StorageError::MalformedData);
        };
        if level == 0 || level > kind.max_level() {
            return Err(StorageError::MalformedData);
        }
        let _: bool = out.add_or_upgrade(kind, level);
    }
    Ok(out)
}

/// Encodes an optional [`ItemStack`] as `"-"`, `"<code>:<count>:<dur>"`, or `"<code>:<count>:<dur>:<ench>"`.
///
/// # Arguments
///
/// - `Option<ItemStack>` - Optional item stack to serialize.
///
/// # Returns
///
/// - `String` - Compact encoded stack token.
pub(crate) fn encode_opt_stack(stack: Option<ItemStack>) -> String {
    match stack {
        None => TAG_NONE.to_string(),
        Some(s) => {
            let mut out: String = String::with_capacity(20);
            push_u32_dec(&mut out, s.get_item().encode_u16() as u32);
            out.push(COLON_SEP);
            push_u32_dec(&mut out, s.get_count() as u32);
            out.push(COLON_SEP);
            push_u32_dec(&mut out, s.get_durability() as u32);
            if s.is_enchanted() {
                out.push(COLON_SEP);
                out.push_str(&encode_enchants_token(s.get_enchants()));
            }
            out
        }
    }
}

/// Decodes an optional [`ItemStack`] token (accepting both v1 3-field and v2 4-field enchanted tokens).
///
/// # Arguments
///
/// - `&str` - Encoded stack token.
///
/// # Returns
///
/// - `Result<Option<ItemStack>, StorageError>` - Decoded stack, or `MalformedData` on invalid fields.
pub(crate) fn decode_opt_stack(raw: &str) -> Result<Option<ItemStack>, StorageError> {
    if raw == TAG_NONE {
        return Ok(None);
    }
    let mut parts: Vec<&str> = Vec::with_capacity(4);
    for part in raw.split(COLON_SEP) {
        parts.push(part);
    }
    if parts.len() != 3 && parts.len() != 4 {
        return Err(StorageError::MalformedData);
    }
    let Ok(code) = parts[0].parse::<u16>() else {
        return Err(StorageError::MalformedData);
    };
    let Ok(count) = parts[1].parse::<u16>() else {
        return Err(StorageError::MalformedData);
    };
    let Ok(dur) = parts[2].parse::<u16>() else {
        return Err(StorageError::MalformedData);
    };
    if count == 0 {
        return Err(StorageError::MalformedData);
    }
    let Some(item) = HotbarItem::decode_u16(code) else {
        return Err(StorageError::MalformedData);
    };
    let enchants: ItemEnchantments = if parts.len() == 4 {
        decode_enchants_token(parts[3])?
    } else {
        ItemEnchantments::default()
    };
    Ok(Some(ItemStack::new_enchanted(item, count, dur, enchants)))
}

/// Encodes occupied entries of a slot slice sparsely with optional trailing enchantment token.
///
/// # Arguments
///
/// - `&[Option<ItemStack>]` - Slot array slice to encode.
/// - `char` - Delimiter separating consecutive occupied entries.
///
/// # Returns
///
/// - `String` - Sparse serialized slot list (empty string when all slots are `None`).
pub(crate) fn encode_sparse_slots(slots: &[Option<ItemStack>], sep: char) -> String {
    let mut out: String = String::new();
    for (idx, slot) in slots.iter().enumerate() {
        if let Some(stack) = slot {
            if !out.is_empty() {
                out.push(sep);
            }
            push_u32_dec(&mut out, idx as u32);
            out.push(COLON_SEP);
            push_u32_dec(&mut out, stack.get_item().encode_u16() as u32);
            out.push(COLON_SEP);
            push_u32_dec(&mut out, stack.get_count() as u32);
            out.push(COLON_SEP);
            push_u32_dec(&mut out, stack.get_durability() as u32);
            if stack.is_enchanted() {
                out.push(COLON_SEP);
                out.push_str(&encode_enchants_token(stack.get_enchants()));
            }
        }
    }
    out
}

/// Decodes a sparse slot list (accepting both v1 4-field and v2 5-field enchanted entries) into `slots`.
///
/// # Arguments
///
/// - `&str` - Sparse serialized slot list.
/// - `char` - Entry delimiter used during encoding.
/// - `&mut [Option<ItemStack>]` - Destination slot slice.
///
/// # Returns
///
/// - `Result<(), StorageError>` - `Ok(())` on success, or `MalformedData` on bounds/parse error.
pub(crate) fn decode_sparse_slots(
    raw: &str,
    sep: char,
    slots: &mut [Option<ItemStack>],
) -> Result<(), StorageError> {
    if raw.is_empty() {
        return Ok(());
    }
    for entry in raw.split(sep) {
        let mut parts: Vec<&str> = Vec::with_capacity(5);
        for part in entry.split(COLON_SEP) {
            parts.push(part);
        }
        if parts.len() != 4 && parts.len() != 5 {
            return Err(StorageError::MalformedData);
        }
        let Ok(idx) = parts[0].parse::<usize>() else {
            return Err(StorageError::MalformedData);
        };
        if idx >= slots.len() {
            return Err(StorageError::MalformedData);
        }
        let Ok(code) = parts[1].parse::<u16>() else {
            return Err(StorageError::MalformedData);
        };
        let Ok(count) = parts[2].parse::<u16>() else {
            return Err(StorageError::MalformedData);
        };
        let Ok(dur) = parts[3].parse::<u16>() else {
            return Err(StorageError::MalformedData);
        };
        if count == 0 {
            return Err(StorageError::MalformedData);
        }
        let Some(item) = HotbarItem::decode_u16(code) else {
            return Err(StorageError::MalformedData);
        };
        let enchants: ItemEnchantments = if parts.len() == 5 {
            decode_enchants_token(parts[4])?
        } else {
            ItemEnchantments::default()
        };
        slots[idx] = Some(ItemStack::new_enchanted(item, count, dur, enchants));
    }
    Ok(())
}

/// Encodes active status effects as `<kind>:<rem_hex>:<amp>` records separated by `;`.
///
/// # Arguments
///
/// - `&[ActivePotionEffect]` - Active status effects slice.
///
/// # Returns
///
/// - `String` - Serialized status effects body.
pub(crate) fn encode_status_effects(effects: &[ActivePotionEffect]) -> String {
    let mut out: String = String::new();
    for effect in effects {
        if !out.is_empty() {
            out.push(SEMI_SEP);
        }
        push_u32_dec(&mut out, effect.get_kind().encode_u8() as u32);
        out.push(COLON_SEP);
        out.push_str(&encode_f32_hex(effect.get_remaining_secs()));
        out.push(COLON_SEP);
        push_u32_dec(&mut out, effect.get_amplifier() as u32);
    }
    out
}

/// Decodes serialized status effects produced by [`encode_status_effects`].
///
/// # Arguments
///
/// - `&str` - Serialized status effects body.
///
/// # Returns
///
/// - `Result<StatusEffectManager, StorageError>` - Restored status effect manager, or `MalformedData`.
pub(crate) fn decode_status_effects(raw: &str) -> Result<StatusEffectManager, StorageError> {
    let mut mgr: StatusEffectManager = StatusEffectManager::default();
    if raw.is_empty() {
        return Ok(mgr);
    }
    for entry in raw.split(SEMI_SEP) {
        let mut parts: Vec<&str> = Vec::with_capacity(3);
        for part in entry.split(COLON_SEP) {
            parts.push(part);
        }
        if parts.len() != 3 {
            return Err(StorageError::MalformedData);
        }
        let Ok(kind_raw) = parts[0].parse::<u8>() else {
            return Err(StorageError::MalformedData);
        };
        let Some(kind) = PotionEffectKind::decode_u8(kind_raw) else {
            return Err(StorageError::MalformedData);
        };
        let rem: f32 = decode_f32_hex(parts[1])?;
        let Ok(amp) = parts[2].parse::<u8>() else {
            return Err(StorageError::MalformedData);
        };
        if amp == 0 {
            return Err(StorageError::MalformedData);
        }
        mgr.apply(kind, rem, amp);
    }
    Ok(mgr)
}

/// Encodes per-dimension block deltas into a deterministic sorted RLE body string without an outer envelope.
///
/// # Arguments
///
/// - `&[BlockDelta]` - Slice of voxel edits to compress.
///
/// # Returns
///
/// - `String` - Compact RLE-encoded delta body.
pub(crate) fn encode_deltas_body(deltas: &[BlockDelta]) -> String {
    if deltas.is_empty() {
        return String::new();
    }
    let mut sorted: Vec<BlockDelta> = deltas.to_vec();
    sorted.sort_by_key(|d: &BlockDelta| {
        (
            d.get_dimension().encode_u8(),
            d.get_y(),
            d.get_z(),
            d.get_x(),
        )
    });
    let mut deduped: Vec<BlockDelta> = Vec::with_capacity(sorted.len());
    for delta in sorted {
        if let Some(last) = deduped.last_mut()
            && last.get_dimension() == delta.get_dimension()
            && last.get_x() == delta.get_x()
            && last.get_y() == delta.get_y()
            && last.get_z() == delta.get_z()
        {
            *last = delta;
        } else {
            deduped.push(delta);
        }
    }
    let mut out: String = String::with_capacity(deduped.len() * 12);
    let mut idx: usize = 0;
    while idx < deduped.len() {
        let start: BlockDelta = deduped[idx];
        let mut run_len: usize = 1;
        while idx + run_len < deduped.len() && run_len < MAX_DELTA_RUN_LEN {
            let next: BlockDelta = deduped[idx + run_len];
            let expected_x: Option<i32> = start.get_x().checked_add(run_len as i32);
            if expected_x == Some(next.get_x())
                && next.get_dimension() == start.get_dimension()
                && next.get_y() == start.get_y()
                && next.get_z() == start.get_z()
                && next.get_block() == start.get_block()
                && next.get_fluid_level() == start.get_fluid_level()
            {
                run_len += 1;
            } else {
                break;
            }
        }
        if !out.is_empty() {
            out.push(SEMI_SEP);
        }
        push_i32_dec(&mut out, start.get_x());
        out.push(COLON_SEP);
        push_i32_dec(&mut out, start.get_y());
        out.push(COLON_SEP);
        push_i32_dec(&mut out, start.get_z());
        out.push(COLON_SEP);
        push_u32_dec(&mut out, start.get_block() as u32);
        out.push(COLON_SEP);
        push_u32_dec(&mut out, start.get_fluid_level() as u32);
        if start.get_dimension() != DimensionId::Overworld {
            out.push(COLON_SEP);
            push_u32_dec(&mut out, start.get_dimension().encode_u8() as u32);
        }
        if run_len > 1 {
            out.push(RUN_SEP);
            push_u32_dec(&mut out, run_len as u32);
        }
        idx += run_len;
    }
    out
}

/// Decodes a sorted RLE delta body (accepting both 5-field Overworld and 6-field multi-dimension records).
///
/// # Arguments
///
/// - `&str` - RLE-encoded delta body string.
///
/// # Returns
///
/// - `Result<Vec<BlockDelta>, StorageError>` - Expanded voxel deltas, or `MalformedData`.
pub(crate) fn decode_deltas_body(raw: &str) -> Result<Vec<BlockDelta>, StorageError> {
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    let mut out: Vec<BlockDelta> = Vec::new();
    for entry in raw.split(SEMI_SEP) {
        let (core, run_len): (&str, usize) = match entry.split_once(RUN_SEP) {
            Some((left, count_str)) => {
                let Ok(parsed_len) = count_str.parse::<usize>() else {
                    return Err(StorageError::MalformedData);
                };
                if parsed_len == 0 || parsed_len > MAX_DELTA_RUN_LEN {
                    return Err(StorageError::MalformedData);
                }
                (left, parsed_len)
            }
            None => (entry, 1),
        };
        let mut parts: Vec<&str> = Vec::with_capacity(6);
        for part in core.split(COLON_SEP) {
            parts.push(part);
        }
        if parts.len() != 5 && parts.len() != 6 {
            return Err(StorageError::MalformedData);
        }
        let Ok(x) = parts[0].parse::<i32>() else {
            return Err(StorageError::MalformedData);
        };
        let Ok(y) = parts[1].parse::<i32>() else {
            return Err(StorageError::MalformedData);
        };
        let Ok(z) = parts[2].parse::<i32>() else {
            return Err(StorageError::MalformedData);
        };
        let Ok(block_raw) = parts[3].parse::<u8>() else {
            return Err(StorageError::MalformedData);
        };
        if (block_raw as usize) >= BLOCK_COUNT {
            return Err(StorageError::MalformedData);
        }
        let Ok(fluid) = parts[4].parse::<u8>() else {
            return Err(StorageError::MalformedData);
        };
        let dimension: DimensionId = if parts.len() == 6 {
            let Ok(dim_raw) = parts[5].parse::<u8>() else {
                return Err(StorageError::MalformedData);
            };
            decode_dimension_strict(dim_raw)?
        } else {
            DimensionId::Overworld
        };
        if out.len().saturating_add(run_len) > MAX_TOTAL_DELTAS {
            return Err(StorageError::MalformedData);
        }
        let block: BlockId = BlockId::from_u8(block_raw);
        for offset in 0..run_len {
            let Some(nx) = x.checked_add(offset as i32) else {
                return Err(StorageError::MalformedData);
            };
            out.push(BlockDelta::new_in_dimension(
                dimension, nx, y, z, block, fluid,
            ));
        }
    }
    Ok(out)
}

/// Parses an integer `[x, y, z]` coordinate triple formatted as `x@y@z`.
///
/// # Arguments
///
/// - `&str` - Coordinate string separated by `@`.
///
/// # Returns
///
/// - `Result<[i32; 3], StorageError>` - Parsed integer coordinates, or `MalformedData`.
pub(crate) fn decode_pos_i32(raw: &str) -> Result<[i32; 3], StorageError> {
    let mut parts: Vec<&str> = Vec::with_capacity(3);
    for part in raw.split(AT_SEP) {
        parts.push(part);
    }
    if parts.len() != 3 {
        return Err(StorageError::MalformedData);
    }
    let Ok(x) = parts[0].parse::<i32>() else {
        return Err(StorageError::MalformedData);
    };
    let Ok(y) = parts[1].parse::<i32>() else {
        return Err(StorageError::MalformedData);
    };
    let Ok(z) = parts[2].parse::<i32>() else {
        return Err(StorageError::MalformedData);
    };
    Ok([x, y, z])
}

/// Appends an integer `[x, y, z]` coordinate triple formatted as `x@y@z` to `out`.
///
/// # Arguments
///
/// - `&mut String` - Destination buffer.
/// - `[i32; 3]` - Integer coordinates to append.
pub(crate) fn push_pos_i32(out: &mut String, pos: [i32; 3]) {
    push_i32_dec(out, pos[0]);
    out.push(AT_SEP);
    push_i32_dec(out, pos[1]);
    out.push(AT_SEP);
    push_i32_dec(out, pos[2]);
}

/// Builds the primary key-value storage key for a given world identifier.
///
/// # Arguments
///
/// - `&str` - Unique world identifier.
///
/// # Returns
///
/// - `String` - Primary world snapshot key.
pub(crate) fn world_storage_key(world_id: &str) -> String {
    format!("{KEY_WORLD_PREFIX}{world_id}")
}

/// Builds the atomic pre-write backup key corresponding to a primary storage key.
///
/// # Arguments
///
/// - `&str` - Primary key-value storage key.
///
/// # Returns
///
/// - `String` - Backup storage key (`<key>_bak`).
pub(crate) fn backup_storage_key(key: &str) -> String {
    format!("{key}{KEY_BACKUP_SUFFIX}")
}
