use super::*;

/// Inherent implementation of [`BlockDelta`].
impl BlockDelta {
    /// Creates a voxel override delta anchored in an explicit [`DimensionId`].
    ///
    /// # Arguments
    ///
    /// - `DimensionId` - Dimension realm containing the voxel override.
    /// - `i32` - World integer X coordinate.
    /// - `i32` - World integer Y coordinate.
    /// - `i32` - World integer Z coordinate.
    /// - `BlockId` - Overridden block variant.
    /// - `u8` - Fluid level and falling-flag metadata byte.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed per-dimension block delta.
    pub const fn new_in_dimension(
        dimension: DimensionId,
        x: i32,
        y: i32,
        z: i32,
        block: BlockId,
        fluid_level: u8,
    ) -> Self {
        Self {
            x,
            y,
            z,
            block,
            fluid_level,
            dimension,
        }
    }

    /// Returns a copy of this block delta assigned to `dimension`.
    ///
    /// # Arguments
    ///
    /// - `DimensionId` - Target dimension realm.
    ///
    /// # Returns
    ///
    /// - `Self` - Block delta tagged with `dimension`.
    pub const fn with_dimension(self, dimension: DimensionId) -> Self {
        Self { dimension, ..self }
    }
}

/// Default calibrated graphics, audio, and input settings.
impl Default for GameSettings {
    /// Returns balanced default user settings.
    ///
    /// # Returns
    ///
    /// - `Self` - Default [`GameSettings`].
    fn default() -> Self {
        Self {
            render_radius: DEFAULT_RENDER_RADIUS,
            fov_deg: DEFAULT_FOV_DEG,
            mouse_sens_scale: DEFAULT_MOUSE_SENS_SCALE,
            audio_muted: false,
            shader_preset: ShaderPreset::NaturalAgx,
            minimap_enabled: true,
            touch_mode_raw: DEFAULT_TOUCH_MODE_RAW,
        }
    }
}

/// Inherent implementation of [`GameSettings`].
impl GameSettings {
    /// Encodes these settings into a versioned, CRC32-authenticated string payload.
    ///
    /// # Returns
    ///
    /// - `String` - Encoded settings envelope.
    pub fn encode(&self) -> String {
        let mut body: String = String::with_capacity(64);
        push_i32_dec(&mut body, self.get_render_radius());
        body.push(COMMA_SEP);
        body.push_str(&encode_f32_hex(self.get_fov_deg()));
        body.push(COMMA_SEP);
        body.push_str(&encode_f32_hex(self.get_mouse_sens_scale()));
        body.push(COMMA_SEP);
        push_u32_dec(&mut body, encode_bool_flag(self.get_audio_muted()) as u32);
        body.push(COMMA_SEP);
        push_u32_dec(&mut body, self.get_shader_preset().encode_u8() as u32);
        body.push(COMMA_SEP);
        push_u32_dec(
            &mut body,
            encode_bool_flag(self.get_minimap_enabled()) as u32,
        );
        body.push(COMMA_SEP);
        push_u32_dec(&mut body, self.get_touch_mode_raw() as u32);
        wrap_envelope(&body)
    }

    /// Decodes a versioned (`v1` or `v2`), CRC32-authenticated settings payload produced by [`GameSettings::encode`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw encoded settings payload.
    ///
    /// # Returns
    ///
    /// - `Result<Self, StorageError>` - Verified decoded settings, or a typed storage error.
    pub fn decode(raw: &str) -> Result<Self, StorageError> {
        let body: &str = unwrap_envelope(raw)?;
        let mut parts: Vec<&str> = Vec::with_capacity(7);
        for part in body.split(COMMA_SEP) {
            parts.push(part);
        }
        if parts.len() != 7 {
            return Err(StorageError::MalformedData);
        }
        let Ok(render_radius) = parts[0].parse::<i32>() else {
            return Err(StorageError::MalformedData);
        };
        let fov_deg: f32 = decode_f32_hex(parts[1])?;
        let mouse_sens_scale: f32 = decode_f32_hex(parts[2])?;
        let audio_muted: bool = decode_bool_flag(parts[3])?;
        let Ok(preset_raw) = parts[4].parse::<u8>() else {
            return Err(StorageError::MalformedData);
        };
        let shader_preset: ShaderPreset = decode_shader_preset_strict(preset_raw)?;
        let minimap_enabled: bool = decode_bool_flag(parts[5])?;
        let Ok(touch_mode_raw) = parts[6].parse::<u8>() else {
            return Err(StorageError::MalformedData);
        };
        if touch_mode_raw > MAX_TOUCH_MODE_RAW {
            return Err(StorageError::MalformedData);
        }
        Ok(Self {
            render_radius: render_radius.clamp(MIN_RENDER_RADIUS, MAX_RENDER_RADIUS),
            fov_deg: fov_deg.clamp(MIN_FOV_DEG, MAX_FOV_DEG),
            mouse_sens_scale: mouse_sens_scale.clamp(MIN_MOUSE_SENS_SCALE, MAX_MOUSE_SENS_SCALE),
            audio_muted,
            shader_preset,
            minimap_enabled,
            touch_mode_raw,
        })
    }
}

