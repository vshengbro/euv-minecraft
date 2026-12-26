use super::*;

/// Snapshot of runtime telemetry displayed in the F3 debug overlay.
#[derive(Clone, Copy, CustomDebug, Getter)]
pub struct F3Telemetry<'a> {
    #[get(type(copy))]
    pub(crate) fps: f32,
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) vel: [f32; 3],
    #[get(type(copy))]
    pub(crate) yaw_deg: f32,
    #[get(type(copy))]
    pub(crate) pitch_deg: f32,
    #[get(type(copy))]
    pub(crate) facing_zh: &'a str,
    #[get(type(copy))]
    pub(crate) biome: BiomeId,
    #[get(type(copy))]
    pub(crate) dimension: DimensionId,
    #[get(type(copy))]
    pub(crate) sky_light: u8,
    #[get(type(copy))]
    pub(crate) block_light: u8,
    #[get(type(copy))]
    pub(crate) loaded_chunks: usize,
    #[get(type(copy))]
    pub(crate) visible_chunks: usize,
    #[get(type(copy))]
    pub(crate) total_triangles: usize,
    #[get(type(copy))]
    pub(crate) draw_batches: usize,
    #[get(type(copy))]
    pub(crate) render_radius: i32,
    #[get(type(copy))]
    pub(crate) seed: u32,
    #[get(type(copy))]
    pub(crate) mode: GameMode,
    #[get(type(copy))]
    pub(crate) shader_preset: ShaderPreset,
    #[get(type(copy))]
    pub(crate) perspective: CameraPerspective,
    #[get(type(copy))]
    pub(crate) target_name: Option<&'a str>,
}

/// Editable form draft used on the Create World and Rename World screens.
#[derive(Clone, CustomDebug, Data)]
pub struct WorldCreateDraft {
    pub(crate) name: String,
    pub(crate) seed_text: String,
    #[get(type(copy))]
    pub(crate) seed: u32,
    #[get(type(copy))]
    pub(crate) mode: GameMode,
    #[get(type(copy))]
    pub(crate) gen_type: WorldGenType,
    pub(crate) renaming_world_id: Option<String>,
}

/// Interactive container, inventory, 2x2/3x3 crafting, furnace, chest, and creative picker UI.
#[derive(Clone, CustomDebug, Data)]
pub struct InventoryUi {
    #[get(type(copy))]
    pub(crate) open: bool,
    #[get(type(copy))]
    pub(crate) container: ContainerScreen,
    #[get(type(copy))]
    pub(crate) recipe_category: Option<RecipeCategory>,
    #[get(type(copy))]
    pub(crate) mobile_side_open: bool,
    pub(crate) items: Vec<(HotbarItem, ImageBuffer)>,
    pub(crate) icon_cache: HashMap<u16, ImageBuffer>,
}

/// Read-only snapshot of game settings and telemetry rendered by menu overlays.
#[derive(Clone, Copy, CustomDebug, Getter)]
pub struct MenuStateSnapshot {
    #[get(type(copy))]
    pub(crate) screen: UiScreen,
    #[get(type(copy))]
    pub(crate) return_screen: UiScreen,
    #[get(type(copy))]
    pub(crate) mode: GameMode,
    #[get(type(copy))]
    pub(crate) dimension: DimensionId,
    #[get(type(copy))]
    pub(crate) render_radius: i32,
    #[get(type(copy))]
    pub(crate) fov_deg: f32,
    #[get(type(copy))]
    pub(crate) shader_preset: ShaderPreset,
    #[get(type(copy))]
    pub(crate) mouse_sens_scale: f32,
    #[get(type(copy))]
    pub(crate) muted: bool,
    #[get(type(copy))]
    pub(crate) weather: WeatherKind,
    #[get(type(copy))]
    pub(crate) time_label: &'static str,
    #[get(type(copy))]
    pub(crate) minimap_enabled: bool,
    #[get(type(copy))]
    pub(crate) touch_mode: TouchControlMode,
    #[get(type(copy))]
    pub(crate) touch_active: bool,
    #[get(type(copy))]
    pub(crate) fps: f32,
    #[get(type(copy))]
    pub(crate) loaded_chunks: usize,
    #[get(type(copy))]
    pub(crate) selected_world_idx: usize,
    #[get(type(copy))]
    pub(crate) world_count: usize,
}

