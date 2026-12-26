use super::*;

/// Canonical UV coordinates for the four corners of one voxel face.
pub(crate) type QuadUvCoordinates = [[f32; 2]; 4];

/// Outward normal, tangent, four local corner positions, and UV coordinates for a slim torch quad.
pub(crate) type TorchFaceDef = ([f32; 3], [f32; 3], [[f32; 3]; 4], [[f32; 2]; 4]);

/// Outward normal, tangent, four local corner positions, and directional shade for a sub-voxel face.
pub(crate) type SubvoxelFaceDef = ([f32; 3], [f32; 3], [[f32; 3]; 4], f32);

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