/// Inherent implementation of [`WorldMeta`].
impl WorldMeta {
    /// Encodes world metadata fields as comma-separated tokens with hex-encoded `id` and `name`.
    ///
    /// # Returns
    ///
    /// - `String` - Comma-separated metadata record without section tag.
    pub(crate) fn encode_record(&self) -> String {
        let mut out: String = String::with_capacity(64);
        out.push_str(&encode_hex(self.get_id()));
        out.push(COMMA_SEP);
        out.push_str(&encode_hex(self.get_name()));
        out.push(COMMA_SEP);
        push_u32_dec(&mut out, self.get_seed());
        out.push(COMMA_SEP);
        push_u32_dec(&mut out, self.get_mode().encode_u8() as u32);
        out.push(COMMA_SEP);
        push_u32_dec(&mut out, encode_world_gen_u8(self.get_gen_type()) as u32);
        out.push(COMMA_SEP);
        push_u64_dec(&mut out, self.get_playtime_secs());
        out.push(COMMA_SEP);
        push_u32_dec(&mut out, encode_bool_flag(self.get_hardcore_dead()) as u32);
        out.push(COMMA_SEP);
        push_u32_dec(&mut out, self.get_modified_blocks());
        out
    }

    /// Decodes a comma-separated world metadata record produced by [`WorldMeta::encode_record`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Comma-separated metadata record string.
    ///
    /// # Returns
    ///
    /// - `Result<Self, StorageError>` - Decoded [`WorldMeta`], or `MalformedData`.
    pub(crate) fn decode_record(raw: &str) -> Result<Self, StorageError> {
        let mut parts: Vec<&str> = Vec::with_capacity(8);
        for part in raw.split(COMMA_SEP) {
            parts.push(part);
        }
        if parts.len() != 8 {
            return Err(StorageError::MalformedData);
        }
        let id: String = decode_hex(parts[0])?;
        if id.is_empty() {
            return Err(StorageError::MalformedData);
        }
        let name: String = decode_hex(parts[1])?;
        let Ok(seed) = parts[2].parse::<u32>() else {
            return Err(StorageError::MalformedData);
        };
        let Ok(mode_raw) = parts[3].parse::<u8>() else {
            return Err(StorageError::MalformedData);
        };
        let mode: GameMode = decode_game_mode_strict(mode_raw)?;
        let Ok(gen_raw) = parts[4].parse::<u8>() else {
            return Err(StorageError::MalformedData);
        };
        let gen_type: WorldGenType = decode_world_gen_u8(gen_raw)?;
        let Ok(playtime_secs) = parts[5].parse::<u64>() else {
            return Err(StorageError::MalformedData);
        };
        let hardcore_dead: bool = decode_bool_flag(parts[6])?;
        let Ok(modified_blocks) = parts[7].parse::<u32>() else {
            return Err(StorageError::MalformedData);
        };
        Ok(Self {
            id,
            name,
            seed,
            mode,
            gen_type,
            playtime_secs,
            hardcore_dead,
            modified_blocks,
        })
    }
}

/// Inherent implementation of [`WorldSaveSnapshot`].
impl WorldSaveSnapshot {
    /// Compresses `deltas` into a versioned, CRC32-authenticated sorted RLE string.
    ///
    /// # Arguments
    ///
    /// - `&[BlockDelta]` - Slice of block deltas to encode.
    ///
    /// # Returns
    ///
    /// - `String` - Versioned, checksummed RLE delta payload.
    pub fn encode_deltas(deltas: &[BlockDelta]) -> String {
        let body: String = encode_deltas_body(deltas);
        wrap_envelope(&body)
    }

    /// Verifies and decodes a versioned (`v1` or `v2`) RLE delta payload produced by [`WorldSaveSnapshot::encode_deltas`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Versioned RLE delta payload string.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<BlockDelta>, StorageError>` - Decoded block deltas, or a typed corruption/format error.
    pub fn decode_deltas(raw: &str) -> Result<Vec<BlockDelta>, StorageError> {
        let body: &str = unwrap_envelope(raw)?;
        decode_deltas_body(body)
    }

