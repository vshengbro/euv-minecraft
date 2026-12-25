use super::*;

/// Inherent implementation of [`CameraPerspective`].
impl CameraPerspective {
    /// Cycles to the next camera perspective mode.
    ///
    /// # Returns
    /// - `Self` - Next camera perspective in the F5 cycle.
    pub(crate) const fn next(self) -> Self {
        match self {
            Self::FirstPerson => Self::ThirdPersonBack,
            Self::ThirdPersonBack => Self::ThirdPersonFront,
            Self::ThirdPersonFront => Self::FirstPerson,
        }
    }

    /// Returns the localized Chinese label for this camera perspective.
    ///
    /// # Returns
    /// - `&'static str` - Localized perspective name.
    pub(crate) const fn name_zh(self) -> &'static str {
        match self {
            Self::FirstPerson => PERSPECTIVE_FIRST_ZH,
            Self::ThirdPersonBack => PERSPECTIVE_THIRD_BACK_ZH,
            Self::ThirdPersonFront => PERSPECTIVE_THIRD_FRONT_ZH,
        }
    }
}

/// Inherent implementation of [`McInputTracker`].
impl McInputTracker {
    /// Creates an input tracker initialized to an idle state.
    ///
    /// # Returns
    /// - `Self` - Newly initialized tracker.
    pub(crate) fn create() -> Self {
        Self::new(-10.0, -10.0, 0.0, false)
    }

    /// Polls edge-triggered actions and updates double-tap sprint and flight latches.
    ///
    /// # Arguments
    /// - `f32` - Frame delta time in seconds.
    /// - `&InputState` - Current frame input state.
    /// - `bool` - Whether a modal UI overlay is currently open.
    ///
    /// # Returns
    /// - `McFrameActions` - Frame action flags triggered on this tick.
    pub(crate) fn poll(
        &mut self,
        dt: f32,
        input: &InputState,
        ui_modal_open: bool,
    ) -> McFrameActions {
        self.set_clock(self.get_clock() + dt);
        let mut act: McFrameActions = McFrameActions::default();
        if input.is_key_just_pressed(KeyCode::Character('\u{F704}'))
            || input.is_key_just_pressed(KeyCode::Home)
            || (!ui_modal_open && key_just_ch(input, 'z'))
        {
            act.set_toggle_hud(true);
        }
        if input.is_key_just_pressed(KeyCode::Character('\u{F706}'))
            || input.is_key_just_pressed(KeyCode::End)
            || (!ui_modal_open && input.is_key_just_pressed(KeyCode::Character('`')))
        {
            act.set_toggle_f3(true);
        }
        if input.is_key_just_pressed(KeyCode::Character('\u{F708}'))
            || input.is_key_just_pressed(KeyCode::PageUp)
            || (!ui_modal_open && key_just_ch(input, 'c'))
        {
            act.set_cycle_f5(true);
        }
        if ui_modal_open {
            return act;
        }
        if key_just_ch(input, 'w') {
            if self.get_clock() - self.get_last_w_tap() <= DOUBLE_TAP_SPRINT_WINDOW {
                self.set_sprinting_latch(true);
            }
            self.set_last_w_tap(self.get_clock());
        }
        let moving: bool = key_down_ch(input, 'w')
            || key_down_ch(input, 'a')
            || key_down_ch(input, 's')
            || key_down_ch(input, 'd');
        if !moving {
            self.set_sprinting_latch(false);
        } else if input.get_modifiers().get_shift() {
            self.set_sprinting_latch(true);
        } else if !key_down_ch(input, 'w') {
            self.set_sprinting_latch(false);
        }
        if input.is_key_just_pressed(KeyCode::Space) {
            if self.get_clock() - self.get_last_space_tap() <= DOUBLE_TAP_FLY_WINDOW {
                act.set_double_tap_space(true);
                self.set_last_space_tap(-10.0);
            } else {
                self.set_last_space_tap(self.get_clock());
            }
        }
        if key_just_ch(input, 'e') {
            act.set_toggle_inventory(true);
        }
        if input.is_key_just_pressed(KeyCode::Character('/')) {
            act.set_open_command_slash(true);
        }
        if key_just_ch(input, 't') {
            act.set_open_command_chat(true);
        }
        if key_just_ch(input, 'q') {
            act.set_drop_item(true);
        }
        if key_just_ch(input, 'f') {
            act.set_swap_offhand(true);
        }
        if input.is_button_just_pressed(PointerButton::Auxiliary) || key_just_ch(input, 'b') {
            act.set_pick_block(true);
        }
        if input.is_key_just_pressed(KeyCode::Tab) {
            act.set_cycle_hotbar_page(true);
        }
        if key_just_ch(input, 'm') {
            act.set_toggle_gamemode(true);
        }
        if key_just_ch(input, 'v') {
            act.set_toggle_weather(true);
        }
        if key_just_ch(input, 'h') {
            act.set_toggle_help(true);
        }
        if key_just_ch(input, 'u') {
            act.set_toggle_mute(true);
        }
        if key_just_ch(input, 'r') {
            act.set_respawn(true);
        }
        if key_just_ch(input, 'g') {
            act.set_cycle_time(true);
        }
        if input.is_key_just_pressed(KeyCode::Character(']')) {
            act.set_increase_radius(true);
        }
        if input.is_key_just_pressed(KeyCode::Character('[')) {
            act.set_decrease_radius(true);
        }
        if key_just_ch(input, 'n') {
            act.set_toggle_minimap(true);
        }
        if key_just_ch(input, 'p') {
            act.set_quick_save(true);
        }
        for idx in 0..9_usize {
            let ch: char = char::from(b'1' + idx as u8);
            if input.is_key_just_pressed(KeyCode::Character(ch)) {
                act.set_hotbar_slot(Some(idx));
                break;
            }
        }
        let wheel: f32 = input.get_scroll_delta().get_y();
        if wheel.abs() > 0.01 {
            act.set_scroll_delta(if wheel > 0.0 { 1 } else { -1 });
        }
        act
    }
}

