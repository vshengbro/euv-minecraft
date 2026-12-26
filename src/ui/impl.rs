use super::*;

/// Inherent implementation of [`TouchControlMode`].
impl TouchControlMode {
    /// Cycles through `Auto -> Enabled -> Disabled -> Auto`.
    ///
    /// # Returns
    ///
    /// - `Self` - Next touch control preference.
    pub const fn next(self) -> Self {
        match self {
            Self::Auto => Self::Enabled,
            Self::Enabled => Self::Disabled,
            Self::Disabled => Self::Auto,
        }
    }

    /// Encodes this touch mode to a compact byte for settings storage.
    ///
    /// # Returns
    ///
    /// - `u8` - `0=Auto`, `1=Enabled`, `2=Disabled`.
    pub const fn encode_u8(self) -> u8 {
        match self {
            Self::Auto => 0,
            Self::Enabled => 1,
            Self::Disabled => 2,
        }
    }

    /// Decodes a touch mode byte from persisted settings.
    ///
    /// # Arguments
    ///
    /// - `u8` - Stored byte value.
    ///
    /// # Returns
    ///
    /// - `Self` - Decoded touch control preference.
    pub const fn decode_u8(raw: u8) -> Self {
        match raw {
            1 => Self::Enabled,
            2 => Self::Disabled,
            _ => Self::Auto,
        }
    }

    /// Returns the localized Chinese label for this touch mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized touch mode caption.
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Auto => TOUCH_MODE_AUTO_ZH,
            Self::Enabled => TOUCH_MODE_ON_ZH,
            Self::Disabled => TOUCH_MODE_OFF_ZH,
        }
    }
}

/// Default construction for [`TouchController`].
impl Default for TouchController {
    /// Creates an idle touch controller.
    ///
    /// # Returns
    ///
    /// - `Self` - Idle touch controller.
    fn default() -> Self {
        Self::new()
    }
}

/// Inherent implementation of [`TouchController`].
impl TouchController {
    /// Creates an idle mobile touch controller.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized touch controller.
    pub fn new() -> Self {
        Self {
            active_zone: TouchZone::None,
            stick_x: 0.0,
            stick_y: 0.0,
            sneak_latched: false,
            last_jump_tap: -10.0,
            clock: 0.0,
            last_look_x: 0.0,
            last_look_y: 0.0,
            has_last_look: false,
            contacts: [TouchContactSlot::default(); MAX_TOUCH_CONTACTS],
        }
    }

    /// Resets transient active pointer captures and virtual stick deflection.
    pub fn reset(&mut self) {
        self.set_active_zone(TouchZone::None);
        self.set_stick_x(0.0);
        self.set_stick_y(0.0);
        self.set_has_last_look(false);
        self.set_contacts([TouchContactSlot::default(); MAX_TOUCH_CONTACTS]);
    }

    /// Returns whether any tracked pointer (single-pointer or multi-touch) currently holds `zone`.
    ///
    /// # Arguments
    ///
    /// - `TouchZone` - Touch zone to query.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one active pointer owns `zone`.
    pub fn is_zone_active(&self, zone: TouchZone) -> bool {
        if self.get_active_zone() == zone {
            return true;
        }
        self.get_contacts()
            .iter()
            .any(|slot: &TouchContactSlot| slot.get_active() && slot.get_zone() == zone)
    }

    /// Returns whether at least one multi-touch contact slot is currently active.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when any multi-touch pointer is active.
    fn has_active_contacts(&self) -> bool {
        self.get_contacts()
            .iter()
            .any(|slot: &TouchContactSlot| slot.get_active())
    }

    /// Polls pointer and virtual stick input against the mobile HUD layout.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    /// - `&InputState` - Current frame input state.
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    /// - `f32` - Effective top safe-area inset in logical points.
    /// - `bool` - Whether creative flight mode is currently enabled.
    ///
    /// # Returns
    ///
    /// - `TouchFrameActions` - Resolved movement, camera look, and button actions for this tick.
    pub fn poll(
        &mut self,
        dt: f32,
        input: &InputState,
        vp_w: f32,
        vp_h: f32,
        safe_top: f32,
        flying: bool,
    ) -> TouchFrameActions {
        self.poll_with_pointers(dt, input, &[], [vp_w, vp_h], [safe_top, 0.0], flying)
    }

    /// Polls multi-touch per-`pointer_id` events (falling back to single-pointer `InputState` when idle).
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    /// - `&InputState` - Current frame input state.
    /// - `&[TouchPointerEvent]` - Queued multi-touch pointer events for this frame.
    /// - `[f32; 2]` - Viewport `[width, height]` in logical points.
    /// - `[f32; 2]` - Effective `[safe_top, safe_bottom]` insets in logical points.
    /// - `bool` - Whether creative flight mode is currently enabled.
    ///
    /// # Returns
    ///
    /// - `TouchFrameActions` - Resolved movement, camera look, and button actions for this tick.
    pub fn poll_with_pointers(
        &mut self,
        dt: f32,
        input: &InputState,
        pointer_events: &[TouchPointerEvent],
        vp: [f32; 2],
        insets: [f32; 2],
        flying: bool,
    ) -> TouchFrameActions {
        let vp_w: f32 = vp[0];
        let vp_h: f32 = vp[1];
        let safe_top: f32 = insets[0];
        let safe_bottom: f32 = insets[1];
        self.set_clock(self.get_clock() + dt);
        let mut out: TouchFrameActions = TouchFrameActions::default();
        let layout: TouchHudLayout = compute_touch_hud_layout(vp_w, vp_h, safe_top, safe_bottom);
        let use_multi_touch: bool = !pointer_events.is_empty() || self.has_active_contacts();
        if use_multi_touch {
            for ev in pointer_events {
                match ev.get_phase() {
                    TouchPointerPhase::CancelAll => {
                        self.reset();
                    }
                    TouchPointerPhase::Down => {
                        let pt: Point = ev.get_pos();
                        if point_in_rect(pt, layout.get_pause_btn()) {
                            self.reset();
                            out.set_open_pause(true);
                            return out;
                        }
                        if point_in_rect(pt, layout.get_inv_btn()) {
                            self.reset();
                            out.set_open_inventory(true);
                            return out;
                        }
                        if point_in_rect(pt, layout.get_camera_btn()) {
                            out.set_cycle_camera(true);
                            continue;
                        }
                        if point_in_rect(pt, layout.get_page_btn()) {
                            out.set_cycle_page(true);
                            continue;
                        }
                        if let Some(slot) = hit_test_hotbar_slot(pt, vp_w, vp_h, safe_bottom) {
                            out.set_hotbar_slot(Some(slot));
                            continue;
                        }
                        let sc: Point = layout.get_stick_center();
                        let sdist: f32 = (pt.get_x() - sc.get_x()).hypot(pt.get_y() - sc.get_y());
                        let stick_taken: bool = self.is_zone_active(TouchZone::Stick);
                        let zone: TouchZone =
                            if !stick_taken && sdist <= layout.get_stick_radius() * 1.35 {
                                TouchZone::Stick
                            } else if point_in_rect(pt, layout.get_jump_btn()) {
                                out.set_jump_just(true);
                                if self.get_clock() - self.get_last_jump_tap() <= 0.34 {
                                    out.set_double_tap_jump(true);
                                    self.set_last_jump_tap(-10.0);
                                } else {
                                    self.set_last_jump_tap(self.get_clock());
                                }
                                TouchZone::Jump
                            } else if point_in_rect(pt, layout.get_sneak_btn()) {
                                if !flying {
                                    self.set_sneak_latched(!self.get_sneak_latched());
                                }
                                TouchZone::Sneak
                            } else if point_in_rect(pt, layout.get_attack_btn()) {
                                out.set_attack_just(true);
                                TouchZone::Attack
                            } else if point_in_rect(pt, layout.get_use_btn()) {
                                out.set_use_just(true);
                                TouchZone::Use
                            } else {
                                TouchZone::Look
                            };
                        let pid: u64 = ev.get_pointer_id();
                        let mut contacts: [TouchContactSlot; MAX_TOUCH_CONTACTS] =
                            self.get_contacts();
                        let target_idx: Option<usize> = contacts
                            .iter()
                            .position(|s: &TouchContactSlot| {
                                s.get_active() && s.get_pointer_id() == pid
                            })
                            .or_else(|| {
                                contacts
                                    .iter()
                                    .position(|s: &TouchContactSlot| !s.get_active())
                            });
                        if let Some(idx) = target_idx {
                            contacts[idx].set_active(true);
                            contacts[idx].set_pointer_id(pid);
                            contacts[idx].set_zone(zone);
                            contacts[idx].set_pos(pt);
                            contacts[idx].set_last_pos(pt);
                            self.set_contacts(contacts);
                        }
                    }
                    TouchPointerPhase::Move => {
                        let pid: u64 = ev.get_pointer_id();
                        let mut contacts: [TouchContactSlot; MAX_TOUCH_CONTACTS] =
                            self.get_contacts();
                        for slot in &mut contacts {
                            if slot.get_active() && slot.get_pointer_id() == pid {
                                slot.set_pos(ev.get_pos());
                                break;
                            }
                        }
                        self.set_contacts(contacts);
                    }
                    TouchPointerPhase::Up | TouchPointerPhase::Cancel => {
                        let pid: u64 = ev.get_pointer_id();
                        let mut contacts: [TouchContactSlot; MAX_TOUCH_CONTACTS] =
                            self.get_contacts();
                        for slot in &mut contacts {
                            if slot.get_active() && slot.get_pointer_id() == pid {
                                slot.set_active(false);
                                slot.set_zone(TouchZone::None);
                            }
                        }
                        self.set_contacts(contacts);
                    }
                }
            }
            self.set_active_zone(TouchZone::None);
            self.set_stick_x(0.0);
            self.set_stick_y(0.0);
            let mut contacts: [TouchContactSlot; MAX_TOUCH_CONTACTS] = self.get_contacts();
            for slot in &mut contacts {
                if !slot.get_active() {
                    continue;
                }
                match slot.get_zone() {
                    TouchZone::Stick => {
                        let sc: Point = layout.get_stick_center();
                        let rad: f32 = layout.get_stick_radius().max(1.0);
                        let mut dx: f32 = (slot.get_pos().get_x() - sc.get_x()) / rad;
                        let mut dy: f32 = (slot.get_pos().get_y() - sc.get_y()) / rad;
                        let len: f32 = dx.hypot(dy);
                        if len > 1.0 {
                            dx /= len;
                            dy /= len;
                        }
                        self.set_active_zone(TouchZone::Stick);
                        self.set_stick_x(dx);
                        self.set_stick_y(dy);
                        out.set_stick_x(dx);
                        out.set_stick_y(dy);
                    }
                    TouchZone::Look => {
                        let dx: f32 = (slot.get_pos().get_x() - slot.get_last_pos().get_x())
                            .clamp(-64.0, 64.0);
                        let dy: f32 = (slot.get_pos().get_y() - slot.get_last_pos().get_y())
                            .clamp(-64.0, 64.0);
                        slot.set_last_pos(slot.get_pos());
                        out.set_look_dx(out.get_look_dx() + dx);
                        out.set_look_dy(out.get_look_dy() + dy);
                    }
                    TouchZone::Jump => {
                        out.set_jump_down(true);
                    }
                    TouchZone::Sneak => {
                        if flying {
                            out.set_sneak_down(true);
                        }
                    }
                    TouchZone::Attack => {
                        out.set_attack_down(true);
                    }
                    TouchZone::Use => {
                        out.set_use_down(true);
                    }
                    TouchZone::None => {}
                }
            }
            self.set_contacts(contacts);
            if !flying && self.get_sneak_latched() {
                out.set_sneak_down(true);
            }
            return out;
        }
        let ptr: Point = input.get_pointer_position();
        let down: bool = input.is_button_down(PointerButton::Primary);
        let just_down: bool = input.is_button_just_pressed(PointerButton::Primary);
        if just_down {
            if point_in_rect(ptr, layout.get_pause_btn()) {
                self.reset();
                out.set_open_pause(true);
                return out;
            }
            if point_in_rect(ptr, layout.get_inv_btn()) {
                self.reset();
                out.set_open_inventory(true);
                return out;
            }
            if point_in_rect(ptr, layout.get_camera_btn()) {
                self.reset();
                out.set_cycle_camera(true);
                return out;
            }
            if point_in_rect(ptr, layout.get_page_btn()) {
                self.reset();
                out.set_cycle_page(true);
                return out;
            }
            if let Some(slot) = hit_test_hotbar_slot(ptr, vp_w, vp_h, safe_bottom) {
                self.reset();
                out.set_hotbar_slot(Some(slot));
                return out;
            }
            let sc: Point = layout.get_stick_center();
            let sdist: f32 = (ptr.get_x() - sc.get_x()).hypot(ptr.get_y() - sc.get_y());
            if sdist <= layout.get_stick_radius() * 1.35 {
                self.set_active_zone(TouchZone::Stick);
            } else if point_in_rect(ptr, layout.get_jump_btn()) {
                self.set_active_zone(TouchZone::Jump);
                out.set_jump_just(true);
                if self.get_clock() - self.get_last_jump_tap() <= 0.34 {
                    out.set_double_tap_jump(true);
                    self.set_last_jump_tap(-10.0);
                } else {
                    self.set_last_jump_tap(self.get_clock());
                }
            } else if point_in_rect(ptr, layout.get_sneak_btn()) {
                self.set_active_zone(TouchZone::Sneak);
                if !flying {
                    self.set_sneak_latched(!self.get_sneak_latched());
                }
            } else if point_in_rect(ptr, layout.get_attack_btn()) {
                self.set_active_zone(TouchZone::Attack);
                out.set_attack_just(true);
            } else if point_in_rect(ptr, layout.get_use_btn()) {
                self.set_active_zone(TouchZone::Use);
                out.set_use_just(true);
            } else {
                self.set_active_zone(TouchZone::Look);
                self.set_last_look_x(ptr.get_x());
                self.set_last_look_y(ptr.get_y());
                self.set_has_last_look(true);
            }
        }
        if !down {
            self.reset();
            out.set_sneak_down(!flying && self.get_sneak_latched());
            return out;
        }
        match self.get_active_zone() {
            TouchZone::Stick => {
                let sc: Point = layout.get_stick_center();
                let rad: f32 = layout.get_stick_radius().max(1.0);
                let mut dx: f32 = (ptr.get_x() - sc.get_x()) / rad;
                let mut dy: f32 = (ptr.get_y() - sc.get_y()) / rad;
                let len: f32 = dx.hypot(dy);
                if len > 1.0 {
                    dx /= len;
                    dy /= len;
                }
                self.set_stick_x(dx);
                self.set_stick_y(dy);
                out.set_stick_x(dx);
                out.set_stick_y(dy);
            }
            TouchZone::Look => {
                let raw_delta: Point = input.get_pointer_delta();
                let (dx, dy): (f32, f32) =
                    if raw_delta.get_x().abs() > 0.01 || raw_delta.get_y().abs() > 0.01 {
                        (raw_delta.get_x(), raw_delta.get_y())
                    } else if self.get_has_last_look() {
                        (
                            (ptr.get_x() - self.get_last_look_x()).clamp(-64.0, 64.0),
                            (ptr.get_y() - self.get_last_look_y()).clamp(-64.0, 64.0),
                        )
                    } else {
                        (0.0, 0.0)
                    };
                self.set_last_look_x(ptr.get_x());
                self.set_last_look_y(ptr.get_y());
                self.set_has_last_look(true);
                out.set_look_dx(dx);
                out.set_look_dy(dy);
            }
            TouchZone::Jump => {
                out.set_jump_down(true);
            }
            TouchZone::Sneak => {
                if flying {
                    out.set_sneak_down(true);
                }
            }
            TouchZone::Attack => {
                out.set_attack_down(true);
            }
            TouchZone::Use => {
                out.set_use_down(true);
            }
            TouchZone::None => {}
        }
        if !flying && self.get_sneak_latched() {
            out.set_sneak_down(true);
        }
        out
    }
}