    /// Encodes this full world snapshot into a deterministic schema-v2, CRC32-authenticated string.
    ///
    /// # Returns
    ///
    /// - `String` - Serialized schema-v2 snapshot envelope.
    pub fn encode(&self) -> String {
        let mut body: String = String::with_capacity(640 + self.get_deltas().len() * 12);
        body.push_str(TAG_META);
        body.push(COMMA_SEP);
        body.push_str(&self.get_meta().encode_record());
        body.push(SECTION_SEP);
        body.push_str(TAG_PLAYER);
        let pos: [f32; 3] = self.get_player_pos();
        for coord in pos {
            body.push(COMMA_SEP);
            body.push_str(&encode_f32_hex(coord));
        }
        body.push(COMMA_SEP);
        body.push_str(&encode_f32_hex(self.get_yaw()));
        body.push(COMMA_SEP);
        body.push_str(&encode_f32_hex(self.get_pitch()));
        body.push(COMMA_SEP);
        body.push_str(&encode_f32_hex(self.get_health()));
        body.push(COMMA_SEP);
        body.push_str(&encode_f32_hex(self.get_hunger()));
        body.push(COMMA_SEP);
        body.push_str(&encode_f32_hex(self.get_saturation()));
        body.push(COMMA_SEP);
        body.push_str(&encode_f32_hex(self.get_oxygen()));
        body.push(COMMA_SEP);
        push_u32_dec(&mut body, self.get_xp_level());
        body.push(COMMA_SEP);
        body.push_str(&encode_f32_hex(self.get_xp_progress()));
        body.push(COMMA_SEP);
        push_u32_dec(&mut body, encode_bool_flag(self.get_fly_mode()) as u32);
        body.push(SECTION_SEP);
        body.push_str(TAG_ENV);
        body.push(COMMA_SEP);
        body.push_str(&encode_f32_hex(self.get_time_of_day()));
        body.push(COMMA_SEP);
        push_u32_dec(&mut body, self.get_weather().encode_u8() as u32);
        body.push(COMMA_SEP);
        match self.get_custom_spawn() {
            None => body.push_str(TAG_NONE),
            Some(spawn) => {
                body.push_str(&encode_f32_hex(spawn[0]));
                body.push(COLON_SEP);
                body.push_str(&encode_f32_hex(spawn[1]));
                body.push(COLON_SEP);
                body.push_str(&encode_f32_hex(spawn[2]));
            }
        }
        body.push(SECTION_SEP);
        body.push_str(TAG_INV);
        body.push(COMMA_SEP);
        push_u32_dec(&mut body, self.get_inventory().get_selected_hotbar() as u32);
        body.push(COMMA_SEP);
        body.push_str(&encode_sparse_slots(
            self.get_inventory().get_slots(),
            SEMI_SEP,
        ));
        body.push(SECTION_SEP);
        body.push_str(TAG_ARMOR);
        body.push(COMMA_SEP);
        body.push_str(&encode_sparse_slots(
            self.get_inventory().get_armor(),
            SEMI_SEP,
        ));
        body.push(SECTION_SEP);
        body.push_str(TAG_OFFHAND);
        body.push(COMMA_SEP);
        body.push_str(&encode_opt_stack(self.get_inventory().get_offhand()));
        body.push(COMMA_SEP);
        body.push_str(&encode_opt_stack(self.get_inventory().get_cursor()));
        body.push(COMMA_SEP);
        body.push_str(&encode_sparse_slots(
            self.get_inventory().get_craft_grid(),
            SEMI_SEP,
        ));
        body.push(SECTION_SEP);
        body.push_str(TAG_CHESTS);
        body.push(COMMA_SEP);
        let mut chest_entries: Vec<([i32; 3], &ChestState)> = self
            .get_entities()
            .get_chests()
            .iter()
            .map(|entry: (&[i32; 3], &ChestState)| (*entry.0, entry.1))
            .collect();
        chest_entries.sort_by_key(|entry: &([i32; 3], &ChestState)| entry.0);
        for (idx, (pos, chest)) in chest_entries.iter().enumerate() {
            if idx > 0 {
                body.push(SEMI_SEP);
            }
            push_pos_i32(&mut body, *pos);
            body.push(EQ_SEP);
            body.push_str(&encode_sparse_slots(chest.get_slots(), TILDE_SEP));
        }
        body.push(SECTION_SEP);
        body.push_str(TAG_FURNACES);
        body.push(COMMA_SEP);
        let mut furnace_entries: Vec<([i32; 3], FurnaceState)> = self
            .get_entities()
            .get_furnaces()
            .iter()
            .map(|entry: (&[i32; 3], &FurnaceState)| (*entry.0, *entry.1))
            .collect();
        furnace_entries.sort_by_key(|entry: &([i32; 3], FurnaceState)| entry.0);
        for (idx, (pos, furnace)) in furnace_entries.iter().enumerate() {
            if idx > 0 {
                body.push(SEMI_SEP);
            }
            push_pos_i32(&mut body, *pos);
            body.push(EQ_SEP);
            body.push_str(&encode_opt_stack(furnace.get_input()));
            body.push(TILDE_SEP);
            body.push_str(&encode_opt_stack(furnace.get_fuel()));
            body.push(TILDE_SEP);
            body.push_str(&encode_opt_stack(furnace.get_output()));
            body.push(TILDE_SEP);
            body.push_str(&encode_f32_hex(furnace.get_burn_remaining()));
            body.push(TILDE_SEP);
            body.push_str(&encode_f32_hex(furnace.get_burn_max()));
            body.push(TILDE_SEP);
            body.push_str(&encode_f32_hex(furnace.get_smelt_progress()));
            body.push(TILDE_SEP);
            push_u32_dec(&mut body, furnace.get_kind().encode_u8() as u32);
        }
        body.push(SECTION_SEP);
        body.push_str(TAG_DELTAS);
        body.push(COMMA_SEP);
        body.push_str(&encode_deltas_body(self.get_deltas()));
        body.push(SECTION_SEP);
        body.push_str(TAG_STATS);
        body.push(COMMA_SEP);
        push_u32_dec(&mut body, self.get_blocks_broken());
        body.push(COMMA_SEP);
        push_u32_dec(&mut body, self.get_blocks_placed());
        body.push(COMMA_SEP);
        push_u32_dec(&mut body, self.get_items_crafted());
        body.push(COMMA_SEP);
        push_u32_dec(&mut body, self.get_mobs_slain());
        body.push(COMMA_SEP);
        push_u32_dec(&mut body, self.get_treasures_found());
        body.push(COMMA_SEP);
        push_u32_dec(&mut body, self.get_quests_completed() as u32);
        body.push(SECTION_SEP);
        body.push_str(TAG_V2_STATE);
        body.push(COMMA_SEP);
        push_u32_dec(&mut body, self.get_current_dimension().encode_u8() as u32);
        body.push(COMMA_SEP);
        push_u32_dec(
            &mut body,
            encode_bool_flag(self.get_dragon_defeated()) as u32,
        );
        body.push(COMMA_SEP);
        push_u32_dec(
            &mut body,
            encode_bool_flag(self.get_wither_defeated()) as u32,
        );
        body.push(COMMA_SEP);
        push_u32_dec(
            &mut body,
            encode_bool_flag(self.get_sun_spirit_defeated()) as u32,
        );
        body.push(SECTION_SEP);
        body.push_str(TAG_EFFECTS);
        body.push(COMMA_SEP);
        body.push_str(&encode_status_effects(
            self.get_status_effects().get_effects(),
        ));
        body.push(SECTION_SEP);
        body.push_str(TAG_BREWING);
        body.push(COMMA_SEP);
        let mut brew_entries: Vec<([i32; 3], BrewingStandState)> = self
            .get_entities()
            .get_brewing_stands()
            .iter()
            .map(|entry: (&[i32; 3], &BrewingStandState)| (*entry.0, *entry.1))
            .collect();
        brew_entries.sort_by_key(|entry: &([i32; 3], BrewingStandState)| entry.0);
        for (idx, (pos, stand)) in brew_entries.iter().enumerate() {
            if idx > 0 {
                body.push(SEMI_SEP);
            }
            push_pos_i32(&mut body, *pos);
            body.push(EQ_SEP);
            body.push_str(&encode_opt_stack(stand.get_reagent()));
            body.push(TILDE_SEP);
            body.push_str(&encode_opt_stack(stand.get_fuel()));
            for bottle in stand.get_bottles() {
                body.push(TILDE_SEP);
                body.push_str(&encode_opt_stack(bottle));
            }
            body.push(TILDE_SEP);
            push_u32_dec(&mut body, stand.get_fuel_charges() as u32);
            body.push(TILDE_SEP);
            body.push_str(&encode_f32_hex(stand.get_brew_progress()));
        }
        body.push(SECTION_SEP);
        body.push_str(TAG_ENDER_CHEST);
        body.push(COMMA_SEP);
        body.push_str(&encode_sparse_slots(
            self.get_entities().get_ender_chest().get_slots(),
            SEMI_SEP,
        ));
        wrap_envelope(&body)
    }

