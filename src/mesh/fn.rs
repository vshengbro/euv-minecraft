use super::*;

/// Builds a pure Minecraft 1x1x1 voxel PBR mesh with cross-chunk culling, 4-corner AO, GI, and sloped fluids.
///
/// # Arguments
/// - `ChunkCoord` - World-space chunk coordinate.
/// - `&LightSnapshot` - Thread-safe 3x3 chunk neighborhood snapshot.
///
/// # Returns
/// - `ChunkMesh` - Complete opaque and translucent voxel mesh slices for the chunk.
pub(crate) fn build_chunk_mesh(coord: ChunkCoord, snap: &LightSnapshot) -> ChunkMesh {
    let mut mat_verts: Vec<Vec<QuantizedVertex3D>> =
        (0..MATERIAL_COUNT).map(|_: usize| Vec::new()).collect();
    let mut mat_inds: Vec<Vec<u32>> = (0..MATERIAL_COUNT).map(|_: usize| Vec::new()).collect();
    let Some(chunk) = snap.center() else {
        return ChunkMesh::new(coord, snap.get_revision(), Vec::new(), 0);
    };
    let face_defs: [VoxelFaceDef; 6] = [
        (
            [0, 1, 0],
            BlockFace::Top,
            [0.0, 1.0, 0.0],
            [1.0, 0.0, 0.0],
            [
                [0.0, 1.0, 0.0],
                [0.0, 1.0, 1.0],
                [1.0, 1.0, 1.0],
                [1.0, 1.0, 0.0],
            ],
            [[-1, 0, 0], [-1, 0, 0], [1, 0, 0], [1, 0, 0]],
            [[0, 0, -1], [0, 0, 1], [0, 0, 1], [0, 0, -1]],
        ),
        (
            [0, -1, 0],
            BlockFace::Bottom,
            [0.0, -1.0, 0.0],
            [1.0, 0.0, 0.0],
            [
                [0.0, 0.0, 1.0],
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 0.0, 1.0],
            ],
            [[-1, 0, 0], [-1, 0, 0], [1, 0, 0], [1, 0, 0]],
            [[0, 0, 1], [0, 0, -1], [0, 0, -1], [0, 0, 1]],
        ),
        (
            [1, 0, 0],
            BlockFace::North,
            [1.0, 0.0, 0.0],
            [0.0, 0.0, -1.0],
            [
                [1.0, 1.0, 1.0],
                [1.0, 0.0, 1.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
            ],
            [[0, 1, 0], [0, -1, 0], [0, -1, 0], [0, 1, 0]],
            [[0, 0, 1], [0, 0, 1], [0, 0, -1], [0, 0, -1]],
        ),
        (
            [-1, 0, 0],
            BlockFace::North,
            [-1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
                [0.0, 1.0, 1.0],
            ],
            [[0, 1, 0], [0, -1, 0], [0, -1, 0], [0, 1, 0]],
            [[0, 0, -1], [0, 0, -1], [0, 0, 1], [0, 0, 1]],
        ),
        (
            [0, 0, 1],
            BlockFace::North,
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            [
                [0.0, 1.0, 1.0],
                [0.0, 0.0, 1.0],
                [1.0, 0.0, 1.0],
                [1.0, 1.0, 1.0],
            ],
            [[-1, 0, 0], [-1, 0, 0], [1, 0, 0], [1, 0, 0]],
            [[0, 1, 0], [0, -1, 0], [0, -1, 0], [0, 1, 0]],
        ),
        (
            [0, 0, -1],
            BlockFace::North,
            [0.0, 0.0, -1.0],
            [-1.0, 0.0, 0.0],
            [
                [1.0, 1.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
            ],
            [[1, 0, 0], [1, 0, 0], [-1, 0, 0], [-1, 0, 0]],
            [[0, 1, 0], [0, -1, 0], [0, -1, 0], [0, 1, 0]],
        ),
    ];
    let uvs: [[f32; 2]; 4] = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
    for y in 0..CHUNK_HEIGHT {
        let yi: i32 = y as i32;
        for lz in 0..CHUNK_SIZE {
            let lzi: i32 = lz as i32;
            for lx in 0..CHUNK_SIZE {
                let block: BlockId = chunk.get_block(lx, y, lz);
                if block.is_air() {
                    continue;
                }
                let lxi: i32 = lx as i32;
                let is_liquid: bool = block.is_liquid();
                let top_h: f32 = if is_liquid {
                    let above: BlockId = snap.get_local_block(lxi, yi + 1, lzi);
                    if above == block {
                        1.0
                    } else {
                        fluid_surface_height(chunk.get_fluid_level(lx, y, lz))
                    }
                } else {
                    1.0
                };
                for (dir, face, nrm, tan, corners, ao_u, ao_v) in face_defs {
                    let nx: i32 = lxi + dir[0];
                    let ny: i32 = yi + dir[1];
                    let nz: i32 = lzi + dir[2];
                    let nb: BlockId = snap.get_local_block(nx, ny, nz);
                    if !should_emit_voxel_face(block, nb, dir[1]) {
                        continue;
                    }
                    let mat: MaterialId = MaterialId::from_block_face(block, face);
                    let verts: &mut Vec<QuantizedVertex3D> = &mut mat_verts[mat.index()];
                    let inds: &mut Vec<u32> = &mut mat_inds[mat.index()];
                    let base: u32 = verts.len() as u32;
                    let enc_n: [i16; 2] = encode_octahedral_i16(nrm);
                    let enc_t: [i16; 2] = encode_octahedral_i16(tan);
                    let dir_shade: f32 = if dir[1] > 0 {
                        1.0
                    } else if dir[1] < 0 {
                        0.72
                    } else if dir[0] != 0 {
                        0.88
                    } else {
                        0.93
                    };
                    let light: [f32; 3] = if block.is_emissive() {
                        [1.0, 1.0, 1.0]
                    } else {
                        snap.sample_light_rgb(nx, ny, nz)
                    };
                    let mut ao_vals: [f32; 4] = [1.0; 4];
                    for i in 0..4_usize {
                        let c: [f32; 3] = corners[i];
                        let py: f32 = if is_liquid && c[1] > 0.5 {
                            sample_fluid_corner_height(
                                snap,
                                block,
                                [lxi, yi, lzi],
                                [c[0], c[2]],
                                top_h,
                            )
                        } else {
                            c[1] * top_h
                        };
                        let ao: f32 = if block.is_emissive() || mat.is_translucent() {
                            1.0
                        } else {
                            compute_vertex_ao(snap, [nx, ny, nz], ao_u[i], ao_v[i])
                        };
                        ao_vals[i] = ao;
                        let r: u8 =
                            ((light[0] * dir_shade * ao).clamp(0.0, 1.0) * 255.0).round() as u8;
                        let g: u8 =
                            ((light[1] * dir_shade * ao).clamp(0.0, 1.0) * 255.0).round() as u8;
                        let b: u8 =
                            ((light[2] * dir_shade * ao).clamp(0.0, 1.0) * 255.0).round() as u8;
                        let pos: [f32; 3] = [lx as f32 + c[0], y as f32 + py, lz as f32 + c[2]];
                        verts.push(QuantizedVertex3D::new(
                            quantize_chunk_local(pos),
                            0,
                            enc_n,
                            enc_t,
                            [f32_to_f16(uvs[i][0]), f32_to_f16(uvs[i][1])],
                            [r, g, b, 255],
                        ));
                    }
                    if ao_vals[0] + ao_vals[2] < ao_vals[1] + ao_vals[3] {
                        inds.extend_from_slice(&[
                            base + 1,
                            base + 2,
                            base + 3,
                            base + 1,
                            base + 3,
                            base,
                        ]);
                    } else {
                        inds.extend_from_slice(&[
                            base,
                            base + 1,
                            base + 2,
                            base,
                            base + 2,
                            base + 3,
                        ]);
                    }
                }
            }
        }
    }
    let mut slices: Vec<ChunkMaterialSlice> = Vec::new();
    let mut total_triangles: usize = 0;
    for (idx, (verts, inds)) in mat_verts.into_iter().zip(mat_inds).enumerate() {
        if inds.is_empty() {
            continue;
        }
        let mat: MaterialId = ALL_MATERIALS[idx];
        total_triangles += inds.len() / 3;
        slices.push(ChunkMaterialSlice::new(
            mat,
            mat.is_translucent(),
            verts,
            inds,
        ));
    }
    ChunkMesh::new(coord, snap.get_revision(), slices, total_triangles)
}

/// Determines whether a voxel face between `block` and neighbor `neighbor` should be emitted.
///
/// # Arguments
/// - `BlockId` - Current voxel block.
/// - `BlockId` - Adjacent neighbor voxel block.
/// - `i32` - Vertical component of the face normal (`1`, `0`, or `-1`).
///
/// # Returns
/// - `bool` - `true` when the face is visible and should be meshed.
fn should_emit_voxel_face(block: BlockId, neighbor: BlockId, dir_y: i32) -> bool {
    if block.is_opaque() {
        !neighbor.is_opaque()
    } else if block.is_liquid() {
        if neighbor == block {
            false
        } else if dir_y > 0 {
            true
        } else {
            !neighbor.is_opaque()
        }
    } else {
        neighbor != block && !neighbor.is_opaque()
    }
}

/// Computes smooth sloped liquid top-corner height in `[0.12, 1.0]` by averaging neighboring fluid columns.
///
/// # Arguments
/// - `&LightSnapshot` - 3x3 chunk neighborhood snapshot.
/// - `BlockId` - Liquid block variant.
/// - `[i32; 3]` - Local voxel coordinates `[lx, y, lz]`.
/// - `[f32; 2]` - Local corner offsets `[cx, cz]` (`0.0` or `1.0`).
/// - `f32` - Base top height of this liquid cell.
///
/// # Returns
/// - `f32` - Averaged corner height within the voxel.
fn sample_fluid_corner_height(
    snap: &LightSnapshot,
    liquid: BlockId,
    pos: [i32; 3],
    corner: [f32; 2],
    base_h: f32,
) -> f32 {
    if base_h >= 0.99 {
        return 1.0;
    }
    let [lx, y, lz]: [i32; 3] = pos;
    let sx: i32 = if corner[0] > 0.5 { 1 } else { -1 };
    let sz: i32 = if corner[1] > 0.5 { 1 } else { -1 };
    let mut sum: f32 = base_h;
    let mut count: f32 = 1.0;
    for (dx, dz) in [(sx, 0), (0, sz), (sx, sz)] {
        let nb: BlockId = snap.get_local_block(lx + dx, y, lz + dz);
        if nb == liquid {
            let above: BlockId = snap.get_local_block(lx + dx, y + 1, lz + dz);
            if above == liquid {
                return 1.0;
            }
            let nh: f32 = fluid_surface_height(snap.get_local_fluid_level(lx + dx, y, lz + dz));
            sum += nh;
            count += 1.0;
        } else if nb.is_air() {
            count += 0.35;
        }
    }
    (sum / count).clamp(0.12, 0.96)
}

/// Computes classic 4-level Minecraft voxel ambient occlusion for one face corner.
///
/// # Arguments
/// - `&LightSnapshot` - 3x3 chunk neighborhood snapshot.
/// - `[i32; 3]` - Neighbor voxel coordinate in front of the face.
/// - `[i32; 3]` - First tangent offset along the face plane.
/// - `[i32; 3]` - Second tangent offset along the face plane.
///
/// # Returns
/// - `f32` - Ambient occlusion multiplier in `[0.54, 1.0]`.
fn compute_vertex_ao(
    snap: &LightSnapshot,
    front: [i32; 3],
    u_off: [i32; 3],
    v_off: [i32; 3],
) -> f32 {
    let s1: bool = snap
        .get_local_block(
            front[0] + u_off[0],
            front[1] + u_off[1],
            front[2] + u_off[2],
        )
        .is_opaque();
    let s2: bool = snap
        .get_local_block(
            front[0] + v_off[0],
            front[1] + v_off[1],
            front[2] + v_off[2],
        )
        .is_opaque();
    let c: bool = snap
        .get_local_block(
            front[0] + u_off[0] + v_off[0],
            front[1] + u_off[1] + v_off[1],
            front[2] + u_off[2] + v_off[2],
        )
        .is_opaque();
    let occ: u8 = if s1 && s2 {
        3
    } else {
        (s1 as u8) + (s2 as u8) + (c as u8)
    };
    match occ {
        0 => 1.0,
        1 => 0.85,
        2 => 0.70,
        _ => 0.54,
    }
}

/// Quantizes a chunk-local 3D position into normalized 16-bit unsigned coordinates.
///
/// # Arguments
/// - `[f32; 3]` - Chunk-local position in block units.
///
/// # Returns
/// - `[u16; 3]` - Quantized position components.
fn quantize_chunk_local(p: [f32; 3]) -> [u16; 3] {
    let qx: u16 = ((p[0] / CHUNK_SIZE as f32).clamp(0.0, 1.0) * 65535.0).round() as u16;
    let qy: u16 = ((p[1] / CHUNK_HEIGHT as f32).clamp(0.0, 1.0) * 65535.0).round() as u16;
    let qz: u16 = ((p[2] / CHUNK_SIZE as f32).clamp(0.0, 1.0) * 65535.0).round() as u16;
    [qx, qy, qz]
}

/// Encodes a unit 3D direction vector using octahedral signed 16-bit compression.
///
/// # Arguments
/// - `[f32; 3]` - Direction vector to normalize and encode.
///
/// # Returns
/// - `[i16; 2]` - Octahedral encoded XY components.
pub(crate) fn encode_octahedral_i16(v: [f32; 3]) -> [i16; 2] {
    let len: f32 = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    let n: [f32; 3] = if len > 1e-6 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        [0.0, 1.0, 0.0]
    };
    let denom: f32 = n[0].abs() + n[1].abs() + n[2].abs();
    let mut ox: f32 = if denom > 1e-6 { n[0] / denom } else { 0.0 };
    let mut oy: f32 = if denom > 1e-6 { n[1] / denom } else { 0.0 };
    if n[2] < 0.0 {
        let sx: f32 = if ox >= 0.0 { 1.0 } else { -1.0 };
        let sy: f32 = if oy >= 0.0 { 1.0 } else { -1.0 };
        let nx: f32 = (1.0 - oy.abs()) * sx;
        let ny: f32 = (1.0 - ox.abs()) * sy;
        ox = nx;
        oy = ny;
    }
    [
        (ox.clamp(-1.0, 1.0) * 32767.0).round() as i16,
        (oy.clamp(-1.0, 1.0) * 32767.0).round() as i16,
    ]
}

/// Converts a 32-bit float into an IEEE 754 binary16 half-float bit pattern.
///
/// # Arguments
/// - `f32` - Single-precision floating-point value.
///
/// # Returns
/// - `u16` - Half-precision IEEE 754 bit representation.
pub(crate) fn f32_to_f16(val: f32) -> u16 {
    let bits: u32 = val.to_bits();
    let sign: u16 = ((bits >> 16) & 0x8000) as u16;
    let exp: i32 = ((bits >> 23) & 0xFF) as i32;
    let frac: u32 = bits & 0x007F_FFFF;
    if exp == 255 {
        let qnan: u16 = if frac != 0 { 0x0200 } else { 0 };
        let inf_bits: u16 = sign | 0x7C00;
        return inf_bits | qnan;
    }
    let new_exp: i32 = exp - 127 + 15;
    if new_exp >= 31 {
        return sign | 0x7C00;
    }
    if new_exp <= 0 {
        if new_exp < -10 {
            return sign;
        }
        let mant: u32 = (frac | 0x0080_0000) >> (14 - new_exp);
        return sign | (mant as u16);
    }
    sign | ((new_exp as u16) << 10) | ((frac >> 13) as u16)
}