/// Inherent implementation of [`WorldCreateDraft`].
impl WorldCreateDraft {
    /// Creates a new world creation draft pre-populated with a default name and seed.
    ///
    /// # Arguments
    ///
    /// - `u32` - Initial deterministic terrain seed.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized creation draft.
    pub fn new_default(seed: u32) -> Self {
        Self {
            name: UI_DEFAULT_WORLD_NAME_ZH.to_string(),
            seed_text: format!("{seed}"),
            seed,
            mode: GameMode::Survival,
            gen_type: WorldGenType::Normal,
            renaming_world_id: None,
        }
    }

    /// Creates a draft pre-filled to rename an existing persisted world.
    ///
    /// # Arguments
    ///
    /// - `&WorldMeta` - Existing world metadata being renamed.
    ///
    /// # Returns
    ///
    /// - `Self` - Rename draft preserving the world's seed, mode, and generator.
    pub fn new_rename(meta: &WorldMeta) -> Self {
        Self {
            name: meta.get_name().clone(),
            seed_text: format!("{}", meta.get_seed()),
            seed: meta.get_seed(),
            mode: meta.get_mode(),
            gen_type: meta.get_gen_type(),
            renaming_world_id: Some(meta.get_id().clone()),
        }
    }

    /// Advances the draft seed using a deterministic hash mix.
    ///
    /// # Arguments
    ///
    /// - `u32` - Additional entropy salt (e.g. animation clock bits).
    pub fn randomize_seed(&mut self, salt: u32) {
        let mixed: u32 = self
            .get_seed()
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223)
            ^ salt.wrapping_mul(2_246_822_519);
        let next: u32 = if mixed == 0 { 2026_0517 } else { mixed };
        self.set_seed(next);
        self.set_seed_text(format!("{next}"));
    }

    /// Cycles the draft game mode across `Survival -> Creative -> Hardcore -> Spectator`.
    pub fn cycle_mode(&mut self) {
        self.set_mode(self.get_mode().next());
    }

    /// Cycles the draft terrain generator preset across `Normal -> Flat -> Amplified`.
    pub fn cycle_gen_type(&mut self) {
        self.set_gen_type(self.get_gen_type().next());
    }

    /// Processes keyboard character entry and Backspace for editing the world name.
    ///
    /// # Arguments
    ///
    /// - `&InputState` - Current frame input state.
    pub fn update_typing(&mut self, input: &InputState) {
        if input.is_key_just_pressed(KeyCode::Backspace) {
            let _: Option<char> = self.get_mut_name().pop();
        }
        let shift: bool = input.get_modifiers().get_shift();
        if input.is_key_just_pressed(KeyCode::Space) && self.get_name().chars().count() < 24 {
            self.get_mut_name().push(' ');
        }
        for ch in ('a'..='z').chain('0'..='9').chain(['-', '_']) {
            let pressed: bool = input.is_key_just_pressed(KeyCode::Character(ch))
                || (ch.is_ascii_alphabetic()
                    && input.is_key_just_pressed(KeyCode::Character(ch.to_ascii_uppercase())));
            if pressed && self.get_name().chars().count() < 24 {
                self.get_mut_name()
                    .push(if shift && ch.is_ascii_alphabetic() {
                        ch.to_ascii_uppercase()
                    } else {
                        ch
                    });
            }
        }
    }
}

/// Inherent implementation of [`InventoryUi`].
impl InventoryUi {
    /// Creates a closed container and inventory UI with pre-baked item icons.
    ///
    /// # Arguments
    ///
    /// - `F` - Icon generator closure for each hotbar item.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized inventory UI.
    pub(crate) fn new<F>(icon_fn: F) -> Self
    where
        F: Fn(HotbarItem) -> ImageBuffer,
    {
        let mut icon_cache: HashMap<u16, ImageBuffer> = HashMap::new();
        let items: Vec<(HotbarItem, ImageBuffer)> = INVENTORY_ALL_ITEMS
            .iter()
            .map(|&it: &HotbarItem| {
                let img: ImageBuffer = icon_fn(it);
                let _: Option<ImageBuffer> = icon_cache.insert(it.encode_u16(), img.clone());
                (it, img)
            })
            .collect();
        for recipe in CraftRecipe::all() {
            let out_it: HotbarItem = recipe.get_output_item();
            let _: &mut ImageBuffer = icon_cache
                .entry(out_it.encode_u16())
                .or_insert_with(|| icon_fn(out_it));
            for &(inp_it, cnt) in recipe.get_inputs().iter().take(recipe.get_input_count()) {
                if cnt > 0 {
                    let _: &mut ImageBuffer = icon_cache
                        .entry(inp_it.encode_u16())
                        .or_insert_with(|| icon_fn(inp_it));
                }
            }
        }
        Self {
            open: false,
            container: ContainerScreen::None,
            recipe_category: None,
            mobile_side_open: false,
            items,
            icon_cache,
        }
    }

    /// Opens the container UI in the specified station or player inventory mode.
    ///
    /// # Arguments
    ///
    /// - `ContainerScreen` - Target container screen to present.
    pub(crate) fn open_container(&mut self, screen: ContainerScreen) {
        self.set_container(screen);
        self.set_open(screen != ContainerScreen::None);
        self.set_mobile_side_open(false);
        if matches!(screen, ContainerScreen::BrewingStand(_)) {
            self.set_recipe_category(Some(RecipeCategory::Brewing));
        } else if matches!(screen, ContainerScreen::CraftingTable3x3) {
            self.set_recipe_category(None);
        }
    }

    /// Closes the container UI and clears the active container station.
    pub(crate) fn close(&mut self) {
        self.set_open(false);
        self.set_container(ContainerScreen::None);
        self.set_mobile_side_open(false);
    }

    /// Returns a cached icon buffer for `item`, synthesizing one on demand if absent.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Item whose icon is requested.
    ///
    /// # Returns
    ///
    /// - `ImageBuffer` - Ready-to-draw 48x48 item icon.
    pub(crate) fn icon_for(&self, item: HotbarItem) -> ImageBuffer {
        if let Some(img) = self.get_icon_cache().get(&item.encode_u16()) {
            img.clone()
        } else {
            build_item_icon(item)
        }
    }