    /// Verifies and decodes a `v1` or `v2` world snapshot payload, migrating legacy v1 saves losslessly.
    ///
    /// # Arguments
    ///
    /// - `&str` - Versioned, checksummed snapshot envelope string.
    ///
    /// # Returns
    ///
    /// - `Result<Self, StorageError>` - Decoded world snapshot, or a typed corruption/format error.
    pub fn decode(raw: &str) -> Result<Self, StorageError> {
        let (version, body): (u32, &str) = unwrap_envelope_versioned(raw)?;
        let expected_sections: usize = if version == MIN_SUPPORTED_SCHEMA_VERSION {
            V1_SECTION_COUNT
        } else {
            V2_SECTION_COUNT
        };
        let mut sections: Vec<&str> = Vec::with_capacity(expected_sections);
        for sec in body.split(SECTION_SEP) {
            sections.push(sec);
        }
        if sections.len() != expected_sections {
            return Err(StorageError::MalformedData);
        }
        let Some((meta_tag, meta_rest)) = sections[0].split_once(COMMA_SEP) else {
            return Err(StorageError::MalformedData);
        };
        if meta_tag != TAG_META {
            return Err(StorageError::MalformedData);
        }
        let meta: WorldMeta = WorldMeta::decode_record(meta_rest)?;
        let mut p_parts: Vec<&str> = Vec::with_capacity(13);
        for part in sections[1].split(COMMA_SEP) {
            p_parts.push(part);
        }
        if p_parts.len() != 13 || p_parts[0] != TAG_PLAYER {
            return Err(StorageError::MalformedData);
        }
        let player_pos: [f32; 3] = [
            decode_f32_hex(p_parts[1])?,
            decode_f32_hex(p_parts[2])?,
            decode_f32_hex(p_parts[3])?,
        ];
        let yaw: f32 = decode_f32_hex(p_parts[4])?;
        let pitch: f32 = decode_f32_hex(p_parts[5])?;
        let health: f32 = decode_f32_hex(p_parts[6])?;
        let hunger: f32 = decode_f32_hex(p_parts[7])?;
        let saturation: f32 = decode_f32_hex(p_parts[8])?;
        let oxygen: f32 = decode_f32_hex(p_parts[9])?;
        let Ok(xp_level) = p_parts[10].parse::<u32>() else {
            return Err(StorageError::MalformedData);
        };
        let xp_progress: f32 = decode_f32_hex(p_parts[11])?;
        let fly_mode: bool = decode_bool_flag(p_parts[12])?;
        let mut e_parts: Vec<&str> = Vec::with_capacity(4);
        for part in sections[2].split(COMMA_SEP) {
            e_parts.push(part);
        }
        if e_parts.len() != 4 || e_parts[0] != TAG_ENV {
            return Err(StorageError::MalformedData);
        }
        let time_of_day: f32 = decode_f32_hex(e_parts[1])?;
        let Ok(weather_raw) = e_parts[2].parse::<u8>() else {
            return Err(StorageError::MalformedData);
        };
        let weather: WeatherKind = decode_weather_strict(weather_raw)?;
        let custom_spawn: Option<[f32; 3]> = if e_parts[3] == TAG_NONE {
            None
        } else {
            let mut sp: Vec<&str> = Vec::with_capacity(3);
            for part in e_parts[3].split(COLON_SEP) {
                sp.push(part);
            }
            if sp.len() != 3 {
                return Err(StorageError::MalformedData);
            }
            Some([
                decode_f32_hex(sp[0])?,
                decode_f32_hex(sp[1])?,
                decode_f32_hex(sp[2])?,
            ])
        };
        let mut inventory: PlayerInventory = PlayerInventory::default();
        let Some((inv_tag, inv_rest)) = sections[3].split_once(COMMA_SEP) else {
            return Err(StorageError::MalformedData);
        };
        if inv_tag != TAG_INV {
            return Err(StorageError::MalformedData);
        }
        let Some((sel_str, slots_raw)) = inv_rest.split_once(COMMA_SEP) else {
            return Err(StorageError::MalformedData);
        };
        let Ok(selected_hotbar) = sel_str.parse::<usize>() else {
            return Err(StorageError::MalformedData);
        };
        if selected_hotbar >= HOTBAR_SLOTS {
            return Err(StorageError::MalformedData);
        }
        inventory.set_selected_hotbar(selected_hotbar);
        decode_sparse_slots(slots_raw, SEMI_SEP, inventory.get_mut_slots())?;
        let Some((armor_tag, armor_raw)) = sections[4].split_once(COMMA_SEP) else {
            return Err(StorageError::MalformedData);
        };
        if armor_tag != TAG_ARMOR {
            return Err(StorageError::MalformedData);
        }
        decode_sparse_slots(armor_raw, SEMI_SEP, inventory.get_mut_armor())?;
        let mut o_parts: Vec<&str> = Vec::with_capacity(4);
        for part in sections[5].split(COMMA_SEP) {
            o_parts.push(part);
        }
        if o_parts.len() != 4 || o_parts[0] != TAG_OFFHAND {
            return Err(StorageError::MalformedData);
        }
        let offhand: Option<ItemStack> = decode_opt_stack(o_parts[1])?;
        let cursor: Option<ItemStack> = decode_opt_stack(o_parts[2])?;
        inventory.set_offhand(offhand);
        inventory.set_cursor(cursor);
        decode_sparse_slots(o_parts[3], SEMI_SEP, inventory.get_mut_craft_grid())?;
        let mut entities: BlockEntityStore = BlockEntityStore::default();
        let Some((chests_tag, chests_raw)) = sections[6].split_once(COMMA_SEP) else {
            return Err(StorageError::MalformedData);
        };
        if chests_tag != TAG_CHESTS {
            return Err(StorageError::MalformedData);
        }
        if !chests_raw.is_empty() {
            for entry in chests_raw.split(SEMI_SEP) {
                let Some((pos_raw, slots_str)) = entry.split_once(EQ_SEP) else {
                    return Err(StorageError::MalformedData);
                };
                let pos: [i32; 3] = decode_pos_i32(pos_raw)?;
                let mut chest: ChestState = ChestState::default();
                decode_sparse_slots(slots_str, TILDE_SEP, chest.get_mut_slots())?;
                let _: Option<ChestState> = entities.get_mut_chests().insert(pos, chest);
            }
        }
        let Some((furn_tag, furn_raw)) = sections[7].split_once(COMMA_SEP) else {
            return Err(StorageError::MalformedData);
        };
        if furn_tag != TAG_FURNACES {
            return Err(StorageError::MalformedData);
        }
        if !furn_raw.is_empty() {
            for entry in furn_raw.split(SEMI_SEP) {
                let Some((pos_raw, fields_raw)) = entry.split_once(EQ_SEP) else {
                    return Err(StorageError::MalformedData);
                };
                let pos: [i32; 3] = decode_pos_i32(pos_raw)?;
                let mut f_parts: Vec<&str> = Vec::with_capacity(7);
                for part in fields_raw.split(TILDE_SEP) {
                    f_parts.push(part);
                }
                if f_parts.len() != 6 && f_parts.len() != 7 {
                    return Err(StorageError::MalformedData);
                }
                let mut furnace: FurnaceState = FurnaceState::default();
                furnace.set_input(decode_opt_stack(f_parts[0])?);
                furnace.set_fuel(decode_opt_stack(f_parts[1])?);
                furnace.set_output(decode_opt_stack(f_parts[2])?);
                furnace.set_burn_remaining(decode_f32_hex(f_parts[3])?);
                furnace.set_burn_max(decode_f32_hex(f_parts[4])?);
                furnace.set_smelt_progress(decode_f32_hex(f_parts[5])?);
                if f_parts.len() == 7 {
                    let Ok(kind_raw) = f_parts[6].parse::<u8>() else {
                        return Err(StorageError::MalformedData);
                    };
                    furnace.set_kind(decode_furnace_kind_strict(kind_raw)?);
                }
                let _: Option<FurnaceState> = entities.get_mut_furnaces().insert(pos, furnace);
            }
        }
        let Some((deltas_tag, deltas_raw)) = sections[8].split_once(COMMA_SEP) else {
            return Err(StorageError::MalformedData);
        };
        if deltas_tag != TAG_DELTAS {
            return Err(StorageError::MalformedData);
        }
        let deltas: Vec<BlockDelta> = decode_deltas_body(deltas_raw)?;
        let mut s_parts: Vec<&str> = Vec::with_capacity(7);
        for part in sections[9].split(COMMA_SEP) {
            s_parts.push(part);
        }
        if s_parts.len() != 7 || s_parts[0] != TAG_STATS {
            return Err(StorageError::MalformedData);
        }
        let Ok(blocks_broken) = s_parts[1].parse::<u32>() else {
            return Err(StorageError::MalformedData);
        };
        let Ok(blocks_placed) = s_parts[2].parse::<u32>() else {
            return Err(StorageError::MalformedData);
        };
        let Ok(items_crafted) = s_parts[3].parse::<u32>() else {
            return Err(StorageError::MalformedData);
        };
        let Ok(mobs_slain) = s_parts[4].parse::<u32>() else {
            return Err(StorageError::MalformedData);
        };
        let Ok(treasures_found) = s_parts[5].parse::<u32>() else {
            return Err(StorageError::MalformedData);
        };
        let Ok(quests_completed) = s_parts[6].parse::<u8>() else {
            return Err(StorageError::MalformedData);
        };
        let mut current_dimension: DimensionId = DimensionId::Overworld;
        let mut status_effects: StatusEffectManager = StatusEffectManager::default();
        let mut dragon_defeated: bool = false;
        let mut wither_defeated: bool = false;
        let mut sun_spirit_defeated: bool = false;
        if version >= STORAGE_SCHEMA_VERSION {
            let mut v_parts: Vec<&str> = Vec::with_capacity(5);
            for part in sections[10].split(COMMA_SEP) {
                v_parts.push(part);
            }
            if v_parts.len() != 5 || v_parts[0] != TAG_V2_STATE {
                return Err(StorageError::MalformedData);
            }
            let Ok(dim_raw) = v_parts[1].parse::<u8>() else {
                return Err(StorageError::MalformedData);
            };
            current_dimension = decode_dimension_strict(dim_raw)?;
            dragon_defeated = decode_bool_flag(v_parts[2])?;
            wither_defeated = decode_bool_flag(v_parts[3])?;
            sun_spirit_defeated = decode_bool_flag(v_parts[4])?;
            let Some((eff_tag, eff_raw)) = sections[11].split_once(COMMA_SEP) else {
                return Err(StorageError::MalformedData);
            };
            if eff_tag != TAG_EFFECTS {
                return Err(StorageError::MalformedData);
            }
            status_effects = decode_status_effects(eff_raw)?;
            let Some((brew_tag, brew_raw)) = sections[12].split_once(COMMA_SEP) else {
                return Err(StorageError::MalformedData);
            };
            if brew_tag != TAG_BREWING {
                return Err(StorageError::MalformedData);
            }
            if !brew_raw.is_empty() {
                for entry in brew_raw.split(SEMI_SEP) {
                    let Some((pos_raw, fields_raw)) = entry.split_once(EQ_SEP) else {
                        return Err(StorageError::MalformedData);
                    };
                    let pos: [i32; 3] = decode_pos_i32(pos_raw)?;
                    let mut b_parts: Vec<&str> = Vec::with_capacity(7);
                    for part in fields_raw.split(TILDE_SEP) {
                        b_parts.push(part);
                    }
                    if b_parts.len() != 7 {
                        return Err(StorageError::MalformedData);
                    }
                    let mut stand: BrewingStandState = BrewingStandState::default();
                    stand.set_reagent(decode_opt_stack(b_parts[0])?);
                    stand.set_fuel(decode_opt_stack(b_parts[1])?);
                    let bottles: [Option<ItemStack>; BREW_BOTTLE_SLOTS] = [
                        decode_opt_stack(b_parts[2])?,
                        decode_opt_stack(b_parts[3])?,
                        decode_opt_stack(b_parts[4])?,
                    ];
                    stand.set_bottles(bottles);
                    let Ok(charges) = b_parts[5].parse::<u8>() else {
                        return Err(StorageError::MalformedData);
                    };
                    stand.set_fuel_charges(charges);
                    stand.set_brew_progress(decode_f32_hex(b_parts[6])?);
                    let _: Option<BrewingStandState> =
                        entities.get_mut_brewing_stands().insert(pos, stand);
                }
            }
            let Some((ender_tag, ender_raw)) = sections[13].split_once(COMMA_SEP) else {
                return Err(StorageError::MalformedData);
            };
            if ender_tag != TAG_ENDER_CHEST {
                return Err(StorageError::MalformedData);
            }
            decode_sparse_slots(
                ender_raw,
                SEMI_SEP,
                entities.get_mut_ender_chest().get_mut_slots(),
            )?;
        }
        Ok(Self {
            meta,
            player_pos,
            yaw,
            pitch,
            health,
            hunger,
            saturation,
            oxygen,
            xp_level,
            xp_progress,
            fly_mode,
            time_of_day,
            weather,
            custom_spawn,
            inventory,
            entities,
            deltas,
            blocks_broken,
            blocks_placed,
            items_crafted,
            mobs_slain,
            treasures_found,
            quests_completed,
            current_dimension,
            status_effects,
            dragon_defeated,
            wither_defeated,
            sun_spirit_defeated,
        })
    }
}

