use super::*;

/// Key shared by adjacent flat-color opaque voxel faces eligible for greedy merging.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GreedyFaceCell {
    pub(crate) material_index: usize,
    pub(crate) color: [u8; 3],
}

#[derive(Clone, Copy, Debug, Getter, New)]
pub(crate) struct TerrainSurface {
    #[get(type(copy))]
    pub(crate) height: usize,
    #[get(type(copy))]
    pub(crate) block: BlockId,
    #[get(type(copy))]
    pub(crate) color: [u8; 3],
}

#[derive(Clone, Copy, Getter, New)]
pub(crate) struct GreedyFaceRect {
    #[get(type(copy))]
    pub(crate) face_index: u8,
    #[get(type(copy))]
    pub(crate) plane: usize,
    #[get(type(copy))]
    pub(crate) u: usize,
    #[get(type(copy))]
    pub(crate) v: usize,
    #[get(type(copy))]
    pub(crate) width: usize,
    #[get(type(copy))]
    pub(crate) height: usize,
    #[get(type(copy))]
    pub(crate) cell: GreedyFaceCell,
}

/// Mutable buffers and face definitions for a voxel chunk mesh build.
pub(crate) struct GreedyMeshBuilder<'a> {
    pub(crate) snap: &'a LightSnapshot,
    pub(crate) face_defs: [VoxelFaceDef; 6],
    pub(crate) mat_verts: &'a mut [Vec<QuantizedVertex3D>],
    pub(crate) mat_inds: &'a mut [Vec<u32>],
}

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
    #[get(type(copy))]
    pub(crate) lod_level: u8,
}
