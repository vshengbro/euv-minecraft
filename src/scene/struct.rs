use super::*;

/// Playable 3D PBR voxel sandbox scene implementing `euv::GameScene`.
#[derive(CustomDebug, Data)]
pub struct MinecraftScene {
    pub(crate) world: InfiniteWorld,
    pub(crate) headless_pool: Option<RenderBufferPool>,
    #[get(type(copy))]
    pub(crate) headless: bool,
    #[get(type(copy))]
    pub(crate) headless_fence: u64,
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) vel: [f32; 3],
    #[get(type(copy))]
    pub(crate) yaw: f32,
    #[get(type(copy))]
    pub(crate) pitch: f32,
    #[get(type(copy))]
    pub(crate) on_ground: bool,
    #[get(type(copy))]
    pub(crate) in_water: bool,
    #[get(type(copy))]
    pub(crate) eyes_in_water: bool,
    #[get(type(copy))]
    pub(crate) sneaking: bool,
    #[get(type(copy))]
    pub(crate) is_sprinting: bool,
    #[get(type(copy))]
    pub(crate) fly_mode: bool,
    #[get(type(copy))]
    pub(crate) mode: GameMode,
    #[get(type(copy))]
    pub(crate) hardcore_dead: bool,
    #[get(type(copy))]
    pub(crate) health: f32,
    #[get(type(copy))]
    pub(crate) hunger: f32,
    #[get(type(copy))]
    pub(crate) saturation: f32,
    #[get(type(copy))]
    pub(crate) oxygen: f32,
    #[get(type(copy))]
    pub(crate) xp_progress: f32,
    #[get(type(copy))]
    pub(crate) xp_level: u32,
    #[get(type(copy))]
    pub(crate) drown_timer: f32,
    #[get(type(copy))]
    pub(crate) burn_timer: f32,
    #[get(type(copy))]
    pub(crate) starve_timer: f32,
    #[get(type(copy))]
    pub(crate) custom_spawn: Option<[f32; 3]>,
    #[get(type(copy))]
    pub(crate) hurt_flash: f32,
    #[get(type(copy))]
    pub(crate) walk_phase: f32,
    #[get(type(copy))]
    pub(crate) step_accum: f32,
    #[get(type(copy))]
    pub(crate) landing_dip: f32,
    #[get(type(copy))]
    pub(crate) camera_punch: f32,
    #[get(type(copy))]
    pub(crate) swing_t: f32,
    #[get(type(copy))]
    pub(crate) equip_t: f32,
    #[get(type(copy))]
    pub(crate) coyote_timer: f32,
    #[get(type(copy))]
    pub(crate) jump_buffer_timer: f32,
    #[get(type(copy))]
    pub(crate) base_fov_deg: f32,
    #[get(type(copy))]
    pub(crate) current_fov: f32,
    #[get(type(copy))]
    pub(crate) sprint_dust_timer: f32,
    #[get(type(copy))]
    pub(crate) mining_chip_timer: f32,
    pub(crate) inventory: PlayerInventory,
    pub(crate) block_entities: BlockEntityStore,
    pub(crate) storage: PersistentWorldStore,
    pub(crate) active_world: WorldMeta,
    pub(crate) cached_worlds: Vec<WorldMeta>,
    #[get(type(copy))]
    pub(crate) selected_world_idx: usize,
    pub(crate) world_draft: WorldCreateDraft,
    #[get(type(copy))]
    pub(crate) autosave_timer: f32,
    #[get(type(copy))]
    pub(crate) playtime_accum: f32,
    #[get(type(copy))]
    pub(crate) target_hit: Option<RaycastHit>,
    #[get(type(copy))]
    pub(crate) mining_block: Option<[i32; 3]>,
    #[get(type(copy))]
    pub(crate) mining_progress: f32,
    #[get(type(copy))]
    pub(crate) place_cooldown: f32,
    #[get(type(copy))]
    pub(crate) blocks_broken: u32,
    #[get(type(copy))]
    pub(crate) blocks_placed: u32,
    #[get(type(copy))]
    pub(crate) items_crafted: u32,
    #[get(type(copy))]
    pub(crate) mobs_slain: u32,
    #[get(type(copy))]
    pub(crate) treasures_found: u32,
    #[get(type(copy))]
    pub(crate) max_explore_dist: f32,
    #[get(type(copy))]
    pub(crate) quests_completed: u8,
    pub(crate) gpu_renderer: GpuVoxelRenderer,
    pub(crate) input_mc: McInputTracker,
    #[get(type(copy))]
    pub(crate) perspective: CameraPerspective,
    pub(crate) ballistics: BallisticsSystem,
    pub(crate) world_physics: WorldPhysics,
    pub(crate) fluid_sim: FluidSimulator,
    pub(crate) mobs: MobSystem,
    pub(crate) vfx: VfxSystem,
    pub(crate) inventory_ui: InventoryUi,
    pub(crate) command_bar: CommandBar,
    pub(crate) mouse_lock: MouseLock,
    pub(crate) audio: SpatialAudio,
    #[get(type(copy))]
    pub(crate) time_of_day: f32,
    #[get(type(copy))]
    pub(crate) anim_time: f32,
    #[get(type(copy))]
    pub(crate) ambient_timer: f32,
    #[get(type(copy))]
    pub(crate) weather: WeatherKind,
    #[get(type(copy))]
    pub(crate) lightning_flash: f32,
    #[get(type(copy))]
    pub(crate) thunder_timer: f32,
    #[get(type(copy))]
    pub(crate) shader_preset: ShaderPreset,
    #[get(type(copy))]
    pub(crate) minimap_enabled: bool,
    #[get(type(copy))]
    pub(crate) show_hud: bool,
    #[get(type(copy))]
    pub(crate) show_f3: bool,
    #[get(type(copy))]
    pub(crate) ui_screen: UiScreen,
    #[get(type(copy))]
    pub(crate) menu_return_screen: UiScreen,
    #[get(type(copy))]
    pub(crate) mouse_sens_scale: f32,
    #[get(type(copy))]
    pub(crate) audio_muted: bool,
    #[get(type(copy))]
    pub(crate) bow_charge: f32,
    #[get(type(copy))]
    pub(crate) bow_drawing: bool,
    #[get(type(copy))]
    pub(crate) last_pointer: Point,
    #[get(type(copy))]
    pub(crate) using_metal_gpu: bool,
    #[get(type(copy))]
    pub(crate) fps: f32,
    #[get(type(copy))]
    pub(crate) last_render_stats: RenderStats,
    #[cfg(not(target_arch = "wasm32"))]
    #[get(type(copy))]
    pub(crate) last_frame_instant: Instant,
    #[cfg(target_arch = "wasm32")]
    #[get(type(copy))]
    pub(crate) last_frame_ms: f64,
    #[get(type(copy))]
    pub(crate) last_vp_w: f32,
    #[get(type(copy))]
    pub(crate) last_vp_h: f32,
    pub(crate) safe_area_signal: Option<Signal<SafeAreaInsets>>,
    #[get(type(copy))]
    pub(crate) safe_top: f32,
    #[get(type(copy))]
    pub(crate) safe_bottom: f32,
    #[get(type(copy))]
    pub(crate) touch_mode: TouchControlMode,
    pub(crate) touch_ctrl: TouchController,
    pub(crate) status_effects: StatusEffectManager,
    #[get(type(copy))]
    pub(crate) dragon_defeated: bool,
    #[get(type(copy))]
    pub(crate) wither_defeated: bool,
    #[get(type(copy))]
    pub(crate) sun_spirit_defeated: bool,
    #[get(type(copy))]
    pub(crate) portal_cooldown: f32,
    pub(crate) active_crystal_beams: Vec<([f32; 3], [f32; 3])>,
    /// Whether the scene is running a deterministic visual showcase preset with player damage disabled.
    #[get(type(copy))]
    pub(crate) showcase_mode: bool,
}