/// Inherent implementation of [`PersistentWorldStore`].
impl PersistentWorldStore {
    /// Opens the platform-default persistent store (atomic JSON on native OSes, `localStorage` on Web).
    ///
    /// # Returns
    ///
    /// - `Self` - Platform-backed world and settings store.
    pub fn platform_default() -> Self {
        Self {
            store: KeyValueStore::platform_default(STORAGE_NAMESPACE),
        }
    }

    /// Creates an isolated in-memory store with zero filesystem or browser side effects.
    ///
    /// # Returns
    ///
    /// - `Self` - Ephemeral in-memory store for tests or temporary sessions.
    pub fn in_memory() -> Self {
        Self {
            store: KeyValueStore::in_memory(STORAGE_NAMESPACE),
        }
    }

    /// Opens a persistent store anchored inside the specified directory path.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Target storage directory path.
    ///
    /// # Returns
    ///
    /// - `Self` - Directory-backed persistent store.
    pub fn with_dir(dir: PathBuf) -> Self {
        Self {
            store: KeyValueStore::with_dir(STORAGE_NAMESPACE, dir),
        }
    }

    /// Writes `encoded` to `<key>_bak` first and then to `<key>` so primary corruption always has a clean fallback.
    ///
    /// # Arguments
    ///
    /// - `&str` - Primary key-value storage key.
    /// - `&str` - Encoded envelope string.
    ///
    /// # Returns
    ///
    /// - `Result<(), StorageError>` - `Ok(())` when both backup and primary writes succeed.
    fn write_with_backup(&self, key: &str, encoded: &str) -> Result<(), StorageError> {
        let bak_key: String = backup_storage_key(key);
        if !self.get_store().set(&bak_key, encoded) {
            return Err(StorageError::WriteFailed);
        }
        if !self.get_store().set(key, encoded) {
            return Err(StorageError::WriteFailed);
        }
        Ok(())
    }

