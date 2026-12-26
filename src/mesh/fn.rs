use super::*;

/// Builds a full-detail voxel mesh for a chunk.
///
/// # Arguments
///
/// - `ChunkCoord` - World-space chunk coordinate.
/// - `&LightSnapshot` - Thread-safe 3x3 chunk neighborhood snapshot.
///
/// # Returns
///
/// - `ChunkMesh` - Full-detail opaque and translucent voxel mesh slices.
pub(crate) fn build_chunk_mesh(coord: ChunkCoord, snap: &LightSnapshot) -> ChunkMesh {
    build_chunk_mesh_with_lod(coord, snap, 0)
}

/// Dispatches full-detail and reduced-detail chunk mesh builds from a camera-selected LOD.
///
/// # Arguments
///
/// - `ChunkCoord` - World-space chunk coordinate.
/// - `&LightSnapshot` - Thread-safe 3x3 chunk neighborhood snapshot.
/// - `u8` - Detail level selected for the chunk.
///
/// # Returns
///
/// - `ChunkMesh` - Mesh built at the requested LOD.
pub(crate) fn build_chunk_mesh_for_lod(
    coord: ChunkCoord,
    snap: &LightSnapshot,
    lod_level: u8,
) -> ChunkMesh {
    if lod_level == 0 {
        build_chunk_mesh(coord, snap)
    } else {
        build_chunk_mesh_with_lod(coord, snap, lod_level)
    }
}

/// Builds a chunk mesh at the requested distance-dependent level of detail.
///
/// # Arguments
///
/// - `ChunkCoord` - World-space chunk coordinate.
/// - `&LightSnapshot` - Thread-safe 3x3 chunk neighborhood snapshot.
/// - `u8` - LOD level (`0` full detail, `1` medium, `2` far).
///
/// # Returns
///
/// - `ChunkMesh` - Chunk mesh with the requested detail level.
pub(crate) fn build_chunk_mesh_with_lod(
    coord: ChunkCoord,
    snap: &LightSnapshot,
    lod_level: u8,
) -> ChunkMesh {
    if lod_level == 0 {
        build_chunk_mesh_full(coord, snap)
    } else {
        build_coarse_chunk_mesh(coord, snap, lod_level.min(2))
    }
}

/// Returns the six axis-aligned voxel face definitions used by full and coarse meshers.
///
/// # Returns
///
/// - `[VoxelFaceDef; 6]` - Oriented face geometry, texture basis, and ambient-occlusion axes.
fn voxel_face_definitions() -> [VoxelFaceDef; 6] {
    [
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
    ]
}

/// Returns the subtle natural biome color multiplier for grass and leaf materials.
///
/// # Arguments
///
/// - `MaterialId` - Material slot of the emitted voxel surface.
/// - `BiomeId` - Biome classification of the voxel column.
///
/// # Returns
///
/// - `[f32; 3]` - Per-channel linear tint multiplier (`[1.0, 1.0, 1.0]` for untinted blocks).
fn biome_tint_for_material(mat: MaterialId, biome: BiomeId) -> [f32; 3] {
    match mat {
        MaterialId::GrassTop
        | MaterialId::GrassSide
        | MaterialId::TallGrass
        | MaterialId::AetherGrassTop
        | MaterialId::AetherGrassSide => biome.grass_tint(),
        MaterialId::OakLeaves
        | MaterialId::BirchLeaves
        | MaterialId::SpruceLeaves
        | MaterialId::GoldenOakLeaves
        | MaterialId::SkyrootLeaves => biome.foliage_tint(),
        _ => [1.0, 1.0, 1.0],
    }
}

/// Returns whether `block` uses dedicated non-full custom voxel geometry rather than a full unit cube.
///
/// # Arguments
///
/// - `BlockId` - Voxel block variant to classify.
///
/// # Returns
///
/// - `bool` - `true` when emitted by a custom sub-voxel mesher.
fn is_custom_non_full_block(block: BlockId) -> bool {
    matches!(
        block,
        BlockId::Torch
            | BlockId::SoulTorch
            | BlockId::NetherPortal
            | BlockId::HeavenPortal
            | BlockId::EndPortal
            | BlockId::EndRod
            | BlockId::EndCrystal
            | BlockId::DragonEgg
            | BlockId::BrewingStand
            | BlockId::EnchantingTable
            | BlockId::Anvil
            | BlockId::Rail
            | BlockId::ChorusPlant
            | BlockId::ChorusFlower
    )
}

