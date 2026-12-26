use super::*;

/// Background chunk generation request carrying target dimension and chunk coordinate.
pub(crate) type ChunkBuildRequest = (DimensionId, ChunkCoord);
/// Result tuple returned by background chunk builders carrying dimension, coordinate, and chunk.
pub(crate) type ChunkBuildResult = (DimensionId, ChunkCoord, Arc<Chunk>);
/// Channel endpoints streaming finished chunk builds back to the main world.
pub(crate) type ChunkResultChannel = (Sender<ChunkBuildResult>, Receiver<ChunkBuildResult>);
/// Local block edit tuple `(lx, y, lz, block, fluid_level)` queued inside a single chunk.
pub(crate) type LocalBlockDelta = (usize, usize, usize, BlockId, u8);
/// Batch of local block deltas grouped by owning chunk coordinate.
pub(crate) type ChunkDeltaBatch = HashMap<ChunkCoord, Vec<LocalBlockDelta>>;
/// Scoped thread handle for initial parallel chunk batch preloading.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type ChunkBatchHandle<'a> = ScopedJoinHandle<'a, Vec<(ChunkCoord, Arc<Chunk>)>>;