    /// Reads and decodes `key`, automatically falling back to `<key>_bak` if the primary payload is missing or corrupted.
    ///
    /// # Arguments
    ///
    /// - `&str` - Primary key-value storage key.
    /// - `F` - Decoder function validating envelope version, CRC32 checksum, and syntax.
    ///
    /// # Returns
    ///
    /// - `Result<T, StorageError>` - Decoded value from primary or backup, or the error when neither recovers.
    fn read_with_backup<T, F>(&self, key: &str, decode: F) -> Result<T, StorageError>
    where
        F: Fn(&str) -> Result<T, StorageError>,
    {
        let primary: Option<String> = self.get_store().get(key);
        let bak_key: String = backup_storage_key(key);
        let backup: Option<String> = self.get_store().get(&bak_key);
        if let Some(raw) = primary {
            match decode(&raw) {
                Ok(val) => return Ok(val),
                Err(primary_err) => {
                    if let Some(bak_raw) = backup
                        && let Ok(val) = decode(&bak_raw)
                    {
                        return Ok(val);
                    }
                    return Err(primary_err);
                }
            }
        }
        if let Some(bak_raw) = backup {
            return decode(&bak_raw);
        }
        Err(StorageError::NotFound)
    }

    /// Encodes the world catalog index into a versioned, CRC32-authenticated payload.
    ///
    /// # Arguments
    ///
    /// - `&[WorldMeta]` - World metadata list.
    ///
    /// # Returns
    ///
    /// - `String` - Serialized index envelope.
    fn encode_worlds_index(worlds: &[WorldMeta]) -> String {
        let mut body: String = String::with_capacity(worlds.len() * 64);
        for (idx, meta) in worlds.iter().enumerate() {
            if idx > 0 {
                body.push(SEMI_SEP);
            }
            body.push_str(&meta.encode_record());
        }
        wrap_envelope(&body)
    }

