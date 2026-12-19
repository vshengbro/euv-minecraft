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
        }
    }

    /// Resets transient active pointer capture and virtual stick deflection.
    pub fn reset(&mut self) {
        self.set_active_zone(TouchZone::None);
        self.set_stick_x(0.0);
        self.set_stick_y(0.0);
        self.set_has_last_look(false);
    }

    /// Polls pointer and virtual stick input against the mobile HUD layout.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    /// - `&InputState` - Current frame input state.
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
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
        self.set_clock(self.get_clock() + dt);
        let mut out: TouchFrameActions = TouchFrameActions::default();
        let layout: TouchHudLayout = compute_touch_hud_layout(vp_w, vp_h, safe_top);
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
            if let Some(slot) = hit_test_hotbar_slot(ptr, vp_w, vp_h) {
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

/// Inherent implementation of [`InventoryUi`].
impl InventoryUi {
    /// Creates a closed inventory and crafting modal pre-populated with all items and recipes.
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
        let items: Vec<(HotbarItem, ImageBuffer)> = INVENTORY_ALL_ITEMS
            .iter()
            .map(|&it: &HotbarItem| (it, icon_fn(it)))
            .collect();
        let recipe_icons: Vec<ImageBuffer> = CRAFTING_RECIPES
            .iter()
            .map(|r: &CraftingRecipe| icon_fn(r.get_output().0))
            .collect();
        Self {
            open: false,
            items,
            recipe_icons,
        }
    }

    /// Computes responsive panel bounds, item grid metrics, recipe dimensions, and close button.
    ///
    /// # Arguments
    ///
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    ///
    /// # Returns
    ///
    /// - `(Rect, Rect, f32, f32, f32, f32, usize)` - Panel rect, close rect, grid X/Y, cell, gap, cols.
    fn modal_metrics(&self, vp_w: f32, vp_h: f32) -> (Rect, Rect, f32, f32, f32, f32, usize) {
        let cols: usize = if vp_w < 540.0 { 6 } else { 8 };
        let rows: usize = self.get_items().len().div_ceil(cols);
        let compact: bool = vp_w < 680.0 || vp_h < 520.0;
        let pad: f32 = if compact { 12.0 } else { 22.0 };
        let gap: f32 = if compact { 4.5 } else { 7.0 };
        let header_h: f32 = if compact { 28.0 } else { 36.0 };
        let rec_h: f32 = if compact { 28.0 } else { 42.0 };
        let craft_block_h: f32 = 22.0 + rec_h * 3.0 + gap * 2.0;
        let max_cell_w: f32 =
            ((vp_w - pad * 2.0 - 20.0 - (cols - 1) as f32 * gap) / cols as f32).floor();
        let max_cell_h: f32 = ((vp_h
            - pad * 2.0
            - header_h
            - craft_block_h
            - 24.0
            - (rows.saturating_sub(1)) as f32 * gap)
            / rows as f32)
            .floor();
        let cell: f32 = max_cell_w.min(max_cell_h).clamp(26.0, 46.0);
        let grid_w: f32 = cols as f32 * cell + (cols - 1) as f32 * gap;
        let grid_h: f32 = rows as f32 * cell + (rows.saturating_sub(1)) as f32 * gap;
        let pw: f32 = grid_w + pad * 2.0;
        let ph: f32 = header_h + grid_h + craft_block_h + pad * 2.0;
        let px: f32 = (vp_w - pw) * 0.5;
        let py: f32 = (vp_h - ph) * 0.5;
        let gx: f32 = px + pad;
        let gy: f32 = py + pad + header_h;
        let close_s: f32 = if compact { 24.0 } else { 28.0 };
        let close_rect: Rect = Rect::new(px + pw - pad - close_s, py + pad * 0.6, close_s, close_s);
        (
            Rect::new(px, py, pw, ph),
            close_rect,
            gx,
            gy,
            cell,
            gap,
            cols,
        )
    }

    /// Handles primary clicks inside the open inventory grid, crafting strip, or close controls.
    ///
    /// # Arguments
    ///
    /// - `&InputState` - Current frame input state.
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    ///
    /// # Returns
    ///
    /// - `Option<InventoryAction>` - Clicked equip item, crafting recipe index, or close action.
    pub(crate) fn handle_click(
        &self,
        input: &InputState,
        vp_w: f32,
        vp_h: f32,
    ) -> Option<InventoryAction> {
        if !self.get_open() || !input.is_button_just_pressed(PointerButton::Primary) {
            return None;
        }
        let ptr: Point = input.get_pointer_position();
        let (mx, my): (f32, f32) = (ptr.get_x(), ptr.get_y());
        let (panel, close_rect, gx, gy, cell, gap, cols): (Rect, Rect, f32, f32, f32, f32, usize) =
            self.modal_metrics(vp_w, vp_h);
        if point_in_rect(ptr, close_rect) || !point_in_rect(ptr, panel) {
            return Some(InventoryAction::Close);
        }
        for (i, (item, _)) in self.get_items().iter().enumerate() {
            let col: usize = i % cols;
            let row: usize = i / cols;
            let sx: f32 = gx + col as f32 * (cell + gap);
            let sy: f32 = gy + row as f32 * (cell + gap);
            if mx >= sx && mx <= sx + cell && my >= sy && my <= sy + cell {
                return Some(InventoryAction::Equip(*item));
            }
        }
        let rows: usize = self.get_items().len().div_ceil(cols);
        let grid_w: f32 = cols as f32 * cell + (cols - 1) as f32 * gap;
        let craft_y: f32 = gy + rows as f32 * (cell + gap) + 22.0;
        let rec_cols: usize = 3;
        let rec_w: f32 = (grid_w - (rec_cols - 1) as f32 * gap) / rec_cols as f32;
        let rec_h: f32 = if vp_w < 680.0 || vp_h < 520.0 {
            28.0
        } else {
            42.0
        };
        for i in 0..CRAFTING_RECIPES.len() {
            let col: usize = i % rec_cols;
            let row: usize = i / rec_cols;
            let rx: f32 = gx + col as f32 * (rec_w + gap);
            let ry: f32 = craft_y + row as f32 * (rec_h + gap);
            if mx >= rx && mx <= rx + rec_w && my >= ry && my <= ry + rec_h {
                return Some(InventoryAction::Craft(i));
            }
        }
        None
    }

    /// Draws the inventory picker and crafting table modal when open.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active frame render context.
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    pub fn draw(&self, ctx: &mut GameRenderContext<'_>, vp_w: f32, vp_h: f32) {
        if !self.get_open() {
            return;
        }
        ctx.fill_rect(
            Rect::new(0.0, 0.0, vp_w, vp_h),
            Color::rgba(12, 14, 16, 132),
        );
        let (panel, close_rect, gx, gy, cell, gap, cols): (Rect, Rect, f32, f32, f32, f32, usize) =
            self.modal_metrics(vp_w, vp_h);
        let compact: bool = vp_w < 680.0 || vp_h < 520.0;
        let rows: usize = self.get_items().len().div_ceil(cols);
        let grid_w: f32 = cols as f32 * cell + (cols - 1) as f32 * gap;
        let stone_body: Color = Color::rgba(50, 54, 60, 246);
        let stone_hl: Color = Color::rgba(112, 118, 128, 226);
        let stone_sh: Color = Color::rgba(28, 31, 36, 248);
        let stone_out: Color = Color::rgba(14, 16, 18, 252);
        let oak_body: Color = Color::rgba(104, 74, 46, 242);
        let oak_hl: Color = Color::rgba(148, 110, 72, 225);
        let oak_sh: Color = Color::rgba(62, 42, 24, 246);
        draw_voxel_panel(ctx, panel, stone_body, stone_hl, stone_sh, stone_out);
        let hdr_h: f32 = (gy - panel.get_y() - 6.0).max(26.0);
        draw_voxel_panel(
            ctx,
            Rect::new(
                panel.get_x() + 4.0,
                panel.get_y() + 4.0,
                panel.get_width() - 8.0,
                hdr_h,
            ),
            oak_body,
            oak_hl,
            oak_sh,
            stone_out,
        );
        let title_f: f32 = if compact { 11.5 } else { 14.0 };
        ctx.draw_text(
            Point::new(gx, panel.get_y() + 4.0 + (hdr_h - title_f * 1.25) * 0.5),
            UI_INVENTORY_TITLE.to_string(),
            title_f,
            Color::rgba(255, 248, 224, 255),
        );
        draw_voxel_close_icon(ctx, close_rect);
        let icon_inset: f32 = (cell * 0.16).clamp(3.0, 7.0);
        let icon_s: f32 = (cell - icon_inset * 2.0).max(16.0);
        for (i, (_, icon)) in self.get_items().iter().enumerate() {
            let col: usize = i % cols;
            let row: usize = i / cols;
            let sx: f32 = gx + col as f32 * (cell + gap);
            let sy: f32 = gy + row as f32 * (cell + gap);
            draw_voxel_slot(
                ctx,
                Rect::new(sx, sy, cell, cell),
                false,
                Color::rgba(32, 36, 42, 240),
            );
            ctx.draw_image(
                Rect::new(sx + icon_inset, sy + icon_inset, icon_s, icon_s),
                icon.clone(),
            );
        }
        let craft_header_y: f32 = gy + rows as f32 * (cell + gap) + 4.0;
        ctx.draw_text(
            Point::new(gx, craft_header_y),
            UI_CRAFT_SECTION_TITLE.to_string(),
            if compact { 10.5 } else { 12.5 },
            Color::rgba(156, 242, 114, 248),
        );
        let craft_y: f32 = craft_header_y + 18.0;
        let rec_cols: usize = 3;
        let rec_w: f32 = (grid_w - (rec_cols - 1) as f32 * gap) / rec_cols as f32;
        let rec_h: f32 = if compact { 28.0 } else { 42.0 };
        let rec_icon: f32 = if compact { 18.0 } else { 28.0 };
        for (i, recipe) in CRAFTING_RECIPES.iter().enumerate() {
            let col: usize = i % rec_cols;
            let row: usize = i / rec_cols;
            let rx: f32 = gx + col as f32 * (rec_w + gap);
            let ry: f32 = craft_y + row as f32 * (rec_h + gap);
            draw_voxel_panel(
                ctx,
                Rect::new(rx, ry, rec_w, rec_h),
                Color::rgba(86, 64, 42, 238),
                Color::rgba(134, 102, 68, 224),
                Color::rgba(50, 36, 22, 246),
                stone_out,
            );
            if let Some(icon) = self.get_recipe_icons().get(i) {
                let iy: f32 = ry + (rec_h - rec_icon) * 0.5;
                ctx.draw_image(Rect::new(rx + 6.0, iy, rec_icon, rec_icon), icon.clone());
            }
            ctx.draw_text(
                Point::new(
                    rx + rec_icon + 10.0,
                    ry + (rec_h - if compact { 12.5 } else { 14.5 }) * 0.5,
                ),
                recipe.get_label_zh().to_string(),
                if compact { 10.0 } else { 11.5 },
                Color::rgba(252, 246, 232, 250),
            );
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
            self.get_mut_buffer().pop();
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
        let stone_out: Color = Color::rgba(14, 16, 18, 248);
        if self.get_toast_timer() > 0.0 && !self.get_toast_text().is_empty() {
            let msg: &String = self.get_toast_text();
            let f: f32 = if vp_w < 680.0 { 11.5 } else { 13.0 };
            let w: f32 = (estimate_ui_width(msg, f) + 28.0).min(vp_w - 24.0);
            let x: f32 = (vp_w - w) * 0.5;
            let y: f32 = safe_top + if vp_w < 680.0 { 52.0 } else { 66.0 };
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
                Some(CMD_RAIN | CMD_THUNDER) => Self::WeatherRain,
                _ => Self::Message(UI_CMD_WEATHER_USAGE.to_string()),
            },
            "tp" => {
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
                match parts
                    .get(1)
                    .map(|s: &&str| s.to_ascii_lowercase())
                    .as_deref()
                {
                    Some("sword") => Self::Give(HotbarItem::DiamondSword, count),
                    Some("pickaxe" | "pick") => Self::Give(HotbarItem::DiamondPickaxe, count),
                    Some("axe") => Self::Give(HotbarItem::DiamondAxe, count),
                    Some("shovel") => Self::Give(HotbarItem::DiamondShovel, count),
                    Some("bow") => Self::Give(HotbarItem::Bow, count),
                    Some("apple") => Self::Give(HotbarItem::Apple, count),
                    Some("steak" | "beef" | "food") => Self::Give(HotbarItem::CookedSteak, count),
                    Some("bucket") => Self::Give(HotbarItem::EmptyBucket, count),
                    Some("water" | "water_bucket") => Self::Give(HotbarItem::WaterBucket, count),
                    Some("lava" | "lava_bucket") => Self::Give(HotbarItem::LavaBucket, count),
                    Some("wind" | "wind_charge") => Self::Give(HotbarItem::WindCharge, count),
                    Some("tnt") => Self::Give(HotbarItem::Block(BlockId::Tnt), count),
                    Some("wood" | "log") => Self::Give(HotbarItem::Block(BlockId::OakLog), count),
                    Some("diamond") => Self::Give(HotbarItem::Block(BlockId::DiamondOre), count),
                    Some("lantern") => Self::Give(HotbarItem::Block(BlockId::Lantern), count),
                    _ => Self::Message(UI_CMD_GIVE_USAGE.to_string()),
                }
            }
            CMD_HEAL => Self::Heal,
            CMD_SETSPAWN => Self::SetSpawn,
            CMD_SUMMON => match parts
                .get(1)
                .map(|s: &&str| s.to_ascii_lowercase())
                .as_deref()
            {
                Some("sheep") => Self::Summon(MobKind::Sheep),
                Some("cow") => Self::Summon(MobKind::Cow),
                Some("pig") => Self::Summon(MobKind::Pig),
                Some("chicken") => Self::Summon(MobKind::Chicken),
                Some("wolf") => Self::Summon(MobKind::Wolf),
                Some("zombie") => Self::Summon(MobKind::Zombie),
                Some("skeleton") => Self::Summon(MobKind::Skeleton),
                Some("creeper") => Self::Summon(MobKind::Creeper),
                _ => Self::Message(UI_CMD_SUMMON_USAGE.to_string()),
            },
            CMD_CLEAR => Self::ClearInventory,
            CMD_KILL => Self::KillSelf,
            _ => Self::Message(format!("未知命令: {trimmed}")),
        }
    }
}
