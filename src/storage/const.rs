/// Cross-platform key-value store namespace isolating EuvCraft saves and preferences.
pub const STORAGE_NAMESPACE: &str = "euv_minecraft";
/// Current persisted payload schema version written into every versioned envelope.
pub const STORAGE_SCHEMA_VERSION: u32 = 2;
/// Key-value storage key holding user graphics, audio, and input settings.
pub const KEY_SETTINGS: &str = "settings";
/// Key-value storage key holding the catalog index of created worlds.
pub const KEY_WORLDS_INDEX: &str = "worlds_index";
/// Key prefix combined with a world ID to address a serialized world snapshot.
pub const KEY_WORLD_PREFIX: &str = "world_";
/// Suffix appended to primary storage keys for atomic pre-write backup copies.
pub const KEY_BACKUP_SUFFIX: &str = "_bak";

/// Oldest persisted payload schema version accepted for automatic lossless migration.
pub(crate) const MIN_SUPPORTED_SCHEMA_VERSION: u32 = 1;
/// Number of `#`-delimited sections in a legacy schema-v1 world snapshot body.
pub(crate) const V1_SECTION_COUNT: usize = 10;
/// Number of `#`-delimited sections in a schema-v2 world snapshot body.
pub(crate) const V2_SECTION_COUNT: usize = 14;
/// Maximum valid [`DimensionId`] wire discriminant (`0..=3`).
pub(crate) const MAX_DIMENSION_RAW: u8 = 3;
/// Maximum valid [`FurnaceKind`] wire discriminant (`0..=2`).
pub(crate) const MAX_FURNACE_KIND_RAW: u8 = 2;
/// Default chunk streaming render radius in chunks.
pub(crate) const DEFAULT_RENDER_RADIUS: i32 = 12;
/// Minimum clamped render radius accepted when loading settings.
pub(crate) const MIN_RENDER_RADIUS: i32 = 4;
/// Maximum clamped render radius accepted when loading settings.
pub(crate) const MAX_RENDER_RADIUS: i32 = 28;
/// Default vertical camera field of view in degrees.
pub(crate) const DEFAULT_FOV_DEG: f32 = 72.0;
/// Minimum clamped vertical field of view in degrees.
pub(crate) const MIN_FOV_DEG: f32 = 45.0;
/// Maximum clamped vertical field of view in degrees.
pub(crate) const MAX_FOV_DEG: f32 = 110.0;
/// Default mouse look sensitivity multiplier.
pub(crate) const DEFAULT_MOUSE_SENS_SCALE: f32 = 1.0;
/// Minimum clamped mouse look sensitivity multiplier.
pub(crate) const MIN_MOUSE_SENS_SCALE: f32 = 0.1;
/// Maximum clamped mouse look sensitivity multiplier.
pub(crate) const MAX_MOUSE_SENS_SCALE: f32 = 4.0;
/// Default touch control mode (`0=Auto, 1=Enabled, 2=Disabled`).
pub(crate) const DEFAULT_TOUCH_MODE_RAW: u8 = 0;
/// Maximum valid touch control mode discriminant.
pub(crate) const MAX_TOUCH_MODE_RAW: u8 = 2;
/// Fallback display name used when creating or renaming a world with blank text.
pub(crate) const DEFAULT_WORLD_NAME: &str = "New World";
/// Prefix used when generating deterministic unique world identifiers.
pub(crate) const WORLD_ID_PREFIX: &str = "w_";
/// Underscore separator used inside generated world identifiers.
pub(crate) const UNDERSCORE_SEP: char = '_';
/// Envelope version prefix character (`v2|...`).
pub(crate) const VERSION_PREFIX: char = 'v';
/// Top-level envelope delimiter separating version, CRC32 checksum, and payload body.
pub(crate) const PIPE_SEP: char = '|';
/// Snapshot section delimiter separating metadata, player, environment, inventory, entities, deltas, stats, and v2 state.
pub(crate) const SECTION_SEP: char = '#';
/// List entry delimiter separating multiple items within a section or index.
pub(crate) const SEMI_SEP: char = ';';
/// Field delimiter separating columns within a structured record.
pub(crate) const COMMA_SEP: char = ',';
/// Sub-field delimiter separating components of a stack or coordinate tuple.
pub(crate) const COLON_SEP: char = ':';
/// Coordinate delimiter separating integer `[x, y, z]` components for block entities.
pub(crate) const AT_SEP: char = '@';
/// Key-value delimiter separating block entity coordinates from slot payload.
pub(crate) const EQ_SEP: char = '=';
/// Sub-entry delimiter separating individual entries inside a chest, furnace, or brewing stand record.
pub(crate) const TILDE_SEP: char = '~';
/// Run-length delimiter separating a block delta record from its positive-X repetition count.
pub(crate) const RUN_SEP: char = '*';
/// Pair delimiter separating an enchantment kind code from its level (`<kind>+<level>`).
pub(crate) const ENCH_PAIR_SEP: char = '+';
/// List delimiter separating multiple enchantment pairs inside a stack record.
pub(crate) const ENCH_LIST_SEP: char = '/';
/// Negative sign character emitted when encoding negative integers.
pub(crate) const MINUS_CHAR: char = '-';
/// Sentinel token encoding an empty `Option::None` field.
pub(crate) const TAG_NONE: &str = "-";
/// Snapshot section header tag for world metadata.
pub(crate) const TAG_META: &str = "M";
/// Snapshot section header tag for player transform, vitals, and XP.
pub(crate) const TAG_PLAYER: &str = "P";
/// Snapshot section header tag for time of day, weather, and custom spawn.
pub(crate) const TAG_ENV: &str = "E";
/// Snapshot section header tag for main 36-slot inventory and selected hotbar.
pub(crate) const TAG_INV: &str = "I";
/// Snapshot section header tag for equipped 4-slot armor.
pub(crate) const TAG_ARMOR: &str = "A";
/// Snapshot section header tag for offhand, cursor, and crafting grid slots.
pub(crate) const TAG_OFFHAND: &str = "O";
/// Snapshot section header tag for placed chest containers.
pub(crate) const TAG_CHESTS: &str = "C";
/// Snapshot section header tag for placed furnace containers.
pub(crate) const TAG_FURNACES: &str = "F";
/// Snapshot section header tag for RLE-compressed world block deltas.
pub(crate) const TAG_DELTAS: &str = "D";
/// Snapshot section header tag for player lifetime statistics.
pub(crate) const TAG_STATS: &str = "S";
/// Snapshot section header tag for v2 dimension and boss progression flags.
pub(crate) const TAG_V2_STATE: &str = "V";
/// Snapshot section header tag for v2 active player status effects.
pub(crate) const TAG_EFFECTS: &str = "X";
/// Snapshot section header tag for v2 placed Brewing Stand block entities.
pub(crate) const TAG_BREWING: &str = "B";
/// Snapshot section header tag for v2 dimensional Ender Chest storage slots.
pub(crate) const TAG_ENDER_CHEST: &str = "N";
/// Reversed IEEE 802.3 CRC32 polynomial used for payload integrity verification.
pub(crate) const CRC32_IEEE_POLY: u32 = 0xEDB8_8320;
/// Fixed lowercase hexadecimal width of a 32-bit CRC checksum or `f32` bit pattern.
pub(crate) const HEX_U32_LEN: usize = 8;
/// Maximum allowed RLE run length per delta record to bound decode memory safely.
pub(crate) const MAX_DELTA_RUN_LEN: usize = 65_536;
/// Maximum total decoded block deltas permitted from a single payload.
pub(crate) const MAX_TOTAL_DELTAS: usize = 2_000_000;
/// Lowercase hexadecimal and decimal digit lookup table.
pub(crate) const HEX_CHARS: [char; 16] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'a', 'b', 'c', 'd', 'e', 'f',
];