    /// Decodes a versioned world catalog index envelope.
    ///
    /// # Arguments
    ///
    /// - `&str` - Encoded index payload.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<WorldMeta>, StorageError>` - Decoded metadata catalog.
    fn decode_worlds_index(raw: &str) -> Result<Vec<WorldMeta>, StorageError> {
        let body: &str = unwrap_envelope(raw)?;
        if body.is_empty() {
            return Ok(Vec::new());
        }
        let mut out: Vec<WorldMeta> = Vec::new();
        for entry in body.split(SEMI_SEP) {
            out.push(WorldMeta::decode_record(entry)?);
        }
        Ok(out)
    }

    /// Persists `settings` atomically with backup protection.
    ///
    /// # Arguments
    ///
    /// - `&GameSettings` - User preferences to store.
    ///
    /// # Returns
    ///
    /// - `Result<(), StorageError>` - `Ok(())` on successful write.
    pub fn save_settings(&self, settings: &GameSettings) -> Result<(), StorageError> {
        let encoded: String = settings.encode();
        self.write_with_backup(KEY_SETTINGS, &encoded)
    }

    /// Loads persisted user settings, recovering from backup or falling back safely to [`GameSettings::default`].
    ///
    /// # Returns
    ///
    /// - `GameSettings` - Validated settings or defaults if absent/unrecoverable.
    pub fn load_settings(&self) -> GameSettings {
        self.read_with_backup(KEY_SETTINGS, GameSettings::decode)
            .unwrap_or_default()
    }

    /// Lists all worlds currently registered in the world catalog index.
    ///
    /// # Returns
    ///
    /// - `Vec<WorldMeta>` - Stored world metadata entries (empty when none exist).
    pub fn list_worlds(&self) -> Vec<WorldMeta> {
        self.read_with_backup(KEY_WORLDS_INDEX, Self::decode_worlds_index)
            .unwrap_or_default()
    }

