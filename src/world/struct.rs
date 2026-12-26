use super::*;

/// Integer chunk grid coordinate `(cx, cz)` in the infinite world.
#[derive(Clone, Copy, CustomDebug, Eq, Getter, Hash, New, Ord, PartialEq, PartialOrd)]
pub struct ChunkCoord {
    /// Chunk X grid index.
    #[get(type(copy))]
    pub(crate) cx: i32,
    /// Chunk Z grid index.
    #[get(type(copy))]
    pub(crate) cz: i32,
}

/// Core 16x128x16 voxel chunk storage with fluid, packed BFS lighting, height cache, and emissive list.
#[derive(Clone, CustomDebug, Data)]
pub struct Chunk {
    /// Grid coordinate of this chunk.
    #[get(type(copy))]
    pub(crate) coord: ChunkCoord,
    /// Dimension this chunk belongs to.
    #[get(type(copy))]
    #[set(pub(crate))]
    #[get_mut(pub(crate))]
    pub(crate) dimension: DimensionId,
    /// Flat voxel block storage indexed by `(y * 16 + lz) * 16 + lx`.
    #[get(pub(crate))]
    #[set(pub(crate))]
    #[get_mut(pub(crate))]
    pub(crate) blocks: Vec<BlockId>,
    /// Per-voxel fluid distance and falling bit metadata.
    #[get(pub(crate))]
    #[set(pub(crate))]
    #[get_mut(pub(crate))]
    pub(crate) fluid_levels: Vec<u8>,
    /// Packed per-voxel skylight (high nibble) and block-light (low nibble) in `0..=15`.
    #[get(pub(crate))]
    #[set(pub(crate))]
    #[get_mut(pub(crate))]
    pub(crate) light_levels: Vec<u8>,
    /// Column biome map indexed by `lz * 16 + lx`.
    #[get(pub(crate))]
    #[set(pub(crate))]
    #[get_mut(pub(crate))]
    pub(crate) biomes: [BiomeId; CHUNK_SIZE * CHUNK_SIZE],
    /// Cached surface terrain height before structure placement.
    #[get(pub(crate))]
    #[set(pub(crate))]
    #[get_mut(pub(crate))]
    pub(crate) terrain_heights: [u8; CHUNK_SIZE * CHUNK_SIZE],
    /// Highest opaque block Y coordinate per column.
    #[get(pub(crate))]
    #[set(pub(crate))]
    #[get_mut(pub(crate))]
    pub(crate) column_top: [u8; CHUNK_SIZE * CHUNK_SIZE],
    /// Local coordinates of all emissive blocks inside this chunk.
    #[get(pub(crate))]
    #[set(pub(crate))]
    #[get_mut(pub(crate))]
    pub(crate) emissives: Vec<[u8; 3]>,
    /// Monotonic edit revision counter.
    #[get(type(copy))]
    pub(crate) revision: u64,
}

/// Immutable 3x3 chunk neighborhood snapshot for lock-free meshing and AO/GI sampling.
#[derive(CustomDebug, Getter)]
pub struct LightSnapshot {
    /// Center chunk grid coordinate.
    #[get(type(copy))]
    pub(crate) center_coord: ChunkCoord,
    /// Three-by-three neighborhood grid indexed by `[dx + 1][dz + 1]`.
    #[get(pub(crate))]
    pub(crate) neighbors: [[Option<Arc<Chunk>>; 3]; 3],
    /// Combined revision hash of all loaded neighbor chunks.
    #[get(type(copy))]
    pub(crate) revision: u64,
}

/// Result of a 3D DDA voxel raycast intersection against a solid block.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct RaycastHit {
    /// World integer coordinates of the hit voxel.
    #[get(type(copy))]
    pub(crate) block: [i32; 3],
    /// Outward face normal of the hit voxel surface.
    #[get(type(copy))]
    pub(crate) normal: [i32; 3],
    /// Ray distance in blocks from origin to intersection.
    #[get(type(copy))]
    pub(crate) dist: f32,
    /// Block variant at the hit voxel.
    #[get(type(copy))]
    pub(crate) block_id: BlockId,
}

/// Active ignited TNT block counting down to detonation.
#[derive(Clone, Copy, CustomDebug, Data, New)]
pub struct PrimedTnt {
    /// World integer coordinates of the TNT block.
    pub(crate) pos: [i32; 3],
    /// Remaining fuse time in seconds.
    #[get(type(copy))]
    pub(crate) fuse: f32,
}

/// Multi-threaded infinite voxel world streamer, editor, persistent delta store, and raycast query engine.
#[derive(CustomDebug, Data)]
pub struct InfiniteWorld {
    /// Deterministic world generation seed.
    #[get(type(copy))]
    pub(crate) seed: u32,
    /// Active procedural terrain generation preset.
    #[get(type(copy))]
    pub(crate) gen_type: WorldGenType,
    /// Currently active playable dimension loaded in this world streamer.
    #[get(type(copy))]
    #[set(pub(crate))]
    #[get_mut(pub(crate))]
    pub(crate) active_dimension: DimensionId,
    /// Active chunk streaming radius in chunks.
    #[get(type(copy))]
    pub(crate) render_radius: i32,
    /// Loaded chunks keyed by grid coordinate.
    #[get(pub(crate))]
    #[set(pub(crate))]
    #[get_mut(pub(crate))]
    pub(crate) chunks: HashMap<ChunkCoord, Arc<Chunk>>,
    /// Persistent gameplay block and fluid edits for the active dimension keyed by world coordinate.
    #[get(pub(crate))]
    #[set(pub(crate))]
    #[get_mut(pub(crate))]
    pub(crate) modified_blocks: HashMap<[i32; 3], (BlockId, u8)>,
    /// Persistent gameplay block and fluid edits stored for inactive dimensions.
    #[get(pub(crate))]
    #[set(pub(crate))]
    #[get_mut(pub(crate))]
    pub(crate) dimension_deltas: HashMap<DimensionId, HashMap<[i32; 3], (BlockId, u8)>>,
    /// Chunks currently queued on background generation threads.
    #[get(pub(crate))]
    #[set(pub(crate))]
    #[get_mut(pub(crate))]
    pub(crate) in_flight: HashSet<ChunkCoord>,
    /// Chunks requiring mesh rebuild after edits or neighbor loads.
    #[get(pub(crate))]
    #[set(pub(crate))]
    #[get_mut(pub(crate))]
    pub(crate) dirty_chunks: HashSet<ChunkCoord>,
    /// Monotonic world edit revision counter.
    #[get(type(copy))]
    pub(crate) world_revision: u64,
    /// Active ignited TNT entities.
    pub(crate) primed_tnt: Vec<PrimedTnt>,
    /// Background chunk request channel sender carrying dimension and chunk coordinate.
    #[get(pub(crate))]
    #[set(pub(crate))]
    #[get_mut(pub(crate))]
    pub(crate) req_tx: Option<Sender<ChunkBuildRequest>>,
    /// Background chunk completion channel receiver carrying dimension, coordinate, and chunk.
    #[get(pub(crate))]
    #[set(pub(crate))]
    #[get_mut(pub(crate))]
    pub(crate) res_rx: Receiver<ChunkBuildResult>,
    /// Background chunk worker thread handles.
    #[get(pub(crate))]
    #[set(pub(crate))]
    #[get_mut(pub(crate))]
    pub(crate) workers: Vec<JoinHandle<()>>,
}