/// Builds a full-detail greedy voxel mesh with smooth 4-voxel vertex lighting, biome tinting, flora, and torches.
///
/// # Arguments
///
/// - `ChunkCoord` - World-space chunk coordinate.
/// - `&LightSnapshot` - Thread-safe 3x3 chunk neighborhood snapshot.
///
/// # Returns
///
/// - `ChunkMesh` - Full-detail PBR chunk mesh.
fn build_chunk_mesh_full(coord: ChunkCoord, snap: &LightSnapshot) -> ChunkMesh {
    let mut mat_verts: Vec<Vec<QuantizedVertex3D>> =
        (0..MATERIAL_COUNT).map(|_: usize| Vec::new()).collect();
    let mut mat_inds: Vec<Vec<u32>> = (0..MATERIAL_COUNT).map(|_: usize| Vec::new()).collect();
    let mut greedy_faces: HashMap<(u8, u8, u8, u8), GreedyFaceCell> = HashMap::new();
    let Some(chunk) = snap.center() else {
        return ChunkMesh::new(coord, snap.get_revision(), Vec::new(), 0, 0);
    };
    let face_defs: [VoxelFaceDef; 6] = voxel_face_definitions();
    let uvs: [[f32; 2]; 4] = uvs();
    for y in 0..CHUNK_HEIGHT {
        let yi: i32 = y as i32;
        for lz in 0..CHUNK_SIZE {
            let lzi: i32 = lz as i32;
            for lx in 0..CHUNK_SIZE {
                let block: BlockId = chunk.get_block(lx, y, lz);
                if block.is_air() {
                    continue;
                }
                let biome: BiomeId = chunk.biome_at(lx, lz);
                if block.is_flora() {
                    emit_flora_cross_quads(
                        snap,
                        [lx, y, lz],
                        block,
                        biome,
                        &mut mat_verts,
                        &mut mat_inds,
                    );
                    continue;
                }
                if is_custom_non_full_block(block) {
                    emit_custom_block_mesh(snap, [lx, y, lz], block, &mut mat_verts, &mut mat_inds);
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
                for (face_index, (dir, face, nrm, tan, corners, ao_u, ao_v)) in
                    face_defs.into_iter().enumerate()
                {
                    let nx: i32 = lxi + dir[0];
                    let ny: i32 = yi + dir[1];
                    let nz: i32 = lzi + dir[2];
                    let nb: BlockId = snap.get_local_block(nx, ny, nz);
                    if !should_emit_voxel_face(block, nb, dir[1]) {
                        continue;
                    }
                    let mat: MaterialId = MaterialId::from_block_face(block, face);
                    let tint: [f32; 3] = biome_tint_for_material(mat, biome);
                    let verts: &mut Vec<QuantizedVertex3D> = &mut mat_verts[mat.index()];
                    let inds: &mut Vec<u32> = &mut mat_inds[mat.index()];
                    let base: u32 = verts.len() as u32;
                    let enc_n: [i16; 2] = encode_octahedral_i16(nrm);
                    let enc_t: [i16; 2] = encode_octahedral_i16(tan);
                    let dir_shade: f32 = if dir[1] > 0 {
                        1.0
                    } else if dir[1] < 0 {
                        0.82
                    } else if dir[0] != 0 {
                        0.92
                    } else {
                        0.96
                    };
                    let mut ao_vals: [f32; 4] = [1.0; 4];
                    let mut lum_vals: [f32; 4] = [1.0; 4];
                    let mut face_rgb: [[u8; 3]; 4] = [[0; 3]; 4];
                    let mut face_positions: [[f32; 3]; 4] = [[0.0; 3]; 4];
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
                        let (ao, light): (f32, [f32; 3]) = if block.is_emissive() {
                            (1.0, [1.0, 1.0, 1.0])
                        } else {
                            let (raw_ao, smooth_rgb): (f32, [f32; 3]) =
                                sample_smooth_corner_ao_and_light(
                                    snap,
                                    [nx, ny, nz],
                                    ao_u[i],
                                    ao_v[i],
                                );
                            let eff_ao: f32 = if mat.is_translucent() { 1.0 } else { raw_ao };
                            (eff_ao, smooth_rgb)
                        };
                        ao_vals[i] = ao;
                        let r: f32 = (light[0] * dir_shade * ao * tint[0]).clamp(0.0, 1.0);
                        let g: f32 = (light[1] * dir_shade * ao * tint[1]).clamp(0.0, 1.0);
                        let b: f32 = (light[2] * dir_shade * ao * tint[2]).clamp(0.0, 1.0);
                        lum_vals[i] = r + g + b;
                        face_rgb[i] = [
                            (r * 255.0).round() as u8,
                            (g * 255.0).round() as u8,
                            (b * 255.0).round() as u8,
                        ];
                        face_positions[i] = [lx as f32 + c[0], y as f32 + py, lz as f32 + c[2]];
                    }
                    let color: [u8; 3] = face_rgb[0];
                    if block.is_opaque()
                        && !is_liquid
                        && !mat.is_translucent()
                        && face_rgb.iter().all(|value: &[u8; 3]| *value == color)
                    {
                        let (plane, u, v): (i32, i32, i32) = match face_index {
                            0 => (yi + 1, lxi, lzi),
                            1 => (yi, lxi, lzi),
                            2 => (lxi + 1, lzi, yi),
                            3 => (lxi, lzi, yi),
                            4 => (lzi + 1, lxi, yi),
                            _ => (lzi, lxi, yi),
                        };
                        greedy_faces.insert(
                            (face_index as u8, plane as u8, u as u8, v as u8),
                            GreedyFaceCell {
                                material_index: mat.index(),
                                color,
                            },
                        );
                        continue;
                    }
                    for i in 0..4_usize {
                        verts.push(QuantizedVertex3D::new(
                            quantize_chunk_local(face_positions[i]),
                            0,
                            enc_n,
                            enc_t,
                            [f32_to_f16(uvs[i][0]), f32_to_f16(uvs[i][1])],
                            [face_rgb[i][0], face_rgb[i][1], face_rgb[i][2], 255],
                        ));
                    }
                    let ao_diag_a: f32 = ao_vals[0] + ao_vals[2];
                    let ao_diag_b: f32 = ao_vals[1] + ao_vals[3];
                    let flip_quad: bool = ao_diag_a < ao_diag_b
                        || ((ao_diag_a - ao_diag_b).abs() < 1e-4
                            && lum_vals[0] + lum_vals[2] < lum_vals[1] + lum_vals[3]);
                    if flip_quad {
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
    {
        let mut builder: GreedyMeshBuilder<'_> = GreedyMeshBuilder {
            snap,
            face_defs,
            mat_verts: &mut mat_verts,
            mat_inds: &mut mat_inds,
        };
        emit_greedy_faces(&mut builder, &mut greedy_faces);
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
    ChunkMesh::new(coord, snap.get_revision(), slices, total_triangles, 0)
}

/// Emits crossed X-shaped double-sided alpha-masked quads for meadow grass and wildflower flora.
///
/// # Arguments
///
/// - `&LightSnapshot` - 3x3 chunk neighborhood snapshot for voxel light sampling.
/// - `[usize; 3]` - Local voxel coordinates `[lx, y, lz]`.
/// - `BlockId` - Flora block type (`TallGrass`, `Poppy`, or `Dandelion`).
/// - `BiomeId` - Column biome for subtle natural grass tinting.
/// - `&mut [Vec<QuantizedVertex3D>]` - Per-material vertex buffers.
/// - `&mut [Vec<u32>]` - Per-material index buffers.
fn emit_flora_cross_quads(
    snap: &LightSnapshot,
    pos: [usize; 3],
    block: BlockId,
    biome: BiomeId,
    mat_verts: &mut [Vec<QuantizedVertex3D>],
    mat_inds: &mut [Vec<u32>],
) {
    let mat: MaterialId = MaterialId::from_block_face(block, BlockFace::North);
    let tint: [f32; 3] = biome_tint_for_material(mat, biome);
    let light: [f32; 3] = snap.sample_light_rgb(pos[0] as i32, pos[1] as i32, pos[2] as i32);
    let top_col: [u8; 4] = [
        ((light[0] * tint[0]).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((light[1] * tint[1]).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((light[2] * tint[2]).clamp(0.0, 1.0) * 255.0).round() as u8,
        255,
    ];
    let bot_col: [u8; 4] = [
        ((light[0] * tint[0] * 0.88).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((light[1] * tint[1] * 0.88).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((light[2] * tint[2] * 0.88).clamp(0.0, 1.0) * 255.0).round() as u8,
        255,
    ];
    let x0: f32 = pos[0] as f32 + 0.15;
    let x1: f32 = pos[0] as f32 + 0.85;
    let y0: f32 = pos[1] as f32;
    let y1: f32 = pos[1] as f32 + 0.88;
    let z0: f32 = pos[2] as f32 + 0.15;
    let z1: f32 = pos[2] as f32 + 0.85;
    let enc_n: [i16; 2] = encode_octahedral_i16([0.0, 1.0, 0.0]);
    let enc_t1: [i16; 2] = encode_octahedral_i16([1.0, 0.0, 1.0]);
    let enc_t2: [i16; 2] = encode_octahedral_i16([1.0, 0.0, -1.0]);
    let verts: &mut Vec<QuantizedVertex3D> = &mut mat_verts[mat.index()];
    let inds: &mut Vec<u32> = &mut mat_inds[mat.index()];
    let planes: [([[f32; 3]; 4], [i16; 2]); 2] = [
        (
            [[x0, y1, z0], [x0, y0, z0], [x1, y0, z1], [x1, y1, z1]],
            enc_t1,
        ),
        (
            [[x0, y1, z1], [x0, y0, z1], [x1, y0, z0], [x1, y1, z0]],
            enc_t2,
        ),
    ];
    let uv_quad: [[f32; 2]; 4] = uvs();
    let vcols: [[u8; 4]; 4] = [top_col, bot_col, bot_col, top_col];
    for (quad, enc_t) in planes {
        let base_front: u32 = verts.len() as u32;
        for i in 0..4_usize {
            verts.push(QuantizedVertex3D::new(
                quantize_chunk_local(quad[i]),
                0,
                enc_n,
                enc_t,
                [f32_to_f16(uv_quad[i][0]), f32_to_f16(uv_quad[i][1])],
                vcols[i],
            ));
        }
        inds.extend_from_slice(&[
            base_front,
            base_front + 1,
            base_front + 2,
            base_front,
            base_front + 2,
            base_front + 3,
            base_front,
            base_front + 2,
            base_front + 1,
            base_front,
            base_front + 3,
            base_front + 2,
        ]);
    }
}

/// Dispatches custom non-full block emitters for portals, torches, rods, crystals, stations, rails, and chorus.
///
/// # Arguments
///
/// - `&LightSnapshot` - 3x3 chunk neighborhood snapshot for neighbor checks and lighting.
/// - `[usize; 3]` - Local voxel coordinates `[lx, y, lz]`.
/// - `BlockId` - Custom non-full block variant to emit.
/// - `&mut [Vec<QuantizedVertex3D>]` - Per-material vertex buffers.
/// - `&mut [Vec<u32>]` - Per-material index buffers.
fn emit_custom_block_mesh(
    snap: &LightSnapshot,
    pos: [usize; 3],
    block: BlockId,
    mat_verts: &mut [Vec<QuantizedVertex3D>],
    mat_inds: &mut [Vec<u32>],
) {
    match block {
        BlockId::Torch => emit_torch_post(pos, block, [255, 248, 232, 255], mat_verts, mat_inds),
        BlockId::SoulTorch => {
            emit_torch_post(pos, block, [215, 250, 255, 255], mat_verts, mat_inds);
        }
        BlockId::NetherPortal | BlockId::HeavenPortal => {
            emit_vertical_portal_pane(snap, pos, block, mat_verts, mat_inds);
        }
        BlockId::EndPortal => {
            let mat: MaterialId = MaterialId::from_block_face(block, BlockFace::Top);
            emit_subvoxel_box(
                pos,
                [0.0, 0.68, 0.0],
                [1.0, 0.82, 1.0],
                [235, 220, 255, 255],
                mat,
                mat_verts,
                mat_inds,
            );
        }
        BlockId::EndRod => {
            let mat: MaterialId = MaterialId::from_block_face(block, BlockFace::North);
            emit_subvoxel_box(
                pos,
                [0.36, 0.0, 0.36],
                [0.64, 0.12, 0.64],
                [238, 232, 246, 255],
                mat,
                mat_verts,
                mat_inds,
            );
            emit_subvoxel_box(
                pos,
                [0.43, 0.12, 0.43],
                [0.57, 1.0, 0.57],
                [255, 252, 255, 255],
                mat,
                mat_verts,
                mat_inds,
            );
        }
        BlockId::EndCrystal => {
            let mat: MaterialId = MaterialId::from_block_face(block, BlockFace::North);
            emit_subvoxel_box(
                pos,
                [0.26, 0.30, 0.26],
                [0.74, 0.78, 0.74],
                [255, 225, 255, 255],
                mat,
                mat_verts,
                mat_inds,
            );
            emit_subvoxel_box(
                pos,
                [0.18, 0.42, 0.36],
                [0.82, 0.66, 0.64],
                [255, 245, 255, 255],
                mat,
                mat_verts,
                mat_inds,
            );
            emit_subvoxel_box(
                pos,
                [0.36, 0.22, 0.18],
                [0.64, 0.86, 0.82],
                [245, 215, 255, 255],
                mat,
                mat_verts,
                mat_inds,
            );
        }
        BlockId::DragonEgg => {
            let mat: MaterialId = MaterialId::from_block_face(block, BlockFace::North);
            let col: [u8; 4] = sample_voxel_lit_rgba(snap, pos, true);
            emit_subvoxel_box(
                pos,
                [0.18, 0.0, 0.18],
                [0.82, 0.28, 0.82],
                col,
                mat,
                mat_verts,
                mat_inds,
            );
            emit_subvoxel_box(
                pos,
                [0.12, 0.28, 0.12],
                [0.88, 0.56, 0.88],
                col,
                mat,
                mat_verts,
                mat_inds,
            );
            emit_subvoxel_box(
                pos,
                [0.22, 0.56, 0.22],
                [0.78, 0.80, 0.78],
                col,
                mat,
                mat_verts,
                mat_inds,
            );
            emit_subvoxel_box(
                pos,
                [0.34, 0.80, 0.34],
                [0.66, 0.96, 0.66],
                col,
                mat,
                mat_verts,
                mat_inds,
            );
        }
        BlockId::BrewingStand => {
            let mat: MaterialId = MaterialId::from_block_face(block, BlockFace::North);
            let col: [u8; 4] = sample_voxel_lit_rgba(snap, pos, true);
            emit_subvoxel_box(
                pos,
                [0.08, 0.0, 0.08],
                [0.92, 0.14, 0.92],
                col,
                mat,
                mat_verts,
                mat_inds,
            );
            emit_subvoxel_box(
                pos,
                [0.42, 0.14, 0.42],
                [0.58, 0.88, 0.58],
                col,
                mat,
                mat_verts,
                mat_inds,
            );
            emit_subvoxel_box(
                pos,
                [0.14, 0.22, 0.40],
                [0.42, 0.54, 0.60],
                col,
                mat,
                mat_verts,
                mat_inds,
            );
            emit_subvoxel_box(
                pos,
                [0.58, 0.22, 0.22],
                [0.84, 0.54, 0.44],
                col,
                mat,
                mat_verts,
                mat_inds,
            );
            emit_subvoxel_box(
                pos,
                [0.58, 0.22, 0.56],
                [0.84, 0.54, 0.78],
                col,
                mat,
                mat_verts,
                mat_inds,
            );
        }
        BlockId::EnchantingTable => {
            let mat_top: MaterialId = MaterialId::from_block_face(block, BlockFace::Top);
            let col: [u8; 4] = sample_voxel_lit_rgba(snap, pos, true);
            emit_subvoxel_box(
                pos,
                [0.0, 0.0, 0.0],
                [1.0, 0.75, 1.0],
                col,
                mat_top,
                mat_verts,
                mat_inds,
            );
            emit_subvoxel_box(
                pos,
                [0.30, 0.78, 0.34],
                [0.70, 0.90, 0.66],
                col,
                mat_top,
                mat_verts,
                mat_inds,
            );
        }
        BlockId::Anvil => {
            let mat: MaterialId = MaterialId::from_block_face(block, BlockFace::North);
            let col: [u8; 4] = sample_voxel_lit_rgba(snap, pos, false);
            emit_subvoxel_box(
                pos,
                [0.12, 0.0, 0.12],
                [0.88, 0.25, 0.88],
                col,
                mat,
                mat_verts,
                mat_inds,
            );
            emit_subvoxel_box(
                pos,
                [0.25, 0.25, 0.30],
                [0.75, 0.62, 0.70],
                col,
                mat,
                mat_verts,
                mat_inds,
            );
            emit_subvoxel_box(
                pos,
                [0.06, 0.62, 0.18],
                [0.94, 1.0, 0.82],
                col,
                mat,
                mat_verts,
                mat_inds,
            );
        }
        BlockId::Rail => {
            let mat: MaterialId = MaterialId::from_block_face(block, BlockFace::Top);
            let col: [u8; 4] = sample_voxel_lit_rgba(snap, pos, false);
            emit_subvoxel_box(
                pos,
                [0.0, 0.02, 0.0],
                [1.0, 0.06, 1.0],
                col,
                mat,
                mat_verts,
                mat_inds,
            );
        }
        BlockId::ChorusPlant => {
            let mat: MaterialId = MaterialId::from_block_face(block, BlockFace::North);
            let col: [u8; 4] = sample_voxel_lit_rgba(snap, pos, false);
            emit_subvoxel_box(
                pos,
                [0.22, 0.0, 0.22],
                [0.78, 1.0, 0.78],
                col,
                mat,
                mat_verts,
                mat_inds,
            );
            let x: i32 = pos[0] as i32;
            let y: i32 = pos[1] as i32;
            let z: i32 = pos[2] as i32;
            if matches!(
                snap.get_local_block(x + 1, y, z),
                BlockId::ChorusPlant | BlockId::ChorusFlower
            ) {
                emit_subvoxel_box(
                    pos,
                    [0.78, 0.22, 0.26],
                    [1.0, 0.78, 0.74],
                    col,
                    mat,
                    mat_verts,
                    mat_inds,
                );
            }
            if matches!(
                snap.get_local_block(x - 1, y, z),
                BlockId::ChorusPlant | BlockId::ChorusFlower
            ) {
                emit_subvoxel_box(
                    pos,
                    [0.0, 0.22, 0.26],
                    [0.22, 0.78, 0.74],
                    col,
                    mat,
                    mat_verts,
                    mat_inds,
                );
            }
            if matches!(
                snap.get_local_block(x, y, z + 1),
                BlockId::ChorusPlant | BlockId::ChorusFlower
            ) {
                emit_subvoxel_box(
                    pos,
                    [0.26, 0.22, 0.78],
                    [0.74, 0.78, 1.0],
                    col,
                    mat,
                    mat_verts,
                    mat_inds,
                );
            }
            if matches!(
                snap.get_local_block(x, y, z - 1),
                BlockId::ChorusPlant | BlockId::ChorusFlower
            ) {
                emit_subvoxel_box(
                    pos,
                    [0.26, 0.22, 0.0],
                    [0.74, 0.78, 0.22],
                    col,
                    mat,
                    mat_verts,
                    mat_inds,
                );
            }
        }
        BlockId::ChorusFlower => {
            let mat: MaterialId = MaterialId::from_block_face(block, BlockFace::North);
            let col: [u8; 4] = sample_voxel_lit_rgba(snap, pos, true);
            emit_subvoxel_box(
                pos,
                [0.18, 0.10, 0.18],
                [0.82, 0.90, 0.82],
                col,
                mat,
                mat_verts,
                mat_inds,
            );
        }
        _ => {}
    }
}

/// Samples a lit RGBA8 vertex color for a custom sub-voxel block at `pos`.
///
/// # Arguments
///
/// - `&LightSnapshot` - 3x3 chunk neighborhood snapshot.
/// - `[usize; 3]` - Local voxel coordinates `[lx, y, lz]`.
/// - `bool` - When `true`, boosts minimum luminance for softly glowing blocks.
///
/// # Returns
///
/// - `[u8; 4]` - Quantized linear RGBA8 vertex tint.
fn sample_voxel_lit_rgba(snap: &LightSnapshot, pos: [usize; 3], soft_emissive: bool) -> [u8; 4] {
    if soft_emissive {
        return [248, 244, 255, 255];
    }
    let light: [f32; 3] = snap.sample_light_rgb(pos[0] as i32, pos[1] as i32, pos[2] as i32);
    [
        (light[0].clamp(0.0, 1.0) * 255.0).round() as u8,
        (light[1].clamp(0.0, 1.0) * 255.0).round() as u8,
        (light[2].clamp(0.0, 1.0) * 255.0).round() as u8,
        255,
    ]
}

/// Emits a glowing translucent vertical portal pane aligned to its surrounding Obsidian or Glowstone frame.
///
/// # Arguments
///
/// - `&LightSnapshot` - 3x3 chunk neighborhood snapshot used to infer portal plane orientation.
/// - `[usize; 3]` - Local voxel coordinates `[lx, y, lz]`.
/// - `BlockId` - Portal block variant (`NetherPortal` or `HeavenPortal`).
/// - `&mut [Vec<QuantizedVertex3D>]` - Per-material vertex buffers.
/// - `&mut [Vec<u32>]` - Per-material index buffers.
fn emit_vertical_portal_pane(
    snap: &LightSnapshot,
    pos: [usize; 3],
    block: BlockId,
    mat_verts: &mut [Vec<QuantizedVertex3D>],
    mat_inds: &mut [Vec<u32>],
) {
    let x: i32 = pos[0] as i32;
    let y: i32 = pos[1] as i32;
    let z: i32 = pos[2] as i32;
    let frame: BlockId = if block == BlockId::NetherPortal {
        BlockId::Obsidian
    } else {
        BlockId::Glowstone
    };
    let align_x: bool = snap.get_local_block(x - 1, y, z) == block
        || snap.get_local_block(x + 1, y, z) == block
        || snap.get_local_block(x - 1, y, z) == frame
        || snap.get_local_block(x + 1, y, z) == frame;
    let (min_b, max_b): ([f32; 3], [f32; 3]) = if align_x {
        ([0.0, 0.0, 0.38], [1.0, 1.0, 0.62])
    } else {
        ([0.38, 0.0, 0.0], [0.62, 1.0, 1.0])
    };
    let col: [u8; 4] = if block == BlockId::NetherPortal {
        [255, 215, 255, 255]
    } else {
        [220, 252, 255, 255]
    };
    let mat: MaterialId = MaterialId::from_block_face(block, BlockFace::North);
    emit_subvoxel_box(pos, min_b, max_b, col, mat, mat_verts, mat_inds);
}

/// Emits a six-face axis-aligned sub-voxel box inside voxel `pos` into the target material slice.
///
/// # Arguments
///
/// - `[usize; 3]` - Local voxel coordinates `[lx, y, lz]`.
/// - `[f32; 3]` - Box minimum corner offsets in `[0.0, 1.0]`.
/// - `[f32; 3]` - Box maximum corner offsets in `[0.0, 1.0]`.
/// - `[u8; 4]` - Base RGBA8 vertex color before directional face shading.
/// - `MaterialId` - Target PBR material slot.
/// - `&mut [Vec<QuantizedVertex3D>]` - Per-material vertex buffers.
/// - `&mut [Vec<u32>]` - Per-material index buffers.
fn emit_subvoxel_box(
    pos: [usize; 3],
    bounds_min: [f32; 3],
    bounds_max: [f32; 3],
    color: [u8; 4],
    mat: MaterialId,
    mat_verts: &mut [Vec<QuantizedVertex3D>],
    mat_inds: &mut [Vec<u32>],
) {
    let mat_idx: usize = mat.index();
    if mat_idx >= mat_verts.len() {
        return;
    }
    let verts: &mut Vec<QuantizedVertex3D> = &mut mat_verts[mat_idx];
    let inds: &mut Vec<u32> = &mut mat_inds[mat_idx];
    let x0: f32 = pos[0] as f32 + bounds_min[0];
    let x1: f32 = pos[0] as f32 + bounds_max[0];
    let y0: f32 = pos[1] as f32 + bounds_min[1];
    let y1: f32 = pos[1] as f32 + bounds_max[1];
    let z0: f32 = pos[2] as f32 + bounds_min[2];
    let z1: f32 = pos[2] as f32 + bounds_max[2];
    let uv_quad: [[f32; 2]; 4] = uvs();
    let faces: [SubvoxelFaceDef; 6] = [
        (
            [0.0, 1.0, 0.0],
            [1.0, 0.0, 0.0],
            [[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]],
            1.0,
        ),
        (
            [0.0, -1.0, 0.0],
            [1.0, 0.0, 0.0],
            [[x0, y0, z1], [x0, y0, z0], [x1, y0, z0], [x1, y0, z1]],
            0.84,
        ),
        (
            [1.0, 0.0, 0.0],
            [0.0, 0.0, -1.0],
            [[x1, y1, z1], [x1, y0, z1], [x1, y0, z0], [x1, y1, z0]],
            0.92,
        ),
        (
            [-1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [[x0, y1, z0], [x0, y0, z0], [x0, y0, z1], [x0, y1, z1]],
            0.92,
        ),
        (
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            [[x0, y1, z1], [x0, y0, z1], [x1, y0, z1], [x1, y1, z1]],
            0.96,
        ),
        (
            [0.0, 0.0, -1.0],
            [-1.0, 0.0, 0.0],
            [[x1, y1, z0], [x1, y0, z0], [x0, y0, z0], [x0, y1, z0]],
            0.96,
        ),
    ];
    for (nrm, tan, corners, shade) in faces {
        let base: u32 = verts.len() as u32;
        let enc_n: [i16; 2] = encode_octahedral_i16(nrm);
        let enc_t: [i16; 2] = encode_octahedral_i16(tan);
        let shaded: [u8; 4] = [
            ((color[0] as f32 * shade).round() as u16).min(255) as u8,
            ((color[1] as f32 * shade).round() as u16).min(255) as u8,
            ((color[2] as f32 * shade).round() as u16).min(255) as u8,
            color[3],
        ];
        for i in 0..4_usize {
            verts.push(QuantizedVertex3D::new(
                quantize_chunk_local(corners[i]),
                0,
                enc_n,
                enc_t,
                [f32_to_f16(uv_quad[i][0]), f32_to_f16(uv_quad[i][1])],
                shaded,
            ));
        }
        inds.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// Emits a slim centered upright torch post (`0.42..0.58` XZ, `0.0..0.68` Y) with emissive tint.
///
/// # Arguments
///
/// - `[usize; 3]` - Local voxel coordinates `[lx, y, lz]`.
/// - `BlockId` - Torch block variant (`Torch` or `SoulTorch`).
/// - `[u8; 4]` - Emissive RGBA8 tint color.
/// - `&mut [Vec<QuantizedVertex3D>]` - Per-material vertex buffers.
/// - `&mut [Vec<u32>]` - Per-material index buffers.
fn emit_torch_post(
    pos: [usize; 3],
    block: BlockId,
    glow_col: [u8; 4],
    mat_verts: &mut [Vec<QuantizedVertex3D>],
    mat_inds: &mut [Vec<u32>],
) {
    let mat: MaterialId = MaterialId::from_block_face(block, BlockFace::North);
    let mat_idx: usize = mat.index();
    if mat_idx >= mat_verts.len() {
        return;
    }
    let verts: &mut Vec<QuantizedVertex3D> = &mut mat_verts[mat_idx];
    let inds: &mut Vec<u32> = &mut mat_inds[mat_idx];
    let x0: f32 = pos[0] as f32 + 0.42;
    let x1: f32 = pos[0] as f32 + 0.58;
    let y0: f32 = pos[1] as f32;
    let y1: f32 = pos[1] as f32 + 0.68;
    let z0: f32 = pos[2] as f32 + 0.42;
    let z1: f32 = pos[2] as f32 + 0.58;
    let side_uvs: [[f32; 2]; 4] = [[0.39, 0.07], [0.39, 0.99], [0.61, 0.99], [0.61, 0.07]];
    let top_uvs: [[f32; 2]; 4] = [[0.42, 0.12], [0.42, 0.28], [0.58, 0.28], [0.58, 0.12]];
    let bot_uvs: [[f32; 2]; 4] = [[0.42, 0.75], [0.42, 0.95], [0.58, 0.95], [0.58, 0.75]];
    let faces: [TorchFaceDef; 6] = [
        (
            [0.0, 1.0, 0.0],
            [1.0, 0.0, 0.0],
            [[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]],
            top_uvs,
        ),
        (
            [0.0, -1.0, 0.0],
            [1.0, 0.0, 0.0],
            [[x0, y0, z1], [x0, y0, z0], [x1, y0, z0], [x1, y0, z1]],
            bot_uvs,
        ),
        (
            [1.0, 0.0, 0.0],
            [0.0, 0.0, -1.0],
            [[x1, y1, z1], [x1, y0, z1], [x1, y0, z0], [x1, y1, z0]],
            side_uvs,
        ),
        (
            [-1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [[x0, y1, z0], [x0, y0, z0], [x0, y0, z1], [x0, y1, z1]],
            side_uvs,
        ),
        (
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            [[x0, y1, z1], [x0, y0, z1], [x1, y0, z1], [x1, y1, z1]],
            side_uvs,
        ),
        (
            [0.0, 0.0, -1.0],
            [-1.0, 0.0, 0.0],
            [[x1, y1, z0], [x1, y0, z0], [x0, y0, z0], [x0, y1, z0]],
            side_uvs,
        ),
    ];
    for (nrm, tan, corners, face_uvs) in faces {
        let base: u32 = verts.len() as u32;
        let enc_n: [i16; 2] = encode_octahedral_i16(nrm);
        let enc_t: [i16; 2] = encode_octahedral_i16(tan);
        for i in 0..4_usize {
            verts.push(QuantizedVertex3D::new(
                quantize_chunk_local(corners[i]),
                0,
                enc_n,
                enc_t,
                [f32_to_f16(face_uvs[i][0]), f32_to_f16(face_uvs[i][1])],
                glow_col,
            ));
        }
        inds.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// Builds a heightmap proxy mesh for a distant terrain chunk.
///
/// # Arguments
///
/// - `ChunkCoord` - World-space chunk coordinate.
/// - `&LightSnapshot` - Thread-safe 3x3 chunk neighborhood snapshot.
/// - `u8` - Coarse terrain LOD level (`1` samples 4x4 columns, `2` samples 8x8).
///
/// # Returns
///
/// - `ChunkMesh` - Low-triangle terrain surface and silhouette mesh.
fn build_coarse_chunk_mesh(coord: ChunkCoord, snap: &LightSnapshot, lod_level: u8) -> ChunkMesh {
    let Some(_chunk) = snap.center() else {
        return ChunkMesh::new(coord, snap.get_revision(), Vec::new(), 0, lod_level);
    };
    let cell_size: usize = if lod_level == 1 { 4 } else { 8 };
    let grid_size: usize = CHUNK_SIZE / cell_size;
    let face_defs: [VoxelFaceDef; 6] = voxel_face_definitions();
    let mut mat_verts: Vec<Vec<QuantizedVertex3D>> =
        (0..MATERIAL_COUNT).map(|_: usize| Vec::new()).collect();
    let mut mat_inds: Vec<Vec<u32>> = (0..MATERIAL_COUNT).map(|_: usize| Vec::new()).collect();
    {
        let mut builder: GreedyMeshBuilder<'_> = GreedyMeshBuilder {
            snap,
            face_defs,
            mat_verts: &mut mat_verts,
            mat_inds: &mut mat_inds,
        };
        let mut tiles: Vec<Option<TerrainSurface>> = vec![None; grid_size * grid_size];
        for tile_z in 0..grid_size {
            for tile_x in 0..grid_size {
                let x0: usize = tile_x * cell_size;
                let z0: usize = tile_z * cell_size;
                let Some(surface) = sample_terrain_surface(snap, x0 as i32, z0 as i32, cell_size)
                else {
                    continue;
                };
                tiles[tile_z * grid_size + tile_x] = Some(surface);
                let material: MaterialId =
                    MaterialId::from_block_face(surface.get_block(), BlockFace::Top);
                let top_cell: GreedyFaceCell = GreedyFaceCell {
                    material_index: material.index(),
                    color: surface.get_color(),
                };
                emit_greedy_rectangle(
                    &mut builder,
                    GreedyFaceRect::new(
                        0,
                        surface.get_height(),
                        x0,
                        z0,
                        cell_size,
                        cell_size,
                        top_cell,
                    ),
                );
            }
        }
        for tile_z in 0..grid_size {
            for tile_x in 0..grid_size {
                let Some(surface) = tiles[tile_z * grid_size + tile_x] else {
                    continue;
                };
                let x0: usize = tile_x * cell_size;
                let z0: usize = tile_z * cell_size;
                let west: Option<TerrainSurface> = if tile_x > 0 {
                    tiles[tile_z * grid_size + tile_x - 1]
                } else {
                    sample_terrain_surface(snap, x0 as i32 - cell_size as i32, z0 as i32, cell_size)
                };
                let east: Option<TerrainSurface> = if tile_x + 1 < grid_size {
                    tiles[tile_z * grid_size + tile_x + 1]
                } else {
                    sample_terrain_surface(snap, (x0 + cell_size) as i32, z0 as i32, cell_size)
                };
                let north: Option<TerrainSurface> = if tile_z > 0 {
                    tiles[(tile_z - 1) * grid_size + tile_x]
                } else {
                    sample_terrain_surface(snap, x0 as i32, z0 as i32 - cell_size as i32, cell_size)
                };
                let south: Option<TerrainSurface> = if tile_z + 1 < grid_size {
                    tiles[(tile_z + 1) * grid_size + tile_x]
                } else {
                    sample_terrain_surface(snap, x0 as i32, (z0 + cell_size) as i32, cell_size)
                };
                emit_coarse_side_face(
                    &mut builder,
                    surface,
                    west.map_or(0, |neighbor: TerrainSurface| neighbor.get_height()),
                    3,
                    x0,
                    z0,
                    cell_size,
                );
                emit_coarse_side_face(
                    &mut builder,
                    surface,
                    east.map_or(0, |neighbor: TerrainSurface| neighbor.get_height()),
                    2,
                    x0 + cell_size,
                    z0,
                    cell_size,
                );
                emit_coarse_side_face(
                    &mut builder,
                    surface,
                    north.map_or(0, |neighbor: TerrainSurface| neighbor.get_height()),
                    5,
                    z0,
                    x0,
                    cell_size,
                );
                emit_coarse_side_face(
                    &mut builder,
                    surface,
                    south.map_or(0, |neighbor: TerrainSurface| neighbor.get_height()),
                    4,
                    z0 + cell_size,
                    x0,
                    cell_size,
                );
            }
        }
    }
    let mut slices: Vec<ChunkMaterialSlice> = Vec::new();
    let mut total_triangles: usize = 0;
    for (index, (vertices, indices)) in mat_verts.into_iter().zip(mat_inds).enumerate() {
        if indices.is_empty() {
            continue;
        }
        let material: MaterialId = ALL_MATERIALS[index];
        total_triangles += indices.len() / 3;
        slices.push(ChunkMaterialSlice::new(
            material,
            material.is_translucent(),
            vertices,
            indices,
        ));
    }
    ChunkMesh::new(
        coord,
        snap.get_revision(),
        slices,
        total_triangles,
        lod_level,
    )
}

/// Samples the median top surface and its representative block for one coarse terrain tile.
///
/// # Arguments
///
/// - `&LightSnapshot` - Chunk neighborhood containing the tile.
/// - `i32` - Tile origin X in center-chunk local coordinates.
/// - `i32` - Tile origin Z in center-chunk local coordinates.
/// - `usize` - Tile width and depth in voxels.
///
/// # Returns
///
/// - `Option<TerrainSurface>` - Median surface sample, or `None` for an all-air tile.
fn sample_terrain_surface(
    snap: &LightSnapshot,
    x0: i32,
    z0: i32,
    cell_size: usize,
) -> Option<TerrainSurface> {
    let mut column_tops: Vec<(usize, BlockId)> = Vec::with_capacity(cell_size * cell_size);
    for dz in 0..cell_size {
        for dx in 0..cell_size {
            let x: i32 = x0 + dx as i32;
            let z: i32 = z0 + dz as i32;
            for y in (0..CHUNK_HEIGHT).rev() {
                let block: BlockId = snap.get_local_block(x, y as i32, z);
                if !block.is_air()
                    && !block.is_flora()
                    && !matches!(
                        block,
                        BlockId::Torch | BlockId::SoulTorch | BlockId::Rail | BlockId::EndRod
                    )
                {
                    column_tops.push((y + 1, block));
                    break;
                }
            }
        }
    }
    if column_tops.is_empty() {
        return None;
    }
    column_tops.sort_unstable_by_key(|sample: &(usize, BlockId)| sample.0);
    let (height, block): (usize, BlockId) = column_tops[column_tops.len() / 2];
    let cx: i32 = x0 + (cell_size / 2) as i32;
    let cz: i32 = z0 + (cell_size / 2) as i32;
    let light: [f32; 3] = if block.is_emissive() {
        [1.0, 1.0, 1.0]
    } else {
        snap.sample_light_rgb(cx, height as i32, cz)
    };
    let mat: MaterialId = MaterialId::from_block_face(block, BlockFace::Top);
    let tint: [f32; 3] = biome_tint_for_material(mat, snap.biome_at_local(cx, cz));
    let color: [u8; 3] = [
        ((light[0] * tint[0]).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((light[1] * tint[1]).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((light[2] * tint[2]).clamp(0.0, 1.0) * 255.0).round() as u8,
    ];
    Some(TerrainSurface::new(height, block, color))
}

/// Emits a vertical silhouette face when one coarse terrain tile rises above its neighbor.
///
/// # Arguments
///
/// - `&mut GreedyMeshBuilder<'_>` - Current buffers, face definitions, and lighting snapshot.
/// - `TerrainSurface` - High tile surface and material sample.
/// - `usize` - Neighbor terrain height.
/// - `u8` - Face orientation index.
/// - `usize` - Face plane coordinate.
/// - `usize` - First face-axis origin.
/// - `usize` - Face width in voxels.
fn emit_coarse_side_face(
    builder: &mut GreedyMeshBuilder<'_>,
    surface: TerrainSurface,
    neighbor_height: usize,
    face_index: u8,
    plane: usize,
    u: usize,
    cell_size: usize,
) {
    if surface.get_height() <= neighbor_height {
        return;
    }
    let material: MaterialId = MaterialId::from_block_face(surface.get_block(), BlockFace::North);
    let shade: f32 = if face_index == 2 || face_index == 3 {
        0.92
    } else {
        0.96
    };
    let x: i32 = if face_index == 2 || face_index == 3 {
        plane as i32
    } else {
        u as i32 + (cell_size / 2) as i32
    };
    let z: i32 = if face_index == 4 || face_index == 5 {
        plane as i32
    } else {
        u as i32 + (cell_size / 2) as i32
    };
    let y: i32 = ((surface.get_height() + neighbor_height) / 2) as i32;
    let light: [f32; 3] = if surface.get_block().is_emissive() {
        [1.0, 1.0, 1.0]
    } else {
        builder.snap.sample_light_rgb(x, y, z)
    };
    let tint: [f32; 3] = biome_tint_for_material(material, builder.snap.biome_at_local(x, z));
    let color: [u8; 3] = [
        ((light[0] * tint[0] * shade).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((light[1] * tint[1] * shade).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((light[2] * tint[2] * shade).clamp(0.0, 1.0) * 255.0).round() as u8,
    ];
    emit_greedy_rectangle(
        builder,
        GreedyFaceRect::new(
            face_index,
            plane,
            u,
            neighbor_height,
            cell_size,
            surface.get_height() - neighbor_height,
            GreedyFaceCell {
                material_index: material.index(),
                color,
            },
        ),
    );
}

/// Emits greedy rectangles for mergeable coplanar opaque voxel faces.
///
/// # Arguments
///
/// - `&mut GreedyMeshBuilder<'_>` - Face definitions and per-material output buffers.
/// - `&mut HashMap<(u8, u8, u8, u8), GreedyFaceCell>` - Sparse face occupancy mask.
fn emit_greedy_faces(
    builder: &mut GreedyMeshBuilder<'_>,
    faces: &mut HashMap<(u8, u8, u8, u8), GreedyFaceCell>,
) {
    for face_index in 0..6_u8 {
        let (plane_count, u_count, v_count): (usize, usize, usize) = match face_index {
            0 | 1 => (CHUNK_HEIGHT + 1, CHUNK_SIZE, CHUNK_SIZE),
            _ => (CHUNK_SIZE + 1, CHUNK_SIZE, CHUNK_HEIGHT),
        };
        for plane in 0..plane_count {
            for v in 0..v_count {
                for u in 0..u_count {
                    let key: (u8, u8, u8, u8) = (face_index, plane as u8, u as u8, v as u8);
                    let Some(cell) = faces.remove(&key) else {
                        continue;
                    };
                    let mut width: usize = 1;
                    while u + width < u_count {
                        let next: (u8, u8, u8, u8) =
                            (face_index, plane as u8, (u + width) as u8, v as u8);
                        if faces.get(&next) != Some(&cell) {
                            break;
                        }
                        width += 1;
                    }
                    let mut height: usize = 1;
                    'height: while v + height < v_count {
                        for next_u in u..u + width {
                            let next: (u8, u8, u8, u8) =
                                (face_index, plane as u8, next_u as u8, (v + height) as u8);
                            if faces.get(&next) != Some(&cell) {
                                break 'height;
                            }
                        }
                        height += 1;
                    }
                    for dv in 0..height {
                        for du in 0..width {
                            faces.remove(&(
                                face_index,
                                plane as u8,
                                (u + du) as u8,
                                (v + dv) as u8,
                            ));
                        }
                    }
                    emit_greedy_rectangle(
                        builder,
                        GreedyFaceRect::new(face_index, plane, u, v, width, height, cell),
                    );
                }
            }
        }
    }
}

/// Packs one greedy rectangle as a four-vertex, two-triangle PBR quad.
///
/// # Arguments
///
/// - `&mut GreedyMeshBuilder<'_>` - Face geometry and material output buffers.
/// - `GreedyFaceRect` - Rectangle position, extent, orientation, and material.
fn emit_greedy_rectangle(builder: &mut GreedyMeshBuilder<'_>, rect: GreedyFaceRect) {
    let face_index: u8 = rect.get_face_index();
    let plane: usize = rect.get_plane();
    let u: usize = rect.get_u();
    let v: usize = rect.get_v();
    let width: usize = rect.get_width();
    let height: usize = rect.get_height();
    let cell: GreedyFaceCell = rect.get_cell();
    let (_, _, normal, tangent, corners, _, _) = builder.face_defs[face_index as usize];
    let encoded_normal: [i16; 2] = encode_octahedral_i16(normal);
    let encoded_tangent: [i16; 2] = encode_octahedral_i16(tangent);
    let plane_f: f32 = plane as f32;
    let u_f: f32 = u as f32;
    let v_f: f32 = v as f32;
    let width_f: f32 = width as f32;
    let height_f: f32 = height as f32;
    let origin: [f32; 3] = match face_index {
        0 => [u_f, plane_f - 1.0, v_f],
        1 => [u_f, plane_f, v_f],
        2 => [plane_f - 1.0, v_f, u_f],
        3 => [plane_f, v_f, u_f],
        4 => [u_f, v_f, plane_f - 1.0],
        _ => [u_f, v_f, plane_f],
    };
    let uvs: [[f32; 2]; 4] = uvs();
    let vertices: &mut Vec<QuantizedVertex3D> = &mut builder.mat_verts[cell.material_index];
    let indices: &mut Vec<u32> = &mut builder.mat_inds[cell.material_index];
    let base: u32 = vertices.len() as u32;
    for (corner_index, corner) in corners.iter().enumerate() {
        let position: [f32; 3] = match face_index {
            0 | 1 => [
                origin[0] + corner[0] * width_f,
                origin[1] + corner[1],
                origin[2] + corner[2] * height_f,
            ],
            2 | 3 => [
                origin[0] + corner[0],
                origin[1] + corner[1] * height_f,
                origin[2] + corner[2] * width_f,
            ],
            _ => [
                origin[0] + corner[0] * width_f,
                origin[1] + corner[1] * height_f,
                origin[2] + corner[2],
            ],
        };
        let uv: [f32; 2] = [
            uvs[corner_index][0] * width_f,
            uvs[corner_index][1] * height_f,
        ];
        vertices.push(QuantizedVertex3D::new(
            quantize_chunk_local(position),
            0,
            encoded_normal,
            encoded_tangent,
            [f32_to_f16(uv[0]), f32_to_f16(uv[1])],
            [cell.color[0], cell.color[1], cell.color[2], 255],
        ));
    }
    indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// Returns the local quad UV pattern used by each voxel face.
///
/// # Returns
///
/// - `QuadUvCoordinates` - Four local UV pairs in canonical face order.
fn uvs() -> QuadUvCoordinates {
    [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]]
}

/// Determines whether a voxel face between `block` and neighbor `neighbor` should be emitted.
///
/// # Arguments
///
/// - `BlockId` - Current voxel block.
/// - `BlockId` - Adjacent neighbor voxel block.
/// - `i32` - Vertical component of the face normal (`1`, `0`, or `-1`).
///
/// # Returns
///
/// - `bool` - `true` when the face is visible and should be meshed.
fn should_emit_voxel_face(block: BlockId, neighbor: BlockId, dir_y: i32) -> bool {
    let neighbor_occludes: bool = neighbor.is_opaque() && !is_custom_non_full_block(neighbor);
    if block.is_opaque() {
        !neighbor_occludes
    } else if block.is_liquid() {
        if neighbor == block {
            false
        } else if dir_y > 0 {
            true
        } else {
            !neighbor_occludes
        }
    } else {
        neighbor != block && !neighbor_occludes
    }
}

/// Computes smooth sloped liquid top-corner height in `[0.12, 1.0]` by averaging neighboring fluid columns.
///
/// # Arguments
///
/// - `&LightSnapshot` - 3x3 chunk neighborhood snapshot.
/// - `BlockId` - Liquid block variant.
/// - `[i32; 3]` - Local voxel coordinates `[lx, y, lz]`.
/// - `[f32; 2]` - Local corner offsets `[cx, cz]` (`0.0` or `1.0`).
/// - `f32` - Base top height of this liquid cell.
///
/// # Returns
///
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

/// Computes smooth 4-voxel per-vertex ambient occlusion and averaged skylight/block-light RGB.
///
/// # Arguments
///
/// - `&LightSnapshot` - 3x3 chunk neighborhood snapshot.
/// - `[i32; 3]` - Neighbor voxel coordinate in front of the face.
/// - `[i32; 3]` - First tangent offset along the face plane.
/// - `[i32; 3]` - Second tangent offset along the face plane.
///
/// # Returns
///
/// - `(f32, [f32; 3])` - Corner AO multiplier in `[0.52, 1.0]` and smooth linear RGB lighting.
fn sample_smooth_corner_ao_and_light(
    snap: &LightSnapshot,
    front: [i32; 3],
    u_off: [i32; 3],
    v_off: [i32; 3],
) -> (f32, [f32; 3]) {
    let p_u: [i32; 3] = [
        front[0] + u_off[0],
        front[1] + u_off[1],
        front[2] + u_off[2],
    ];
    let p_v: [i32; 3] = [
        front[0] + v_off[0],
        front[1] + v_off[1],
        front[2] + v_off[2],
    ];
    let p_c: [i32; 3] = [
        front[0] + u_off[0] + v_off[0],
        front[1] + u_off[1] + v_off[1],
        front[2] + u_off[2] + v_off[2],
    ];
    let s1: bool = snap.get_local_block(p_u[0], p_u[1], p_u[2]).is_opaque();
    let s2: bool = snap.get_local_block(p_v[0], p_v[1], p_v[2]).is_opaque();
    let c: bool = snap.get_local_block(p_c[0], p_c[1], p_c[2]).is_opaque();
    let occ: u8 = if s1 && s2 {
        3
    } else {
        (s1 as u8) + (s2 as u8) + (c as u8)
    };
    let ao: f32 = match occ {
        0 => 1.0,
        1 => 0.89,
        2 => 0.78,
        _ => 0.67,
    };
    let (s0, b0): (u8, u8) = snap.sample_sky_block_light(front[0], front[1], front[2]);
    let mut sky_sum: f32 = s0 as f32;
    let mut blk_sum: f32 = b0 as f32;
    let mut count: f32 = 1.0;
    if !s1 {
        let (su, bu): (u8, u8) = snap.sample_sky_block_light(p_u[0], p_u[1], p_u[2]);
        sky_sum += su as f32;
        blk_sum += bu as f32;
        count += 1.0;
    }
    if !s2 {
        let (sv, bv): (u8, u8) = snap.sample_sky_block_light(p_v[0], p_v[1], p_v[2]);
        sky_sum += sv as f32;
        blk_sum += bv as f32;
        count += 1.0;
    }
    if !(s1 && s2) && !c {
        let (sc, bc): (u8, u8) = snap.sample_sky_block_light(p_c[0], p_c[1], p_c[2]);
        sky_sum += sc as f32;
        blk_sum += bc as f32;
        count += 1.0;
    }
    (
        ao,
        light_levels_to_rgb_for_dim(snap.dimension(), sky_sum / count, blk_sum / count),
    )
}

/// Quantizes a chunk-local 3D position into normalized 16-bit unsigned coordinates.
///
/// # Arguments
///
/// - `[f32; 3]` - Chunk-local position in block units.
///
/// # Returns
///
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
///
/// - `[f32; 3]` - Direction vector to normalize and encode.
///
/// # Returns
///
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
///
/// - `f32` - Single-precision floating-point value.
///
/// # Returns
///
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
