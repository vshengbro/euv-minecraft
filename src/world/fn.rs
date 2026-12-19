use super::*;

/// Deterministic 2D integer hash returning a float in `[0.0, 1.0]`.
///
/// # Arguments
/// - `i32` - Grid X coordinate.
/// - `i32` - Grid Z coordinate.
/// - `u32` - Deterministic seed.
///
/// # Returns
/// - `f32` - Hash value in `[0.0, 1.0]`.
pub(crate) fn hash2d_f32(x: i32, z: i32, seed: u32) -> f32 {
    let mut n: u32 = (x as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((z as u32).wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(1_442_695_041));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0x00FF_FFFF) as f32 / 16_777_215.0
}

/// Deterministic 3D integer hash returning a float in `[0.0, 1.0]`.
///
/// # Arguments
/// - `i32` - Grid X coordinate.
/// - `i32` - Grid Y coordinate.
/// - `i32` - Grid Z coordinate.
/// - `u32` - Deterministic seed.
///
/// # Returns
/// - `f32` - Hash value in `[0.0, 1.0]`.
pub(crate) fn hash3d_f32(x: i32, y: i32, z: i32, seed: u32) -> f32 {
    let mut n: u32 = (x as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((y as u32).wrapping_mul(2_246_822_519))
        .wrapping_add((z as u32).wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(1_442_695_041));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0x00FF_FFFF) as f32 / 16_777_215.0
}

