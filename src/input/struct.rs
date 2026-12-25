use super::*;

/// Single-frame edge-triggered keyboard and mouse actions.
#[derive(Clone, Copy, CustomDebug, Data, Default)]
pub(crate) struct McFrameActions {
    /// Whether Space was double-tapped to toggle Creative flight.
    #[get(type(copy))]
    pub(crate) double_tap_space: bool,
    /// Whether the inventory modal was toggled.
    #[get(type(copy))]
    pub(crate) toggle_inventory: bool,
    /// Whether the slash command bar was opened.
    #[get(type(copy))]
    pub(crate) open_command_slash: bool,
    /// Whether the chat bar was opened.
    #[get(type(copy))]
    pub(crate) open_command_chat: bool,
    /// Whether the drop-item key was pressed.
    #[get(type(copy))]
    pub(crate) drop_item: bool,
    /// Whether the swap-offhand key was pressed.
    #[get(type(copy))]
    pub(crate) swap_offhand: bool,
    /// Whether HUD visibility was toggled.
    #[get(type(copy))]
    pub(crate) toggle_hud: bool,
    /// Whether the F3 debug telemetry overlay was toggled.
    #[get(type(copy))]
    pub(crate) toggle_f3: bool,
    /// Whether camera perspective was cycled.
    #[get(type(copy))]
    pub(crate) cycle_f5: bool,
    /// Whether middle-click or pick-block was triggered.
    #[get(type(copy))]
    pub(crate) pick_block: bool,
    /// Direct hotbar slot selection in `0..9`.
    #[get(type(copy))]
    pub(crate) hotbar_slot: Option<usize>,
    /// Mouse wheel hotbar scroll delta (`-1`, `0`, or `1`).
    #[get(type(copy))]
    pub(crate) scroll_delta: i32,
    /// Whether Tab cycled the active hotbar page.
    #[get(type(copy))]
    pub(crate) cycle_hotbar_page: bool,
    /// Whether gamemode was toggled.
    #[get(type(copy))]
    pub(crate) toggle_gamemode: bool,
    /// Whether rain weather was toggled.
    #[get(type(copy))]
    pub(crate) toggle_weather: bool,
    /// Whether the help overlay was toggled.
    #[get(type(copy))]
    pub(crate) toggle_help: bool,
    /// Whether audio mute was toggled.
    #[get(type(copy))]
    pub(crate) toggle_mute: bool,
    /// Whether respawn was requested.
    #[get(type(copy))]
    pub(crate) respawn: bool,
    /// Whether time-of-day preset cycling was requested.
    #[get(type(copy))]
    pub(crate) cycle_time: bool,
    /// Whether render radius increase was requested.
    #[get(type(copy))]
    pub(crate) increase_radius: bool,
    /// Whether render radius decrease was requested.
    #[get(type(copy))]
    pub(crate) decrease_radius: bool,
    /// Whether the HUD minimap and compass overlay was toggled.
    #[get(type(copy))]
    pub(crate) toggle_minimap: bool,
    /// Whether quick manual save was triggered.
    #[get(type(copy))]
    pub(crate) quick_save: bool,
}

/// Tracks double-tap sprint, double-tap Creative flight, and keyboard shortcuts.
#[derive(Clone, Copy, CustomDebug, Data, New)]
pub(crate) struct McInputTracker {
    /// Timestamp of the previous W press.
    #[get(type(copy))]
    pub(crate) last_w_tap: f32,
    /// Timestamp of the previous Space press.
    #[get(type(copy))]
    pub(crate) last_space_tap: f32,
    /// Accumulated input clock in seconds.
    #[get(type(copy))]
    pub(crate) clock: f32,
    /// Whether sprint latch is currently engaged.
    #[get(type(copy))]
    pub(crate) sprinting_latch: bool,
}

/// Manages native FPS pointer lock and raw relative mouse delta capture.
#[derive(CustomDebug, Data)]
pub(crate) struct MouseLock {
    /// Whether the cursor is currently bound to the crosshair.
    #[get(type(copy))]
    pub(crate) locked: bool,
    /// Whether OS pointer APIs are disabled for headless execution.
    #[get(type(copy))]
    pub(crate) headless: bool,
}