    /// Computes responsive modal panel bounds, close button, slot pitch, and side-panel geometry.
    ///
    /// # Arguments
    ///
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    ///
    /// # Returns
    ///
    /// - `(Rect, Rect, f32, f32, f32, f32)` - `(panel, close_rect, cell, gap, left_x, side_x)`.
    fn modal_layout(&self, vp_w: f32, vp_h: f32) -> (Rect, Rect, f32, f32, f32, f32) {
        let compact: bool = vp_w < 780.0 || vp_h < 560.0;
        let show_side: bool =
            vp_w >= 680.0 && !matches!(self.get_container(), ContainerScreen::Chest(_));
        let pad: f32 = if compact { 12.0 } else { 18.0 };
        let gap: f32 = if compact { 4.0 } else { 5.5 };
        let side_w: f32 = if show_side {
            if compact { 190.0 } else { 246.0 }
        } else {
            0.0
        };
        let side_gap: f32 = if show_side { 14.0 } else { 0.0 };
        let max_left_w: f32 = (vp_w - pad * 2.0 - side_w - side_gap - 24.0).max(260.0);
        let max_cell_w: f32 = ((max_left_w - 8.0 * gap) / 9.0).floor();
        let max_cell_h: f32 = ((vp_h - 130.0 - 7.0 * gap) / 8.2).floor();
        let cell: f32 = max_cell_w.min(max_cell_h).clamp(26.0, 44.0);
        let grid_w: f32 = 9.0 * cell + 8.0 * gap;
        let header_h: f32 = if compact { 32.0 } else { 38.0 };
        let top_h: f32 = match self.get_container() {
            ContainerScreen::Chest(_) => 3.0 * cell + 2.0 * gap + 22.0,
            ContainerScreen::CraftingTable3x3 => 3.0 * cell + 2.0 * gap + 24.0,
            ContainerScreen::Furnace(_) => 3.0 * cell + 2.0 * gap + 22.0,
            _ => 3.0 * cell + 2.0 * gap + 24.0,
        };
        let inv_h: f32 = 4.0 * cell + 3.0 * gap + 36.0;
        let pw: f32 = pad * 2.0 + grid_w + side_gap + side_w;
        let ph: f32 = (header_h + top_h + inv_h + pad * 2.0).min(vp_h - 16.0);
        let px: f32 = (vp_w - pw) * 0.5;
        let py: f32 = (vp_h - ph) * 0.5;
        let close_s: f32 = if compact { 24.0 } else { 28.0 };
        let close_rect: Rect = Rect::new(px + pw - pad - close_s, py + 8.0, close_s, close_s);
        let left_x: f32 = px + pad;
        let side_x: f32 = left_x + grid_w + side_gap;
        (
            Rect::new(px, py, pw, ph),
            close_rect,
            cell,
            gap,
            left_x,
            side_x,
        )
    }

    /// Computes the narrow-viewport header button that toggles the crafting recipe book / creative picker.
    ///
    /// # Arguments
    ///
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Toggle button hitbox when `vp_w < 680.0` on non-chest screens.
    pub(crate) fn mobile_side_toggle_rect(&self, vp_w: f32, vp_h: f32) -> Option<Rect> {
        if vp_w >= 680.0 || matches!(self.get_container(), ContainerScreen::Chest(_)) {
            return None;
        }
        let (_, close_rect, _, _, _, _): (Rect, Rect, f32, f32, f32, f32) =
            self.modal_layout(vp_w, vp_h);
        let btn_w: f32 = 58.0;
        let btn_h: f32 = close_rect.get_height();
        Some(Rect::new(
            close_rect.get_x() - btn_w - 6.0,
            close_rect.get_y(),
            btn_w,
            btn_h,
        ))
    }

    /// Collects all interactive container slot rectangles for the active screen layout.
    ///
    /// # Arguments
    ///
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    ///
    /// # Returns
    ///
    /// - `Vec<(ContainerSlotRef, Rect)>` - Ordered interactive slots and their hitboxes.
    fn collect_slot_rects(&self, vp_w: f32, vp_h: f32) -> Vec<(ContainerSlotRef, Rect)> {
        let (panel, _, cell, gap, left_x, _): (Rect, Rect, f32, f32, f32, f32) =
            self.modal_layout(vp_w, vp_h);
        let compact: bool = vp_w < 780.0 || vp_h < 560.0;
        let header_h: f32 = if compact { 32.0 } else { 38.0 };
        let top_y: f32 = panel.get_y() + header_h + 18.0;
        let mut out: Vec<(ContainerSlotRef, Rect)> = Vec::with_capacity(68);
        match self.get_container() {
            ContainerScreen::Inventory2x2 | ContainerScreen::None => {
                for a in 0..4_usize {
                    let col: usize = a % 2;
                    let row: usize = a / 2;
                    out.push((
                        ContainerSlotRef::Armor(a),
                        Rect::new(
                            left_x + col as f32 * (cell + gap),
                            top_y + row as f32 * (cell + gap),
                            cell,
                            cell,
                        ),
                    ));
                }
                out.push((
                    ContainerSlotRef::Offhand,
                    Rect::new(
                        left_x + 2.5 * (cell + gap),
                        top_y + (cell + gap) * 0.5,
                        cell,
                        cell,
                    ),
                ));
                let cg_x: f32 = left_x + 4.3 * (cell + gap);
                let cg_idx: [usize; 4] = [0, 1, 3, 4];
                for (i, &grid_i) in cg_idx.iter().enumerate() {
                    let col: usize = i % 2;
                    let row: usize = i / 2;
                    out.push((
                        ContainerSlotRef::CraftGrid(grid_i),
                        Rect::new(
                            cg_x + col as f32 * (cell + gap),
                            top_y + row as f32 * (cell + gap),
                            cell,
                            cell,
                        ),
                    ));
                }
                out.push((
                    ContainerSlotRef::CraftOutput,
                    Rect::new(
                        cg_x + 2.8 * (cell + gap),
                        top_y + (cell + gap) * 0.5,
                        cell,
                        cell,
                    ),
                ));
            }
            ContainerScreen::CraftingTable3x3 => {
                let cg_x: f32 = left_x + 1.5 * (cell + gap);
                for grid_i in 0..9_usize {
                    let col: usize = grid_i % 3;
                    let row: usize = grid_i / 3;
                    out.push((
                        ContainerSlotRef::CraftGrid(grid_i),
                        Rect::new(
                            cg_x + col as f32 * (cell + gap),
                            top_y + row as f32 * (cell + gap),
                            cell,
                            cell,
                        ),
                    ));
                }
                out.push((
                    ContainerSlotRef::CraftOutput,
                    Rect::new(cg_x + 4.2 * (cell + gap), top_y + (cell + gap), cell, cell),
                ));
            }
            ContainerScreen::Furnace(_) => {
                let fx: f32 = left_x + 2.2 * (cell + gap);
                out.push((
                    ContainerSlotRef::FurnaceInput,
                    Rect::new(fx, top_y, cell, cell),
                ));
                out.push((
                    ContainerSlotRef::FurnaceFuel,
                    Rect::new(fx, top_y + 2.0 * (cell + gap), cell, cell),
                ));
                out.push((
                    ContainerSlotRef::FurnaceOutput,
                    Rect::new(fx + 3.2 * (cell + gap), top_y + (cell + gap), cell, cell),
                ));
            }
            ContainerScreen::Chest(_) => {
                for idx in 0..27_usize {
                    let col: usize = idx % 9;
                    let row: usize = idx / 9;
                    out.push((
                        ContainerSlotRef::ChestSlot(idx),
                        Rect::new(
                            left_x + col as f32 * (cell + gap),
                            top_y + row as f32 * (cell + gap),
                            cell,
                            cell,
                        ),
                    ));
                }
            }
            ContainerScreen::BrewingStand(_) => {
                let bx: f32 = left_x + 1.4 * (cell + gap);
                out.push((ContainerSlotRef::BrewFuel, Rect::new(bx, top_y, cell, cell)));
                out.push((
                    ContainerSlotRef::BrewReagent,
                    Rect::new(bx + 2.5 * (cell + gap), top_y, cell, cell),
                ));
                for idx in 0..3_usize {
                    out.push((
                        ContainerSlotRef::BrewBottle(idx),
                        Rect::new(
                            bx + (1.2 + idx as f32 * 1.3) * (cell + gap),
                            top_y + 1.85 * (cell + gap),
                            cell,
                            cell,
                        ),
                    ));
                }
            }
            ContainerScreen::EnchantingTable(_) => {
                let ex: f32 = left_x + 2.2 * (cell + gap);
                out.push((
                    ContainerSlotRef::EnchantTarget,
                    Rect::new(ex, top_y + (cell + gap) * 0.85, cell, cell),
                ));
                out.push((
                    ContainerSlotRef::EnchantLapis,
                    Rect::new(
                        ex + 1.8 * (cell + gap),
                        top_y + (cell + gap) * 0.85,
                        cell,
                        cell,
                    ),
                ));
            }
            ContainerScreen::Anvil(_) => {
                let ax: f32 = left_x + 1.2 * (cell + gap);
                let ay: f32 = top_y + (cell + gap) * 0.85;
                out.push((ContainerSlotRef::AnvilLeft, Rect::new(ax, ay, cell, cell)));
                out.push((
                    ContainerSlotRef::AnvilRight,
                    Rect::new(ax + 2.2 * (cell + gap), ay, cell, cell),
                ));
                out.push((
                    ContainerSlotRef::AnvilOutput,
                    Rect::new(ax + 5.0 * (cell + gap), ay, cell, cell),
                ));
            }
            ContainerScreen::SmithingTable(_) => {
                let sx: f32 = left_x + 1.2 * (cell + gap);
                let sy: f32 = top_y + (cell + gap) * 0.85;
                out.push((ContainerSlotRef::SmithBase, Rect::new(sx, sy, cell, cell)));
                out.push((
                    ContainerSlotRef::SmithUpgrade,
                    Rect::new(sx + 2.2 * (cell + gap), sy, cell, cell),
                ));
                out.push((
                    ContainerSlotRef::SmithOutput,
                    Rect::new(sx + 5.0 * (cell + gap), sy, cell, cell),
                ));
            }
            ContainerScreen::Stonecutter(_) => {
                let cx: f32 = left_x + 2.6 * (cell + gap);
                out.push((
                    ContainerSlotRef::StonecutterInput,
                    Rect::new(cx, top_y + (cell + gap) * 0.85, cell, cell),
                ));
            }
            ContainerScreen::VillagerTrade => {}
        }
        let inv_y: f32 = top_y + 3.0 * cell + 2.0 * gap + 22.0;
        for row in 0..3_usize {
            for col in 0..9_usize {
                let slot_idx: usize = 9 + row * 9 + col;
                out.push((
                    ContainerSlotRef::Inventory(slot_idx),
                    Rect::new(
                        left_x + col as f32 * (cell + gap),
                        inv_y + row as f32 * (cell + gap),
                        cell,
                        cell,
                    ),
                ));
            }
        }
        let hotbar_y: f32 = inv_y + 3.0 * (cell + gap) + 12.0;
        for col in 0..9_usize {
            out.push((
                ContainerSlotRef::Inventory(col),
                Rect::new(left_x + col as f32 * (cell + gap), hotbar_y, cell, cell),
            ));
        }
        out
    }

    /// Returns filtered recipe indices into [`CraftRecipe::all`] for the active category tab.
    ///
    /// # Returns
    ///
    /// - `Vec<usize>` - Matching recipe indices.
    fn filtered_recipe_indices(&self) -> Vec<usize> {
        let cat: Option<RecipeCategory> = self.try_get_recipe_category();
        CraftRecipe::all()
            .iter()
            .enumerate()
            .filter(|&(_, r): &(usize, &CraftRecipe)| {
                cat.is_none_or(|c: RecipeCategory| r.get_category() == c)
            })
            .map(|(i, _): (usize, &CraftRecipe)| i)
            .collect()
    }