/// Responsive geometry for the mobile virtual joystick, action pad, and top quick bar.
#[derive(Clone, Copy, CustomDebug, Getter)]
pub struct TouchHudLayout {
    #[get(type(copy))]
    pub(crate) stick_center: Point,
    #[get(type(copy))]
    pub(crate) stick_radius: f32,
    #[get(type(copy))]
    pub(crate) jump_btn: Rect,
    #[get(type(copy))]
    pub(crate) sneak_btn: Rect,
    #[get(type(copy))]
    pub(crate) attack_btn: Rect,
    #[get(type(copy))]
    pub(crate) use_btn: Rect,
    #[get(type(copy))]
    pub(crate) pause_btn: Rect,
    #[get(type(copy))]
    pub(crate) inv_btn: Rect,
    #[get(type(copy))]
    pub(crate) camera_btn: Rect,
    #[get(type(copy))]
    pub(crate) page_btn: Rect,
}

/// Single-frame outputs emitted by [`TouchController::poll`] for mobile play.
#[derive(Clone, Copy, CustomDebug, Data, Default)]
pub struct TouchFrameActions {
    #[get(type(copy))]
    pub(crate) stick_x: f32,
    #[get(type(copy))]
    pub(crate) stick_y: f32,
    #[get(type(copy))]
    pub(crate) look_dx: f32,
    #[get(type(copy))]
    pub(crate) look_dy: f32,
    #[get(type(copy))]
    pub(crate) jump_down: bool,
    #[get(type(copy))]
    pub(crate) jump_just: bool,
    #[get(type(copy))]
    pub(crate) double_tap_jump: bool,
    #[get(type(copy))]
    pub(crate) sneak_down: bool,
    #[get(type(copy))]
    pub(crate) attack_down: bool,
    #[get(type(copy))]
    pub(crate) attack_just: bool,
    #[get(type(copy))]
    pub(crate) use_down: bool,
    #[get(type(copy))]
    pub(crate) use_just: bool,
    #[get(type(copy))]
    pub(crate) open_pause: bool,
    #[get(type(copy))]
    pub(crate) open_inventory: bool,
    #[get(type(copy))]
    pub(crate) cycle_camera: bool,
    #[get(type(copy))]
    pub(crate) cycle_page: bool,
    #[get(type(copy))]
    pub(crate) hotbar_slot: Option<usize>,
}

/// Non-overlapping auxiliary HUD bounds for mobile portrait and landscape viewports.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct MobileHudRects {
    #[get(type(copy))]
    pub(crate) compass_rect: Rect,
    #[get(type(copy))]
    pub(crate) minimap_rect: Rect,
    #[get(type(copy))]
    pub(crate) minimap_cells: i32,
    #[get(type(copy))]
    pub(crate) quest_rect: Rect,
    #[get(type(copy))]
    pub(crate) aim_rect: Rect,
    #[get(type(copy))]
    pub(crate) toast_y: f32,
}

/// Incoming per-pointer touch event delivered to [`TouchController::poll_with_pointers`].
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct TouchPointerEvent {
    #[get(type(copy))]
    pub(crate) pointer_id: u64,
    #[get(type(copy))]
    pub(crate) phase: TouchPointerPhase,
    #[get(type(copy))]
    pub(crate) pos: Point,
}

/// One active multi-touch pointer contact tracked by [`TouchController`].
#[derive(Clone, Copy, CustomDebug, Data, Default)]
pub struct TouchContactSlot {
    #[get(type(copy))]
    pub(crate) active: bool,
    #[get(type(copy))]
    pub(crate) pointer_id: u64,
    #[get(type(copy))]
    pub(crate) zone: TouchZone,
    #[get(type(copy))]
    pub(crate) pos: Point,
    #[get(type(copy))]
    pub(crate) last_pos: Point,
}

/// Stateful mobile touch HUD controller managing multi-touch virtual stick drag, look drag, and action buttons.
#[derive(Clone, Copy, CustomDebug, Data)]
pub struct TouchController {
    #[get(type(copy))]
    pub(crate) active_zone: TouchZone,
    #[get(type(copy))]
    pub(crate) stick_x: f32,
    #[get(type(copy))]
    pub(crate) stick_y: f32,
    #[get(type(copy))]
    pub(crate) sneak_latched: bool,
    #[get(type(copy))]
    pub(crate) last_jump_tap: f32,
    #[get(type(copy))]
    pub(crate) clock: f32,
    #[get(type(copy))]
    pub(crate) last_look_x: f32,
    #[get(type(copy))]
    pub(crate) last_look_y: f32,
    #[get(type(copy))]
    pub(crate) has_last_look: bool,
    #[get(type(copy))]
    pub(crate) contacts: [TouchContactSlot; MAX_TOUCH_CONTACTS],
}

/// Interactive slash command and toast notification bar toggled with `T` or `/`.
#[derive(Clone, CustomDebug, Data)]
pub struct CommandBar {
    #[get(type(copy))]
    pub(crate) open: bool,
    pub(crate) buffer: String,
    pub(crate) toast_text: String,
    #[get(type(copy))]
    pub(crate) toast_timer: f32,
}
