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
pub(crate) const BIOME_PLAINS_ZH: &str = "翠绿平原";
pub(crate) const BIOME_CHERRY_ZH: &str = "樱花镜湖";
pub(crate) const BIOME_OAK_ZH: &str = "橡木森林";
pub(crate) const BIOME_DESERT_ZH: &str = "金色沙漠";
pub(crate) const BIOME_SNOW_ZH: &str = "雪域高山";
pub(crate) const BIOME_OCEAN_ZH: &str = "蔚蓝海岸";
pub(crate) const BIOME_HILLS_ZH: &str = "繁茂丘陵";
