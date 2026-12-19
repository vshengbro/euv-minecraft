use super::*;

#[cfg(target_os = "macos")]
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    /// Body of the `CGMainDisplayID` free function.
    ///
    /// # Returns
    ///
    /// - `u32` - A 32-bit unsigned integer.
    fn CGMainDisplayID() -> u32;
    /// Body of the `CGAssociateMouseAndMouseCursorPosition` free function.
    ///
    /// # Arguments
    ///
    /// - `u32` - A 32-bit unsigned integer (`u32`).
    ///
    /// # Returns
    ///
    /// - `i32` - A 32-bit signed integer.
    fn CGAssociateMouseAndMouseCursorPosition(connected: u32) -> i32;
    /// Body of the `CGDisplayHideCursor` free function.
    ///
    /// # Arguments
    ///
    /// - `u32` - A 32-bit unsigned integer (`u32`).
    ///
    /// # Returns
    ///
    /// - `i32` - A 32-bit signed integer.
    fn CGDisplayHideCursor(display: u32) -> i32;
    /// Body of the `CGDisplayShowCursor` free function.
    ///
    /// # Arguments
    ///
    /// - `u32` - A 32-bit unsigned integer (`u32`).
    ///
    /// # Returns
    ///
    /// - `i32` - A 32-bit signed integer.
    fn CGDisplayShowCursor(display: u32) -> i32;
    /// Body of the `CGGetLastMouseDelta` free function.
    ///
    /// # Arguments
    ///
    /// - `*mut i32` - A `*mut i32` parameter.
    /// - `*mut i32` - A `*mut i32` parameter.
    fn CGGetLastMouseDelta(delta_x: *mut i32, delta_y: *mut i32);
}

/// Checks whether a case-insensitive ASCII character key is currently held down.
///
/// # Arguments
/// - `&InputState` - Current frame input state.
/// - `char` - Lowercase ASCII character key to check.
///
/// # Returns
/// - `bool` - `true` if either lowercase or uppercase variant is held down.
pub(crate) fn key_down_ch(input: &InputState, lower: char) -> bool {
    input.is_key_down(KeyCode::Character(lower))
        || input.is_key_down(KeyCode::Character(lower.to_ascii_uppercase()))
}

/// Checks whether a case-insensitive ASCII character key was pressed on this frame.
///
/// # Arguments
/// - `&InputState` - Current frame input state.
/// - `char` - Lowercase ASCII character key to check.
///
/// # Returns
/// - `bool` - `true` if either lowercase or uppercase variant was just pressed.
pub(crate) fn key_just_ch(input: &InputState, lower: char) -> bool {
    input.is_key_just_pressed(KeyCode::Character(lower))
        || input.is_key_just_pressed(KeyCode::Character(lower.to_ascii_uppercase()))
}

/// Locks the macOS cursor to the center crosshair and flushes pending relative deltas.
#[cfg(target_os = "macos")]
pub(crate) fn os_lock_cursor() {
    unsafe {
        let display: u32 = CGMainDisplayID();
        let _: i32 = CGAssociateMouseAndMouseCursorPosition(0);
        let _: i32 = CGDisplayHideCursor(display);
        let mut dx: i32 = 0;
        let mut dy: i32 = 0;
        CGGetLastMouseDelta(&mut dx, &mut dy);
    }
}

/// Releases the macOS cursor from FPS pointer lock.
#[cfg(target_os = "macos")]
pub(crate) fn os_unlock_cursor() {
    unsafe {
        let display: u32 = CGMainDisplayID();
        let _: i32 = CGAssociateMouseAndMouseCursorPosition(1);
        let _: i32 = CGDisplayShowCursor(display);
    }
}

/// Polls raw relative mouse movement delta on macOS.
///
/// # Returns
/// - `(f32, f32)` - Raw relative horizontal and vertical mouse delta in pixels.
#[cfg(target_os = "macos")]
pub(crate) fn os_poll_mouse_delta() -> (f32, f32) {
    unsafe {
        let mut dx: i32 = 0;
        let mut dy: i32 = 0;
        CGGetLastMouseDelta(&mut dx, &mut dy);
        (dx as f32, dy as f32)
    }
}

/// No-op cursor lock fallback on non-macOS targets.
#[cfg(not(target_os = "macos"))]
pub(crate) fn os_lock_cursor() {}

/// No-op cursor unlock fallback on non-macOS targets.
#[cfg(not(target_os = "macos"))]
pub(crate) fn os_unlock_cursor() {}

/// No-op raw mouse delta fallback on non-macOS targets.
///
/// # Returns
/// - `(f32, f32)` - Zero mouse delta.
#[cfg(not(target_os = "macos"))]
pub(crate) fn os_poll_mouse_delta() -> (f32, f32) {
    (0.0, 0.0)
}