/// Smoothstep cubic interpolation curve.
///
/// # Arguments
/// - `f32` - Normalized parameter in `[0.0, 1.0]`.
///
/// # Returns
/// - `f32` - Smoothed curve value.
fn fade(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Linear interpolation between `a` and `b`.
///
/// # Arguments
/// - `f32` - Start value.
/// - `f32` - End value.
/// - `f32` - Interpolation weight.
///
/// # Returns
/// - `f32` - Interpolated result.
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Smooth 2D value noise in `[0.0, 1.0]`.
///
/// # Arguments
/// - `f32` - Sample X coordinate.
/// - `f32` - Sample Z coordinate.
/// - `u32` - Deterministic seed.
///
/// # Returns
/// - `f32` - Interpolated noise sample.
pub(crate) fn value_noise_2d(x: f32, z: f32, seed: u32) -> f32 {
    let ix: i32 = x.floor() as i32;
    let iz: i32 = z.floor() as i32;
    let tx: f32 = fade(x - ix as f32);
    let tz: f32 = fade(z - iz as f32);
    let v00: f32 = hash2d_f32(ix, iz, seed);
    let v10: f32 = hash2d_f32(ix + 1, iz, seed);
    let v01: f32 = hash2d_f32(ix, iz + 1, seed);
    let v11: f32 = hash2d_f32(ix + 1, iz + 1, seed);
    lerp(lerp(v00, v10, tx), lerp(v01, v11, tx), tz)
}

/// Multi-octave 2D fractal Brownian motion noise in `[0.0, 1.0]`.
///
/// # Arguments
/// - `f32` - Sample X coordinate.
/// - `f32` - Sample Z coordinate.
/// - `u32` - Number of octaves.
/// - `u32` - Deterministic seed.
///
/// # Returns
/// - `f32` - Normalized fractal noise value.
pub(crate) fn fbm_2d(x: f32, z: f32, octaves: u32, seed: u32) -> f32 {
    let mut sum: f32 = 0.0;
    let mut amp: f32 = 0.5;
    let mut norm: f32 = 0.0;
    let mut freq: f32 = 1.0;
    for i in 0..octaves {
        sum += value_noise_2d(x * freq, z * freq, seed.wrapping_add(i * 157)) * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2.02;
    }
    if norm > 0.0 { sum / norm } else { 0.5 }
}

/// Smooth 3D value noise for underground cave carving.
///
/// # Arguments
/// - `f32` - Sample X coordinate.
/// - `f32` - Sample Y coordinate.
/// - `f32` - Sample Z coordinate.
/// - `u32` - Deterministic seed.
///
/// # Returns
/// - `f32` - Interpolated 3D noise value.
fn value_noise_3d(x: f32, y: f32, z: f32, seed: u32) -> f32 {
    let ix: i32 = x.floor() as i32;
    let iy: i32 = y.floor() as i32;
    let iz: i32 = z.floor() as i32;
    let tx: f32 = fade(x - ix as f32);
    let ty: f32 = fade(y - iy as f32);
    let tz: f32 = fade(z - iz as f32);
    let c000: f32 = hash3d_f32(ix, iy, iz, seed);
    let c100: f32 = hash3d_f32(ix + 1, iy, iz, seed);
    let c010: f32 = hash3d_f32(ix, iy + 1, iz, seed);
    let c110: f32 = hash3d_f32(ix + 1, iy + 1, iz, seed);
    let c001: f32 = hash3d_f32(ix, iy, iz + 1, seed);
    let c101: f32 = hash3d_f32(ix + 1, iy, iz + 1, seed);
    let c011: f32 = hash3d_f32(ix, iy + 1, iz + 1, seed);
    let c111: f32 = hash3d_f32(ix + 1, iy + 1, iz + 1, seed);
    let x00: f32 = lerp(c000, c100, tx);
    let x10: f32 = lerp(c010, c110, tx);
    let x01: f32 = lerp(c001, c101, tx);
    let x11: f32 = lerp(c011, c111, tx);
    lerp(lerp(x00, x10, ty), lerp(x01, x11, ty), tz)
}

/// Evaluates biome and terrain height with a sculpted Cherry Blossom Mirror Lake sanctuary at spawn.
///
/// # Arguments
/// - `i32` - World X coordinate.
/// - `i32` - World Z coordinate.
/// - `u32` - World generation seed.
///
/// # Returns
/// - `(BiomeId, i32)` - Biome classification and integer voxel surface elevation.
pub(crate) fn sample_biome_and_height(wx: i32, wz: i32, seed: u32) -> (BiomeId, i32) {
    let x: f32 = wx as f32;
    let z: f32 = wz as f32;
    let d_lake: f32 = ((x - 10.0) / 30.0).hypot((z - 28.0) / 20.0);
    let d_shore: f32 = (x - 12.0).hypot(z - 4.0);
    let d_sanctuary: f32 = (x - 10.0).hypot(z - 22.0);
    let continental: f32 = fbm_2d(x * 0.0038, z * 0.0038, 3, seed ^ 0x1A2B);
    let biome: BiomeId = if d_sanctuary < 48.0 {
        if d_lake < 0.96 {
            BiomeId::Ocean
        } else {
            BiomeId::CherryGrove
        }
    } else if continental < 0.34 {
        BiomeId::Ocean
    } else {
        let temp: f32 = fbm_2d(x * 0.0045, z * 0.0045, 2, seed ^ 0x4C5D);
        let humid: f32 = fbm_2d(x * 0.0045, z * 0.0045, 2, seed ^ 0x7E8F);
        if temp < 0.30 && continental > 0.52 {
            BiomeId::SnowyPeaks
        } else if temp > 0.68 && humid < 0.44 {
            BiomeId::Desert
        } else if humid > 0.58 && temp > 0.38 && temp < 0.72 {
            BiomeId::CherryGrove
        } else if humid > 0.52 {
            BiomeId::OakForest
        } else if continental > 0.66 {
            BiomeId::LushHills
        } else {
            BiomeId::Plains
        }
    };
    let rolling: f32 = fbm_2d(x * 0.014, z * 0.014, 3, seed ^ 0x91A3);
    let ridge_raw: f32 = value_noise_2d(x * 0.024, z * 0.024, seed ^ 0xB3C5);
    let ridge: f32 = (1.0 - (2.0 * ridge_raw - 1.0).abs()).powi(2);
    let mut h: f32 = if continental < 0.34 {
        let ocean_t: f32 = (0.34 - continental) / 0.34;
        SEA_LEVEL as f32 - 2.0 - ocean_t * 14.0 + rolling * 3.0
    } else {
        let land_t: f32 = ((continental - 0.34) / 0.66).clamp(0.0, 1.0);
        let mountain: f32 = ((land_t - 0.48).max(0.0) / 0.52).powf(1.55);
        SEA_LEVEL as f32 + 2.0 + rolling * 14.0 + mountain * (28.0 + ridge * 26.0)
    };
    if d_lake < 1.25 {
        let basin_t: f32 = fade(((1.25 - d_lake) / 0.35).clamp(0.0, 1.0));
        let target_bed: f32 = if d_lake < 0.92 {
            (SEA_LEVEL - 5) as f32
        } else {
            (SEA_LEVEL + 2) as f32
        };
        h = lerp(h, target_bed, basin_t);
    }
    if d_shore < 16.0 {
        let shore_t: f32 = fade(((16.0 - d_shore) / 10.0).clamp(0.0, 1.0));
        h = lerp(h, (SEA_LEVEL + 2) as f32, shore_t);
    }
    let dx_plaza: f32 = ((x - 29.0).abs() - 8.0).max(0.0);
    let dz_plaza: f32 = ((z - 9.0).abs() - 8.0).max(0.0);
    let d_plaza: f32 = dx_plaza.hypot(dz_plaza);
    if d_plaza < 6.0 {
        let pt: f32 = fade(((6.0 - d_plaza) / 6.0).clamp(0.0, 1.0));
        h = lerp(h, (SEA_LEVEL + 2) as f32, pt);
    }
    (
        biome,
        h.round().clamp(12.0, (CHUNK_HEIGHT as i32 - 16) as f32) as i32,
    )
}

/// Evaluates the biome classification at world `(wx, wz)`.
///
/// # Arguments
/// - `i32` - World X coordinate.
/// - `i32` - World Z coordinate.
/// - `u32` - World generation seed.
///
/// # Returns
/// - `BiomeId` - Column biome identifier.
pub(crate) fn sample_biome(wx: i32, wz: i32, seed: u32) -> BiomeId {
    sample_biome_and_height(wx, wz, seed).0
}

/// Generates terrain, water, 3D caves, ores, MC voxel landmarks, trees, and metadata for one chunk.
///
/// # Arguments
/// - `ChunkCoord` - Grid coordinate to generate.
/// - `u32` - World generation seed.
///
/// # Returns
/// - `Chunk` - Fully populated voxel chunk with rebuilt height and emissive caches.
pub(crate) fn build_full_chunk(coord: ChunkCoord, seed: u32) -> Chunk {
    let mut chunk: Chunk = generate_chunk_terrain(coord, seed);
    populate_chunk_structures(&mut chunk, seed);
    chunk.rebuild_metadata();
    chunk
}

/// Generates base terrain, water fill, caves, and ores for one `16x128x16` chunk.
///
/// # Arguments
/// - `ChunkCoord` - Target chunk grid coordinate.
/// - `u32` - Deterministic world seed.
///
/// # Returns
/// - `Chunk` - Terrain-populated chunk.
fn generate_chunk_terrain(coord: ChunkCoord, seed: u32) -> Chunk {
    let mut chunk: Chunk = Chunk::new_empty(coord);
    let (ox, oz): (i32, i32) = coord.world_origin();
    for lz in 0..CHUNK_SIZE {
        let wz: i32 = oz + lz as i32;
        let wz_f: f32 = wz as f32;
        for lx in 0..CHUNK_SIZE {
            let wx: i32 = ox + lx as i32;
            let wx_f: f32 = wx as f32;
            let (biome, h): (BiomeId, i32) = sample_biome_and_height(wx, wz, seed);
            chunk.set_biome(lx, lz, biome);
            chunk.set_terrain_height(lx, lz, h as u8);
            let allow_cave: bool = (wx_f - 10.0).hypot(wz_f - 20.0) > 46.0;
            let h_usize: usize = h as usize;
            chunk.set_block_raw(lx, 0, lz, BlockId::Bedrock);
            for y in 1..=2_usize {
                let b: BlockId = if hash3d_f32(wx, y as i32, wz, seed ^ 0x55) < 0.45 {
                    BlockId::Bedrock
                } else {
                    BlockId::Deepslate
                };
                chunk.set_block_raw(lx, y, lz, b);
            }
            let sub_top: usize = h_usize.saturating_sub(3);
            for y in 3..sub_top {
                let yi: i32 = y as i32;
                let is_cave: bool = allow_cave
                    && yi >= 6
                    && value_noise_3d(wx_f * 0.065, yi as f32 * 0.085, wz_f * 0.065, seed ^ 0xCAFE)
                        > 0.72
                    && value_noise_3d(wx_f * 0.09, yi as f32 * 0.09, wz_f * 0.09, seed ^ 0xBEEF)
                        > 0.56;
                let block: BlockId = if is_cave {
                    if yi <= 10 {
                        BlockId::Lava
                    } else {
                        BlockId::Air
                    }
                } else {
                    let ore_r: f32 = hash3d_f32(wx, yi, wz, seed ^ 0x7777);
                    if yi < 18 {
                        if ore_r > 0.986 {
                            BlockId::DiamondOre
                        } else if ore_r > 0.974 {
                            BlockId::Amethyst
                        } else {
                            BlockId::Deepslate
                        }
                    } else if ore_r > 0.984 {
                        BlockId::GoldOre
                    } else if ore_r > 0.978 && yi < 32 {
                        BlockId::CopperBlock
                    } else {
                        BlockId::Stone
                    }
                };
                chunk.set_block_raw(lx, y, lz, block);
            }
            let soil_block: BlockId = match biome {
                BiomeId::Desert | BiomeId::Ocean => BlockId::Sand,
                BiomeId::SnowyPeaks if h > SEA_LEVEL + 16 => BlockId::Snow,
                _ => BlockId::Dirt,
            };
            for y in sub_top.max(3)..h_usize {
                chunk.set_block_raw(lx, y, lz, soil_block);
            }
            let top_block: BlockId = match biome {
                BiomeId::Desert | BiomeId::Ocean => BlockId::Sand,
                BiomeId::SnowyPeaks => {
                    if h > SEA_LEVEL + 18 {
                        BlockId::Snow
                    } else {
                        BlockId::Stone
                    }
                }
                _ => {
                    if h <= SEA_LEVEL {
                        BlockId::Sand
                    } else {
                        BlockId::Grass
                    }
                }
            };
            chunk.set_block_raw(lx, h_usize, lz, top_block);
            if h < SEA_LEVEL {
                for y in (h_usize + 1)..=(SEA_LEVEL as usize) {
                    let b: BlockId = if biome == BiomeId::SnowyPeaks && y == SEA_LEVEL as usize {
                        BlockId::Ice
                    } else {
                        BlockId::Water
                    };
                    chunk.set_block_raw(lx, y, lz, b);
                }
            }
        }
    }
    chunk
}

/// Writes a block at world `(wx, wy, wz)` only if it falls inside `chunk`.
///
/// # Arguments
/// - `&mut Chunk` - Target chunk to modify.
/// - `i32` - World X coordinate.
/// - `i32` - World Y coordinate.
/// - `i32` - World Z coordinate.
/// - `BlockId` - Block variant to place.
fn place_world_in_chunk(chunk: &mut Chunk, wx: i32, wy: i32, wz: i32, block: BlockId) {
    if wy < 1 || wy >= CHUNK_HEIGHT as i32 {
        return;
    }
    let (ox, oz): (i32, i32) = chunk.get_coord().world_origin();
    let lx: i32 = wx - ox;
    let lz: i32 = wz - oz;
    if lx >= 0 && lx < CHUNK_SIZE as i32 && lz >= 0 && lz < CHUNK_SIZE as i32 {
        chunk.set_block_raw(lx as usize, wy as usize, lz as usize, block);
    }
}

/// Populates MC voxel landmarks (Mirror Lake Pavilion, Bridge, Twin Stone Lanterns, Lighthouse, White Building) and trees.
///
/// # Arguments
/// - `&mut Chunk` - Target chunk to populate.
/// - `u32` - Deterministic world seed.
fn populate_chunk_structures(chunk: &mut Chunk, seed: u32) {
    let coord: ChunkCoord = chunk.get_coord();
    if coord.get_cx() >= -2 && coord.get_cx() <= 3 && coord.get_cz() >= -1 && coord.get_cz() <= 3 {
        build_voxel_pavilion_and_bridge(chunk);
        build_voxel_stone_lantern(chunk, -4, 24);
        build_voxel_stone_lantern(chunk, 22, 26);
        build_voxel_lighthouse_pier(chunk);
        build_voxel_white_building(chunk);
        build_sanctuary_voxel_trees(chunk);
    }
    build_procedural_world_landmarks(chunk, seed);
    let (ox, oz): (i32, i32) = coord.world_origin();
    for lz in 2..(CHUNK_SIZE - 2) {
        let wz: i32 = oz + lz as i32;
        for lx in 2..(CHUNK_SIZE - 2) {
            let wx: i32 = ox + lx as i32;
            if ((wx - 10) as f32).hypot((wz - 22) as f32) < 42.0 {
                continue;
            }
            let h: i32 = chunk.get_terrain_heights()[lz * CHUNK_SIZE + lx] as i32;
            if h <= SEA_LEVEL + 1 || h >= CHUNK_HEIGHT as i32 - 12 {
                continue;
            }
            let biome: BiomeId = chunk.biome_at(lx, lz);
            let r: f32 = hash2d_f32(wx, wz, seed ^ 0x51A7);
            match biome {
                BiomeId::CherryGrove if r > 0.972 => {
                    place_voxel_tree(chunk, wx, h + 1, wz, true);
                }
                BiomeId::OakForest if r > 0.974 => {
                    place_voxel_tree(chunk, wx, h + 1, wz, false);
                }
                BiomeId::Plains | BiomeId::LushHills if r > 0.992 => {
                    place_voxel_tree(chunk, wx, h + 1, wz, r > 0.996);
                }
                _ => {}
            }
        }
    }
}

/// Builds the MC voxel Chinese lakeside pavilion and wooden bridge over Mirror Lake.
///
/// # Arguments
/// - `&mut Chunk` - Target chunk receiving overlapping pavilion blocks.
fn build_voxel_pavilion_and_bridge(chunk: &mut Chunk) {
    let deck_y: i32 = SEA_LEVEL + 2;
    for bz in 8..=18_i32 {
        for bx in 11..=13_i32 {
            place_world_in_chunk(chunk, bx, deck_y, bz, BlockId::OakPlanks);
            if bz % 4 == 0 && (bx == 11 || bx == 13) {
                for py in (SEA_LEVEL - 4)..deck_y {
                    place_world_in_chunk(chunk, bx, py, bz, BlockId::TuffBricks);
                }
                place_world_in_chunk(chunk, bx, deck_y + 1, bz, BlockId::OakLog);
                if bz == 12 || bz == 16 {
                    place_world_in_chunk(chunk, bx, deck_y + 2, bz, BlockId::Lantern);
                }
            }
        }
    }
    for pz in 19..=27_i32 {
        for px in 6..=16_i32 {
            place_world_in_chunk(chunk, px, deck_y, pz, BlockId::TuffBricks);
            let corner: bool = (px == 6 || px == 16) && (pz == 19 || pz == 27);
            if corner {
                for py in (SEA_LEVEL - 5)..deck_y {
                    place_world_in_chunk(chunk, px, py, pz, BlockId::TuffBricks);
                }
            }
            let edge: bool = px == 6 || px == 16 || pz == 19 || pz == 27;
            let door: bool = pz == 19 && (10..=12).contains(&px);
            if edge && !door {
                place_world_in_chunk(chunk, px, deck_y + 1, pz, BlockId::Snow);
                if corner {
                    for wy in (deck_y + 1)..=(deck_y + 4) {
                        place_world_in_chunk(chunk, px, wy, pz, BlockId::OakLog);
                    }
                } else if (px + pz) % 2 == 0 {
                    place_world_in_chunk(chunk, px, deck_y + 2, pz, BlockId::Glass);
                    place_world_in_chunk(chunk, px, deck_y + 3, pz, BlockId::Glass);
                } else {
                    place_world_in_chunk(chunk, px, deck_y + 2, pz, BlockId::OakPlanks);
                    place_world_in_chunk(chunk, px, deck_y + 3, pz, BlockId::OakPlanks);
                }
                place_world_in_chunk(chunk, px, deck_y + 4, pz, BlockId::OakLog);
            }
        }
    }
    place_world_in_chunk(chunk, 11, deck_y + 4, 23, BlockId::Lantern);
    place_world_in_chunk(chunk, 8, deck_y + 3, 21, BlockId::Lantern);
    place_world_in_chunk(chunk, 14, deck_y + 3, 25, BlockId::Lantern);
    for layer in 0..=3_i32 {
        let min_x: i32 = 5 + layer;
        let max_x: i32 = 17 - layer;
        let min_z: i32 = 18 + layer;
        let max_z: i32 = 28 - layer;
        let ry: i32 = deck_y + 5 + layer;
        for rz in min_z..=max_z {
            for rx in min_x..=max_x {
                let rim: bool = rx == min_x || rx == max_x || rz == min_z || rz == max_z;
                if rim || layer == 3 {
                    place_world_in_chunk(chunk, rx, ry, rz, BlockId::Deepslate);
                }
            }
        }
    }
    place_world_in_chunk(chunk, 11, deck_y + 9, 23, BlockId::CopperBlock);
}

/// Builds one glowing MC voxel stone lantern pagoda rising from Mirror Lake.
///
/// # Arguments
/// - `&mut Chunk` - Target chunk receiving overlapping blocks.
/// - `i32` - World center X coordinate.
/// - `i32` - World center Z coordinate.
fn build_voxel_stone_lantern(chunk: &mut Chunk, cx: i32, cz: i32) {
    let base_y: i32 = SEA_LEVEL + 1;
    for dz in -1..=1_i32 {
        for dx in -1..=1_i32 {
            for py in (SEA_LEVEL - 5)..=base_y {
                place_world_in_chunk(chunk, cx + dx, py, cz + dz, BlockId::TuffBricks);
            }
            let is_corner: bool = dx.abs() == 1 && dz.abs() == 1;
            if is_corner {
                place_world_in_chunk(chunk, cx + dx, base_y + 1, cz + dz, BlockId::Snow);
                place_world_in_chunk(chunk, cx + dx, base_y + 2, cz + dz, BlockId::Snow);
            }
        }
    }
    place_world_in_chunk(chunk, cx, base_y + 1, cz, BlockId::Lantern);
    place_world_in_chunk(chunk, cx, base_y + 2, cz, BlockId::Lantern);
    for dz in -2..=2_i32 {
        for dx in -2..=2_i32 {
            if dx.abs() == 2 && dz.abs() == 2 {
                continue;
            }
            place_world_in_chunk(chunk, cx + dx, base_y + 3, cz + dz, BlockId::Deepslate);
        }
    }
    for dz in -1..=1_i32 {
        for dx in -1..=1_i32 {
            place_world_in_chunk(chunk, cx + dx, base_y + 4, cz + dz, BlockId::Deepslate);
        }
    }
    place_world_in_chunk(chunk, cx, base_y + 5, cz, BlockId::TuffBricks);
}

/// Builds the MC voxel coastal lighthouse tower and stone jetty pier on the west shore.
///
/// # Arguments
/// - `&mut Chunk` - Target chunk receiving overlapping blocks.
fn build_voxel_lighthouse_pier(chunk: &mut Chunk) {
    let pier_y: i32 = SEA_LEVEL + 1;
    for px in -24..=-12_i32 {
        for pz in 29..=31_i32 {
            place_world_in_chunk(chunk, px, pier_y, pz, BlockId::Cobblestone);
            if px % 3 == 0 {
                for py in (SEA_LEVEL - 5)..pier_y {
                    place_world_in_chunk(chunk, px, py, pz, BlockId::TuffBricks);
                }
            }
        }
    }
    let lx: i32 = -13;
    let lz: i32 = 30;
    for ty in 0..=11_i32 {
        let wy: i32 = pier_y + 1 + ty;
        let rad: i32 = if ty < 4 { 2 } else { 1 };
        let wall_mat: BlockId = if ty % 3 == 1 {
            BlockId::TuffBricks
        } else {
            BlockId::Snow
        };
        for dz in -rad..=rad {
            for dx in -rad..=rad {
                if rad == 2 && dx.abs() == 2 && dz.abs() == 2 {
                    continue;
                }
                let is_shell: bool = dx.abs() == rad || dz.abs() == rad;
                if is_shell {
                    place_world_in_chunk(chunk, lx + dx, wy, lz + dz, wall_mat);
                }
            }
        }
    }
    let lamp_y: i32 = pier_y + 13;
    for dz in -1..=1_i32 {
        for dx in -1..=1_i32 {
            if dx == 0 && dz == 0 {
                place_world_in_chunk(chunk, lx, lamp_y, lz, BlockId::Glowstone);
                place_world_in_chunk(chunk, lx, lamp_y + 1, lz, BlockId::Glowstone);
            } else {
                place_world_in_chunk(chunk, lx + dx, lamp_y, lz + dz, BlockId::Glass);
                place_world_in_chunk(chunk, lx + dx, lamp_y + 1, lz + dz, BlockId::Glass);
            }
            place_world_in_chunk(chunk, lx + dx, lamp_y + 2, lz + dz, BlockId::Deepslate);
        }
    }
    place_world_in_chunk(chunk, lx, lamp_y + 3, lz, BlockId::CopperBlock);
}

/// Builds the sunlit modern white MC voxel building with glass window bands on the east terrace.
///
/// # Arguments
/// - `&mut Chunk` - Target chunk receiving overlapping blocks.
fn build_voxel_white_building(chunk: &mut Chunk) {
    let base_y: i32 = SEA_LEVEL + 3;
    for bz in 4..=14_i32 {
        for bx in 24..=34_i32 {
            place_world_in_chunk(chunk, bx, base_y - 1, bz, BlockId::TuffBricks);
            let edge: bool = bx == 24 || bx == 34 || bz == 4 || bz == 14;
            let door: bool = bx == 24 && (8..=10).contains(&bz);
            for wy in 0..=8_i32 {
                let y: i32 = base_y + wy;
                if wy == 8 {
                    place_world_in_chunk(chunk, bx, y, bz, BlockId::Snow);
                } else if edge && !(door && wy < 3) {
                    let is_window: bool =
                        (wy == 2 || wy == 3 || wy == 5 || wy == 6) && (bx + bz) % 2 == 0;
                    let mat: BlockId = if is_window {
                        BlockId::Glass
                    } else {
                        BlockId::Snow
                    };
                    place_world_in_chunk(chunk, bx, y, bz, mat);
                }
            }
        }
    }
    place_world_in_chunk(chunk, 29, base_y + 2, 9, BlockId::Lantern);
    place_world_in_chunk(chunk, 29, base_y + 6, 9, BlockId::Lantern);
}

/// Places framing cherry blossom and oak voxel trees around the Mirror Lake shore while keeping spawn clear.
///
/// # Arguments
/// - `&mut Chunk` - Target chunk receiving overlapping tree blocks.
fn build_sanctuary_voxel_trees(chunk: &mut Chunk) {
    let trees: [(i32, i32, bool); 8] = [
        (5, 4, true),
        (19, 4, true),
        (2, 11, true),
        (21, 13, true),
        (18, 2, false),
        (4, -2, false),
        (22, -1, true),
        (-3, 9, false),
    ];
    for (tx, tz, is_cherry) in trees {
        let (_, h): (BiomeId, i32) = sample_biome_and_height(tx, tz, WORLD_SEED);
        if h > SEA_LEVEL {
            place_voxel_tree(chunk, tx, h + 1, tz, is_cherry);
        }
    }
}

/// Places a classic Minecraft 1x1x1 voxel cherry blossom or oak tree centered at `(tx, base_y, tz)`.
///
/// # Arguments
/// - `&mut Chunk` - Target chunk receiving overlapping blocks.
/// - `i32` - Trunk world X coordinate.
/// - `i32` - Trunk base world Y coordinate.
/// - `i32` - Trunk world Z coordinate.
/// - `bool` - When `true`, uses cherry logs and cherry blossom leaves; otherwise oak.
fn place_voxel_tree(chunk: &mut Chunk, tx: i32, base_y: i32, tz: i32, is_cherry: bool) {
    let log: BlockId = if is_cherry {
        BlockId::CherryLog
    } else {
        BlockId::OakLog
    };
    let leaves: BlockId = if is_cherry {
        BlockId::CherryLeaves
    } else {
        BlockId::OakLeaves
    };
    let trunk_h: i32 = if is_cherry { 6 } else { 5 };
    for dy in 0..trunk_h {
        place_world_in_chunk(chunk, tx, base_y + dy, tz, log);
    }
    let crown_y: i32 = base_y + trunk_h - 2;
    for dy in 0..=3_i32 {
        let rad: i32 = match dy {
            0 | 1 => 2,
            2 => 2,
            _ => 1,
        };
        for dz in -rad..=rad {
            for dx in -rad..=rad {
                if dy == 3 && dx.abs() + dz.abs() > 1 {
                    continue;
                }
                if (dy == 0 || dy == 2) && dx.abs() == rad && dz.abs() == rad {
                    continue;
                }
                if dx == 0 && dz == 0 && dy < 2 {
                    continue;
                }
                place_world_in_chunk(chunk, tx + dx, crown_y + dy, tz + dz, leaves);
            }
        }
    }
}

/// Generates deterministic explorable world landmarks on a 6x6 chunk grid outside spawn.
///
/// # Arguments
/// - `&mut Chunk` - Target chunk receiving overlapping landmark blocks.
/// - `u32` - Deterministic world seed.
fn build_procedural_world_landmarks(chunk: &mut Chunk, seed: u32) {
    let coord: ChunkCoord = chunk.get_coord();
    let grid: i32 = 6;
    let base_gx: i32 = coord.get_cx().div_euclid(grid);
    let base_gz: i32 = coord.get_cz().div_euclid(grid);
    for dgz in -1..=1_i32 {
        for dgx in -1..=1_i32 {
            let gx: i32 = base_gx + dgx;
            let gz: i32 = base_gz + dgz;
            let h1: f32 = hash2d_f32(gx, gz, seed ^ 0x6D2B_79F5);
            if h1 < 0.28 {
                continue;
            }
            let h2: f32 = hash2d_f32(gx, gz, seed ^ 0x9E37_79B9);
            let h3: f32 = hash2d_f32(gx, gz, seed ^ 0x85EB_CA6B);
            let cx: i32 = gx * grid * CHUNK_SIZE as i32 + 24 + (h2 * 48.0) as i32;
            let cz: i32 = gz * grid * CHUNK_SIZE as i32 + 24 + (h3 * 48.0) as i32;
            if ((cx - 10) as f32).hypot((cz - 22) as f32) < 60.0 {
                continue;
            }
            let (ox, oz): (i32, i32) = coord.world_origin();
            if (cx - (ox + 8)).abs() > 20 || (cz - (oz + 8)).abs() > 20 {
                continue;
            }
            let (biome, ground_y): (BiomeId, i32) = sample_biome_and_height(cx, cz, seed);
            if biome == BiomeId::Ocean || ground_y <= SEA_LEVEL + 1 {
                continue;
            }
            if ground_y >= CHUNK_HEIGHT as i32 - 22 {
                continue;
            }
            match biome {
                BiomeId::Desert => build_desert_pyramid(chunk, cx, ground_y, cz),
                BiomeId::SnowyPeaks | BiomeId::CherryGrove => {
                    build_crystal_obelisk(chunk, cx, ground_y, cz, biome == BiomeId::CherryGrove);
                }
                _ => build_ancient_watchtower(chunk, cx, ground_y, cz),
            }
        }
    }
}

/// Builds an ancient stone watchtower with a glowing beacon and buried treasure vault.
///
/// # Arguments
/// - `&mut Chunk` - Target chunk receiving overlapping blocks.
/// - `i32` - Tower center world X coordinate.
/// - `i32` - Ground surface world Y coordinate.
/// - `i32` - Tower center world Z coordinate.
fn build_ancient_watchtower(chunk: &mut Chunk, cx: i32, base_y: i32, cz: i32) {
    for dz in -3..=3_i32 {
        for dx in -3..=3_i32 {
            for fy in (base_y - 3)..=base_y {
                place_world_in_chunk(chunk, cx + dx, fy, cz + dz, BlockId::Cobblestone);
            }
        }
    }
    for wy in 1..=10_i32 {
        let y: i32 = base_y + wy;
        for dz in -2..=2_i32 {
            for dx in -2..=2_i32 {
                let on_edge: bool = dx.abs() == 2 || dz.abs() == 2;
                let door: bool = dz == -2 && dx == 0 && wy <= 2;
                if on_edge && !door {
                    let is_corner: bool = dx.abs() == 2 && dz.abs() == 2;
                    let mat: BlockId = if is_corner {
                        BlockId::Deepslate
                    } else if wy == 5 && (dx == 0 || dz == 0) {
                        BlockId::Glass
                    } else {
                        BlockId::TuffBricks
                    };
                    place_world_in_chunk(chunk, cx + dx, y, cz + dz, mat);
                } else if !on_edge {
                    let clear_block: BlockId = if wy == 5 {
                        BlockId::OakPlanks
                    } else {
                        BlockId::Air
                    };
                    place_world_in_chunk(chunk, cx + dx, y, cz + dz, clear_block);
                }
            }
        }
    }
    for dz in -3..=3_i32 {
        for dx in -3..=3_i32 {
            place_world_in_chunk(chunk, cx + dx, base_y + 11, cz + dz, BlockId::Deepslate);
            let is_crenel: bool = (dx.abs() == 3 || dz.abs() == 3) && (dx + dz).rem_euclid(2) == 0;
            if is_crenel {
                place_world_in_chunk(chunk, cx + dx, base_y + 12, cz + dz, BlockId::TuffBricks);
            }
        }
    }
    place_world_in_chunk(chunk, cx, base_y + 12, cz, BlockId::Glowstone);
    place_world_in_chunk(chunk, cx, base_y + 13, cz, BlockId::Lantern);
    place_world_in_chunk(chunk, cx, base_y + 1, cz, BlockId::GoldOre);
    place_world_in_chunk(chunk, cx + 1, base_y + 1, cz, BlockId::DiamondOre);
    place_world_in_chunk(chunk, cx - 1, base_y + 1, cz, BlockId::Lantern);
}

/// Builds a stepped sandstone desert pyramid housing a treasure chamber at its core.
///
/// # Arguments
/// - `&mut Chunk` - Target chunk receiving overlapping blocks.
/// - `i32` - Pyramid center world X coordinate.
/// - `i32` - Ground surface world Y coordinate.
/// - `i32` - Pyramid center world Z coordinate.
fn build_desert_pyramid(chunk: &mut Chunk, cx: i32, base_y: i32, cz: i32) {
    for step in 0..=6_i32 {
        let rad: i32 = 6 - step;
        let y: i32 = base_y + step;
        for dz in -rad..=rad {
            for dx in -rad..=rad {
                let on_shell: bool = dx.abs() == rad || dz.abs() == rad || step == 6;
                let door: bool = dz == -rad && dx.abs() <= 1 && step <= 2;
                if step == 0 {
                    for fy in (base_y - 3)..base_y {
                        place_world_in_chunk(chunk, cx + dx, fy, cz + dz, BlockId::Sand);
                    }
                    place_world_in_chunk(chunk, cx + dx, y, cz + dz, BlockId::TuffBricks);
                } else if on_shell && !door {
                    let mat: BlockId = if step == 6 {
                        BlockId::CopperBlock
                    } else if step == 3 && (dx.abs() == rad && dz.abs() == rad) {
                        BlockId::Lantern
                    } else {
                        BlockId::Sand
                    };
                    place_world_in_chunk(chunk, cx + dx, y, cz + dz, mat);
                } else {
                    place_world_in_chunk(chunk, cx + dx, y, cz + dz, BlockId::Air);
                }
            }
        }
    }
    place_world_in_chunk(chunk, cx, base_y + 1, cz, BlockId::DiamondOre);
    place_world_in_chunk(chunk, cx + 1, base_y + 1, cz, BlockId::GoldOre);
    place_world_in_chunk(chunk, cx - 1, base_y + 1, cz, BlockId::GoldOre);
    place_world_in_chunk(chunk, cx, base_y + 2, cz, BlockId::Lantern);
    place_world_in_chunk(chunk, cx, base_y + 7, cz, BlockId::Glowstone);
}

/// Builds a glowing amethyst and obsidian obelisk shrine with treasure veins.
///
/// # Arguments
/// - `&mut Chunk` - Target chunk receiving overlapping blocks.
/// - `i32` - Shrine center world X coordinate.
/// - `i32` - Ground surface world Y coordinate.
/// - `i32` - Shrine center world Z coordinate.
/// - `bool` - Whether placed in a cherry grove (uses cherry planks accent).
fn build_crystal_obelisk(chunk: &mut Chunk, cx: i32, base_y: i32, cz: i32, cherry_accent: bool) {
    let trim: BlockId = if cherry_accent {
        BlockId::CherryPlanks
    } else {
        BlockId::Ice
    };
    for dz in -3..=3_i32 {
        for dx in -3..=3_i32 {
            if dx.abs() + dz.abs() <= 4 {
                for fy in (base_y - 2)..=base_y {
                    place_world_in_chunk(chunk, cx + dx, fy, cz + dz, BlockId::Deepslate);
                }
                if dx.abs() == 3 || dz.abs() == 3 {
                    place_world_in_chunk(chunk, cx + dx, base_y + 1, cz + dz, trim);
                }
            }
        }
    }
    for wy in 1..=9_i32 {
        let y: i32 = base_y + wy;
        let mat: BlockId = if wy == 4 || wy == 7 {
            BlockId::Amethyst
        } else if wy == 9 {
            BlockId::Glowstone
        } else {
            BlockId::Obsidian
        };
        place_world_in_chunk(chunk, cx, y, cz, mat);
        if wy <= 3 {
            place_world_in_chunk(chunk, cx + 1, y, cz, BlockId::Obsidian);
            place_world_in_chunk(chunk, cx - 1, y, cz, BlockId::Obsidian);
            place_world_in_chunk(chunk, cx, y, cz + 1, BlockId::Obsidian);
            place_world_in_chunk(chunk, cx, y, cz - 1, BlockId::Obsidian);
        }
    }
    place_world_in_chunk(chunk, cx + 2, base_y + 1, cz, BlockId::Amethyst);
    place_world_in_chunk(chunk, cx - 2, base_y + 1, cz, BlockId::DiamondOre);
    place_world_in_chunk(chunk, cx, base_y + 1, cz + 2, BlockId::Lantern);
    place_world_in_chunk(chunk, cx, base_y + 1, cz - 2, BlockId::Lantern);
}