    /// Handles primary, secondary, and Shift-clicks inside the open container modal.
    ///
    /// # Arguments
    ///
    /// - `&InputState` - Current frame input state.
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    /// - `GameMode` - Active game mode (controls Creative catalog visibility).
    ///
    /// # Returns
    ///
    /// - `Option<InventoryAction>` - Resolved slot, recipe, creative equip, category, or close action.
    pub(crate) fn handle_click(
        &self,
        input: &InputState,
        vp_w: f32,
        vp_h: f32,
        mode: GameMode,
    ) -> Option<InventoryAction> {
        if !self.get_open() {
            return None;
        }
        let left_click: bool = input.is_button_just_pressed(PointerButton::Primary);
        let right_click: bool = input.is_button_just_pressed(PointerButton::Secondary);
        if !left_click && !right_click {
            return None;
        }
        let ptr: Point = input.get_pointer_position();
        let (panel, close_rect, _, _, left_x, side_x): (Rect, Rect, f32, f32, f32, f32) =
            self.modal_layout(vp_w, vp_h);
        if left_click && (point_in_rect(ptr, close_rect) || !point_in_rect(ptr, panel)) {
            return Some(InventoryAction::Close);
        }
        if left_click
            && let Some(toggle_rect) = self.mobile_side_toggle_rect(vp_w, vp_h)
            && point_in_rect(ptr, toggle_rect)
        {
            return Some(InventoryAction::ToggleSidePanel);
        }
        let narrow_side_mode: bool = vp_w < 680.0
            && !matches!(self.get_container(), ContainerScreen::Chest(_))
            && self.get_mobile_side_open();
        if !narrow_side_mode {
            let shift: bool = input.get_modifiers().get_shift();
            for (slot_ref, rect) in self.collect_slot_rects(vp_w, vp_h) {
                if point_in_rect(ptr, rect) {
                    if shift && left_click {
                        return Some(InventoryAction::SlotShift(slot_ref));
                    }
                    if right_click {
                        return Some(InventoryAction::SlotRight(slot_ref));
                    }
                    return Some(InventoryAction::SlotLeft(slot_ref));
                }
            }
        }
        if !left_click {
            return None;
        }
        let show_side: bool = !matches!(self.get_container(), ContainerScreen::Chest(_))
            && (vp_w >= 680.0 || narrow_side_mode);
        if !show_side {
            return None;
        }
        let compact: bool = vp_w < 780.0 || vp_h < 560.0;
        let pad: f32 = if compact { 12.0 } else { 18.0 };
        let header_h: f32 = if compact { 32.0 } else { 38.0 };
        let eff_side_x: f32 = if narrow_side_mode { left_x } else { side_x };
        let side_w: f32 = (panel.get_x() + panel.get_width() - pad - eff_side_x).max(160.0);
        let side_y: f32 = panel.get_y() + header_h + 10.0;
        if matches!(self.get_container(), ContainerScreen::EnchantingTable(_)) {
            for tier in 0..3_usize {
                let r: Rect =
                    Rect::new(eff_side_x, side_y + 26.0 + tier as f32 * 54.0, side_w, 46.0);
                if point_in_rect(ptr, r) {
                    return Some(InventoryAction::ApplyEnchantOffer(tier));
                }
            }
            return None;
        }
        if matches!(self.get_container(), ContainerScreen::Stonecutter(_)) {
            let row_h: f32 = 28.0;
            for idx in 0..10_usize {
                let r: Rect = Rect::new(
                    eff_side_x,
                    side_y + 24.0 + idx as f32 * (row_h + 4.0),
                    side_w,
                    row_h,
                );
                if point_in_rect(ptr, r) {
                    return Some(InventoryAction::SelectStonecutter(idx));
                }
            }
            return None;
        }
        if matches!(self.get_container(), ContainerScreen::VillagerTrade) {
            let row_h: f32 = 24.0;
            for idx in 0..12_usize {
                let r: Rect = Rect::new(
                    eff_side_x,
                    side_y + 24.0 + idx as f32 * (row_h + 3.0),
                    side_w,
                    row_h,
                );
                if point_in_rect(ptr, r) {
                    return Some(InventoryAction::ExecuteVillagerTrade(idx));
                }
            }
            return None;
        }
        if mode == GameMode::Creative
            && matches!(self.get_container(), ContainerScreen::Inventory2x2)
        {
            let cols: usize = if compact { 5 } else { 6 };
            let c_gap: f32 = 4.0;
            let c_cell: f32 =
                ((side_w - (cols - 1) as f32 * c_gap) / cols as f32).clamp(24.0, 36.0);
            let grid_y: f32 = side_y + 22.0;
            for (i, (item, _)) in self.get_items().iter().enumerate() {
                let col: usize = i % cols;
                let row: usize = i / cols;
                let r: Rect = Rect::new(
                    eff_side_x + col as f32 * (c_cell + c_gap),
                    grid_y + row as f32 * (c_cell + c_gap),
                    c_cell,
                    c_cell,
                );
                if point_in_rect(ptr, r) {
                    return Some(InventoryAction::Equip(*item));
                }
            }
            return None;
        }
        let cats: [Option<RecipeCategory>; 9] = [
            None,
            Some(RecipeCategory::Basics),
            Some(RecipeCategory::Tools),
            Some(RecipeCategory::Combat),
            Some(RecipeCategory::Armor),
            Some(RecipeCategory::Blocks),
            Some(RecipeCategory::Stations),
            Some(RecipeCategory::Brewing),
            Some(RecipeCategory::Dimensions),
        ];
        let tab_cols: usize = 3;
        let tab_w: f32 = (side_w - (tab_cols - 1) as f32 * 4.0) / tab_cols as f32;
        let tab_h: f32 = 18.0;
        for (idx, cat) in cats.iter().enumerate() {
            let col: usize = idx % tab_cols;
            let row: usize = idx / tab_cols;
            let tr: Rect = Rect::new(
                eff_side_x + col as f32 * (tab_w + 4.0),
                side_y + 20.0 + row as f32 * (tab_h + 3.0),
                tab_w,
                tab_h,
            );
            if point_in_rect(ptr, tr) {
                return Some(InventoryAction::SelectCategory(*cat));
            }
        }
        let list_y: f32 = side_y + 88.0;
        let row_h: f32 = 26.0;
        let max_rows: usize = (((panel.get_y() + panel.get_height() - pad - 18.0 - list_y)
            / (row_h + 4.0))
            .floor() as usize)
            .min(11);
        let indices: Vec<usize> = self.filtered_recipe_indices();
        for (vis_idx, &rec_idx) in indices.iter().take(max_rows).enumerate() {
            let rr: Rect = Rect::new(
                eff_side_x,
                list_y + vis_idx as f32 * (row_h + 4.0),
                side_w,
                row_h,
            );
            if point_in_rect(ptr, rr) {
                return Some(InventoryAction::Craft(rec_idx));
            }
        }
        None
    }

