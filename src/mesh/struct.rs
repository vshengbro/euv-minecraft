use super::*;

/// One material slice of quantized PBR voxel geometry inside a single chunk.
#[derive(Clone, CustomDebug, Getter, New)]
pub struct ChunkMaterialSlice {
    #[get(type(copy))]
    pub(crate) material_id: MaterialId,
    #[get(type(copy))]
    pub(crate) is_translucent: bool,
    pub(crate) vertices: Vec<QuantizedVertex3D>,
    pub(crate) indices: Vec<u32>,
}

/// Cached MC voxel PBR geometry for a single 16x128x16 chunk.
#[derive(Clone, CustomDebug, Getter, New)]
pub struct ChunkMesh {
    #[get(type(copy))]
    pub(crate) coord: ChunkCoord,
    #[get(type(copy))]
    pub(crate) revision: u64,
    pub(crate) slices: Vec<ChunkMaterialSlice>,
    #[get(type(copy))]
    pub(crate) total_triangles: usize,
}
