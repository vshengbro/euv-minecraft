/// Horizontal chunk edge length in voxels.
pub const CHUNK_SIZE: usize = 16;
/// Vertical chunk column height in voxels.
pub const CHUNK_HEIGHT: usize = 128;
/// Global sea and mirror-lake surface elevation in voxels.
pub const SEA_LEVEL: i32 = 42;
/// Total voxel count inside a single chunk.
pub const CHUNK_VOLUME: usize = CHUNK_SIZE * CHUNK_HEIGHT * CHUNK_SIZE;
/// Bit flag marking a vertically falling waterfall or lavafall column.
pub const FLUID_FALLING_BIT: u8 = 0x08;
/// Bit mask extracting fluid horizontal flow distance in `0..=7`.
pub const FLUID_LEVEL_MASK: u8 = 0x07;

/// Maximum queued native world-generation jobs so rapid flight turns stay responsive.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const WORLD_STREAM_IN_FLIGHT_CAP: usize = 64;
/// Maximum synchronous world-generation jobs performed during one WebAssembly update.
#[cfg(target_arch = "wasm32")]
pub(crate) const WASM_STREAM_CHUNK_BUDGET: usize = 2;
/// Bit shift positioning the 4-bit skylight nibble inside a packed light byte.
pub(crate) const LIGHT_SKY_SHIFT: u8 = 4;
/// Bit mask extracting the 4-bit low light nibble in `0..=15`.
pub(crate) const LIGHT_LOW_MASK: u8 = 0x0F;
/// Maximum voxel light level for both skylight and block-light channels.
pub(crate) const LIGHT_MAX_LEVEL: u8 = 15;
/// Surface grass Y coordinate for superflat builder worlds.
pub(crate) const FLAT_SURFACE_Y: usize = 43;
/// Maximum sculpted elevation reached by amplified terrain peaks.
pub(crate) const AMPLIFIED_MAX_HEIGHT: i32 = 112;
/// Grid spacing in chunks between procedural village placement cells.
pub(crate) const VILLAGE_GRID_CHUNKS: i32 = 8;
/// Cross-chunk neighbor dirty margin in blocks when lighting changes near an edge.
pub(crate) const CROSS_CHUNK_LIGHT_DIRTY_MARGIN: usize = 4;
/// Localized Chinese label for the Plains biome.
pub(crate) const BIOME_PLAINS_ZH: &str = "翠绿平原";
/// Localized Chinese label for the Cherry Grove biome.
pub(crate) const BIOME_CHERRY_ZH: &str = "樱花镜湖";
/// Localized Chinese label for the Oak Forest biome.
pub(crate) const BIOME_OAK_ZH: &str = "橡木森林";
/// Localized Chinese label for the Desert biome.
pub(crate) const BIOME_DESERT_ZH: &str = "金色沙漠";
/// Localized Chinese label for the Snowy Peaks biome.
pub(crate) const BIOME_SNOW_ZH: &str = "雪域高山";
/// Localized Chinese label for the Ocean biome.
pub(crate) const BIOME_OCEAN_ZH: &str = "蔚蓝海岸";
/// Localized Chinese label for the Lush Hills biome.
pub(crate) const BIOME_HILLS_ZH: &str = "繁茂丘陵";
/// Localized Chinese label for the Birch Forest biome.
pub(crate) const BIOME_BIRCH_ZH: &str = "白桦森林";
/// Localized Chinese label for the Taiga biome.
pub(crate) const BIOME_TAIGA_ZH: &str = "针叶泰加";
/// Localized Chinese label for the Mountains biome.
pub(crate) const BIOME_MOUNTAINS_ZH: &str = "险峻山脉";
/// Localized Chinese label for the River biome.
pub(crate) const BIOME_RIVER_ZH: &str = "蜿蜒河谷";
/// Localized Chinese label for the Swamp biome.
pub(crate) const BIOME_SWAMP_ZH: &str = "迷雾沼泽";
/// Localized Chinese label for the Normal world generation preset.
pub(crate) const GEN_NORMAL_ZH: &str = "标准世界";
/// Localized Chinese label for the Flat world generation preset.
pub(crate) const GEN_FLAT_ZH: &str = "超平坦";
/// Localized Chinese label for the Amplified world generation preset.
pub(crate) const GEN_AMPLIFIED_ZH: &str = "放大化地形";