    /// Draws the active inventory, crafting table, furnace, or chest modal plus floating cursor stack.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active frame render context.
    /// - `[f32; 2]` - Viewport `[width, height]` in logical points.
    /// - `Point` - Current pointer coordinates for hover highlights and cursor stack.
    /// - `GameMode` - Active game mode.
    /// - `&PlayerInventory` - Live player inventory, armor, offhand, crafting grid, and cursor.
    /// - `&BlockEntityStore` - World chest and furnace states.
    pub(crate) fn draw(
        &self,
        ctx: &mut GameRenderContext<'_>,
        vp: [f32; 2],
        ptr: Point,
        mode: GameMode,
        inv: &PlayerInventory,
        entities: &BlockEntityStore,
    ) {
        if !self.get_open() {
            return;
        }
        let vp_w: f32 = vp[0];
        let vp_h: f32 = vp[1];
        ctx.fill_rect(
            Rect::new(0.0, 0.0, vp_w, vp_h),
            Color::rgba(10, 12, 16, 142),
        );
        let (panel, close_rect, cell, gap, left_x, side_x): (Rect, Rect, f32, f32, f32, f32) =
            self.modal_layout(vp_w, vp_h);
        let compact: bool = vp_w < 780.0 || vp_h < 560.0;
        let pad: f32 = if compact { 12.0 } else { 18.0 };
        let header_h: f32 = if compact { 32.0 } else { 38.0 };
        let stone_body: Color = Color::rgba(48, 52, 58, 248);
        let stone_hl: Color = Color::rgba(112, 118, 128, 226);
        let stone_sh: Color = Color::rgba(26, 29, 34, 250);
        let stone_out: Color = Color::rgba(12, 14, 18, 252);
        let oak_body: Color = Color::rgba(104, 74, 46, 244);
        let oak_hl: Color = Color::rgba(148, 110, 72, 226);
        let oak_sh: Color = Color::rgba(62, 42, 24, 248);
        draw_voxel_panel(ctx, panel, stone_body, stone_hl, stone_sh, stone_out);
        draw_voxel_panel(
            ctx,
            Rect::new(
                panel.get_x() + 4.0,
                panel.get_y() + 4.0,
                panel.get_width() - 8.0,
                header_h,
            ),
            oak_body,
            oak_hl,
            oak_sh,
            stone_out,
        );
        let title_str: &str = if vp_w < 680.0 {
            match self.get_container() {
                ContainerScreen::CraftingTable3x3 => UI_TABLE_TITLE_SHORT,
                ContainerScreen::Furnace(_) => UI_FURNACE_TITLE_SHORT,
                ContainerScreen::Chest(_) => UI_CHEST_TITLE_SHORT,
                ContainerScreen::BrewingStand(_) => UI_BREWING_TITLE_SHORT,
                ContainerScreen::EnchantingTable(_) => UI_ENCHANT_TITLE_SHORT,
                ContainerScreen::Anvil(_) => UI_ANVIL_TITLE_SHORT,
                ContainerScreen::SmithingTable(_) => UI_SMITHING_TITLE_SHORT,
                ContainerScreen::Stonecutter(_) => UI_STONECUTTER_TITLE_SHORT,
                ContainerScreen::VillagerTrade => UI_TRADING_TITLE_SHORT,
                ContainerScreen::Inventory2x2 | ContainerScreen::None => UI_INVENTORY_TITLE_SHORT,
            }
        } else {
            match self.get_container() {
                ContainerScreen::CraftingTable3x3 => UI_TABLE_TITLE,
                ContainerScreen::Furnace(_) => UI_FURNACE_TITLE,
                ContainerScreen::Chest(_) => UI_CHEST_TITLE,
                ContainerScreen::BrewingStand(_) => UI_BREWING_TITLE,
                ContainerScreen::EnchantingTable(_) => UI_ENCHANT_TITLE,
                ContainerScreen::Anvil(_) => UI_ANVIL_TITLE,
                ContainerScreen::SmithingTable(_) => UI_SMITHING_TITLE,
                ContainerScreen::Stonecutter(_) => UI_STONECUTTER_TITLE,
                ContainerScreen::VillagerTrade => UI_TRADING_TITLE,
                ContainerScreen::Inventory2x2 | ContainerScreen::None => UI_INVENTORY_TITLE,
            }
        };
        let title_f: f32 = if compact { 11.5 } else { 13.5 };
        ctx.draw_text(
            Point::new(
                left_x,
                panel.get_y() + 4.0 + (header_h - title_f * 1.25) * 0.5,
            ),
            title_str.to_string(),
            title_f,
            Color::rgba(255, 248, 224, 255),
        );
        if let Some(toggle_rect) = self.mobile_side_toggle_rect(vp_w, vp_h) {
            let hov: bool = point_in_rect(ptr, toggle_rect);
            let active: bool = self.get_mobile_side_open();
            let toggle_label: &str = if active {
                UI_TOGGLE_SLOTS_ZH
            } else if mode == GameMode::Creative
                && matches!(self.get_container(), ContainerScreen::Inventory2x2)
            {
                UI_TOGGLE_CATALOG_ZH
            } else {
                UI_TOGGLE_RECIPES_ZH
            };
            draw_voxel_panel(
                ctx,
                toggle_rect,
                if active || hov {
                    Color::rgba(60, 133, 39, 244)
                } else {
                    Color::rgba(56, 62, 70, 240)
                },
                if active || hov {
                    Color::rgba(124, 212, 92, 232)
                } else {
                    Color::rgba(120, 128, 138, 220)
                },
                Color::rgba(26, 32, 24, 246),
                stone_out,
            );
            draw_centered_in_rect(
                ctx,
                toggle_rect,
                toggle_label,
                10.5,
                Color::rgba(250, 252, 246, 255),
            );
        }
        draw_voxel_close_icon(ctx, close_rect);
        let narrow_side_mode: bool = vp_w < 680.0
            && !matches!(self.get_container(), ContainerScreen::Chest(_))
            && self.get_mobile_side_open();
        let top_y: f32 = panel.get_y() + header_h + 18.0;
        let inv_y: f32 = top_y + 3.0 * cell + 2.0 * gap + 22.0;
        let active_chest: Option<&ChestState> = match self.get_container() {
            ContainerScreen::Chest(pos) => entities.get_chests().get(&pos),
            _ => None,
        };
        let active_furnace: Option<&FurnaceState> = match self.get_container() {
            ContainerScreen::Furnace(pos) => entities.get_furnaces().get(&pos),
            _ => None,
        };
        let active_brew: Option<&BrewingStandState> = match self.get_container() {
            ContainerScreen::BrewingStand(pos) => entities.get_brewing_stands().get(&pos),
            _ => None,
        };
        let active_enchant: Option<&EnchantingState> = match self.get_container() {
            ContainerScreen::EnchantingTable(pos) => entities.get_enchanting_tables().get(&pos),
            _ => None,
        };
        let active_anvil: Option<&AnvilState> = match self.get_container() {
            ContainerScreen::Anvil(pos) => entities.get_anvils().get(&pos),
            _ => None,
        };
        let active_smith: Option<&SmithingState> = match self.get_container() {
            ContainerScreen::SmithingTable(pos) => entities.get_smithing_tables().get(&pos),
            _ => None,
        };
        let active_cutter: Option<ItemStack> = match self.get_container() {
            ContainerScreen::Stonecutter(pos) => entities
                .get_stonecutter_inputs()
                .get(&pos)
                .copied()
                .flatten(),
            _ => None,
        };
        if !narrow_side_mode {
            match self.get_container() {
                ContainerScreen::Inventory2x2 | ContainerScreen::None => {
                    ctx.draw_text(
                        Point::new(left_x, top_y - 14.0),
                        UI_ARMOR_HEADER_ZH.to_string(),
                        11.0,
                        Color::rgba(220, 232, 242, 238),
                    );
                    ctx.draw_text(
                        Point::new(left_x + 4.3 * (cell + gap), top_y - 14.0),
                        UI_CRAFT_GRID_HEADER_ZH.to_string(),
                        11.0,
                        Color::rgba(164, 244, 126, 245),
                    );
                    let arr_x: f32 = left_x + 6.32 * (cell + gap);
                    let arr_end: f32 = arr_x + cell * 0.56;
                    let arr_y: f32 = top_y + (cell + gap) * 0.5 + cell * 0.5;
                    let arr_col: Color = Color::rgba(164, 244, 126, 245);
                    ctx.draw_line(
                        Point::new(arr_x, arr_y),
                        Point::new(arr_end, arr_y),
                        2.5,
                        arr_col,
                    );
                    ctx.draw_line(
                        Point::new(arr_end - 6.0, arr_y - 5.5),
                        Point::new(arr_end, arr_y),
                        2.5,
                        arr_col,
                    );
                    ctx.draw_line(
                        Point::new(arr_end - 6.0, arr_y + 5.5),
                        Point::new(arr_end, arr_y),
                        2.5,
                        arr_col,
                    );
                }
                ContainerScreen::CraftingTable3x3 => {
                    ctx.draw_text(
                        Point::new(left_x + 1.5 * (cell + gap), top_y - 14.0),
                        UI_CRAFT_GRID_HEADER_ZH.to_string(),
                        11.0,
                        Color::rgba(164, 244, 126, 245),
                    );
                    let arr_x: f32 = left_x + 4.65 * (cell + gap);
                    let arr_end: f32 = arr_x + cell * 0.72;
                    let arr_y: f32 = top_y + (cell + gap) + cell * 0.5;
                    let arr_col: Color = Color::rgba(164, 244, 126, 245);
                    ctx.draw_line(
                        Point::new(arr_x, arr_y),
                        Point::new(arr_end, arr_y),
                        2.5,
                        arr_col,
                    );
                    ctx.draw_line(
                        Point::new(arr_end - 6.5, arr_y - 6.0),
                        Point::new(arr_end, arr_y),
                        2.5,
                        arr_col,
                    );
                    ctx.draw_line(
                        Point::new(arr_end - 6.5, arr_y + 6.0),
                        Point::new(arr_end, arr_y),
                        2.5,
                        arr_col,
                    );
                }
                ContainerScreen::Furnace(_) => {
                    let fx: f32 = left_x + 2.2 * (cell + gap);
                    let burn_r: f32 = active_furnace.map_or(0.0, |f: &FurnaceState| f.burn_ratio());
                    let smelt_r: f32 =
                        active_furnace.map_or(0.0, |f: &FurnaceState| f.smelt_ratio());
                    let flame_y: f32 = top_y + cell + gap + 4.0;
                    let flame_h: f32 = (cell - 8.0).max(16.0);
                    ctx.fill_rect(
                        Rect::new(fx + cell * 0.25, flame_y, cell * 0.5, flame_h),
                        Color::rgba(24, 24, 28, 224),
                    );
                    if burn_r > 0.01 {
                        let fh: f32 = flame_h * burn_r.clamp(0.0, 1.0);
                        ctx.fill_rect(
                            Rect::new(fx + cell * 0.25, flame_y + flame_h - fh, cell * 0.5, fh),
                            Color::rgba(255, 148, 42, 250),
                        );
                    }
                    let prog_x: f32 = fx + cell + gap * 2.0 + 6.0;
                    let prog_y: f32 = top_y + (cell + gap) + cell * 0.35;
                    let prog_w: f32 = (cell * 1.9).max(48.0);
                    ctx.fill_rect(
                        Rect::new(prog_x, prog_y, prog_w, 10.0),
                        Color::rgba(24, 28, 34, 232),
                    );
                    ctx.fill_rect(
                        Rect::new(
                            prog_x + 1.0,
                            prog_y + 1.0,
                            (prog_w - 2.0) * smelt_r.clamp(0.0, 1.0),
                            8.0,
                        ),
                        Color::rgba(128, 236, 98, 250),
                    );
                    ctx.draw_text(
                        Point::new(left_x, top_y - 14.0),
                        UI_FURNACE_HINT_ZH.to_string(),
                        10.5,
                        Color::rgba(244, 220, 168, 238),
                    );
                    ctx.draw_text(
                        Point::new(fx - 34.0, top_y + cell * 0.3),
                        UI_FURNACE_IN_ZH.to_string(),
                        10.5,
                        Color::rgba(220, 228, 234, 225),
                    );
                    ctx.draw_text(
                        Point::new(fx - 34.0, top_y + 2.0 * (cell + gap) + cell * 0.3),
                        UI_FURNACE_FUEL_ZH.to_string(),
                        10.5,
                        Color::rgba(252, 186, 114, 228),
                    );
                    ctx.draw_text(
                        Point::new(fx + 3.2 * (cell + gap), top_y + (cell + gap) - 14.0),
                        UI_FURNACE_OUT_ZH.to_string(),
                        10.5,
                        Color::rgba(164, 244, 126, 238),
                    );
                }
                ContainerScreen::Chest(_) => {
                    ctx.draw_text(
                        Point::new(left_x, top_y - 14.0),
                        UI_CHEST_HINT_ZH.to_string(),
                        10.5,
                        Color::rgba(232, 218, 182, 235),
                    );
                }
                ContainerScreen::BrewingStand(_) => {
                    let bx: f32 = left_x + 1.4 * (cell + gap);
                    let brew_r: f32 = active_brew.map_or(0.0, BrewingStandState::brew_ratio);
                    let fuel_ch: u8 = active_brew.map_or(0, BrewingStandState::get_fuel_charges);
                    ctx.draw_text(
                        Point::new(left_x, top_y - 14.0),
                        UI_BREW_HINT_ZH.to_string(),
                        10.0,
                        Color::rgba(218, 198, 255, 240),
                    );
                    ctx.draw_text(
                        Point::new(bx, top_y + cell + 4.0),
                        format!("{UI_BREW_FUEL_ZH} {fuel_ch}/20"),
                        9.5,
                        Color::rgba(255, 196, 98, 240),
                    );
                    ctx.draw_text(
                        Point::new(bx + 3.6 * (cell + gap), top_y + cell * 0.3),
                        UI_BREW_REAGENT_ZH.to_string(),
                        10.0,
                        Color::rgba(220, 232, 248, 235),
                    );
                    let bar_x: f32 = bx + 2.1 * (cell + gap);
                    let bar_y: f32 = top_y + cell + 5.0;
                    let bar_w: f32 = (cell * 1.8).max(64.0);
                    let bar_h: f32 = 12.0;
                    ctx.fill_rect(
                        Rect::new(bar_x, bar_y, bar_w, bar_h),
                        Color::rgba(22, 16, 36, 242),
                    );
                    let fill_w: f32 = (bar_w - 2.0) * brew_r.clamp(0.0, 1.0);
                    if fill_w > 1.0 {
                        ctx.fill_rect(
                            Rect::new(bar_x + 1.0, bar_y + 1.0, fill_w, bar_h - 2.0),
                            Color::rgba(216, 86, 255, 252),
                        );
                        ctx.fill_rect(
                            Rect::new(bar_x + 1.0, bar_y + 1.0, fill_w, 3.0),
                            Color::rgba(250, 192, 255, 248),
                        );
                    }
                    ctx.stroke_rect(
                        Rect::new(bar_x, bar_y, bar_w, bar_h),
                        1.0,
                        Color::rgba(164, 112, 224, 232),
                    );
                    ctx.draw_text(
                        Point::new(bar_x + bar_w + 6.0, bar_y - 1.0),
                        format!("{:.0}%", brew_r.clamp(0.0, 1.0) * 100.0),
                        10.0,
                        Color::rgba(240, 198, 255, 248),
                    );
                    ctx.draw_text(
                        Point::new(bx + 1.2 * (cell + gap), top_y + 1.85 * (cell + gap) - 13.0),
                        UI_BREW_BOTTLES_ZH.to_string(),
                        10.0,
                        Color::rgba(164, 236, 255, 235),
                    );
                }
                ContainerScreen::EnchantingTable(_) => {
                    let shelves: u8 =
                        active_enchant.map_or(0, EnchantingState::get_bookshelf_count);
                    ctx.draw_text(
                        Point::new(left_x, top_y - 14.0),
                        format!("{UI_ENCHANT_HINT_ZH} · 书架 {shelves}/15"),
                        10.0,
                        Color::rgba(198, 174, 255, 245),
                    );
                    let ex: f32 = left_x + 2.2 * (cell + gap);
                    ctx.draw_text(
                        Point::new(ex, top_y + (cell + gap) * 0.85 - 14.0),
                        UI_ENCHANT_ITEM_ZH.to_string(),
                        10.0,
                        Color::rgba(232, 238, 246, 235),
                    );
                    ctx.draw_text(
                        Point::new(ex + 1.8 * (cell + gap), top_y + (cell + gap) * 0.85 - 14.0),
                        UI_ENCHANT_LAPIS_ZH.to_string(),
                        10.0,
                        Color::rgba(128, 178, 255, 242),
                    );
                }
                ContainerScreen::Anvil(_) => {
                    let ax: f32 = left_x + 1.2 * (cell + gap);
                    let ay: f32 = top_y + (cell + gap) * 0.85;
                    ctx.draw_text(
                        Point::new(left_x, top_y - 14.0),
                        UI_ANVIL_HINT_ZH.to_string(),
                        10.0,
                        Color::rgba(224, 232, 242, 238),
                    );
                    ctx.draw_text(
                        Point::new(ax, ay - 14.0),
                        UI_ANVIL_LEFT_ZH.to_string(),
                        10.0,
                        Color::rgba(220, 228, 236, 232),
                    );
                    ctx.draw_text(
                        Point::new(ax + 2.2 * (cell + gap), ay - 14.0),
                        UI_ANVIL_RIGHT_ZH.to_string(),
                        10.0,
                        Color::rgba(220, 228, 236, 232),
                    );
                    ctx.draw_text(
                        Point::new(ax + 5.0 * (cell + gap), ay - 14.0),
                        UI_ANVIL_OUT_ZH.to_string(),
                        10.0,
                        Color::rgba(164, 244, 126, 242),
                    );
                    if let Some((_, xp_cost)) = active_anvil.and_then(AnvilState::preview_output) {
                        ctx.draw_text(
                            Point::new(ax + 3.6 * (cell + gap), ay + cell + 6.0),
                            format!("消耗 {xp_cost} 级经验"),
                            10.5,
                            Color::rgba(166, 248, 118, 248),
                        );
                    }
                }
                ContainerScreen::SmithingTable(_) => {
                    let sx: f32 = left_x + 1.2 * (cell + gap);
                    let sy: f32 = top_y + (cell + gap) * 0.85;
                    ctx.draw_text(
                        Point::new(left_x, top_y - 14.0),
                        UI_SMITH_HINT_ZH.to_string(),
                        10.0,
                        Color::rgba(248, 212, 168, 240),
                    );
                    ctx.draw_text(
                        Point::new(sx, sy - 14.0),
                        UI_SMITH_BASE_ZH.to_string(),
                        10.0,
                        Color::rgba(220, 228, 236, 232),
                    );
                    ctx.draw_text(
                        Point::new(sx + 2.2 * (cell + gap), sy - 14.0),
                        UI_SMITH_INGOT_ZH.to_string(),
                        10.0,
                        Color::rgba(242, 178, 224, 238),
                    );
                    ctx.draw_text(
                        Point::new(sx + 5.0 * (cell + gap), sy - 14.0),
                        UI_SMITH_OUT_ZH.to_string(),
                        10.0,
                        Color::rgba(164, 244, 126, 242),
                    );
                }
                ContainerScreen::Stonecutter(_) => {
                    let cx: f32 = left_x + 2.6 * (cell + gap);
                    ctx.draw_text(
                        Point::new(left_x, top_y - 14.0),
                        UI_CUTTER_HINT_ZH.to_string(),
                        10.0,
                        Color::rgba(220, 230, 238, 238),
                    );
                    ctx.draw_text(
                        Point::new(cx, top_y + (cell + gap) * 0.85 - 14.0),
                        UI_CUTTER_IN_ZH.to_string(),
                        10.0,
                        Color::rgba(228, 234, 242, 235),
                    );
                }
                ContainerScreen::VillagerTrade => {
                    ctx.draw_text(
                        Point::new(left_x, top_y - 14.0),
                        UI_TRADING_HINT_ZH.to_string(),
                        10.5,
                        Color::rgba(146, 246, 164, 245),
                    );
                    let emeralds: u16 = inv.count_item(HotbarItem::Emerald);
                    ctx.draw_text(
                        Point::new(left_x, top_y + 18.0),
                        format!("当前背包绿宝石: {emeralds} 颗 · 点击右侧交易行实时成交"),
                        12.0,
                        Color::rgba(104, 242, 134, 250),
                    );
                }
            }
            ctx.draw_text(
                Point::new(left_x, inv_y - 15.0),
                UI_BACKPACK_TAG_ZH.to_string(),
                10.5,
                Color::rgba(208, 218, 224, 232),
            );
            let craft_kind: CraftingKind = match self.get_container() {
                ContainerScreen::CraftingTable3x3 => CraftingKind::Table3x3,
                _ => CraftingKind::Player2x2,
            };
            let craft_preview: Option<ItemStack> = inv
                .evaluate_grid_recipe(craft_kind)
                .map(|(it, cnt): (HotbarItem, u16)| ItemStack::new_full(it, cnt));
            let show_counts: bool = mode != GameMode::Creative;
            for (slot_ref, rect) in self.collect_slot_rects(vp_w, vp_h) {
                let hovered: bool = point_in_rect(ptr, rect);
                let is_hotbar_sel: bool = matches!(slot_ref, ContainerSlotRef::Inventory(i) if i == inv.get_selected_hotbar());
                let bg: Color = if hovered {
                    Color::rgba(70, 82, 96, 244)
                } else if matches!(
                    slot_ref,
                    ContainerSlotRef::CraftOutput | ContainerSlotRef::FurnaceOutput
                ) {
                    Color::rgba(42, 62, 46, 242)
                } else {
                    Color::rgba(32, 36, 42, 240)
                };
                draw_voxel_slot(ctx, rect, is_hotbar_sel, bg);
                let stack_opt: Option<ItemStack> = match slot_ref {
                    ContainerSlotRef::CraftOutput => craft_preview,
                    ContainerSlotRef::BrewReagent => {
                        active_brew.and_then(BrewingStandState::try_get_reagent)
                    }
                    ContainerSlotRef::BrewFuel => {
                        active_brew.and_then(BrewingStandState::try_get_fuel)
                    }
                    ContainerSlotRef::BrewBottle(idx) => {
                        active_brew.and_then(|b: &BrewingStandState| {
                            b.get_bottles().get(idx).copied().flatten()
                        })
                    }
                    ContainerSlotRef::EnchantTarget => {
                        active_enchant.and_then(EnchantingState::try_get_target)
                    }
                    ContainerSlotRef::EnchantLapis => {
                        active_enchant.and_then(EnchantingState::try_get_lapis)
                    }
                    ContainerSlotRef::AnvilLeft => active_anvil.and_then(AnvilState::try_get_left),
                    ContainerSlotRef::AnvilRight => {
                        active_anvil.and_then(AnvilState::try_get_right)
                    }
                    ContainerSlotRef::AnvilOutput => active_anvil
                        .and_then(AnvilState::preview_output)
                        .map(|(st, _): (ItemStack, u32)| st),
                    ContainerSlotRef::SmithBase => {
                        active_smith.and_then(SmithingState::try_get_base)
                    }
                    ContainerSlotRef::SmithUpgrade => {
                        active_smith.and_then(SmithingState::try_get_upgrade)
                    }
                    ContainerSlotRef::SmithOutput => {
                        active_smith.and_then(SmithingState::preview_output)
                    }
                    ContainerSlotRef::StonecutterInput => active_cutter,
                    other => inv.read_slot(other, active_chest, active_furnace),
                };
                if let Some(stack) = stack_opt {
                    let icon: ImageBuffer = self.icon_for(stack.get_item());
                    draw_item_stack_overlay(ctx, rect, stack, &icon, show_counts);
                } else {
                    match slot_ref {
                        ContainerSlotRef::Armor(idx) if idx < 4 => {
                            draw_centered_in_rect(
                                ctx,
                                rect,
                                UI_ARMOR_SLOT_TAGS[idx],
                                11.5,
                                Color::rgba(204, 218, 232, 230),
                            );
                        }
                        ContainerSlotRef::Offhand => {
                            draw_centered_in_rect(
                                ctx,
                                rect,
                                UI_OFFHAND_TAG_ZH,
                                11.5,
                                Color::rgba(204, 218, 232, 230),
                            );
                        }
                        _ => {}
                    }
                }
            }
        }
        let show_side: bool = !matches!(self.get_container(), ContainerScreen::Chest(_))
            && (vp_w >= 680.0 || narrow_side_mode);
        if show_side {
            let eff_side_x: f32 = if narrow_side_mode { left_x } else { side_x };
            let side_w: f32 = (panel.get_x() + panel.get_width() - pad - eff_side_x).max(160.0);
            let side_y: f32 = panel.get_y() + header_h + 10.0;
            let side_h: f32 = (panel.get_y() + panel.get_height() - pad - side_y).max(120.0);
            draw_voxel_slot(
                ctx,
                Rect::new(eff_side_x - 4.0, side_y - 4.0, side_w + 8.0, side_h + 8.0),
                false,
                Color::rgba(28, 32, 38, 228),
            );
            if matches!(self.get_container(), ContainerScreen::EnchantingTable(_)) {
                ctx.draw_text(
                    Point::new(eff_side_x, side_y),
                    UI_ENCHANT_TITLE_SHORT.to_string(),
                    11.5,
                    Color::rgba(208, 174, 255, 250),
                );
                let offers: [Option<EnchantOffer>; 3] =
                    active_enchant.map_or([None; 3], EnchantingState::offers);
                let mut any_offer: bool = false;
                for (tier, opt_offer) in offers.iter().enumerate() {
                    let r: Rect =
                        Rect::new(eff_side_x, side_y + 26.0 + tier as f32 * 54.0, side_w, 46.0);
                    let hov: bool = point_in_rect(ptr, r);
                    if let Some(offer) = opt_offer {
                        any_offer = true;
                        draw_voxel_slot(
                            ctx,
                            r,
                            hov,
                            if hov {
                                Color::rgba(82, 58, 126, 246)
                            } else {
                                Color::rgba(52, 38, 86, 240)
                            },
                        );
                        let line1: String =
                            format!("{} Lv.{}", offer.get_enchant().name_zh(), offer.get_level());
                        let line2: String = format!(
                            "消耗 {}级经验 · {}青金石",
                            offer.get_xp_cost(),
                            offer.get_lapis_cost()
                        );
                        ctx.draw_text(
                            Point::new(r.get_x() + 10.0, r.get_y() + 6.0),
                            line1,
                            11.5,
                            Color::rgba(244, 224, 255, 255),
                        );
                        ctx.draw_text(
                            Point::new(r.get_x() + 10.0, r.get_y() + 24.0),
                            line2,
                            10.0,
                            Color::rgba(154, 242, 134, 242),
                        );
                    } else {
                        draw_voxel_slot(ctx, r, false, Color::rgba(32, 34, 42, 220));
                    }
                }
                if !any_offer {
                    draw_centered_in_rect(
                        ctx,
                        Rect::new(eff_side_x, side_y + 196.0, side_w, 24.0),
                        UI_ENCHANT_EMPTY_ZH,
                        10.5,
                        Color::rgba(186, 192, 208, 225),
                    );
                }
            } else if matches!(self.get_container(), ContainerScreen::Stonecutter(_)) {
                ctx.draw_text(
                    Point::new(eff_side_x, side_y),
                    UI_STONECUTTER_TITLE_SHORT.to_string(),
                    11.5,
                    Color::rgba(218, 232, 246, 248),
                );
                let offers: Vec<StonecutterOffer> = active_cutter
                    .map_or_else(Vec::new, |st: ItemStack| {
                        StonecutterOffer::offers_for(st.get_item())
                    });
                if offers.is_empty() {
                    draw_centered_in_rect(
                        ctx,
                        Rect::new(eff_side_x, side_y + 44.0, side_w, 24.0),
                        UI_CUTTER_EMPTY_ZH,
                        10.5,
                        Color::rgba(186, 194, 208, 225),
                    );
                } else {
                    let row_h: f32 = 28.0;
                    for (idx, offer) in offers.iter().take(10).enumerate() {
                        let r: Rect = Rect::new(
                            eff_side_x,
                            side_y + 24.0 + idx as f32 * (row_h + 4.0),
                            side_w,
                            row_h,
                        );
                        let hov: bool = point_in_rect(ptr, r);
                        draw_voxel_slot(
                            ctx,
                            r,
                            hov,
                            if hov {
                                Color::rgba(62, 96, 74, 246)
                            } else {
                                Color::rgba(40, 48, 56, 238)
                            },
                        );
                        let icon: ImageBuffer = self.icon_for(offer.get_output_item());
                        ctx.draw_image(
                            Rect::new(r.get_x() + 4.0, r.get_y() + 4.0, 20.0, 20.0),
                            icon,
                        );
                        ctx.draw_text(
                            Point::new(r.get_x() + 28.0, r.get_y() + 7.0),
                            format!(
                                "{} x{}",
                                offer.get_output_item().name_zh(),
                                offer.get_output_count()
                            ),
                            10.5,
                            Color::rgba(244, 250, 246, 252),
                        );
                    }
                }
            } else if matches!(self.get_container(), ContainerScreen::VillagerTrade) {
                ctx.draw_text(
                    Point::new(eff_side_x, side_y),
                    UI_TRADING_TITLE_SHORT.to_string(),
                    11.5,
                    Color::rgba(134, 248, 152, 250),
                );
                let row_h: f32 = 24.0;
                for (idx, trade) in VillagerTrade::all().iter().take(12).enumerate() {
                    let r: Rect = Rect::new(
                        eff_side_x,
                        side_y + 24.0 + idx as f32 * (row_h + 3.0),
                        side_w,
                        row_h,
                    );
                    let afford: bool =
                        inv.count_item(trade.get_cost_item()) >= trade.get_cost_count();
                    let hov: bool = point_in_rect(ptr, r);
                    let fill: Color = if afford {
                        if hov {
                            Color::rgba(54, 118, 62, 246)
                        } else {
                            Color::rgba(42, 86, 48, 240)
                        }
                    } else {
                        Color::rgba(38, 40, 46, 232)
                    };
                    draw_voxel_slot(ctx, r, false, fill);
                    let icon: ImageBuffer = self.icon_for(trade.get_reward_item());
                    ctx.draw_image(
                        Rect::new(r.get_x() + 3.0, r.get_y() + 2.0, 20.0, 20.0),
                        icon,
                    );
                    let txt: String = format!(
                        "{}{} → {}x{}",
                        trade.get_cost_count(),
                        trade.get_cost_item().name_zh(),
                        trade.get_reward_item().name_zh(),
                        trade.get_reward_count()
                    );
                    ctx.draw_text(
                        Point::new(r.get_x() + 26.0, r.get_y() + 5.0),
                        txt,
                        9.5,
                        if afford {
                            Color::rgba(246, 255, 242, 255)
                        } else {
                            Color::rgba(176, 182, 194, 220)
                        },
                    );
                }
            } else if mode == GameMode::Creative
                && matches!(self.get_container(), ContainerScreen::Inventory2x2)
            {
                ctx.draw_text(
                    Point::new(eff_side_x, side_y),
                    UI_CREATIVE_PICKER_ZH.to_string(),
                    11.0,
                    Color::rgba(255, 238, 164, 248),
                );
                let cols: usize = if compact { 5 } else { 6 };
                let c_gap: f32 = 4.0;
                let c_cell: f32 =
                    ((side_w - (cols - 1) as f32 * c_gap) / cols as f32).clamp(24.0, 36.0);
                let grid_y: f32 = side_y + 22.0;
                for (i, (_, icon)) in self.get_items().iter().enumerate() {
                    let col: usize = i % cols;
                    let row: usize = i / cols;
                    let r: Rect = Rect::new(
                        eff_side_x + col as f32 * (c_cell + c_gap),
                        grid_y + row as f32 * (c_cell + c_gap),
                        c_cell,
                        c_cell,
                    );
                    if r.get_y() + r.get_height() > side_y + side_h {
                        break;
                    }
                    let hov: bool = point_in_rect(ptr, r);
                    draw_voxel_slot(
                        ctx,
                        r,
                        hov,
                        if hov {
                            Color::rgba(66, 78, 90, 244)
                        } else {
                            Color::rgba(34, 38, 46, 238)
                        },
                    );
                    let ip: f32 = (c_cell * 0.14).clamp(2.5, 5.0);
                    ctx.draw_image(
                        Rect::new(
                            r.get_x() + ip,
                            r.get_y() + ip,
                            c_cell - ip * 2.0,
                            c_cell - ip * 2.0,
                        ),
                        icon.clone(),
                    );
                }
            } else {
                let indices: Vec<usize> = self.filtered_recipe_indices();
                let list_y: f32 = side_y + 88.0;
                let row_h: f32 = 26.0;
                let max_rows: usize =
                    (((side_y + side_h - 18.0 - list_y) / (row_h + 4.0)).floor() as usize).min(11);
                let shown_cnt: usize = indices.len().min(max_rows);
                ctx.draw_text(
                    Point::new(eff_side_x, side_y),
                    format!("{UI_RECIPE_BOOK_TITLE} ({shown_cnt}/{})", indices.len()),
                    10.5,
                    Color::rgba(162, 244, 122, 248),
                );
                let cats: [(Option<RecipeCategory>, &str); 9] = [
                    (None, UI_CAT_ALL_ZH),
                    (
                        Some(RecipeCategory::Basics),
                        RecipeCategory::Basics.name_zh(),
                    ),
                    (Some(RecipeCategory::Tools), RecipeCategory::Tools.name_zh()),
                    (
                        Some(RecipeCategory::Combat),
                        RecipeCategory::Combat.name_zh(),
                    ),
                    (Some(RecipeCategory::Armor), RecipeCategory::Armor.name_zh()),
                    (
                        Some(RecipeCategory::Blocks),
                        RecipeCategory::Blocks.name_zh(),
                    ),
                    (
                        Some(RecipeCategory::Stations),
                        RecipeCategory::Stations.name_zh(),
                    ),
                    (
                        Some(RecipeCategory::Brewing),
                        RecipeCategory::Brewing.name_zh(),
                    ),
                    (
                        Some(RecipeCategory::Dimensions),
                        RecipeCategory::Dimensions.name_zh(),
                    ),
                ];
                let tab_cols: usize = 3;
                let tab_w: f32 = (side_w - (tab_cols - 1) as f32 * 4.0) / tab_cols as f32;
                let tab_h: f32 = 18.0;
                for (idx, &(cat, label)) in cats.iter().enumerate() {
                    let col: usize = idx % tab_cols;
                    let row: usize = idx / tab_cols;
                    let tr: Rect = Rect::new(
                        eff_side_x + col as f32 * (tab_w + 4.0),
                        side_y + 20.0 + row as f32 * (tab_h + 3.0),
                        tab_w,
                        tab_h,
                    );
                    let active: bool = self.try_get_recipe_category() == cat;
                    draw_voxel_slot(
                        ctx,
                        tr,
                        active,
                        if active {
                            Color::rgba(58, 98, 56, 244)
                        } else {
                            Color::rgba(38, 42, 50, 236)
                        },
                    );
                    draw_centered_in_rect(ctx, tr, label, 9.0, Color::rgba(244, 248, 244, 248));
                }
                let table_open: bool =
                    matches!(self.get_container(), ContainerScreen::CraftingTable3x3);
                let creative: bool = mode == GameMode::Creative;
                for (vis_idx, &rec_idx) in indices.iter().take(max_rows).enumerate() {
                    let Some(recipe) = CraftRecipe::all().get(rec_idx) else {
                        continue;
                    };
                    let rr: Rect = Rect::new(
                        eff_side_x,
                        list_y + vis_idx as f32 * (row_h + 4.0),
                        side_w,
                        row_h,
                    );
                    let craftable: bool = inv.can_craft_recipe(recipe, table_open, creative);
                    let hov: bool = point_in_rect(ptr, rr);
                    let fill: Color = if craftable {
                        if hov {
                            Color::rgba(62, 114, 58, 246)
                        } else {
                            Color::rgba(46, 84, 48, 240)
                        }
                    } else if hov {
                        Color::rgba(56, 52, 56, 236)
                    } else {
                        Color::rgba(38, 40, 46, 232)
                    };
                    draw_voxel_slot(ctx, rr, false, fill);
                    let out_icon: ImageBuffer = self.icon_for(recipe.get_output_item());
                    ctx.draw_image(
                        Rect::new(rr.get_x() + 4.0, rr.get_y() + 3.0, 20.0, 20.0),
                        out_icon,
                    );
                    let rec_txt: String =
                        format!("{} x{}", recipe.get_name_zh(), recipe.get_output_count());
                    ctx.draw_text(
                        Point::new(rr.get_x() + 28.0, rr.get_y() + 6.0),
                        rec_txt,
                        10.0,
                        if craftable {
                            Color::rgba(248, 255, 242, 255)
                        } else {
                            Color::rgba(186, 192, 202, 224)
                        },
                    );
                    let mut req_txt: String = String::new();
                    let inputs: [(HotbarItem, u16); 3] = recipe.get_inputs();
                    for (k, &(inp_it, cnt)) in inputs
                        .iter()
                        .take(recipe.get_input_count().min(2))
                        .enumerate()
                    {
                        if cnt == 0 {
                            continue;
                        }
                        if k > 0 {
                            req_txt.push('+');
                        }
                        let short_n: String = inp_it.name_zh().chars().take(2).collect();
                        req_txt.push_str(&format!("{cnt}{short_n}"));
                    }
                    let req_w: f32 = estimate_ui_width(&req_txt, 9.0);
                    ctx.draw_text(
                        Point::new(rr.get_x() + rr.get_width() - req_w - 6.0, rr.get_y() + 7.0),
                        req_txt,
                        9.0,
                        if craftable {
                            Color::rgba(218, 248, 186, 240)
                        } else {
                            Color::rgba(154, 164, 178, 208)
                        },
                    );
                }
                if indices.len() > max_rows {
                    let more: usize = indices.len() - max_rows;
                    let foot_y: f32 = side_y + side_h - 15.0;
                    draw_centered_in_rect(
                        ctx,
                        Rect::new(eff_side_x, foot_y, side_w, 16.0),
                        &format!("另有 {more} 项配方 · 点上方分类筛选"),
                        9.5,
                        Color::rgba(184, 210, 196, 225),
                    );
                }
            }
        }
        if let Some(cur) = inv.get_cursor() {
            let cur_r: Rect = Rect::new(
                ptr.get_x() - cell * 0.5,
                ptr.get_y() - cell * 0.5,
                cell,
                cell,
            );
            let icon: ImageBuffer = self.icon_for(cur.get_item());
            draw_item_stack_overlay(ctx, cur_r, cur, &icon, true);
        }
    }
}

