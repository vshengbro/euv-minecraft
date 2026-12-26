use super::*;

/// Persisted graphics, audio, camera, shader, and input preferences.
#[derive(Clone, Copy, CustomDebug, Data, PartialEq)]
pub struct GameSettings {
    /// Active chunk render radius in chunks.
    #[get(type(copy))]
    pub(crate) render_radius: i32,
    /// Camera vertical field of view in degrees.
    #[get(type(copy))]
    pub(crate) fov_deg: f32,
    /// Mouse look sensitivity multiplier.
    #[get(type(copy))]
    pub(crate) mouse_sens_scale: f32,
    /// Whether procedural audio output is muted.
    #[get(type(copy))]
    pub(crate) audio_muted: bool,
    /// Active tone-mapping and color-science shader preset.
    #[get(type(copy))]
    pub(crate) shader_preset: ShaderPreset,
    /// Whether the HUD minimap overlay is visible.
    #[get(type(copy))]
    pub(crate) minimap_enabled: bool,
    /// Touch controls override (`0=Auto, 1=Enabled, 2=Disabled`).
    #[get(type(copy))]
    pub(crate) touch_mode_raw: u8,
}

/// Persisted world index metadata displayed in the world selection menu.
#[derive(Clone, CustomDebug, Data, PartialEq)]
pub struct WorldMeta {
    /// Stable unique world identifier used as the storage key suffix.
    pub(crate) id: String,
    /// User-visible world display name.
    pub(crate) name: String,
    /// Deterministic terrain generation seed.
    #[get(type(copy))]
    pub(crate) seed: u32,
    /// World gameplay mode (`Creative`, `Survival`, `Hardcore`, `Spectator`).
    #[get(type(copy))]
    pub(crate) mode: GameMode,
    /// Procedural terrain generation preset (`Normal`, `Flat`, `Amplified`).
    #[get(type(copy))]
    pub(crate) gen_type: WorldGenType,
    /// Total accumulated playtime in seconds.
    #[get(type(copy))]
    pub(crate) playtime_secs: u64,
    /// Whether a Hardcore world has been permanently locked after player death.
    #[get(type(copy))]
    pub(crate) hardcore_dead: bool,
    /// Count of player-modified voxel coordinates stored for this world.
    #[get(type(copy))]
    pub(crate) modified_blocks: u32,
}

/// Single persisted voxel edit overriding procedurally generated terrain in a specific dimension.
#[derive(Clone, Copy, CustomDebug, Eq, Getter, New, PartialEq)]
pub struct BlockDelta {
    /// World integer X coordinate.
    #[get(type(copy))]
    pub(crate) x: i32,
    /// World integer Y coordinate.
    #[get(type(copy))]
    pub(crate) y: i32,
    /// World integer Z coordinate.
    #[get(type(copy))]
    pub(crate) z: i32,
    /// Overridden block variant at `(x, y, z)`.
    #[get(type(copy))]
    pub(crate) block: BlockId,
    /// Fluid level and falling-flag metadata byte.
    #[get(type(copy))]
    pub(crate) fluid_level: u8,
    /// Dimension realm containing this voxel override (defaults to `DimensionId::Overworld`).
    #[get(type(copy))]
    #[new(skip)]
    pub(crate) dimension: DimensionId,
}

/// Complete serializable snapshot of a single saved Minecraft world.
#[derive(Clone, CustomDebug, Data)]
pub struct WorldSaveSnapshot {
    /// World catalog metadata.
    pub(crate) meta: WorldMeta,
    /// Player world position `[x, y, z]`.
    #[get(type(copy))]
    pub(crate) player_pos: [f32; 3],
    /// Player horizontal look yaw in radians.
    #[get(type(copy))]
    pub(crate) yaw: f32,
    /// Player vertical look pitch in radians.
    #[get(type(copy))]
    pub(crate) pitch: f32,
    /// Current player health points.
    #[get(type(copy))]
    pub(crate) health: f32,
    /// Current player hunger points.
    #[get(type(copy))]
    pub(crate) hunger: f32,
    /// Current player food saturation buffer.
    #[get(type(copy))]
    pub(crate) saturation: f32,
    /// Current player underwater oxygen reserve.
    #[get(type(copy))]
    pub(crate) oxygen: f32,
    /// Current player experience level.
    #[get(type(copy))]
    pub(crate) xp_level: u32,
    /// Normalized progress toward the next experience level in `0.0..=1.0`.
    #[get(type(copy))]
    pub(crate) xp_progress: f32,
    /// Whether free flight mode is currently toggled active.
    #[get(type(copy))]
    pub(crate) fly_mode: bool,
    /// Normalized world time of day in `0.0..=1.0`.
    #[get(type(copy))]
    pub(crate) time_of_day: f32,
    /// Active world weather state.
    #[get(type(copy))]
    pub(crate) weather: WeatherKind,
    /// Optional custom bed respawn point `[x, y, z]`.
    #[get(type(copy))]
    pub(crate) custom_spawn: Option<[f32; 3]>,
    /// Complete player inventory, armor, offhand, cursor, and crafting grid.
    pub(crate) inventory: PlayerInventory,
    /// All placed chests, furnaces, brewing stands, and Ender Chest state within this world.
    pub(crate) entities: BlockEntityStore,
    /// Persisted per-dimension terrain block overrides.
    pub(crate) deltas: Vec<BlockDelta>,
    /// Total blocks broken by the player in this world.
    #[get(type(copy))]
    pub(crate) blocks_broken: u32,
    /// Total blocks placed by the player in this world.
    #[get(type(copy))]
    pub(crate) blocks_placed: u32,
    /// Total items crafted by the player in this world.
    #[get(type(copy))]
    pub(crate) items_crafted: u32,
    /// Total mobs defeated by the player in this world.
    #[get(type(copy))]
    pub(crate) mobs_slain: u32,
    /// Total treasure caches discovered in this world.
    #[get(type(copy))]
    pub(crate) treasures_found: u32,
    /// Number of completed progression quests in this world.
    #[get(type(copy))]
    pub(crate) quests_completed: u8,
    /// Active dimension where the player is currently located.
    #[get(type(copy))]
    pub(crate) current_dimension: DimensionId,
    /// Active timed potion and beacon status effects on the player.
    pub(crate) status_effects: StatusEffectManager,
    /// Whether the End dimension Ender Dragon boss has been defeated.
    #[get(type(copy))]
    pub(crate) dragon_defeated: bool,
    /// Whether the Nether Wither boss has been defeated.
    #[get(type(copy))]
    pub(crate) wither_defeated: bool,
    /// Whether the Heaven Sun Spirit boss has been defeated.
    #[get(type(copy))]
    pub(crate) sun_spirit_defeated: bool,
}

/// Atomic, versioned, CRC32-verified persistence facade over [`KeyValueStore`].
#[derive(Clone, CustomDebug, Getter)]
pub struct PersistentWorldStore {
    /// Underlying cross-platform key-value store.
    pub(crate) store: KeyValueStore,
}