    /// Creates a new world metadata entry with a unique ID and registers it in the catalog index.
    ///
    /// # Arguments
    ///
    /// - `&str` - Desired user-visible world name.
    /// - `u32` - Deterministic terrain seed.
    /// - `GameMode` - Initial game mode.
    /// - `WorldGenType` - Terrain generation preset.
    ///
    /// # Returns
    ///
    /// - `Result<WorldMeta, StorageError>` - Newly created world metadata.
    pub fn create_world(
        &self,
        name: &str,
        seed: u32,
        mode: GameMode,
        gen_type: WorldGenType,
    ) -> Result<WorldMeta, StorageError> {
        let trimmed: &str = name.trim();
        let final_name: String = if trimmed.is_empty() {
            DEFAULT_WORLD_NAME.to_string()
        } else {
            trimmed.to_string()
        };
        let mut worlds: Vec<WorldMeta> = self.list_worlds();
        let mut seq: u32 = 1;
        let id: String = loop {
            let mut candidate: String = String::with_capacity(20);
            candidate.push_str(WORLD_ID_PREFIX);
            push_u32_hex(&mut candidate, seed);
            candidate.push(UNDERSCORE_SEP);
            push_u32_dec(&mut candidate, seq);
            let exists: bool = worlds
                .iter()
                .any(|w: &WorldMeta| w.get_id().as_str() == candidate.as_str());
            if !exists {
                break candidate;
            }
            seq = seq.saturating_add(1);
        };
        let meta: WorldMeta = WorldMeta {
            id,
            name: final_name,
            seed,
            mode,
            gen_type,
            playtime_secs: 0,
            hardcore_dead: false,
            modified_blocks: 0,
        };
        worlds.push(meta.clone());
        let encoded_index: String = Self::encode_worlds_index(&worlds);
        self.write_with_backup(KEY_WORLDS_INDEX, &encoded_index)?;
        Ok(meta)
    }

    /// Renames an existing world in the catalog index and updates its saved snapshot if one exists.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target world identifier.
    /// - `&str` - New display name.
    ///
    /// # Returns
    ///
    /// - `Result<(), StorageError>` - `Ok(())` on success, or `NotFound` if `world_id` is absent.
    pub fn rename_world(&self, world_id: &str, new_name: &str) -> Result<(), StorageError> {
        let trimmed: &str = new_name.trim();
        let final_name: String = if trimmed.is_empty() {
            DEFAULT_WORLD_NAME.to_string()
        } else {
            trimmed.to_string()
        };
        let mut worlds: Vec<WorldMeta> = self.list_worlds();
        let mut found: bool = false;
        for meta in worlds.iter_mut() {
            if meta.get_id() == world_id {
                meta.set_name(final_name.clone());
                found = true;
                break;
            }
        }
        if !found {
            return Err(StorageError::NotFound);
        }
        let encoded_index: String = Self::encode_worlds_index(&worlds);
        self.write_with_backup(KEY_WORLDS_INDEX, &encoded_index)?;
        if let Ok(mut snapshot) = self.load_world(world_id) {
            snapshot.get_mut_meta().set_name(final_name);
            let encoded_snap: String = snapshot.encode();
            let key: String = world_storage_key(world_id);
            self.write_with_backup(&key, &encoded_snap)?;
        }
        Ok(())
    }

    /// Deletes a world from the catalog index and removes both its primary and backup snapshots.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target world identifier.
    ///
    /// # Returns
    ///
    /// - `Result<(), StorageError>` - `Ok(())` on success, or `NotFound` if `world_id` does not exist.
    pub fn delete_world(&self, world_id: &str) -> Result<(), StorageError> {
        let mut worlds: Vec<WorldMeta> = self.list_worlds();
        let before_len: usize = worlds.len();
        worlds.retain(|w: &WorldMeta| w.get_id() != world_id);
        if worlds.len() == before_len {
            return Err(StorageError::NotFound);
        }
        let encoded_index: String = Self::encode_worlds_index(&worlds);
        self.write_with_backup(KEY_WORLDS_INDEX, &encoded_index)?;
        let key: String = world_storage_key(world_id);
        let bak_key: String = backup_storage_key(&key);
        let _: Option<String> = self.get_store().remove(&key);
        let _: Option<String> = self.get_store().remove(&bak_key);
        Ok(())
    }

    /// Persists a full world snapshot atomically with backup protection and synchronizes the world index.
    ///
    /// # Arguments
    ///
    /// - `&WorldSaveSnapshot` - Complete world snapshot to save.
    ///
    /// # Returns
    ///
    /// - `Result<(), StorageError>` - `Ok(())` when snapshot and catalog index writes succeed.
    pub fn save_world(&self, snapshot: &WorldSaveSnapshot) -> Result<(), StorageError> {
        let world_id: &str = snapshot.get_meta().get_id().as_str();
        if world_id.is_empty() {
            return Err(StorageError::MalformedData);
        }
        let key: String = world_storage_key(world_id);
        let encoded: String = snapshot.encode();
        self.write_with_backup(&key, &encoded)?;
        let mut worlds: Vec<WorldMeta> = self.list_worlds();
        let mut updated: bool = false;
        for entry in worlds.iter_mut() {
            if entry.get_id() == world_id {
                *entry = snapshot.get_meta().clone();
                updated = true;
                break;
            }
        }
        if !updated {
            worlds.push(snapshot.get_meta().clone());
        }
        let encoded_index: String = Self::encode_worlds_index(&worlds);
        self.write_with_backup(KEY_WORLDS_INDEX, &encoded_index)
    }

    /// Loads and verifies a world snapshot by ID, automatically recovering from `_bak` if the primary payload is corrupted.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target world identifier.
    ///
    /// # Returns
    ///
    /// - `Result<WorldSaveSnapshot, StorageError>` - Verified world snapshot, or a typed storage error.
    pub fn load_world(&self, world_id: &str) -> Result<WorldSaveSnapshot, StorageError> {
        let key: String = world_storage_key(world_id);
        self.read_with_backup(&key, WorldSaveSnapshot::decode)
    }
}