/// Default construction for [`CommandBar`].
impl Default for CommandBar {
    /// Creates a closed command bar with no active toast.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized command bar.
    fn default() -> Self {
        Self::new()
    }
}

/// Inherent implementation of [`CommandBar`].
impl CommandBar {
    /// Creates a closed command bar with no active toast.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized command bar.
    pub fn new() -> Self {
        Self {
            open: false,
            buffer: String::new(),
            toast_text: String::new(),
            toast_timer: 0.0,
        }
    }

    /// Opens the command bar pre-filled with a prefix string.
    ///
    /// # Arguments
    ///
    /// - `&str` - Initial text placed in the input buffer.
    pub fn open_with(&mut self, prefix: &str) {
        self.set_open(true);
        let buf: &mut String = self.get_mut_buffer();
        buf.clear();
        buf.push_str(prefix);
    }

    /// Displays a transient notification toast banner for 3.8 seconds.
    ///
    /// # Arguments
    ///
    /// - `S` - Message string to display.
    pub fn show_toast<S>(&mut self, msg: S)
    where
        S: Into<String>,
    {
        self.set_toast_text(msg.into());
        self.set_toast_timer(3.8);
    }

    /// Advances the toast visibility countdown timer.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    pub fn tick_toast(&mut self, dt: f32) {
        let rem: f32 = self.get_toast_timer();
        if rem > 0.0 {
            let next: f32 = (rem - dt).max(0.0);
            self.set_toast_timer(next);
            if next <= 0.0 {
                self.get_mut_toast_text().clear();
            }
        }
    }

    /// Processes keyboard typing while the command bar is open and returns a parsed command on Enter.
    ///
    /// # Arguments
    ///
    /// - `&InputState` - Current frame input state.
    ///
    /// # Returns
    ///
    /// - `Option<SlashCommand>` - Parsed command when Enter is pressed with non-empty text.
    pub fn update_input(&mut self, input: &InputState) -> Option<SlashCommand> {
        if !self.get_open() {
            return None;
        }
        if input.is_key_just_pressed(KeyCode::Backspace) {
            let _: Option<char> = self.get_mut_buffer().pop();
        }
        if input.is_key_just_pressed(KeyCode::Enter) {
            let line: String = self.get_buffer().trim().to_string();
            self.set_open(false);
            self.get_mut_buffer().clear();
            if line.is_empty() {
                return None;
            }
            return Some(SlashCommand::parse(&line));
        }
        let shift: bool = input.get_modifiers().get_shift();
        if input.is_key_just_pressed(KeyCode::Space) && self.get_buffer().len() < 72 {
            self.get_mut_buffer().push(' ');
        }
        for ch in ('a'..='z').chain('0'..='9').chain(['/', '-', '.', '_']) {
            let pressed: bool = input.is_key_just_pressed(KeyCode::Character(ch))
                || (ch.is_ascii_alphabetic()
                    && input.is_key_just_pressed(KeyCode::Character(ch.to_ascii_uppercase())));
            if pressed && self.get_buffer().len() < 72 {
                self.get_mut_buffer()
                    .push(if shift && ch.is_ascii_alphabetic() {
                        ch.to_ascii_uppercase()
                    } else {
                        ch
                    });
            }
        }
        None
    }

    /// Draws the active toast banner and interactive command input bar.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active frame render context.
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    /// - `f32` - Effective top safe-area inset in logical points.
    pub fn draw(&self, ctx: &mut GameRenderContext<'_>, vp_w: f32, vp_h: f32, safe_top: f32) {
        let toast_y: f32 = safe_top + if vp_w < 680.0 { 52.0 } else { 66.0 };
        self.draw_at_toast_y(ctx, vp_w, vp_h, toast_y);
    }

    /// Draws the active toast banner at an explicit non-overlapping `toast_y` and the command input bar.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active frame render context.
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    /// - `f32` - Top Y coordinate for the toast banner in logical points.
    pub fn draw_at_toast_y(
        &self,
        ctx: &mut GameRenderContext<'_>,
        vp_w: f32,
        vp_h: f32,
        toast_y: f32,
    ) {
        let stone_out: Color = Color::rgba(14, 16, 18, 248);
        if self.get_toast_timer() > 0.0 && !self.get_toast_text().is_empty() {
            let msg: &String = self.get_toast_text();
            let f: f32 = if vp_w < 680.0 { 11.5 } else { 13.0 };
            let w: f32 = (estimate_ui_width(msg, f) + 28.0).min(vp_w - 24.0);
            let x: f32 = (vp_w - w) * 0.5;
            let y: f32 = toast_y;
            draw_voxel_panel(
                ctx,
                Rect::new(x, y, w, 28.0),
                Color::rgba(56, 48, 38, 236),
                Color::rgba(156, 134, 88, 218),
                Color::rgba(32, 26, 20, 242),
                stone_out,
            );
            ctx.draw_text(
                Point::new(x + 14.0, y + (28.0 - f * 1.25) * 0.5),
                msg.clone(),
                f,
                Color::rgba(255, 244, 202, 252),
            );
        }
        if !self.get_open() {
            return;
        }
        let bar_h: f32 = 34.0;
        let bar_y: f32 = (vp_h - 140.0).max(80.0);
        let bar_w: f32 = (vp_w - 32.0).min(680.0);
        let bar_x: f32 = (vp_w - bar_w) * 0.5;
        draw_voxel_panel(
            ctx,
            Rect::new(bar_x, bar_y, bar_w, bar_h),
            Color::rgba(40, 44, 50, 238),
            Color::rgba(104, 112, 122, 220),
            Color::rgba(22, 24, 28, 244),
            stone_out,
        );
        draw_voxel_slot(
            ctx,
            Rect::new(bar_x + 4.0, bar_y + 4.0, bar_w - 8.0, bar_h - 8.0),
            false,
            Color::rgba(22, 25, 30, 238),
        );
        ctx.draw_text(
            Point::new(bar_x + 12.0, bar_y + 8.0),
            format!("{}_", self.get_buffer()),
            14.0,
            Color::rgba(244, 248, 244, 255),
        );
        ctx.draw_text(
            Point::new(bar_x + 12.0, bar_y - 20.0),
            UI_CMD_HELP_HINT.to_string(),
            11.5,
            Color::rgba(220, 228, 224, 230),
        );
    }
}