/// Inherent implementation of [`MouseLock`].
impl MouseLock {
    /// Creates a new pointer-lock controller.
    ///
    /// # Arguments
    /// - `bool` - Whether OS pointer APIs should be bypassed in headless mode.
    ///
    /// # Returns
    /// - `Self` - Unlocked pointer controller.
    pub(crate) fn create(headless: bool) -> Self {
        Self {
            locked: false,
            headless,
        }
    }

    /// Returns whether the cursor is currently locked to the crosshair.
    ///
    /// # Returns
    /// - `bool` - `true` when pointer lock is active.
    pub(crate) fn is_locked(&self) -> bool {
        self.get_locked()
    }

    /// Engages FPS pointer lock, hiding the OS cursor.
    pub(crate) fn lock(&mut self) {
        if self.get_locked() {
            return;
        }
        self.set_locked(true);
        if self.get_headless() {
            return;
        }
        os_lock_cursor();
    }

    /// Releases FPS pointer lock, restoring the OS cursor.
    pub(crate) fn unlock(&mut self) {
        if !self.get_locked() {
            return;
        }
        self.set_locked(false);
        if self.get_headless() {
            return;
        }
        os_unlock_cursor();
    }

    /// Polls raw relative mouse movement delta in pixels since the previous tick.
    ///
    /// # Returns
    /// - `(f32, f32)` - Raw relative horizontal and vertical delta.
    pub(crate) fn poll_raw_delta(&self) -> (f32, f32) {
        if !self.get_locked() || self.get_headless() {
            return (0.0, 0.0);
        }
        os_poll_mouse_delta()
    }
}

/// Implements [`Drop`] for [`MouseLock`].
impl Drop for MouseLock {
    /// Ensures the OS cursor is unlocked when the controller is dropped.
    fn drop(&mut self) {
        self.unlock();
    }
}
