use super::*;

/// Canonical UV coordinates for the four corners of one voxel face.
pub(crate) type QuadUvCoordinates = [[f32; 2]; 4];

/// Face culling direction, material face slot, outward normal, tangent, four local corners, and AO tangent axes.
pub(crate) type VoxelFaceDef = (
    [i32; 3],
    BlockFace,
    [f32; 3],
    [f32; 3],
    [[f32; 3]; 4],
    [[i32; 3]; 4],
    [[i32; 3]; 4],
);