/// Inherent implementation of [`SlashCommand`].
impl SlashCommand {
    /// Parses a Minecraft-style slash command or chat line.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw text submitted from the command bar.
    ///
    /// # Returns
    ///
    /// - `Self` - Structured command action or fallback message.
    pub fn parse(line: &str) -> Self {
        let trimmed: &str = line.trim();
        if !trimmed.starts_with('/') {
            return Self::Message(format!("聊天: {trimmed}"));
        }
        let parts: Vec<&str> = trimmed[1..].split_whitespace().collect();
        if parts.is_empty() {
            return Self::Message(UI_CMD_EMPTY.to_string());
        }
        let head: String = parts[0].to_ascii_lowercase();
        match head.as_str() {
            CMD_GAMEMODE | "gm" => match parts
                .get(1)
                .map(|s: &&str| s.to_ascii_lowercase())
                .as_deref()
            {
                Some(CMD_CREATIVE | "c" | "1") => Self::GamemodeCreative,
                Some(CMD_SURVIVAL | "s" | "0") => Self::GamemodeSurvival,
                Some(CMD_HARDCORE | "h" | "2") => Self::GamemodeHardcore,
                Some(CMD_SPECTATOR | "sp" | "3") => Self::GamemodeSpectator,
                _ => Self::Message(UI_CMD_GAMEMODE_USAGE.to_string()),
            },
            CMD_TIME => {
                let arg: Option<&&str> = if parts
                    .get(1)
                    .is_some_and(|s: &&str| s.eq_ignore_ascii_case("set"))
                {
                    parts.get(2)
                } else {
                    parts.get(1)
                };
                match arg.map(|s: &&str| s.to_ascii_lowercase()).as_deref() {
                    Some("day" | CMD_MORNING) => Self::TimeSet(0.18),
                    Some(CMD_NOON) => Self::TimeSet(0.25),
                    Some(CMD_SUNSET | CMD_DUSK) => Self::TimeSet(0.49),
                    Some(CMD_NIGHT | CMD_MIDNIGHT) => Self::TimeSet(0.75),
                    Some(num) => {
                        if let Ok(ticks) = num.parse::<f32>() {
                            Self::TimeSet((ticks / 24000.0).rem_euclid(1.0))
                        } else {
                            Self::Message(UI_CMD_TIME_USAGE.to_string())
                        }
                    }
                    None => Self::Message(UI_CMD_TIME_USAGE.to_string()),
                }
            }
            CMD_WEATHER => match parts
                .get(1)
                .map(|s: &&str| s.to_ascii_lowercase())
                .as_deref()
            {
                Some(CMD_CLEAR | "sun") => Self::WeatherClear,
                Some(CMD_RAIN) => Self::WeatherRain,
                Some(CMD_THUNDER | "storm") => Self::WeatherThunder,
                _ => Self::Message(UI_CMD_WEATHER_USAGE.to_string()),
            },
            "tp" => {
                if let Some(dim_arg) = parts.get(1) {
                    let low: String = dim_arg.to_ascii_lowercase();
                    if low == CMD_OVERWORLD || low == "ow" || low == "主世界" {
                        return Self::TeleportDimension(DimensionId::Overworld);
                    }
                    if low == CMD_NETHER || low == "地狱" || low == "下界" {
                        return Self::TeleportDimension(DimensionId::Nether);
                    }
                    if low == CMD_HEAVEN || low == CMD_AETHER || low == "天堂" || low == "天境"
                    {
                        return Self::TeleportDimension(DimensionId::Heaven);
                    }
                    if low == CMD_END || low == "末地" {
                        return Self::TeleportDimension(DimensionId::End);
                    }
                }
                if parts.len() >= 4
                    && let (Ok(x), Ok(y), Ok(z)) = (
                        parts[1].parse::<f32>(),
                        parts[2].parse::<f32>(),
                        parts[3].parse::<f32>(),
                    )
                {
                    return Self::Teleport(x, y, z);
                }
                Self::Message(UI_CMD_TP_USAGE.to_string())
            }
            "fly" => Self::ToggleFly,
            CMD_SEED => Self::ShowSeed,
            CMD_SAVE => Self::SaveWorld,
            CMD_RADIUS => {
                if let Some(Ok(r)) = parts.get(1).map(|s: &&str| s.parse::<i32>()) {
                    Self::SetRadius(r.clamp(4, 28))
                } else {
                    Self::Message(UI_CMD_RADIUS_USAGE.to_string())
                }
            }
            CMD_GIVE => {
                let count: u8 = parts
                    .get(2)
                    .and_then(|s: &&str| s.parse::<u8>().ok())
                    .unwrap_or(1)
                    .clamp(1, 64);
                let token: Option<String> = parts.get(1).map(|s: &&str| s.to_ascii_lowercase());
                if let Some(tok) = token.as_deref()
                    && let Some(&(_, item)) = CMD_GIVE_TABLE
                        .iter()
                        .find(|&&(k, _): &&(&str, HotbarItem)| k == tok)
                {
                    return Self::Give(item, count);
                }
                Self::Message(UI_CMD_GIVE_USAGE.to_string())
            }
            CMD_HEAL => Self::Heal,
            CMD_SETSPAWN => Self::SetSpawn,
            CMD_SUMMON => {
                if let Some(arg) = parts.get(1)
                    && let Some(kind) = MobKind::from_name(arg)
                {
                    return Self::Summon(kind);
                }
                Self::Message(UI_CMD_SUMMON_USAGE.to_string())
            }
            CMD_CLEAR => Self::ClearInventory,
            CMD_KILL => Self::KillSelf,
            _ => Self::Message(format!("未知命令: {trimmed}")),
        }
    }
}
