use super::*;

pub(crate) type ChunkBuildResult = (ChunkCoord, Arc<Chunk>);
pub(crate) type ChunkResultChannel = (Sender<ChunkBuildResult>, Receiver<ChunkBuildResult>);
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type ChunkBatchHandle<'a> = ScopedJoinHandle<'a, Vec<ChunkBuildResult>>;
