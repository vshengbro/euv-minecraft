use super::*;

/// Deterministic 2D integer hash returning a float in `[0.0, 1.0]`.
///
/// # Arguments
///
/// - `i32` - Grid X coordinate.
/// - `i32` - Grid Z coordinate.
/// - `u32` - Deterministic seed.
///
/// # Returns
///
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
///
/// - `i32` - Grid X coordinate.
/// - `i32` - Grid Y coordinate.
/// - `i32` - Grid Z coordinate.
/// - `u32` - Deterministic seed.
///
/// # Returns
///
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
///
/// - `f32` - Normalized parameter in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `f32` - Smoothed curve value.
fn fade(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Linear interpolation between `a` and `b`.
///
/// # Arguments
///
/// - `f32` - Start value.
/// - `f32` - End value.
/// - `f32` - Interpolation weight.
///
/// # Returns
///
/// - `f32` - Interpolated result.
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Smooth 2D value noise in `[0.0, 1.0]`.
///
/// # Arguments
///
/// - `f32` - Sample X coordinate.
/// - `f32` - Sample Z coordinate.
/// - `u32` - Deterministic seed.
///
/// # Returns
///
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
///
/// - `f32` - Sample X coordinate.
/// - `f32` - Sample Z coordinate.
/// - `u32` - Number of octaves.
/// - `u32` - Deterministic seed.
///
/// # Returns
///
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

/// Smooth 3D value noise for underground cave and overhang carving.
///
/// # Arguments
///
/// - `f32` - Sample X coordinate.
/// - `f32` - Sample Y coordinate.
/// - `f32` - Sample Z coordinate.
/// - `u32` - Deterministic seed.
///
/// # Returns
///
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

/// Evaluates biome and terrain height for the default `Normal` world preset.
///
/// # Arguments
///
/// - `i32` - World X coordinate.
/// - `i32` - World Z coordinate.
/// - `u32` - World generation seed.
///
/// # Returns
///
/// - `(BiomeId, i32)` - Biome classification and integer voxel surface elevation.
pub(crate) fn sample_biome_and_height(wx: i32, wz: i32, seed: u32) -> (BiomeId, i32) {
    sample_biome_and_height_with_gen(wx, wz, seed, WorldGenType::Normal)
}

/// Evaluates biome and terrain elevation for any [`WorldGenType`] preset across all 12 biomes.
///
/// # Arguments
///
/// - `i32` - World X coordinate.
/// - `i32` - World Z coordinate.
/// - `u32` - World generation seed.
/// - `WorldGenType` - Active world generation preset.
///
/// # Returns
///
/// - `(BiomeId, i32)` - Biome classification and integer voxel surface elevation.
pub(crate) fn sample_biome_and_height_with_gen(
    wx: i32,
    wz: i32,
    seed: u32,
    gen_type: WorldGenType,
) -> (BiomeId, i32) {
    if matches!(gen_type, WorldGenType::Flat) {
        return (BiomeId::Plains, FLAT_SURFACE_Y as i32);
    }
    let x: f32 = wx as f32;
    let z: f32 = wz as f32;
    let use_sanctuary: bool = matches!(gen_type, WorldGenType::Normal) && seed == WORLD_SEED;
    let d_lake: f32 = ((x - 10.0) / 30.0).hypot((z - 28.0) / 20.0);
    let d_shore: f32 = (x - 12.0).hypot(z - 4.0);
    let d_sanctuary: f32 = (x - 10.0).hypot(z - 22.0);
    let continental: f32 = fbm_2d(x * 0.0042, z * 0.0042, 3, seed ^ 0x1A2B);
    let river_n: f32 = fbm_2d(x * 0.0048, z * 0.0048, 3, seed ^ 0x3F19);
    let river_dist: f32 = (river_n - 0.5).abs();
    let temp: f32 = fbm_2d(x * 0.0050, z * 0.0050, 2, seed ^ 0x4C5D);
    let humid: f32 = fbm_2d(x * 0.0050, z * 0.0050, 2, seed ^ 0x7E8F);
    let variety: f32 = fbm_2d(x * 0.0055, z * 0.0055, 2, seed ^ 0xA41D);
    let biome: BiomeId = if use_sanctuary && d_sanctuary < 48.0 {
        if d_lake < 0.96 {
            BiomeId::Ocean
        } else {
            BiomeId::CherryGrove
        }
    } else if continental < 0.36 {
        BiomeId::Ocean
    } else if continental < 0.68 && river_dist < 0.022 {
        BiomeId::River
    } else if continental > 0.64 {
        if temp < 0.44 {
            BiomeId::SnowyPeaks
        } else if variety > 0.50 {
            BiomeId::Mountains
        } else {
            BiomeId::LushHills
        }
    } else if continental < 0.45 && humid > 0.54 && (0.38..=0.68).contains(&temp) {
        BiomeId::Swamp
    } else if temp < 0.39 {
        if continental > 0.55 {
            BiomeId::SnowyPeaks
        } else {
            BiomeId::Taiga
        }
    } else if temp > 0.59 && humid < 0.48 {
        BiomeId::Desert
    } else if humid > 0.58 && variety > 0.52 {
        BiomeId::CherryGrove
    } else if humid > 0.53 && variety <= 0.52 {
        BiomeId::OakForest
    } else if humid > 0.46 && variety > 0.48 {
        BiomeId::BirchForest
    } else if continental > 0.56 {
        BiomeId::LushHills
    } else {
        BiomeId::Plains
    };
    let rolling: f32 = fbm_2d(x * 0.014, z * 0.014, 3, seed ^ 0x91A3);
    let detail: f32 = value_noise_2d(x * 0.036, z * 0.036, seed ^ 0x5E77);
    let ridge_raw: f32 = value_noise_2d(x * 0.022, z * 0.022, seed ^ 0xB3C5);
    let ridge: f32 = (1.0 - (2.0 * ridge_raw - 1.0).abs()).powi(2);
    let mut h: f32 = if continental < 0.36 {
        let ocean_t: f32 = (0.36 - continental) / 0.36;
        SEA_LEVEL as f32 - 2.0 - ocean_t * 16.0 + rolling * 3.5
    } else {
        let land_t: f32 = ((continental - 0.36) / 0.64).clamp(0.0, 1.0);
        let mountain: f32 = ((land_t - 0.42).max(0.0) / 0.58).powf(1.50);
        let base_land: f32 = SEA_LEVEL as f32
            + 2.0
            + rolling * 11.0
            + detail * 2.5
            + mountain * (26.0 + ridge * 26.0);
        match biome {
            BiomeId::Swamp => SEA_LEVEL as f32 - 1.5 + rolling * 4.5 + detail * 1.2,
            BiomeId::Mountains => base_land + 8.0 + ridge * 16.0,
            BiomeId::SnowyPeaks => base_land + 10.0 + ridge * 18.0,
            BiomeId::LushHills => base_land + 4.0 + rolling * 6.0,
            BiomeId::Plains => SEA_LEVEL as f32 + 2.0 + rolling * 7.0 + detail * 1.5,
            BiomeId::Desert => SEA_LEVEL as f32 + 2.0 + rolling * 10.0 + ridge * 3.0,
            _ => base_land,
        }
    };
    if !(use_sanctuary && d_sanctuary < 48.0)
        && (0.36..0.68).contains(&continental)
        && river_dist < 0.048
    {
        let rt: f32 = fade(((0.048 - river_dist) / 0.048).clamp(0.0, 1.0));
        let river_bed: f32 = SEA_LEVEL as f32 - 4.0 + detail * 1.5;
        h = lerp(h, river_bed, rt);
    }
    if matches!(gen_type, WorldGenType::Amplified) {
        let rel: f32 = h - SEA_LEVEL as f32;
        let spire_n: f32 = fbm_2d(x * 0.011, z * 0.011, 3, seed ^ 0xE17C);
        let spire: f32 = ((spire_n - 0.44).max(0.0) / 0.56).powf(1.65);
        h = if rel > 0.0 {
            SEA_LEVEL as f32 + rel * 1.95 + ridge * 20.0 + spire * 34.0
        } else {
            SEA_LEVEL as f32 + rel * 1.35
        };
    }
    if use_sanctuary {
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
    } else if d_shore < 9.0 && h < (SEA_LEVEL + 2) as f32 {
        let safe_t: f32 = fade(((9.0 - d_shore) / 7.0).clamp(0.0, 1.0));
        h = lerp(h, (SEA_LEVEL + 2) as f32, safe_t);
    }
    let max_h: f32 = if matches!(gen_type, WorldGenType::Amplified) {
        AMPLIFIED_MAX_HEIGHT as f32
    } else {
        (CHUNK_HEIGHT as i32 - 16) as f32
    };
    (biome, h.round().clamp(10.0, max_h) as i32)
}

/// Evaluates the biome classification at world `(wx, wz)` for a given [`WorldGenType`].
///
/// # Arguments
///
/// - `i32` - World X coordinate.
/// - `i32` - World Z coordinate.
/// - `u32` - World generation seed.
/// - `WorldGenType` - World generation preset.
///
/// # Returns
///
/// - `BiomeId` - Column biome identifier.
pub(crate) fn sample_biome_with_gen(
    wx: i32,
    wz: i32,
    seed: u32,
    gen_type: WorldGenType,
) -> BiomeId {
    sample_biome_and_height_with_gen(wx, wz, seed, gen_type).0
}

/// Evaluates the biome classification at world `(wx, wz)` for a given dimension and generation preset.
///
/// # Arguments
///
/// - `i32` - World X coordinate.
/// - `i32` - World Z coordinate.
/// - `u32` - World generation seed.
/// - `WorldGenType` - World generation preset.
/// - `DimensionId` - Target playable dimension.
///
/// # Returns
///
/// - `BiomeId` - Column biome identifier inside `dim`.
pub(crate) fn sample_biome_in_dimension(
    wx: i32,
    wz: i32,
    seed: u32,
    gen_type: WorldGenType,
    dim: DimensionId,
) -> BiomeId {
    match dim {
        DimensionId::Overworld => sample_biome_with_gen(wx, wz, seed, gen_type),
        DimensionId::Nether => sample_nether_biome(wx, wz, seed),
        DimensionId::Heaven => sample_heaven_biome(wx, wz, seed),
        DimensionId::End => sample_end_biome(wx, wz, seed),
    }
}

/// Generates a full voxel chunk with terrain, ores, structures, and BFS lighting for any [`DimensionId`].
///
/// # Arguments
///
/// - `ChunkCoord` - Grid coordinate to generate.
/// - `u32` - World generation seed.
/// - `WorldGenType` - World generation preset (applied to Overworld generation).
/// - `DimensionId` - Target dimension (`Overworld`, `Nether`, `Heaven`, or `End`).
///
/// # Returns
///
/// - `Chunk` - Fully populated voxel chunk with rebuilt lighting and metadata.
pub(crate) fn generate_chunk_in_dimension(
    coord: ChunkCoord,
    seed: u32,
    gen_type: WorldGenType,
    dim: DimensionId,
) -> Chunk {
    match dim {
        DimensionId::Overworld => {
            if matches!(gen_type, WorldGenType::Flat) {
                let mut chunk: Chunk = generate_flat_chunk(coord);
                chunk.rebuild_metadata();
                return chunk;
            }
            let mut chunk: Chunk = generate_chunk_terrain(coord, seed, gen_type);
            place_chunk_ore_veins(&mut chunk, seed);
            populate_overworld_underground_biomes(&mut chunk, seed);
            populate_chunk_structures(&mut chunk, seed, gen_type);
            chunk.rebuild_metadata();
            chunk
        }
        DimensionId::Nether => {
            let mut chunk: Chunk = generate_nether_chunk(coord, seed);
            chunk.rebuild_metadata();
            chunk
        }
        DimensionId::Heaven => {
            let mut chunk: Chunk = generate_heaven_chunk(coord, seed);
            chunk.rebuild_metadata();
            chunk
        }
        DimensionId::End => {
            let mut chunk: Chunk = generate_end_chunk(coord, seed);
            chunk.rebuild_metadata();
            chunk
        }
    }
}

/// Generates Overworld terrain, caves, ravines, ore veins, trees, flora, villages, landmarks, and BFS light.
///
/// # Arguments
///
/// - `ChunkCoord` - Grid coordinate to generate.
/// - `u32` - World generation seed.
/// - `WorldGenType` - World generation preset.
///
/// # Returns
///
/// - `Chunk` - Fully populated Overworld voxel chunk with rebuilt lighting and metadata.
pub(crate) fn build_full_chunk_with_gen(
    coord: ChunkCoord,
    seed: u32,
    gen_type: WorldGenType,
) -> Chunk {
    generate_chunk_in_dimension(coord, seed, gen_type, DimensionId::Overworld)
}

/// Generates a clean superflat builder chunk (`y=0` Bedrock, `1..=38` Stone, `39..=42` Dirt, `43` Grass).
///
/// # Arguments
///
/// - `ChunkCoord` - Target chunk grid coordinate.
///
/// # Returns
///
/// - `Chunk` - Superflat chunk prior to metadata rebuild.
fn generate_flat_chunk(coord: ChunkCoord) -> Chunk {
    let mut chunk: Chunk = Chunk::new_empty(coord);
    for lz in 0..CHUNK_SIZE {
        for lx in 0..CHUNK_SIZE {
            chunk.set_biome(lx, lz, BiomeId::Plains);
            chunk.set_terrain_height(lx, lz, FLAT_SURFACE_Y as u8);
            chunk.set_block_raw(lx, 0, lz, BlockId::Bedrock);
            for y in 1..=38_usize {
                chunk.set_block_raw(lx, y, lz, BlockId::Stone);
            }
            for y in 39..=42_usize {
                chunk.set_block_raw(lx, y, lz, BlockId::Dirt);
            }
            chunk.set_block_raw(lx, FLAT_SURFACE_Y, lz, BlockId::Grass);
        }
    }
    chunk
}

/// Generates base terrain, water/ice fill, 3D caves, deep ravines, and amplified overhangs for one chunk.
///
/// # Arguments
///
/// - `ChunkCoord` - Target chunk grid coordinate.
/// - `u32` - Deterministic world seed.
/// - `WorldGenType` - Active world generation preset.
///
/// # Returns
///
/// - `Chunk` - Terrain-populated chunk.
fn generate_chunk_terrain(coord: ChunkCoord, seed: u32, gen_type: WorldGenType) -> Chunk {
    let mut chunk: Chunk = Chunk::new_empty(coord);
    let (ox, oz): (i32, i32) = coord.world_origin();
    let is_sanctuary_world: bool = matches!(gen_type, WorldGenType::Normal) && seed == WORLD_SEED;
    let is_amplified: bool = matches!(gen_type, WorldGenType::Amplified);
    for lz in 0..CHUNK_SIZE {
        let wz: i32 = oz + lz as i32;
        let wz_f: f32 = wz as f32;
        for lx in 0..CHUNK_SIZE {
            let wx: i32 = ox + lx as i32;
            let wx_f: f32 = wx as f32;
            let (biome, h): (BiomeId, i32) =
                sample_biome_and_height_with_gen(wx, wz, seed, gen_type);
            chunk.set_biome(lx, lz, biome);
            chunk.set_terrain_height(lx, lz, h as u8);
            let allow_cave: bool = if is_sanctuary_world {
                (wx_f - 10.0).hypot(wz_f - 20.0) > 46.0
            } else {
                (wx_f - 12.0).hypot(wz_f - 5.0) > 16.0
            };
            let rav_n: f32 = fbm_2d(wx_f * 0.0085, wz_f * 0.0085, 2, seed ^ 0xD4E1);
            let rav_mask: f32 = value_noise_2d(wx_f * 0.0045, wz_f * 0.0045, seed ^ 0x8C3A);
            let in_ravine_band: bool = allow_cave && rav_mask > 0.54 && (rav_n - 0.5).abs() < 0.019;
            let rav_floor: i32 =
                12 + (value_noise_2d(wx_f * 0.04, wz_f * 0.04, seed ^ 0x2291) * 5.0) as i32;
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
            let desert_sandstone_bot: usize = h_usize.saturating_sub(6);
            for y in 3..sub_top {
                let yi: i32 = y as i32;
                let is_cheese_cave: bool = allow_cave
                    && yi >= 6
                    && value_noise_3d(wx_f * 0.065, yi as f32 * 0.085, wz_f * 0.065, seed ^ 0xCAFE)
                        > 0.71
                    && value_noise_3d(wx_f * 0.09, yi as f32 * 0.09, wz_f * 0.09, seed ^ 0xBEEF)
                        > 0.55;
                let is_ravine_air: bool = if in_ravine_band && yi >= rav_floor {
                    let wobble: f32 =
                        (value_noise_2d(yi as f32 * 0.08, (wx_f + wz_f) * 0.02, seed ^ 0x71B3)
                            - 0.5)
                            * 0.006;
                    (rav_n - 0.5 + wobble).abs() < 0.016
                } else {
                    false
                };
                let is_overhang_air: bool = is_amplified
                    && h > SEA_LEVEL + 24
                    && yi > SEA_LEVEL + 10
                    && yi < h - 4
                    && value_noise_3d(wx_f * 0.045, yi as f32 * 0.065, wz_f * 0.045, seed ^ 0xA923)
                        > 0.74;
                let carved_cave: bool = is_cheese_cave || is_ravine_air;
                let block: BlockId = if carved_cave || is_overhang_air {
                    if yi <= 11 {
                        BlockId::Lava
                    } else {
                        BlockId::Air
                    }
                } else if biome == BiomeId::Desert && y >= desert_sandstone_bot {
                    BlockId::Sandstone
                } else if yi < 18 {
                    BlockId::Deepslate
                } else {
                    BlockId::Stone
                };
                chunk.set_block_raw(lx, y, lz, block);
            }
            let surface_ravine_cut: bool =
                in_ravine_band && h > SEA_LEVEL + 2 && (rav_n - 0.5).abs() < 0.012;
            if !surface_ravine_cut {
                let soil_block: BlockId = match biome {
                    BiomeId::Desert => BlockId::Sand,
                    BiomeId::Ocean => {
                        if hash2d_f32(wx, wz, seed ^ 0x4192) > 0.76 {
                            BlockId::Gravel
                        } else {
                            BlockId::Sand
                        }
                    }
                    BiomeId::River => {
                        if hash2d_f32(wx, wz, seed ^ 0x6281) > 0.52 {
                            BlockId::Clay
                        } else {
                            BlockId::Sand
                        }
                    }
                    BiomeId::Swamp if h <= SEA_LEVEL => {
                        if hash2d_f32(wx, wz, seed ^ 0x6281) > 0.45 {
                            BlockId::Clay
                        } else {
                            BlockId::Dirt
                        }
                    }
                    BiomeId::Mountains if h > SEA_LEVEL + 22 => BlockId::Stone,
                    BiomeId::SnowyPeaks if h > SEA_LEVEL + 14 => BlockId::Snow,
                    _ => BlockId::Dirt,
                };
                for y in sub_top.max(3)..h_usize {
                    chunk.set_block_raw(lx, y, lz, soil_block);
                }
                let top_block: BlockId = match biome {
                    BiomeId::Desert => BlockId::Sand,
                    BiomeId::Ocean => {
                        if hash2d_f32(wx, wz, seed ^ 0x4192) > 0.80 {
                            BlockId::Clay
                        } else {
                            BlockId::Sand
                        }
                    }
                    BiomeId::River => {
                        if h <= SEA_LEVEL {
                            if hash2d_f32(wx, wz, seed ^ 0x6281) > 0.48 {
                                BlockId::Clay
                            } else {
                                BlockId::Sand
                            }
                        } else {
                            BlockId::Grass
                        }
                    }
                    BiomeId::Swamp => {
                        if h <= SEA_LEVEL {
                            BlockId::Clay
                        } else {
                            BlockId::Grass
                        }
                    }
                    BiomeId::Mountains => {
                        if h > SEA_LEVEL + 42 {
                            BlockId::Snow
                        } else if h > SEA_LEVEL + 22 {
                            if hash2d_f32(wx, wz, seed ^ 0x3371) > 0.82 {
                                BlockId::Gravel
                            } else {
                                BlockId::Stone
                            }
                        } else {
                            BlockId::Grass
                        }
                    }
                    BiomeId::SnowyPeaks => {
                        if h > SEA_LEVEL + 14 {
                            BlockId::Snow
                        } else {
                            BlockId::Stone
                        }
                    }
                    BiomeId::Taiga => {
                        if h > SEA_LEVEL + 16
                            || (h > SEA_LEVEL + 8 && hash2d_f32(wx, wz, seed ^ 0x9941) > 0.68)
                        {
                            BlockId::Snow
                        } else if h <= SEA_LEVEL {
                            BlockId::Gravel
                        } else {
                            BlockId::Grass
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
            }
            if h < SEA_LEVEL {
                for y in (h_usize + 1)..=(SEA_LEVEL as usize) {
                    let b: BlockId = if biome.is_cold() && y == SEA_LEVEL as usize {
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

/// Populates clustered 3D veins for all 6 authentic ores plus gravel, dirt, copper, and amethyst pockets.
///
/// # Arguments
///
/// - `&mut Chunk` - Chunk whose stone and deepslate strata receive ore veins.
/// - `u32` - Deterministic world seed.
fn place_chunk_ore_veins(chunk: &mut Chunk, seed: u32) {
    let coord: ChunkCoord = chunk.get_coord();
    let cx: i32 = coord.get_cx();
    let cz: i32 = coord.get_cz();
    let vein_specs: [(BlockId, i32, i32, usize, usize, u32); 10] = [
        (BlockId::CoalOre, 8, 90, 14, 10, 0x1011),
        (BlockId::IronOre, 6, 64, 12, 7, 0x2022),
        (BlockId::LapisOre, 10, 34, 4, 6, 0x3033),
        (BlockId::GoldOre, 6, 34, 5, 6, 0x4044),
        (BlockId::RedstoneOre, 5, 20, 6, 6, 0x5055),
        (BlockId::DiamondOre, 4, 18, 4, 5, 0x6066),
        (BlockId::Gravel, 6, 60, 4, 12, 0x7077),
        (BlockId::Dirt, 10, 64, 4, 12, 0x8088),
        (BlockId::CopperBlock, 16, 48, 2, 5, 0x9099),
        (BlockId::Amethyst, 6, 24, 2, 5, 0xA0AA),
    ];
    for (ore, min_y, max_y, veins, size, salt) in vein_specs {
        let span: i32 = (max_y - min_y).max(1);
        for v in 0..veins {
            let vi: i32 = v as i32;
            let vs: u32 = seed ^ salt ^ (v as u32).wrapping_mul(0x9E37_79B9);
            let lx: i32 = (hash3d_f32(cx, vi, cz, vs ^ 0x11) * 14.0) as i32 + 1;
            let lz: i32 = (hash3d_f32(cx, vi, cz, vs ^ 0x22) * 14.0) as i32 + 1;
            let ly: i32 = min_y + (hash3d_f32(cx, vi, cz, vs ^ 0x33) * span as f32) as i32;
            carve_ore_vein(chunk, [lx, ly, lz], size, ore, vs);
        }
    }
    for v in 0..8_usize {
        let vi: i32 = v as i32;
        let vs: u32 = seed ^ 0xE3E4 ^ (v as u32).wrapping_mul(0x9E37_79B9);
        let lx: i32 = (hash3d_f32(cx, vi, cz, vs ^ 0x41) * 14.0) as i32 + 1;
        let lz: i32 = (hash3d_f32(cx, vi, cz, vs ^ 0x52) * 14.0) as i32 + 1;
        let biome: BiomeId = chunk.biome_at(lx as usize, lz as usize);
        if matches!(biome, BiomeId::Mountains | BiomeId::SnowyPeaks) {
            let ly: i32 = 12 + (hash3d_f32(cx, vi, cz, vs ^ 0x63) * 42.0) as i32;
            carve_ore_vein(chunk, [lx, ly, lz], 3, BlockId::EmeraldOre, vs);
        }
    }
}

/// Populates subterranean Deep Dark sculk ruins below `y = 22` and Lush Caves moss grottoes.
///
/// # Arguments
///
/// - `&mut Chunk` - Overworld chunk receiving underground cave biome pockets.
/// - `u32` - Deterministic world generation seed.
fn populate_overworld_underground_biomes(chunk: &mut Chunk, seed: u32) {
    let (ox, oz): (i32, i32) = chunk.get_coord().world_origin();
    for lz in 0..CHUNK_SIZE {
        let wz: i32 = oz + lz as i32;
        let wz_f: f32 = wz as f32;
        for lx in 0..CHUNK_SIZE {
            let wx: i32 = ox + lx as i32;
            let wx_f: f32 = wx as f32;
            let th: usize = chunk.get_terrain_heights()[lz * CHUNK_SIZE + lx] as usize;
            let dd_n: f32 = fbm_2d(wx_f * 0.015, wz_f * 0.015, 2, seed ^ 0xDD11);
            if dd_n > 0.58 && th > 26 {
                let pocket_ceil: usize = if dd_n > 0.65 { 16 } else { 14 };
                if dd_n > 0.65 {
                    for y in 11..=pocket_ceil {
                        if y == 11 {
                            chunk.set_block_raw(lx, y, lz, BlockId::Sculk);
                        } else if y < pocket_ceil {
                            let pillar: bool = wx.rem_euclid(5) == 0 && wz.rem_euclid(5) == 0;
                            chunk.set_block_raw(
                                lx,
                                y,
                                lz,
                                if pillar {
                                    BlockId::TuffBricks
                                } else {
                                    BlockId::Air
                                },
                            );
                        } else {
                            chunk.set_block_raw(lx, y, lz, BlockId::Deepslate);
                        }
                    }
                }
                for y in 3..22_usize {
                    let cur: BlockId = chunk.get_block(lx, y, lz);
                    if matches!(cur, BlockId::Deepslate | BlockId::Stone) {
                        let above_air: bool = chunk.get_block(lx, y + 1, lz).is_air();
                        let below_air: bool = chunk.get_block(lx, y - 1, lz).is_air();
                        if above_air
                            || (below_air && hash3d_f32(wx, y as i32, wz, seed ^ 0xDD44) > 0.55)
                        {
                            chunk.set_block_raw(lx, y, lz, BlockId::Sculk);
                        }
                    }
                }
            }
            let lush_n: f32 = fbm_2d(wx_f * 0.016, wz_f * 0.016, 2, seed ^ 0x105C);
            if lush_n > 0.58 && th > 38 {
                if lush_n > 0.65 {
                    chunk.set_block_raw(lx, 22, lz, BlockId::MossBlock);
                    for y in 23..=26_usize {
                        chunk.set_block_raw(lx, y, lz, BlockId::Air);
                    }
                    chunk.set_block_raw(lx, 27, lz, BlockId::MossBlock);
                    if hash2d_f32(wx, wz, seed ^ 0x1099) > 0.90 {
                        chunk.set_block_raw(lx, 26, lz, BlockId::Glowstone);
                    }
                }
                for y in 18..=36_usize {
                    if y + 4 >= th {
                        break;
                    }
                    let cur: BlockId = chunk.get_block(lx, y, lz);
                    if matches!(cur, BlockId::Stone | BlockId::Dirt) {
                        let above_air: bool = chunk.get_block(lx, y + 1, lz).is_air();
                        let below_air: bool = chunk.get_block(lx, y - 1, lz).is_air();
                        if above_air {
                            chunk.set_block_raw(lx, y, lz, BlockId::MossBlock);
                        } else if below_air && hash3d_f32(wx, y as i32, wz, seed ^ 0x10AA) > 0.65 {
                            chunk.set_block_raw(lx, y, lz, BlockId::MossBlock);
                            if y > 20 && hash3d_f32(wx, y as i32, wz, seed ^ 0x10BB) > 0.88 {
                                chunk.set_block_raw(lx, y - 1, lz, BlockId::Glowstone);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Places one clustered 3D random-walk ore or pocket vein inside stone/deepslate strata.
///
/// # Arguments
///
/// - `&mut Chunk` - Target chunk receiving the vein.
/// - `[i32; 3]` - Local vein seed coordinate `[lx, y, lz]`.
/// - `usize` - Number of cluster steps in the vein.
/// - `BlockId` - Ore or pocket block variant to place.
/// - `u32` - Deterministic vein seed.
fn carve_ore_vein(chunk: &mut Chunk, center: [i32; 3], count: usize, ore: BlockId, seed: u32) {
    let mut px: i32 = center[0];
    let mut py: i32 = center[1];
    let mut pz: i32 = center[2];
    let offsets: [[i32; 3]; 6] = [
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ];
    for step in 0..count {
        if px >= 0
            && px < CHUNK_SIZE as i32
            && py >= 3
            && py < CHUNK_HEIGHT as i32 - 2
            && pz >= 0
            && pz < CHUNK_SIZE as i32
        {
            let cur: BlockId = chunk.get_block(px as usize, py as usize, pz as usize);
            if matches!(cur, BlockId::Stone | BlockId::Deepslate) {
                chunk.set_block_raw(px as usize, py as usize, pz as usize, ore);
            }
        }
        let dir_idx: usize =
            (hash3d_f32(px, py + step as i32, pz, seed ^ 0xC3A5) * 6.0) as usize % 6;
        let d: [i32; 3] = offsets[dir_idx];
        px = (px + d[0]).clamp(0, CHUNK_SIZE as i32 - 1);
        py = (py + d[1]).clamp(3, CHUNK_HEIGHT as i32 - 3);
        pz = (pz + d[2]).clamp(0, CHUNK_SIZE as i32 - 1);
    }
}

/// Writes a block at world `(wx, wy, wz)` only if it falls inside `chunk`.
///
/// # Arguments
///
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

/// Populates sanctuary landmarks, procedural structures, trees, surface flora, and villages.
///
/// # Arguments
///
/// - `&mut Chunk` - Target chunk to populate.
/// - `u32` - Deterministic world seed.
/// - `WorldGenType` - Active world generation preset.
fn populate_chunk_structures(chunk: &mut Chunk, seed: u32, gen_type: WorldGenType) {
    let coord: ChunkCoord = chunk.get_coord();
    let is_sanctuary_world: bool = matches!(gen_type, WorldGenType::Normal) && seed == WORLD_SEED;
    if is_sanctuary_world
        && coord.get_cx() >= -2
        && coord.get_cx() <= 3
        && coord.get_cz() >= -1
        && coord.get_cz() <= 3
    {
        build_voxel_pavilion_and_bridge(chunk);
        build_voxel_stone_lantern(chunk, -4, 24);
        build_voxel_stone_lantern(chunk, 22, 26);
        build_voxel_lighthouse_pier(chunk);
        build_voxel_white_building(chunk);
        build_sanctuary_voxel_trees(chunk);
    }
    build_stronghold_end_portal_room(chunk);
    build_ruined_nether_portal(chunk, seed, gen_type);
    build_procedural_world_landmarks(chunk, seed, gen_type);
    let (ox, oz): (i32, i32) = coord.world_origin();
    for lz in 2..(CHUNK_SIZE - 2) {
        let wz: i32 = oz + lz as i32;
        for lx in 2..(CHUNK_SIZE - 2) {
            let wx: i32 = ox + lx as i32;
            if is_sanctuary_world && ((wx - 10) as f32).hypot((wz - 22) as f32) < 42.0 {
                continue;
            }
            if ((wx - 12) as f32).hypot((wz - 5) as f32) < 5.0 {
                continue;
            }
            let h: i32 = chunk.get_terrain_heights()[lz * CHUNK_SIZE + lx] as i32;
            if h <= SEA_LEVEL + 1 || h >= CHUNK_HEIGHT as i32 - 14 {
                continue;
            }
            let ground: BlockId = chunk.get_block(lx, h as usize, lz);
            if !matches!(ground, BlockId::Grass | BlockId::Snow) {
                continue;
            }
            let biome: BiomeId = chunk.biome_at(lx, lz);
            let r: f32 = hash2d_f32(wx, wz, seed ^ 0x51A7);
            match biome {
                BiomeId::CherryGrove if r > 0.972 => {
                    place_voxel_tree(chunk, wx, h + 1, wz, true);
                }
                BiomeId::OakForest if r > 0.970 => {
                    place_voxel_tree(chunk, wx, h + 1, wz, false);
                }
                BiomeId::BirchForest if r > 0.970 => {
                    place_birch_tree(chunk, wx, h + 1, wz);
                }
                BiomeId::Taiga if r > 0.968 => {
                    place_spruce_tree(chunk, wx, h + 1, wz);
                }
                BiomeId::Swamp if r > 0.978 => {
                    place_swamp_oak_tree(chunk, wx, h + 1, wz);
                }
                BiomeId::Plains | BiomeId::LushHills if r > 0.991 => {
                    if r > 0.996 {
                        place_birch_tree(chunk, wx, h + 1, wz);
                    } else {
                        place_voxel_tree(chunk, wx, h + 1, wz, false);
                    }
                }
                _ => {}
            }
        }
    }
    populate_surface_flora(chunk, seed, is_sanctuary_world);
    build_procedural_villages(chunk, seed, gen_type);
}

/// Scatters natural wildflowers (`Poppy`, `Dandelion`) and `TallGrass` across grassy biomes.
///
/// # Arguments
///
/// - `&mut Chunk` - Target chunk receiving flora blocks.
/// - `u32` - Deterministic world seed.
/// - `bool` - Whether the Mirror Lake Sanctuary exclusion zone is active.
fn populate_surface_flora(chunk: &mut Chunk, seed: u32, is_sanctuary_world: bool) {
    let (ox, oz): (i32, i32) = chunk.get_coord().world_origin();
    for lz in 0..CHUNK_SIZE {
        let wz: i32 = oz + lz as i32;
        for lx in 0..CHUNK_SIZE {
            let wx: i32 = ox + lx as i32;
            if is_sanctuary_world && ((wx - 10) as f32).hypot((wz - 22) as f32) < 38.0 {
                continue;
            }
            if ((wx - 12) as f32).hypot((wz - 5) as f32) < 6.0 {
                continue;
            }
            let h: i32 = chunk.get_terrain_heights()[lz * CHUNK_SIZE + lx] as i32;
            if h <= SEA_LEVEL || h >= CHUNK_HEIGHT as i32 - 3 {
                continue;
            }
            let ground: BlockId = chunk.get_block(lx, h as usize, lz);
            let above: BlockId = chunk.get_block(lx, (h + 1) as usize, lz);
            if ground != BlockId::Grass || !above.is_air() {
                continue;
            }
            let biome: BiomeId = chunk.biome_at(lx, lz);
            if !matches!(
                biome,
                BiomeId::Plains
                    | BiomeId::OakForest
                    | BiomeId::BirchForest
                    | BiomeId::CherryGrove
                    | BiomeId::LushHills
                    | BiomeId::Swamp
            ) {
                continue;
            }
            let r: f32 = hash2d_f32(wx, wz, seed ^ 0xF10A);
            let flora: Option<BlockId> = if r > 0.986 {
                Some(BlockId::Poppy)
            } else if r > 0.972 {
                Some(BlockId::Dandelion)
            } else if r > 0.905 {
                Some(BlockId::TallGrass)
            } else {
                None
            };
            if let Some(block) = flora {
                chunk.set_block_raw(lx, (h + 1) as usize, lz, block);
            }
        }
    }
}

/// Builds the MC voxel Chinese lakeside pavilion and wooden bridge over Mirror Lake.
///
/// # Arguments
///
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
///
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
///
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
///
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
///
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

/// Places a classic Minecraft voxel cherry blossom or oak tree centered at `(tx, base_y, tz)`.
///
/// # Arguments
///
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
            0..=2 => 2,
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

/// Places a slender tall white-bark birch tree centered at `(tx, base_y, tz)`.
///
/// # Arguments
///
/// - `&mut Chunk` - Target chunk receiving overlapping blocks.
/// - `i32` - Trunk world X coordinate.
/// - `i32` - Trunk base world Y coordinate.
/// - `i32` - Trunk world Z coordinate.
fn place_birch_tree(chunk: &mut Chunk, tx: i32, base_y: i32, tz: i32) {
    let trunk_h: i32 = 6;
    for dy in 0..trunk_h {
        place_world_in_chunk(chunk, tx, base_y + dy, tz, BlockId::BirchLog);
    }
    let crown_y: i32 = base_y + trunk_h - 2;
    for dy in 0..=3_i32 {
        let rad: i32 = if dy <= 1 { 2 } else { 1 };
        for dz in -rad..=rad {
            for dx in -rad..=rad {
                if dy == 3 && dx.abs() + dz.abs() > 1 {
                    continue;
                }
                if dy == 1 && dx.abs() == 2 && dz.abs() == 2 {
                    continue;
                }
                if dx == 0 && dz == 0 && dy < 2 {
                    continue;
                }
                place_world_in_chunk(chunk, tx + dx, crown_y + dy, tz + dz, BlockId::BirchLeaves);
            }
        }
    }
}

/// Places a tall conical taiga spruce pine tree centered at `(tx, base_y, tz)`.
///
/// # Arguments
///
/// - `&mut Chunk` - Target chunk receiving overlapping blocks.
/// - `i32` - Trunk world X coordinate.
/// - `i32` - Trunk base world Y coordinate.
/// - `i32` - Trunk world Z coordinate.
fn place_spruce_tree(chunk: &mut Chunk, tx: i32, base_y: i32, tz: i32) {
    let trunk_h: i32 = 7;
    for dy in 0..trunk_h {
        place_world_in_chunk(chunk, tx, base_y + dy, tz, BlockId::SpruceLog);
    }
    let layers: [(i32, i32); 6] = [(2, 2), (3, 1), (4, 2), (5, 1), (6, 1), (7, 0)];
    for (dy, rad) in layers {
        for dz in -rad..=rad {
            for dx in -rad..=rad {
                if rad == 2 && dx.abs() == 2 && dz.abs() == 2 {
                    continue;
                }
                if rad == 1 && dy == 6 && dx.abs() + dz.abs() > 1 {
                    continue;
                }
                if dx == 0 && dz == 0 && dy < trunk_h {
                    continue;
                }
                place_world_in_chunk(chunk, tx + dx, base_y + dy, tz + dz, BlockId::SpruceLeaves);
            }
        }
    }
}

/// Places a broad low-canopy swamp oak tree centered at `(tx, base_y, tz)`.
///
/// # Arguments
///
/// - `&mut Chunk` - Target chunk receiving overlapping blocks.
/// - `i32` - Trunk world X coordinate.
/// - `i32` - Trunk base world Y coordinate.
/// - `i32` - Trunk world Z coordinate.
fn place_swamp_oak_tree(chunk: &mut Chunk, tx: i32, base_y: i32, tz: i32) {
    let trunk_h: i32 = 5;
    for dy in 0..trunk_h {
        place_world_in_chunk(chunk, tx, base_y + dy, tz, BlockId::OakLog);
    }
    let crown_y: i32 = base_y + 3;
    for dy in 0..=2_i32 {
        let rad: i32 = if dy < 2 { 2 } else { 1 };
        for dz in -rad..=rad {
            for dx in -rad..=rad {
                if dy == 2 && dx.abs() + dz.abs() > 1 {
                    continue;
                }
                if dx == 0 && dz == 0 && dy < 2 {
                    continue;
                }
                place_world_in_chunk(chunk, tx + dx, crown_y + dy, tz + dz, BlockId::OakLeaves);
            }
        }
    }
}

/// Builds the Overworld Stronghold End Portal Room near `(48, 24, 48)` with 12 frames (3 pre-lit).
///
/// # Arguments
///
/// - `&mut Chunk` - Target Overworld chunk receiving overlapping stronghold blocks.
fn build_stronghold_end_portal_room(chunk: &mut Chunk) {
    let (ox, oz): (i32, i32) = chunk.get_coord().world_origin();
    let cx: i32 = STRONGHOLD_CENTER_X;
    let cy: i32 = STRONGHOLD_CENTER_Y;
    let cz: i32 = STRONGHOLD_CENTER_Z;
    if ox + CHUNK_SIZE as i32 <= cx - 7
        || ox > cx + 7
        || oz + CHUNK_SIZE as i32 <= cz - 7
        || oz > cz + 7
    {
        return;
    }
    for dz in -6..=6_i32 {
        for dx in -6..=6_i32 {
            let wx: i32 = cx + dx;
            let wz: i32 = cz + dz;
            let on_wall: bool = dx.abs() == 6 || dz.abs() == 6;
            let is_corner: bool = dx.abs() == 6 && dz.abs() == 6;
            for wy in (cy - 3)..=(cy + 6) {
                let block: BlockId = if wy == cy - 3 || wy == cy + 6 {
                    BlockId::TuffBricks
                } else if on_wall {
                    if is_corner {
                        BlockId::Deepslate
                    } else if wy == cy + 2 && (dx == 0 || dz == 0) {
                        BlockId::Lantern
                    } else {
                        BlockId::TuffBricks
                    }
                } else if wy == cy - 2 {
                    if dx.abs() <= 1 && dz.abs() <= 1 {
                        BlockId::Lava
                    } else {
                        BlockId::TuffBricks
                    }
                } else {
                    BlockId::Air
                };
                place_world_in_chunk(chunk, wx, wy, wz, block);
            }
        }
    }
    for dz in -2..=2_i32 {
        for dx in -2..=2_i32 {
            if dx.abs() <= 1 && dz.abs() <= 1 {
                continue;
            }
            place_world_in_chunk(chunk, cx + dx, cy - 1, cz + dz, BlockId::TuffBricks);
        }
    }
    for dx in -1..=1_i32 {
        place_world_in_chunk(chunk, cx + dx, cy - 1, cz - 3, BlockId::TuffBricks);
        place_world_in_chunk(chunk, cx + dx, cy - 1, cz - 4, BlockId::Cobblestone);
    }
    for d in -1..=1_i32 {
        let north_b: BlockId = if d == 0 {
            BlockId::EndPortalFrameLit
        } else {
            BlockId::EndPortalFrame
        };
        let south_b: BlockId = if d == 0 {
            BlockId::EndPortalFrameLit
        } else {
            BlockId::EndPortalFrame
        };
        let east_b: BlockId = if d == 0 {
            BlockId::EndPortalFrameLit
        } else {
            BlockId::EndPortalFrame
        };
        place_world_in_chunk(chunk, cx + d, cy, cz - 2, north_b);
        place_world_in_chunk(chunk, cx + d, cy, cz + 2, south_b);
        place_world_in_chunk(chunk, cx + 2, cy, cz + d, east_b);
        place_world_in_chunk(chunk, cx - 2, cy, cz + d, BlockId::EndPortalFrame);
    }
    for d in -2..=2_i32 {
        place_world_in_chunk(chunk, cx - 5, cy - 1, cz + d, BlockId::Bookshelf);
        place_world_in_chunk(chunk, cx - 5, cy, cz + d, BlockId::Bookshelf);
        place_world_in_chunk(chunk, cx + 5, cy - 1, cz + d, BlockId::Bookshelf);
        place_world_in_chunk(chunk, cx + 5, cy, cz + d, BlockId::Bookshelf);
    }
    place_world_in_chunk(chunk, cx - 4, cy - 1, cz - 4, BlockId::EnchantingTable);
    place_world_in_chunk(chunk, cx + 4, cy - 1, cz - 4, BlockId::Chest);
    place_world_in_chunk(chunk, cx - 4, cy + 1, cz - 4, BlockId::Torch);
    place_world_in_chunk(chunk, cx + 4, cy + 1, cz + 4, BlockId::Torch);
}

/// Builds a visible Ruined Nether Portal landmark near `(22, surface, 18)` with Obsidian and Glowstone accents.
///
/// # Arguments
///
/// - `&mut Chunk` - Target Overworld chunk receiving overlapping ruined portal blocks.
/// - `u32` - World generation seed.
/// - `WorldGenType` - Active world generation preset.
fn build_ruined_nether_portal(chunk: &mut Chunk, seed: u32, gen_type: WorldGenType) {
    let (ox, oz): (i32, i32) = chunk.get_coord().world_origin();
    let cx: i32 = 22;
    let cz: i32 = 18;
    if ox + CHUNK_SIZE as i32 <= cx - 4
        || ox > cx + 4
        || oz + CHUNK_SIZE as i32 <= cz - 4
        || oz > cz + 4
    {
        return;
    }
    let (_, raw_h): (BiomeId, i32) = sample_biome_and_height_with_gen(cx, cz, seed, gen_type);
    let base_y: i32 = raw_h.max(SEA_LEVEL + 1).min(CHUNK_HEIGHT as i32 - 12);
    for dz in -2..=2_i32 {
        for dx in -2..=3_i32 {
            let wx: i32 = cx + dx;
            let wz: i32 = cz + dz;
            if dx.abs() == 2 && dz.abs() == 2 {
                continue;
            }
            for fy in (base_y - 6)..base_y {
                place_world_in_chunk(chunk, wx, fy, wz, BlockId::Blackstone);
            }
            let surf: BlockId = if (wx + wz).rem_euclid(5) == 0 {
                BlockId::MagmaBlock
            } else if (wx * 3 + wz).rem_euclid(3) == 0 {
                BlockId::Blackstone
            } else {
                BlockId::Netherrack
            };
            place_world_in_chunk(chunk, wx, base_y, wz, surf);
            for cy in (base_y + 1)..=(base_y + 6) {
                place_world_in_chunk(chunk, wx, cy, wz, BlockId::Air);
            }
        }
    }
    for x in (cx - 1)..=(cx + 2) {
        place_world_in_chunk(chunk, x, base_y + 1, cz, BlockId::Obsidian);
    }
    for y in (base_y + 2)..=(base_y + 5) {
        place_world_in_chunk(chunk, cx - 1, y, cz, BlockId::Obsidian);
    }
    for y in (base_y + 2)..=(base_y + 4) {
        place_world_in_chunk(chunk, cx + 2, y, cz, BlockId::Obsidian);
    }
    place_world_in_chunk(chunk, cx, base_y + 5, cz, BlockId::Obsidian);
    place_world_in_chunk(chunk, cx - 2, base_y + 1, cz, BlockId::Glowstone);
    place_world_in_chunk(chunk, cx + 3, base_y + 1, cz - 1, BlockId::Glowstone);
    place_world_in_chunk(chunk, cx - 1, base_y + 6, cz, BlockId::GoldOre);
    place_world_in_chunk(chunk, cx + 1, base_y + 1, cz + 1, BlockId::Chest);
}

/// Samples the Nether biome at world `(wx, wz)` across all five distinct Nether realms.
///
/// # Arguments
///
/// - `i32` - World X coordinate.
/// - `i32` - World Z coordinate.
/// - `u32` - World generation seed.
///
/// # Returns
///
/// - `BiomeId` - Nether biome classification.
fn sample_nether_biome(wx: i32, wz: i32, seed: u32) -> BiomeId {
    let x: f32 = wx as f32;
    let z: f32 = wz as f32;
    let temp: f32 = fbm_2d(x * 0.011, z * 0.011, 2, seed ^ 0xA11F);
    let humid: f32 = fbm_2d(x * 0.011, z * 0.011, 2, seed ^ 0xB22E);
    if temp < 0.37 {
        BiomeId::SoulSandValley
    } else if temp > 0.63 {
        BiomeId::BasaltDeltas
    } else if humid < 0.40 {
        BiomeId::CrimsonForest
    } else if humid > 0.60 {
        BiomeId::WarpedForest
    } else {
        BiomeId::NetherWastes
    }
}

/// Generates a cavernous Nether chunk with bedrock ceiling/floor, lava sea, 5 biomes, ores, and Fortress.
///
/// # Arguments
///
/// - `ChunkCoord` - Target chunk coordinate.
/// - `u32` - Deterministic world generation seed.
///
/// # Returns
///
/// - `Chunk` - Nether chunk prior to metadata rebuild.
fn generate_nether_chunk(coord: ChunkCoord, seed: u32) -> Chunk {
    let mut chunk: Chunk = Chunk::new_empty_in_dimension(coord, DimensionId::Nether);
    let (ox, oz): (i32, i32) = coord.world_origin();
    let mut density_grid: [f32; 5 * 32 * 5] = [0.0; 5 * 32 * 5];
    for gy in 0..32_usize {
        let wy_f: f32 = (gy * 4) as f32;
        for gz in 0..5_usize {
            let wz_f: f32 = (oz + (gz * 4) as i32) as f32;
            for gx in 0..5_usize {
                let wx_f: f32 = (ox + (gx * 4) as i32) as f32;
                let n1: f32 =
                    value_noise_3d(wx_f * 0.042, wy_f * 0.055, wz_f * 0.042, seed ^ 0x7711);
                let n2: f32 =
                    value_noise_3d(wx_f * 0.088, wy_f * 0.095, wz_f * 0.088, seed ^ 0x8822);
                density_grid[(gy * 5 + gz) * 5 + gx] = n1 * 0.68 + n2 * 0.32;
            }
        }
    }
    let mut biomes: [BiomeId; CHUNK_SIZE * CHUNK_SIZE] =
        [BiomeId::NetherWastes; CHUNK_SIZE * CHUNK_SIZE];
    for lz in 0..CHUNK_SIZE {
        let wz: i32 = oz + lz as i32;
        let wz_f: f32 = wz as f32;
        let gz: usize = lz / 4;
        let fz: f32 = (lz & 3) as f32 * 0.25;
        for lx in 0..CHUNK_SIZE {
            let wx: i32 = ox + lx as i32;
            let wx_f: f32 = wx as f32;
            let gx: usize = lx / 4;
            let fx: f32 = (lx & 3) as f32 * 0.25;
            let biome: BiomeId = sample_nether_biome(wx, wz, seed);
            biomes[lz * CHUNK_SIZE + lx] = biome;
            chunk.set_biome(lx, lz, biome);
            let floor_n: f32 = fbm_2d(wx_f * 0.018, wz_f * 0.018, 2, seed ^ 0x3141);
            let ceil_n: f32 = fbm_2d(wx_f * 0.018, wz_f * 0.018, 2, seed ^ 0x5926);
            let floor_y: f32 = 24.0 + floor_n * 26.0;
            let ceil_y: f32 = 96.0 + ceil_n * 18.0;
            let spawn_dist: f32 = wx_f.hypot(wz_f);
            chunk.set_terrain_height(lx, lz, floor_y.round().clamp(24.0, 60.0) as u8);
            chunk.set_block_raw(lx, 0, lz, BlockId::Bedrock);
            chunk.set_block_raw(lx, CHUNK_HEIGHT - 1, lz, BlockId::Bedrock);
            chunk.set_block_raw(lx, CHUNK_HEIGHT - 2, lz, BlockId::Bedrock);
            for y in 1..=2_usize {
                let b: BlockId = if hash3d_f32(wx, y as i32, wz, seed ^ 0x1234) < 0.55 {
                    BlockId::Bedrock
                } else {
                    BlockId::Netherrack
                };
                chunk.set_block_raw(lx, y, lz, b);
            }
            for y in 124..=125_usize {
                let b: BlockId = if hash3d_f32(wx, y as i32, wz, seed ^ 0x4321) < 0.60 {
                    BlockId::Bedrock
                } else {
                    BlockId::Netherrack
                };
                chunk.set_block_raw(lx, y, lz, b);
            }
            let base_rock: BlockId = match biome {
                BiomeId::BasaltDeltas => {
                    if hash2d_f32(wx, wz, seed ^ 0xBA5A) > 0.45 {
                        BlockId::Blackstone
                    } else {
                        BlockId::Basalt
                    }
                }
                BiomeId::SoulSandValley => {
                    if hash2d_f32(wx, wz, seed ^ 0x5011) > 0.50 {
                        BlockId::SoulSoil
                    } else {
                        BlockId::Netherrack
                    }
                }
                _ => BlockId::Netherrack,
            };
            for y in 3..124_usize {
                let yi: i32 = y as i32;
                let gy: usize = (y / 4).min(30);
                let fy: f32 = (y & 3) as f32 * 0.25;
                let i000: usize = (gy * 5 + gz) * 5 + gx;
                let i100: usize = i000 + 1;
                let i001: usize = i000 + 5;
                let i101: usize = i001 + 1;
                let i010: usize = i000 + 25;
                let i110: usize = i010 + 1;
                let i011: usize = i010 + 5;
                let i111: usize = i011 + 1;
                let x00: f32 = lerp(density_grid[i000], density_grid[i100], fx);
                let x10: f32 = lerp(density_grid[i010], density_grid[i110], fx);
                let x01: f32 = lerp(density_grid[i001], density_grid[i101], fx);
                let x11: f32 = lerp(density_grid[i011], density_grid[i111], fx);
                let n3d: f32 = lerp(lerp(x00, x10, fy), lerp(x01, x11, fy), fz);
                let floor_bias: f32 = ((floor_y - yi as f32) / 14.0).clamp(-0.35, 0.55);
                let ceil_bias: f32 = ((yi as f32 - ceil_y) / 14.0).clamp(-0.35, 0.55);
                let mut solid: bool = (n3d + floor_bias + ceil_bias) > 0.56;
                if spawn_dist < 9.5 && (NETHER_SPAWN_Y + 1..=NETHER_SPAWN_Y + 12).contains(&yi) {
                    solid = false;
                }
                let block: BlockId = if solid {
                    let is_delta_magma: bool = biome == BiomeId::BasaltDeltas
                        && yi <= NETHER_LAVA_LEVEL + 4
                        && hash3d_f32(wx, yi, wz, seed ^ 0x7A6A) > 0.78;
                    let is_shore_magma: bool = (NETHER_LAVA_LEVEL - 1..=NETHER_LAVA_LEVEL + 2)
                        .contains(&yi)
                        && hash3d_f32(wx, yi, wz, seed ^ 0x6A6A) > 0.85;
                    if is_delta_magma || is_shore_magma {
                        BlockId::MagmaBlock
                    } else {
                        base_rock
                    }
                } else if yi <= NETHER_LAVA_LEVEL {
                    BlockId::Lava
                } else {
                    BlockId::Air
                };
                chunk.set_block_raw(lx, y, lz, block);
            }
            for y in (NETHER_LAVA_LEVEL as usize + 1)..94_usize {
                let cur: BlockId = chunk.get_block(lx, y, lz);
                let above: BlockId = chunk.get_block(lx, y + 1, lz);
                if cur.is_solid() && above.is_air() {
                    let top: BlockId = match biome {
                        BiomeId::CrimsonForest => BlockId::CrimsonNylium,
                        BiomeId::WarpedForest => BlockId::WarpedNylium,
                        BiomeId::SoulSandValley => {
                            if hash2d_f32(wx, wz, seed ^ 0x5A1D) > 0.42 {
                                BlockId::SoulSand
                            } else {
                                BlockId::SoulSoil
                            }
                        }
                        BiomeId::BasaltDeltas => {
                            if hash2d_f32(wx, wz, seed ^ 0xBABA) > 0.50 {
                                BlockId::Basalt
                            } else {
                                BlockId::Blackstone
                            }
                        }
                        _ => cur,
                    };
                    chunk.set_block_raw(lx, y, lz, top);
                }
            }
        }
    }
    place_nether_ores(&mut chunk, seed);
    for lz in 2..(CHUNK_SIZE - 2) {
        let wz: i32 = oz + lz as i32;
        for lx in 2..(CHUNK_SIZE - 2) {
            let wx: i32 = ox + lx as i32;
            let biome: BiomeId = biomes[lz * CHUNK_SIZE + lx];
            let r: f32 = hash2d_f32(wx, wz, seed ^ 0xF011);
            if matches!(biome, BiomeId::CrimsonForest | BiomeId::WarpedForest) && r > 0.945 {
                let is_warped: bool = biome == BiomeId::WarpedForest;
                for y in (NETHER_LAVA_LEVEL as usize + 2)..82_usize {
                    let g: BlockId = chunk.get_block(lx, y, lz);
                    let expected: BlockId = if is_warped {
                        BlockId::WarpedNylium
                    } else {
                        BlockId::CrimsonNylium
                    };
                    if g == expected
                        && chunk.get_block(lx, y + 1, lz).is_air()
                        && chunk.get_block(lx, y + 6, lz).is_air()
                        && chunk.get_block(lx, y + 9, lz).is_air()
                    {
                        place_nether_fungus(&mut chunk, wx, y as i32 + 1, wz, is_warped, seed);
                        break;
                    }
                }
            } else if biome == BiomeId::SoulSandValley && r > 0.955 {
                for y in (NETHER_LAVA_LEVEL as usize + 2)..84_usize {
                    if matches!(
                        chunk.get_block(lx, y, lz),
                        BlockId::SoulSand | BlockId::SoulSoil
                    ) && chunk.get_block(lx, y + 1, lz).is_air()
                    {
                        if r > 0.978 {
                            for dy in 1..=7_usize {
                                if y + dy < 118 {
                                    chunk.set_block_raw(lx, y + dy, lz, BlockId::Basalt);
                                }
                            }
                        } else {
                            chunk.set_block_raw(lx, y + 1, lz, BlockId::SoulTorch);
                        }
                        break;
                    }
                }
            } else if biome == BiomeId::BasaltDeltas && r > 0.940 {
                for y in (NETHER_LAVA_LEVEL as usize + 1)..84_usize {
                    if matches!(
                        chunk.get_block(lx, y, lz),
                        BlockId::Basalt | BlockId::Blackstone
                    ) && chunk.get_block(lx, y + 1, lz).is_air()
                    {
                        let spire_h: usize = 3 + ((r * 100.0) as usize % 5);
                        for dy in 1..=spire_h {
                            if y + dy < 118 {
                                chunk.set_block_raw(lx, y + dy, lz, BlockId::Basalt);
                            }
                        }
                        break;
                    }
                }
            }
            if hash2d_f32(wx, wz, seed ^ 0x610E) > 0.978 {
                for y in (72..118_usize).rev() {
                    if chunk.get_block(lx, y, lz).is_solid()
                        && chunk.get_block(lx, y - 1, lz).is_air()
                    {
                        for dz_g in -1..=1_i32 {
                            for dx_g in -1..=1_i32 {
                                let drop_h: i32 = if dx_g == 0 && dz_g == 0 {
                                    3
                                } else if dx_g.abs() + dz_g.abs() == 1 {
                                    2
                                } else {
                                    1
                                };
                                for dy_g in 1..=drop_h {
                                    place_world_in_chunk(
                                        &mut chunk,
                                        wx + dx_g,
                                        y as i32 - dy_g,
                                        wz + dz_g,
                                        BlockId::Glowstone,
                                    );
                                }
                            }
                        }
                        break;
                    }
                }
            }
        }
    }
    build_nether_fortress(&mut chunk);
    build_nether_arrival_pad(&mut chunk);
    chunk
}

/// Places a giant Crimson or Warped Nether fungus tree centered at `(tx, base_y, tz)`.
///
/// # Arguments
///
/// - `&mut Chunk` - Target Nether chunk.
/// - `i32` - Trunk world X coordinate.
/// - `i32` - Trunk base world Y coordinate.
/// - `i32` - Trunk world Z coordinate.
/// - `bool` - When `true`, uses Warped Stem and Warped Wart; otherwise Crimson.
/// - `u32` - Deterministic seed for height variation.
fn place_nether_fungus(
    chunk: &mut Chunk,
    tx: i32,
    base_y: i32,
    tz: i32,
    is_warped: bool,
    seed: u32,
) {
    let stem: BlockId = if is_warped {
        BlockId::WarpedStem
    } else {
        BlockId::CrimsonStem
    };
    let wart: BlockId = if is_warped {
        BlockId::WarpedWartBlock
    } else {
        BlockId::NetherWartBlock
    };
    let trunk_h: i32 = 5 + (hash2d_f32(tx, tz, seed ^ 0xF165) * 4.0) as i32;
    for dy in 0..trunk_h {
        place_world_in_chunk(chunk, tx, base_y + dy, tz, stem);
    }
    let cap_y: i32 = base_y + trunk_h - 2;
    for dy in 0..=3_i32 {
        let rad: i32 = if dy <= 1 { 2 } else { 1 };
        for dz in -rad..=rad {
            for dx in -rad..=rad {
                if dy == 3 && dx.abs() + dz.abs() > 1 {
                    continue;
                }
                if dx == 0 && dz == 0 && dy < 2 {
                    continue;
                }
                let mat: BlockId = if dy == 1 && (dx.abs() == 1 && dz == 0) {
                    BlockId::Glowstone
                } else {
                    wart
                };
                place_world_in_chunk(chunk, tx + dx, cap_y + dy, tz + dz, mat);
            }
        }
    }
}

/// Populates `NetherQuartzOre`, `NetherGoldOre`, and deep `AncientDebris` veins inside a Nether chunk.
///
/// # Arguments
///
/// - `&mut Chunk` - Target Nether chunk.
/// - `u32` - Deterministic world seed.
fn place_nether_ores(chunk: &mut Chunk, seed: u32) {
    let coord: ChunkCoord = chunk.get_coord();
    let cx: i32 = coord.get_cx();
    let cz: i32 = coord.get_cz();
    let specs: [(BlockId, i32, i32, usize, usize, u32); 3] = [
        (BlockId::NetherQuartzOre, 12, 114, 14, 7, 0x9101),
        (BlockId::NetherGoldOre, 14, 108, 10, 6, 0x9202),
        (BlockId::AncientDebris, 8, 24, 3, 2, 0x9303),
    ];
    let offsets: [[i32; 3]; 6] = [
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ];
    for (ore, min_y, max_y, veins, size, salt) in specs {
        let span: i32 = (max_y - min_y).max(1);
        for v in 0..veins {
            let vi: i32 = v as i32;
            let vs: u32 = seed ^ salt ^ (v as u32).wrapping_mul(0x9E37_79B9);
            let mut px: i32 = (hash3d_f32(cx, vi, cz, vs ^ 0x11) * 14.0) as i32 + 1;
            let mut pz: i32 = (hash3d_f32(cx, vi, cz, vs ^ 0x22) * 14.0) as i32 + 1;
            let mut py: i32 = min_y + (hash3d_f32(cx, vi, cz, vs ^ 0x33) * span as f32) as i32;
            for step in 0..size {
                let cur: BlockId = chunk.get_block(px as usize, py as usize, pz as usize);
                if matches!(
                    cur,
                    BlockId::Netherrack | BlockId::Blackstone | BlockId::Basalt
                ) {
                    chunk.set_block_raw(px as usize, py as usize, pz as usize, ore);
                }
                let dir_idx: usize =
                    (hash3d_f32(px, py + step as i32, pz, vs ^ 0xC3A5) * 6.0) as usize % 6;
                let d: [i32; 3] = offsets[dir_idx];
                px = (px + d[0]).clamp(0, CHUNK_SIZE as i32 - 1);
                py = (py + d[1]).clamp(min_y, max_y);
                pz = (pz + d[2]).clamp(0, CHUNK_SIZE as i32 - 1);
            }
        }
    }
}

/// Builds the iconic Nether Brick Fortress with bridge columns, Soul Torches, and Blaze deck near `(28, 44, 0)`.
///
/// # Arguments
///
/// - `&mut Chunk` - Target Nether chunk receiving overlapping fortress blocks.
fn build_nether_fortress(chunk: &mut Chunk) {
    let (ox, oz): (i32, i32) = chunk.get_coord().world_origin();
    let out_x: bool = ox + CHUNK_SIZE as i32 <= 10 || ox > 46;
    let out_z: bool = oz + CHUNK_SIZE as i32 <= -18 || oz > 18;
    if out_x || out_z {
        return;
    }
    let deck_y: i32 = 44;
    for x in 12..=44_i32 {
        for z in -2..=2_i32 {
            place_world_in_chunk(chunk, x, deck_y, z, BlockId::NetherBricks);
            let rail: bool = z.abs() == 2;
            for wy in 1..=6_i32 {
                let b: BlockId = if rail && wy == 1 {
                    BlockId::NetherBricks
                } else if rail && wy == 2 && x.rem_euclid(4) == 0 {
                    BlockId::SoulTorch
                } else {
                    BlockId::Air
                };
                place_world_in_chunk(chunk, x, deck_y + wy, z, b);
            }
        }
        if x.rem_euclid(10) == 2 {
            for py in 18..deck_y {
                for dz in -1..=1_i32 {
                    for dx in -1..=1_i32 {
                        place_world_in_chunk(chunk, x + dx, py, dz, BlockId::NetherBricks);
                    }
                }
            }
        }
    }
    for z in -16..=16_i32 {
        for x in 26..=30_i32 {
            place_world_in_chunk(chunk, x, deck_y, z, BlockId::NetherBricks);
            let rail: bool = x == 26 || x == 30;
            for wy in 1..=6_i32 {
                let b: BlockId = if rail && wy == 1 {
                    BlockId::NetherBricks
                } else if rail && wy == 2 && z.rem_euclid(5) == 0 {
                    BlockId::SoulTorch
                } else {
                    BlockId::Air
                };
                place_world_in_chunk(chunk, x, deck_y + wy, z, b);
            }
        }
    }
    let fx: i32 = 28;
    for dz in -5..=5_i32 {
        for dx in -5..=5_i32 {
            let wx: i32 = fx + dx;
            let on_edge: bool = dx.abs() == 5 || dz.abs() == 5;
            let is_corner: bool = dx.abs() == 5 && dz.abs() == 5;
            place_world_in_chunk(chunk, wx, deck_y, dz, BlockId::NetherBricks);
            for wy in 1..=8_i32 {
                let is_brick: bool = (is_corner && wy <= 7)
                    || (on_edge && (wy == 1 || wy == 5) && dx.abs() > 1 && dz.abs() > 1)
                    || (wy == 4 && dx.abs() <= 3 && dz.abs() <= 3);
                let b: BlockId = if is_brick {
                    BlockId::NetherBricks
                } else {
                    BlockId::Air
                };
                place_world_in_chunk(chunk, wx, deck_y + wy, dz, b);
            }
        }
    }
    place_world_in_chunk(chunk, fx, deck_y + 5, 0, BlockId::MagmaBlock);
    place_world_in_chunk(chunk, fx + 2, deck_y + 5, 2, BlockId::SoulTorch);
    place_world_in_chunk(chunk, fx - 2, deck_y + 5, 2, BlockId::SoulTorch);
    place_world_in_chunk(chunk, fx + 2, deck_y + 5, -2, BlockId::SoulTorch);
    place_world_in_chunk(chunk, fx - 2, deck_y + 5, -2, BlockId::SoulTorch);
    place_world_in_chunk(chunk, fx + 3, deck_y + 1, 3, BlockId::Chest);
    place_world_in_chunk(chunk, fx - 3, deck_y + 1, 3, BlockId::NetherWartBlock);
    place_world_in_chunk(chunk, fx - 3, deck_y + 1, 4, BlockId::SoulSand);
}

/// Builds the safe Nether arrival landing platform and lit Obsidian return portal near `(0, 48, 0)`.
///
/// # Arguments
///
/// - `&mut Chunk` - Target Nether chunk receiving overlapping arrival pad blocks.
fn build_nether_arrival_pad(chunk: &mut Chunk) {
    let (ox, oz): (i32, i32) = chunk.get_coord().world_origin();
    let out_x: bool = ox + CHUNK_SIZE as i32 <= -4 || ox > 12;
    let out_z: bool = oz + CHUNK_SIZE as i32 <= -4 || oz > 4;
    if out_x || out_z {
        return;
    }
    for z in -2..=2_i32 {
        for x in -2..=2_i32 {
            let pad: BlockId = if x.abs() == 2 || z.abs() == 2 {
                BlockId::Obsidian
            } else {
                BlockId::NetherBricks
            };
            place_world_in_chunk(chunk, x, NETHER_SPAWN_Y, z, pad);
            if x.abs() == 2 && z.abs() == 2 {
                for py in 24..NETHER_SPAWN_Y {
                    place_world_in_chunk(chunk, x, py, z, BlockId::NetherBricks);
                }
            }
            for wy in 1..=6_i32 {
                place_world_in_chunk(chunk, x, NETHER_SPAWN_Y + wy, z, BlockId::Air);
            }
        }
    }
    for x in 4..=12_i32 {
        let step_y: i32 = NETHER_SPAWN_Y - ((x - 3) / 2).min(4);
        for z in -1..=1_i32 {
            place_world_in_chunk(chunk, x, step_y, z, BlockId::NetherBricks);
            for wy in 1..=4_i32 {
                place_world_in_chunk(chunk, x, step_y + wy, z, BlockId::Air);
            }
        }
    }
    for z in -2..=1_i32 {
        place_world_in_chunk(chunk, 3, NETHER_SPAWN_Y, z, BlockId::Obsidian);
        place_world_in_chunk(chunk, 3, NETHER_SPAWN_Y + 4, z, BlockId::Obsidian);
    }
    for y in (NETHER_SPAWN_Y + 1)..=(NETHER_SPAWN_Y + 3) {
        place_world_in_chunk(chunk, 3, y, -2, BlockId::Obsidian);
        place_world_in_chunk(chunk, 3, y, 1, BlockId::Obsidian);
        place_world_in_chunk(chunk, 3, y, -1, BlockId::NetherPortal);
        place_world_in_chunk(chunk, 3, y, 0, BlockId::NetherPortal);
    }
    place_world_in_chunk(chunk, -2, NETHER_SPAWN_Y + 1, -2, BlockId::SoulTorch);
    place_world_in_chunk(chunk, -2, NETHER_SPAWN_Y + 1, 2, BlockId::SoulTorch);
}

/// Samples the Heaven Aether biome at world `(wx, wz)` across all three celestial sky realms.
///
/// # Arguments
///
/// - `i32` - World X coordinate.
/// - `i32` - World Z coordinate.
/// - `u32` - World generation seed.
///
/// # Returns
///
/// - `BiomeId` - Heaven biome classification.
fn sample_heaven_biome(wx: i32, wz: i32, seed: u32) -> BiomeId {
    let x: f32 = wx as f32;
    let z: f32 = wz as f32;
    if x.hypot(z) < 18.0 || (x - 32.0).hypot(z - 20.0) < 16.0 {
        return BiomeId::CelestialSanctuary;
    }
    let n: f32 = fbm_2d(x * 0.015, z * 0.015, 2, seed ^ 0xAE11);
    if n < 0.44 {
        BiomeId::AetherHighlands
    } else if n > 0.56 {
        BiomeId::GoldenMeadow
    } else {
        BiomeId::CelestialSanctuary
    }
}

/// Generates a Heaven Aether sky chunk with floating archipelagos, Aercloud layers, ores, trees, and temples.
///
/// # Arguments
///
/// - `ChunkCoord` - Target chunk coordinate.
/// - `u32` - Deterministic world generation seed.
///
/// # Returns
///
/// - `Chunk` - Heaven chunk prior to metadata rebuild.
fn generate_heaven_chunk(coord: ChunkCoord, seed: u32) -> Chunk {
    let mut chunk: Chunk = Chunk::new_empty_in_dimension(coord, DimensionId::Heaven);
    let (ox, oz): (i32, i32) = coord.world_origin();
    for lz in 0..CHUNK_SIZE {
        let wz: i32 = oz + lz as i32;
        let wz_f: f32 = wz as f32;
        for lx in 0..CHUNK_SIZE {
            let wx: i32 = ox + lx as i32;
            let wx_f: f32 = wx as f32;
            let biome: BiomeId = sample_heaven_biome(wx, wz, seed);
            chunk.set_biome(lx, lz, biome);
            let cloud_n: f32 = fbm_2d(wx_f * 0.022, wz_f * 0.022, 2, seed ^ 0xC10D);
            let d_cloud_anchor: f32 = (wx_f - 6.0).hypot(wz_f - 4.0);
            if cloud_n > 0.54 || d_cloud_anchor < 11.0 {
                let cloud_mid: i32 = 38 + ((cloud_n * 5.0) as i32).clamp(0, 4);
                let cloud_mat: BlockId = if cloud_n > 0.65 || d_cloud_anchor < 5.0 {
                    BlockId::GoldAercloud
                } else {
                    BlockId::BlueAercloud
                };
                for cy in (cloud_mid - 1).max(36)..=(cloud_mid + 1).min(44) {
                    chunk.set_block_raw(lx, cy as usize, lz, cloud_mat);
                }
            }
            let d_home: f32 = wx_f.hypot(wz_f);
            let d_temple: f32 = (wx_f - 32.0).hypot(wz_f - 20.0);
            let island_n: f32 = fbm_2d(wx_f * 0.014, wz_f * 0.014, 3, seed ^ 0xAE74);
            let rolling: f32 = fbm_2d(wx_f * 0.026, wz_f * 0.026, 2, seed ^ 0xAE99);
            let home_t: f32 = ((22.0 - d_home) / 22.0).clamp(0.0, 1.0);
            let temple_t: f32 = ((18.0 - d_temple) / 18.0).clamp(0.0, 1.0);
            let proc_t: f32 = ((island_n - 0.48) / 0.45).clamp(0.0, 1.0);
            let strength: f32 = home_t.max(temple_t).max(proc_t);
            if strength > 0.04 {
                let mut top_y: f32 = 66.0 + strength * 24.0 + rolling * 10.0;
                if home_t > 0.35 {
                    top_y = lerp(
                        top_y,
                        HEAVEN_SPAWN_Y as f32,
                        fade(((home_t - 0.35) / 0.35).clamp(0.0, 1.0)),
                    );
                }
                if temple_t > 0.35 {
                    top_y = lerp(
                        top_y,
                        76.0,
                        fade(((temple_t - 0.35) / 0.35).clamp(0.0, 1.0)),
                    );
                }
                let top_i: i32 = top_y.round().clamp(60.0, 104.0) as i32;
                let depth: i32 = (4.0 + strength * 14.0 + rolling * 3.0).round() as i32;
                let bot_i: i32 = (top_i - depth).max(56);
                chunk.set_terrain_height(lx, lz, top_i as u8);
                for y in bot_i..=top_i {
                    let b: BlockId = if y == top_i {
                        BlockId::AetherGrass
                    } else if y >= top_i - 2 {
                        BlockId::AetherDirt
                    } else {
                        BlockId::Holystone
                    };
                    chunk.set_block_raw(lx, y as usize, lz, b);
                }
            } else {
                chunk.set_terrain_height(lx, lz, 0);
            }
        }
    }
    place_heaven_ores(&mut chunk, seed);
    for lz in 2..(CHUNK_SIZE - 2) {
        let wz: i32 = oz + lz as i32;
        for lx in 2..(CHUNK_SIZE - 2) {
            let wx: i32 = ox + lx as i32;
            let th: i32 = chunk.get_terrain_heights()[lz * CHUNK_SIZE + lx] as i32;
            if !(60..=102).contains(&th) {
                continue;
            }
            if (wx as f32).hypot(wz as f32) < 10.0
                || ((wx - 32) as f32).hypot((wz - 20) as f32) < 11.0
            {
                continue;
            }
            if chunk.get_block(lx, th as usize, lz) != BlockId::AetherGrass {
                continue;
            }
            let biome: BiomeId = chunk.biome_at(lx, lz);
            let r: f32 = hash2d_f32(wx, wz, seed ^ 0xAE55);
            if r > 0.962 {
                let is_golden: bool = match biome {
                    BiomeId::GoldenMeadow => true,
                    BiomeId::CelestialSanctuary => r > 0.972,
                    _ => r > 0.986,
                };
                place_heaven_tree(&mut chunk, wx, th + 1, wz, is_golden);
            } else if r > 0.915 {
                let flora: BlockId = if r > 0.945 {
                    BlockId::Dandelion
                } else {
                    BlockId::TallGrass
                };
                chunk.set_block_raw(lx, (th + 1) as usize, lz, flora);
            }
        }
    }
    build_heaven_sanctuary(&mut chunk);
    build_heaven_sun_temple(&mut chunk);
    chunk
}

/// Places a Golden Oak or Skyroot tree on a floating Heaven Aether island.
///
/// # Arguments
///
/// - `&mut Chunk` - Target Heaven chunk.
/// - `i32` - Trunk world X coordinate.
/// - `i32` - Trunk base world Y coordinate.
/// - `i32` - Trunk world Z coordinate.
/// - `bool` - When `true`, builds a Golden Oak; otherwise builds a Skyroot tree.
fn place_heaven_tree(chunk: &mut Chunk, tx: i32, base_y: i32, tz: i32, is_golden: bool) {
    let log: BlockId = if is_golden {
        BlockId::GoldenOakLog
    } else {
        BlockId::SkyrootLog
    };
    let leaves: BlockId = if is_golden {
        BlockId::GoldenOakLeaves
    } else {
        BlockId::SkyrootLeaves
    };
    let trunk_h: i32 = if is_golden { 6 } else { 5 };
    for dy in 0..trunk_h {
        place_world_in_chunk(chunk, tx, base_y + dy, tz, log);
    }
    let crown_y: i32 = base_y + trunk_h - 2;
    for dy in 0..=3_i32 {
        let rad: i32 = if dy <= 1 { 2 } else { 1 };
        for dz in -rad..=rad {
            for dx in -rad..=rad {
                if dy == 3 && dx.abs() + dz.abs() > 1 {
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

/// Populates `AmbrosiumOre`, `ZaniteOre`, and `GravititeOre` inside Heaven Holystone island cores.
///
/// # Arguments
///
/// - `&mut Chunk` - Target Heaven chunk.
/// - `u32` - Deterministic world seed.
fn place_heaven_ores(chunk: &mut Chunk, seed: u32) {
    let coord: ChunkCoord = chunk.get_coord();
    let cx: i32 = coord.get_cx();
    let cz: i32 = coord.get_cz();
    let specs: [(BlockId, i32, i32, usize, usize, u32); 3] = [
        (BlockId::AmbrosiumOre, 58, 98, 14, 6, 0xA101),
        (BlockId::ZaniteOre, 56, 88, 10, 5, 0xA202),
        (BlockId::GravititeOre, 56, 74, 8, 4, 0xA303),
    ];
    let offsets: [[i32; 3]; 6] = [
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ];
    for (ore, min_y, max_y, veins, size, salt) in specs {
        let span: i32 = (max_y - min_y).max(1);
        for v in 0..veins {
            let vi: i32 = v as i32;
            let vs: u32 = seed ^ salt ^ (v as u32).wrapping_mul(0x9E37_79B9);
            let mut px: i32 = (hash3d_f32(cx, vi, cz, vs ^ 0x11) * 14.0) as i32 + 1;
            let mut pz: i32 = (hash3d_f32(cx, vi, cz, vs ^ 0x22) * 14.0) as i32 + 1;
            let mut py: i32 = min_y + (hash3d_f32(cx, vi, cz, vs ^ 0x33) * span as f32) as i32;
            for step in 0..size {
                if chunk.get_block(px as usize, py as usize, pz as usize) == BlockId::Holystone {
                    chunk.set_block_raw(px as usize, py as usize, pz as usize, ore);
                }
                let dir_idx: usize =
                    (hash3d_f32(px, py + step as i32, pz, vs ^ 0xC3A5) * 6.0) as usize % 6;
                let d: [i32; 3] = offsets[dir_idx];
                px = (px + d[0]).clamp(0, CHUNK_SIZE as i32 - 1);
                py = (py + d[1]).clamp(min_y, max_y);
                pz = (pz + d[2]).clamp(0, CHUNK_SIZE as i32 - 1);
            }
        }
    }
}

/// Builds the Heaven Sky Sanctuary arrival colonnade and return Heaven Portal near `(0, 74, 0)`.
///
/// # Arguments
///
/// - `&mut Chunk` - Target Heaven chunk receiving overlapping sanctuary blocks.
fn build_heaven_sanctuary(chunk: &mut Chunk) {
    let (ox, oz): (i32, i32) = chunk.get_coord().world_origin();
    let out_x: bool = ox + CHUNK_SIZE as i32 <= -8 || ox > 8;
    let out_z: bool = oz + CHUNK_SIZE as i32 <= -8 || oz > 8;
    if out_x || out_z {
        return;
    }
    let y0: i32 = HEAVEN_SPAWN_Y;
    for z in -6..=6_i32 {
        for x in -6..=6_i32 {
            if x.abs() == 6 && z.abs() == 6 {
                continue;
            }
            let floor: BlockId = if (x + z).rem_euclid(2) == 0 {
                BlockId::AetherMarble
            } else {
                BlockId::HolystoneBricks
            };
            place_world_in_chunk(chunk, x, y0 - 1, z, BlockId::Holystone);
            place_world_in_chunk(chunk, x, y0, z, floor);
            for wy in 1..=8_i32 {
                place_world_in_chunk(chunk, x, y0 + wy, z, BlockId::Air);
            }
            let is_pillar: bool =
                (x.abs() == 5 && (z == -5 || z == 0 || z == 5)) || (z.abs() == 5 && x == 0);
            if is_pillar {
                for wy in 1..=5_i32 {
                    place_world_in_chunk(chunk, x, y0 + wy, z, BlockId::AetherMarble);
                }
                place_world_in_chunk(chunk, x, y0 + 6, z, BlockId::Sunstone);
            }
        }
    }
    for z in -2..=1_i32 {
        place_world_in_chunk(chunk, 4, y0, z, BlockId::Glowstone);
        place_world_in_chunk(chunk, 4, y0 + 4, z, BlockId::Glowstone);
    }
    for y in (y0 + 1)..=(y0 + 3) {
        place_world_in_chunk(chunk, 4, y, -2, BlockId::Glowstone);
        place_world_in_chunk(chunk, 4, y, 1, BlockId::Glowstone);
        place_world_in_chunk(chunk, 4, y, -1, BlockId::HeavenPortal);
        place_world_in_chunk(chunk, 4, y, 0, BlockId::HeavenPortal);
    }
}

/// Builds the celestial Sun Temple colonnade and blazing Sunstone shrine near `(32, 76, 20)`.
///
/// # Arguments
///
/// - `&mut Chunk` - Target Heaven chunk receiving overlapping Sun Temple blocks.
fn build_heaven_sun_temple(chunk: &mut Chunk) {
    let (ox, oz): (i32, i32) = chunk.get_coord().world_origin();
    let cx: i32 = 32;
    let cz: i32 = 20;
    let y0: i32 = 76;
    if ox + CHUNK_SIZE as i32 <= cx - 9
        || ox > cx + 9
        || oz + CHUNK_SIZE as i32 <= cz - 9
        || oz > cz + 9
    {
        return;
    }
    for dz in -7..=7_i32 {
        for dx in -7..=7_i32 {
            let wx: i32 = cx + dx;
            let wz: i32 = cz + dz;
            let floor: BlockId = if dx.abs() <= 2 && dz.abs() <= 2 {
                BlockId::Sunstone
            } else if (dx + dz).rem_euclid(2) == 0 {
                BlockId::AetherMarble
            } else {
                BlockId::HolystoneBricks
            };
            place_world_in_chunk(chunk, wx, y0 - 1, wz, BlockId::HolystoneBricks);
            place_world_in_chunk(chunk, wx, y0, wz, floor);
            for wy in 1..=10_i32 {
                place_world_in_chunk(chunk, wx, y0 + wy, wz, BlockId::Air);
            }
            let on_col: bool = (dx.abs() == 6 && dz.rem_euclid(3) == 0)
                || (dz.abs() == 6 && dx.rem_euclid(3) == 0);
            if on_col {
                for wy in 1..=7_i32 {
                    place_world_in_chunk(chunk, wx, y0 + wy, wz, BlockId::AetherMarble);
                }
            }
            if dx.abs() == 6 || dz.abs() == 6 {
                place_world_in_chunk(chunk, wx, y0 + 8, wz, BlockId::HolystoneBricks);
            }
            if dx.abs() <= 5 && dz.abs() <= 5 {
                let roof_mat: BlockId = if dx.abs() <= 1 && dz.abs() <= 1 {
                    BlockId::Sunstone
                } else if (dx + dz).rem_euclid(3) == 0 {
                    BlockId::Glowstone
                } else {
                    BlockId::AetherMarble
                };
                place_world_in_chunk(chunk, wx, y0 + 9, wz, roof_mat);
            }
        }
    }
    place_world_in_chunk(chunk, cx, y0 + 1, cz, BlockId::AetherMarble);
    place_world_in_chunk(chunk, cx, y0 + 2, cz, BlockId::Sunstone);
    place_world_in_chunk(chunk, cx, y0 + 10, cz, BlockId::Sunstone);
    place_world_in_chunk(chunk, cx, y0 + 11, cz, BlockId::Glowstone);
    place_world_in_chunk(chunk, cx - 3, y0 + 1, cz - 3, BlockId::EnchantingTable);
    place_world_in_chunk(chunk, cx + 3, y0 + 1, cz + 3, BlockId::Chest);
    place_world_in_chunk(chunk, cx - 4, y0 + 1, cz - 4, BlockId::Bookshelf);
    place_world_in_chunk(chunk, cx + 4, y0 + 1, cz - 4, BlockId::GoldenOakPlanks);
}

/// Samples the End dimension biome at world `(wx, wz)`.
///
/// # Arguments
///
/// - `i32` - World X coordinate.
/// - `i32` - World Z coordinate.
/// - `u32` - World generation seed.
///
/// # Returns
///
/// - `BiomeId` - End biome classification (`EndMainIsland`, `EndHighlands`, or `EndBarrens`).
fn sample_end_biome(wx: i32, wz: i32, seed: u32) -> BiomeId {
    let x: f32 = wx as f32;
    let z: f32 = wz as f32;
    let dist: f32 = x.hypot(z);
    if dist <= 52.0 {
        return BiomeId::EndMainIsland;
    }
    if dist > 88.0 {
        let city_dist: f32 = (x - 112.0).hypot(z);
        let outer_n: f32 = fbm_2d(x * 0.017, z * 0.017, 3, seed ^ 0xE1D0);
        if city_dist < 22.0 || outer_n > 0.50 {
            return BiomeId::EndHighlands;
        }
    }
    BiomeId::EndBarrens
}

/// Generates an End chunk with cosmic void, main island, 10 Obsidian Pillars, Exit Fountain, and outer cities.
///
/// # Arguments
///
/// - `ChunkCoord` - Target chunk coordinate.
/// - `u32` - Deterministic world generation seed.
///
/// # Returns
///
/// - `Chunk` - End chunk prior to metadata rebuild.
fn generate_end_chunk(coord: ChunkCoord, seed: u32) -> Chunk {
    let mut chunk: Chunk = Chunk::new_empty_in_dimension(coord, DimensionId::End);
    let (ox, oz): (i32, i32) = coord.world_origin();
    for lz in 0..CHUNK_SIZE {
        let wz: i32 = oz + lz as i32;
        let wz_f: f32 = wz as f32;
        for lx in 0..CHUNK_SIZE {
            let wx: i32 = ox + lx as i32;
            let wx_f: f32 = wx as f32;
            let dist: f32 = wx_f.hypot(wz_f);
            let biome: BiomeId = sample_end_biome(wx, wz, seed);
            chunk.set_biome(lx, lz, biome);
            if dist < 52.0 {
                let wobble: f32 = (fbm_2d(wx_f * 0.04, wz_f * 0.04, 2, seed ^ 0xE001) - 0.5) * 6.5;
                let radius: f32 = 46.0 + wobble;
                if dist < radius {
                    let norm_r: f32 = (dist / radius).clamp(0.0, 1.0);
                    let relief: f32 = fbm_2d(wx_f * 0.032, wz_f * 0.032, 2, seed ^ 0xE002);
                    let mut top_f: f32 = 52.0 + (1.0 - norm_r * norm_r) * 4.5 + relief * 2.5;
                    if dist < 9.0 {
                        top_f = END_FOUNTAIN_Y as f32 - 1.0;
                    }
                    let d_pad: f32 = wx_f.hypot(wz_f - END_ARRIVAL_Z as f32);
                    if d_pad < 5.0 {
                        top_f = END_ARRIVAL_Y as f32;
                    }
                    let top_y: i32 = top_f.round().clamp(52.0, 58.0) as i32;
                    let bot_y: i32 = (top_y as f32 - 4.0 - (1.0 - norm_r * norm_r) * 20.0)
                        .round()
                        .max(26.0) as i32;
                    chunk.set_terrain_height(lx, lz, top_y as u8);
                    for y in bot_y..=top_y {
                        chunk.set_block_raw(lx, y as usize, lz, BlockId::EndStone);
                    }
                } else {
                    chunk.set_terrain_height(lx, lz, 0);
                }
            } else if dist > 88.0 {
                let city_dist: f32 = (wx_f - 112.0).hypot(wz_f);
                let outer_n: f32 = fbm_2d(wx_f * 0.017, wz_f * 0.017, 3, seed ^ 0xE1D0);
                let city_t: f32 = ((20.0 - city_dist) / 20.0).clamp(0.0, 1.0);
                let proc_t: f32 = ((outer_n - 0.49) / 0.45).clamp(0.0, 1.0);
                let strength: f32 = city_t.max(proc_t);
                if strength > 0.05 {
                    let mut top_f: f32 = 54.0 + strength * 14.0;
                    if city_t > 0.4 {
                        top_f = lerp(top_f, 60.0, fade(((city_t - 0.4) / 0.4).clamp(0.0, 1.0)));
                    }
                    let top_y: i32 = top_f.round().clamp(52.0, 70.0) as i32;
                    let bot_y: i32 = (top_y - (4.0 + strength * 12.0).round() as i32).max(38);
                    chunk.set_terrain_height(lx, lz, top_y as u8);
                    for y in bot_y..=top_y {
                        chunk.set_block_raw(lx, y as usize, lz, BlockId::EndStone);
                    }
                } else {
                    chunk.set_terrain_height(lx, lz, 0);
                }
            } else {
                chunk.set_terrain_height(lx, lz, 0);
            }
        }
    }
    build_end_obsidian_pillars(&mut chunk);
    build_end_exit_fountain(&mut chunk);
    build_end_arrival_pad(&mut chunk);
    for lz in 2..(CHUNK_SIZE - 2) {
        let wz: i32 = oz + lz as i32;
        for lx in 2..(CHUNK_SIZE - 2) {
            let wx: i32 = ox + lx as i32;
            let dist: f32 = (wx as f32).hypot(wz as f32);
            if dist <= 90.0 || ((wx - 112) as f32).hypot(wz as f32) < 10.0 {
                continue;
            }
            let th: i32 = chunk.get_terrain_heights()[lz * CHUNK_SIZE + lx] as i32;
            if !(52..=72).contains(&th) || chunk.get_block(lx, th as usize, lz) != BlockId::EndStone
            {
                continue;
            }
            if hash2d_f32(wx, wz, seed ^ 0xC405) > 0.968 {
                place_chorus_tree(&mut chunk, wx, th + 1, wz, seed);
            }
        }
    }
    build_purpur_end_cities(&mut chunk, seed);
    chunk
}

/// Builds the ring of 10 Obsidian Pillars around `(0, 0)` each topped with Bedrock and an End Crystal.
///
/// # Arguments
///
/// - `&mut Chunk` - Target End chunk receiving overlapping pillar blocks.
fn build_end_obsidian_pillars(chunk: &mut Chunk) {
    let (ox, oz): (i32, i32) = chunk.get_coord().world_origin();
    let out_x: bool = ox + CHUNK_SIZE as i32 <= -32 || ox > 32;
    let out_z: bool = oz + CHUNK_SIZE as i32 <= -32 || oz > 32;
    if out_x || out_z {
        return;
    }
    for i in 0..END_PILLAR_COUNT {
        let angle: f32 = (i as f32) * TAU / END_PILLAR_COUNT as f32;
        let px: i32 = (angle.cos() * END_PILLAR_RADIUS).round() as i32;
        let pz: i32 = (angle.sin() * END_PILLAR_RADIUS).round() as i32;
        if ox + CHUNK_SIZE as i32 <= px - 2
            || ox > px + 2
            || oz + CHUNK_SIZE as i32 <= pz - 2
            || oz > pz + 2
        {
            continue;
        }
        let top_y: i32 = 68 + (i as i32 % 5) * 6;
        for y in 44..=top_y {
            for dz in -1..=1_i32 {
                for dx in -1..=1_i32 {
                    place_world_in_chunk(chunk, px + dx, y, pz + dz, BlockId::Obsidian);
                }
            }
        }
        for dz in -1..=1_i32 {
            for dx in -1..=1_i32 {
                place_world_in_chunk(chunk, px + dx, top_y + 1, pz + dz, BlockId::Air);
                place_world_in_chunk(chunk, px + dx, top_y + 2, pz + dz, BlockId::Air);
            }
        }
        place_world_in_chunk(chunk, px, top_y + 1, pz, BlockId::Bedrock);
        place_world_in_chunk(chunk, px, top_y + 2, pz, BlockId::EndCrystal);
    }
}

/// Builds the central Bedrock Exit Portal Fountain at `(0, 55, 0)` with rim and 4-block center pillar.
///
/// # Arguments
///
/// - `&mut Chunk` - Target End chunk receiving overlapping fountain blocks.
fn build_end_exit_fountain(chunk: &mut Chunk) {
    let (ox, oz): (i32, i32) = chunk.get_coord().world_origin();
    let out_x: bool = ox + CHUNK_SIZE as i32 <= -4 || ox > 4;
    let out_z: bool = oz + CHUNK_SIZE as i32 <= -4 || oz > 4;
    if out_x || out_z {
        return;
    }
    for dz in -3..=3_i32 {
        for dx in -3..=3_i32 {
            if dx * dx + dz * dz <= 9 {
                place_world_in_chunk(chunk, dx, END_FOUNTAIN_Y - 1, dz, BlockId::Bedrock);
                for wy in 0..=8_i32 {
                    place_world_in_chunk(chunk, dx, END_FOUNTAIN_Y + wy, dz, BlockId::Air);
                }
            }
            let on_rim: bool = dx.abs() <= 2
                && dz.abs() <= 2
                && (dx.abs() == 2 || dz.abs() == 2)
                && !(dx.abs() == 2 && dz.abs() == 2);
            if on_rim {
                place_world_in_chunk(chunk, dx, END_FOUNTAIN_Y, dz, BlockId::Bedrock);
            }
        }
    }
    for y in END_FOUNTAIN_Y..=(END_FOUNTAIN_Y + 3) {
        place_world_in_chunk(chunk, 0, y, 0, BlockId::Bedrock);
    }
    place_world_in_chunk(chunk, 1, END_FOUNTAIN_Y + 2, 0, BlockId::EndRod);
    place_world_in_chunk(chunk, -1, END_FOUNTAIN_Y + 2, 0, BlockId::EndRod);
    place_world_in_chunk(chunk, 0, END_FOUNTAIN_Y + 2, 1, BlockId::EndRod);
    place_world_in_chunk(chunk, 0, END_FOUNTAIN_Y + 2, -1, BlockId::EndRod);
}

/// Builds the 5x5 Obsidian arrival pad near `(0, 56, 36)` facing the central Obsidian Pillars.
///
/// # Arguments
///
/// - `&mut Chunk` - Target End chunk receiving overlapping arrival pad blocks.
fn build_end_arrival_pad(chunk: &mut Chunk) {
    let (ox, oz): (i32, i32) = chunk.get_coord().world_origin();
    if ox + CHUNK_SIZE as i32 <= -3
        || ox > 3
        || oz + CHUNK_SIZE as i32 <= END_ARRIVAL_Z - 3
        || oz > END_ARRIVAL_Z + 3
    {
        return;
    }
    for dz in -2..=2_i32 {
        for dx in -2..=2_i32 {
            place_world_in_chunk(
                chunk,
                dx,
                END_ARRIVAL_Y,
                END_ARRIVAL_Z + dz,
                BlockId::Obsidian,
            );
            for wy in 1..=5_i32 {
                place_world_in_chunk(
                    chunk,
                    dx,
                    END_ARRIVAL_Y + wy,
                    END_ARRIVAL_Z + dz,
                    BlockId::Air,
                );
            }
        }
    }
}

/// Places a branching Chorus Plant stalk topped with glowing Chorus Flower buds on an outer End island.
///
/// # Arguments
///
/// - `&mut Chunk` - Target End chunk.
/// - `i32` - Root world X coordinate.
/// - `i32` - Root base world Y coordinate.
/// - `i32` - Root world Z coordinate.
/// - `u32` - Deterministic seed controlling branching shape.
fn place_chorus_tree(chunk: &mut Chunk, tx: i32, base_y: i32, tz: i32, seed: u32) {
    let trunk_h: i32 = 3 + (hash2d_f32(tx, tz, seed ^ 0xC411) * 3.0) as i32;
    for dy in 0..trunk_h {
        place_world_in_chunk(chunk, tx, base_y + dy, tz, BlockId::ChorusPlant);
    }
    let split_y: i32 = base_y + trunk_h;
    place_world_in_chunk(chunk, tx, split_y, tz, BlockId::ChorusPlant);
    let dirs: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    for (idx, (dx, dz)) in dirs.into_iter().enumerate() {
        let r: f32 = hash3d_f32(tx, idx as i32, tz, seed ^ 0xC422);
        if r > 0.35 {
            let bx: i32 = tx + dx;
            let bz: i32 = tz + dz;
            let arm_h: i32 = 2 + (r * 3.0) as i32;
            place_world_in_chunk(chunk, bx, split_y, bz, BlockId::ChorusPlant);
            for ay in 1..arm_h {
                place_world_in_chunk(chunk, bx, split_y + ay, bz, BlockId::ChorusPlant);
            }
            place_world_in_chunk(chunk, bx, split_y + arm_h, bz, BlockId::ChorusFlower);
        }
    }
    place_world_in_chunk(chunk, tx, split_y + 1, tz, BlockId::ChorusPlant);
    place_world_in_chunk(chunk, tx, split_y + 2, tz, BlockId::ChorusFlower);
}

/// Places Purpur End Cities on outer End Highlands islands overlapping `chunk`.
///
/// # Arguments
///
/// - `&mut Chunk` - Target End chunk receiving overlapping End City blocks.
/// - `u32` - Deterministic world generation seed.
fn build_purpur_end_cities(chunk: &mut Chunk, seed: u32) {
    build_purpur_end_city(chunk, 112, 60, 0);
    let coord: ChunkCoord = chunk.get_coord();
    let grid: i32 = 6;
    let base_gx: i32 = coord.get_cx().div_euclid(grid);
    let base_gz: i32 = coord.get_cz().div_euclid(grid);
    for dgz in -1..=1_i32 {
        for dgx in -1..=1_i32 {
            let gx: i32 = base_gx + dgx;
            let gz: i32 = base_gz + dgz;
            if hash2d_f32(gx, gz, seed ^ 0xEC17) < 0.55 {
                continue;
            }
            let cx: i32 = gx * grid * CHUNK_SIZE as i32 + 48;
            let cz: i32 = gz * grid * CHUNK_SIZE as i32 + 48;
            if (cx as f32).hypot(cz as f32) < 110.0 || ((cx - 112) as f32).hypot(cz as f32) < 36.0 {
                continue;
            }
            let outer_n: f32 = fbm_2d(cx as f32 * 0.017, cz as f32 * 0.017, 3, seed ^ 0xE1D0);
            if outer_n > 0.54 {
                let base_y: i32 = (54.0 + ((outer_n - 0.49) / 0.45).clamp(0.0, 1.0) * 14.0)
                    .round()
                    .clamp(56.0, 68.0) as i32;
                build_purpur_end_city(chunk, cx, base_y, cz);
            }
        }
    }
}

/// Builds a Purpur End City tower with End Stone Bricks foundation, End Rods, and Shulker Box vault.
///
/// # Arguments
///
/// - `&mut Chunk` - Target End chunk receiving overlapping tower blocks.
/// - `i32` - City tower center world X coordinate.
/// - `i32` - Ground foundation world Y coordinate.
/// - `i32` - City tower center world Z coordinate.
fn build_purpur_end_city(chunk: &mut Chunk, cx: i32, base_y: i32, cz: i32) {
    let (ox, oz): (i32, i32) = chunk.get_coord().world_origin();
    if ox + CHUNK_SIZE as i32 <= cx - 6
        || ox > cx + 6
        || oz + CHUNK_SIZE as i32 <= cz - 6
        || oz > cz + 6
    {
        return;
    }
    for dz in -4..=4_i32 {
        for dx in -4..=4_i32 {
            for fy in (base_y - 3)..=base_y {
                place_world_in_chunk(chunk, cx + dx, fy, cz + dz, BlockId::EndStoneBricks);
            }
        }
    }
    for wy in 1..=12_i32 {
        let y: i32 = base_y + wy;
        let rad: i32 = if wy <= 7 { 3 } else { 4 };
        for dz in -rad..=rad {
            for dx in -rad..=rad {
                let on_wall: bool = dx.abs() == rad || dz.abs() == rad;
                let door: bool = dz == -rad && dx == 0 && wy <= 2;
                let mat: BlockId = if wy == 8 || wy == 12 {
                    BlockId::PurpurBlock
                } else if on_wall && !door {
                    if (dx + dz + wy).rem_euclid(3) == 0 {
                        BlockId::EndStoneBricks
                    } else {
                        BlockId::PurpurBlock
                    }
                } else {
                    BlockId::Air
                };
                place_world_in_chunk(chunk, cx + dx, y, cz + dz, mat);
            }
        }
    }
    place_world_in_chunk(chunk, cx - 2, base_y + 9, cz - 2, BlockId::ShulkerBox);
    place_world_in_chunk(chunk, cx + 2, base_y + 9, cz + 2, BlockId::ShulkerBox);
    place_world_in_chunk(chunk, cx, base_y + 9, cz, BlockId::EnderChest);
    for (dx, dz) in [(-4, -4), (4, -4), (-4, 4), (4, 4)] {
        place_world_in_chunk(chunk, cx + dx, base_y + 13, cz + dz, BlockId::EndRod);
    }
    place_world_in_chunk(chunk, cx, base_y + 13, cz, BlockId::PurpurBlock);
    place_world_in_chunk(chunk, cx, base_y + 14, cz, BlockId::EndRod);
}

/// Generates deterministic explorable world landmarks on a 6x6 chunk grid outside spawn.
///
/// # Arguments
///
/// - `&mut Chunk` - Target chunk receiving overlapping landmark blocks.
/// - `u32` - Deterministic world seed.
/// - `WorldGenType` - Active world generation preset.
fn build_procedural_world_landmarks(chunk: &mut Chunk, seed: u32, gen_type: WorldGenType) {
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
            let (biome, ground_y): (BiomeId, i32) =
                sample_biome_and_height_with_gen(cx, cz, seed, gen_type);
            if matches!(biome, BiomeId::Ocean | BiomeId::River) || ground_y <= SEA_LEVEL + 1 {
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
///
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
///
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
                        place_world_in_chunk(chunk, cx + dx, fy, cz + dz, BlockId::Sandstone);
                    }
                    place_world_in_chunk(chunk, cx + dx, y, cz + dz, BlockId::Sandstone);
                } else if on_shell && !door {
                    let mat: BlockId = if step == 6 {
                        BlockId::CopperBlock
                    } else if step == 3 && (dx.abs() == rad && dz.abs() == rad) {
                        BlockId::Lantern
                    } else if step % 2 == 0 {
                        BlockId::Sandstone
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
///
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

/// Evaluates whether village grid cell `(gx, gz)` hosts a procedural village and returns its center.
///
/// # Arguments
///
/// - `i32` - Village grid cell X index.
/// - `i32` - Village grid cell Z index.
/// - `u32` - World generation seed.
/// - `WorldGenType` - Active world generation preset.
///
/// # Returns
///
/// - `Option<(i32, i32, BiomeId)>` - Village center `(vx, vz)` and biome when valid.
pub(crate) fn village_center_in_cell(
    gx: i32,
    gz: i32,
    seed: u32,
    gen_type: WorldGenType,
) -> Option<(i32, i32, BiomeId)> {
    if matches!(gen_type, WorldGenType::Flat) {
        return None;
    }
    let roll: f32 = hash2d_f32(gx, gz, seed ^ 0x517C_C1B7);
    if roll < 0.25 {
        return None;
    }
    let ox_f: f32 = hash2d_f32(gx, gz, seed ^ 0x2F6E_2B10);
    let oz_f: f32 = hash2d_f32(gx, gz, seed ^ 0x89A1_4D35);
    let cell_blocks: i32 = VILLAGE_GRID_CHUNKS * CHUNK_SIZE as i32;
    let vx: i32 = gx * cell_blocks + 32 + (ox_f * 64.0) as i32;
    let vz: i32 = gz * cell_blocks + 32 + (oz_f * 64.0) as i32;
    if ((vx - 10) as f32).hypot((vz - 22) as f32) < 76.0 {
        return None;
    }
    let (biome, ground_y): (BiomeId, i32) =
        sample_biome_and_height_with_gen(vx, vz, seed, gen_type);
    if !matches!(biome, BiomeId::Plains | BiomeId::Taiga | BiomeId::Desert) {
        return None;
    }
    if ground_y <= SEA_LEVEL + 1 || ground_y >= CHUNK_HEIGHT as i32 - 22 {
        return None;
    }
    Some((vx, vz, biome))
}

/// Builds deterministic procedural Plains, Taiga, and Desert villages overlapping `chunk`.
///
/// # Arguments
///
/// - `&mut Chunk` - Target chunk receiving village blocks.
/// - `u32` - Deterministic world seed.
/// - `WorldGenType` - Active world generation preset.
fn build_procedural_villages(chunk: &mut Chunk, seed: u32, gen_type: WorldGenType) {
    let coord: ChunkCoord = chunk.get_coord();
    let (ox, oz): (i32, i32) = coord.world_origin();
    let base_gx: i32 = coord.get_cx().div_euclid(VILLAGE_GRID_CHUNKS);
    let base_gz: i32 = coord.get_cz().div_euclid(VILLAGE_GRID_CHUNKS);
    for dgz in -1..=1_i32 {
        for dgx in -1..=1_i32 {
            let Some((vx, vz, biome)) =
                village_center_in_cell(base_gx + dgx, base_gz + dgz, seed, gen_type)
            else {
                continue;
            };
            if (vx - (ox + 8)).abs() > 28 || (vz - (oz + 8)).abs() > 28 {
                continue;
            }
            let (_, well_y): (BiomeId, i32) =
                sample_biome_and_height_with_gen(vx, vz, seed, gen_type);
            build_village_paths(chunk, vx, vz, biome, seed, gen_type);
            build_village_well(chunk, vx, well_y, vz, biome);
            let cottage_offsets: [(i32, i32); 4] = [(-10, -8), (10, -8), (-10, 9), (10, 9)];
            for (variant, (dx, dz)) in cottage_offsets.into_iter().enumerate() {
                let cx: i32 = vx + dx;
                let cz: i32 = vz + dz;
                let (_, gy): (BiomeId, i32) =
                    sample_biome_and_height_with_gen(cx, cz, seed, gen_type);
                if gy > SEA_LEVEL && gy < CHUNK_HEIGHT as i32 - 16 {
                    build_village_cottage(chunk, cx, gy, cz, biome, variant);
                }
            }
        }
    }
}

/// Lays village gravel or sandstone crossroads radiating from the central water well.
///
/// # Arguments
///
/// - `&mut Chunk` - Target chunk receiving path blocks.
/// - `i32` - Village center X coordinate.
/// - `i32` - Village center Z coordinate.
/// - `BiomeId` - Village biome theme.
/// - `u32` - World generation seed.
/// - `WorldGenType` - Active world generation preset.
fn build_village_paths(
    chunk: &mut Chunk,
    vx: i32,
    vz: i32,
    biome: BiomeId,
    seed: u32,
    gen_type: WorldGenType,
) {
    let path_mat: BlockId = if biome == BiomeId::Desert {
        BlockId::Sandstone
    } else {
        BlockId::Gravel
    };
    for d in -15..=15_i32 {
        for w in -1..=1_i32 {
            let (_, hy1): (BiomeId, i32) =
                sample_biome_and_height_with_gen(vx + d, vz + w, seed, gen_type);
            if hy1 > SEA_LEVEL {
                place_world_in_chunk(chunk, vx + d, hy1, vz + w, path_mat);
                place_world_in_chunk(chunk, vx + d, hy1 + 1, vz + w, BlockId::Air);
            }
            let (_, hy2): (BiomeId, i32) =
                sample_biome_and_height_with_gen(vx + w, vz + d, seed, gen_type);
            if hy2 > SEA_LEVEL {
                place_world_in_chunk(chunk, vx + w, hy2, vz + d, path_mat);
                place_world_in_chunk(chunk, vx + w, hy2 + 1, vz + d, BlockId::Air);
            }
        }
    }
}

/// Builds a village central stone or sandstone water well with canopy posts and warm torchlight.
///
/// # Arguments
///
/// - `&mut Chunk` - Target chunk receiving overlapping well blocks.
/// - `i32` - Well center world X coordinate.
/// - `i32` - Ground surface world Y coordinate.
/// - `i32` - Well center world Z coordinate.
/// - `BiomeId` - Village biome theme.
fn build_village_well(chunk: &mut Chunk, cx: i32, base_y: i32, cz: i32, biome: BiomeId) {
    let stone: BlockId = if biome == BiomeId::Desert {
        BlockId::Sandstone
    } else {
        BlockId::Cobblestone
    };
    let post: BlockId = match biome {
        BiomeId::Desert => BlockId::Sandstone,
        BiomeId::Taiga => BlockId::SpruceLog,
        _ => BlockId::OakLog,
    };
    let roof: BlockId = match biome {
        BiomeId::Desert => BlockId::Sandstone,
        BiomeId::Taiga => BlockId::SprucePlanks,
        _ => BlockId::OakPlanks,
    };
    for dz in -2..=2_i32 {
        for dx in -2..=2_i32 {
            for fy in (base_y - 3)..=base_y {
                place_world_in_chunk(chunk, cx + dx, fy, cz + dz, stone);
            }
            let inner: bool = dx.abs() <= 1 && dz.abs() <= 1;
            let rim: bool = dx.abs() == 2 || dz.abs() == 2;
            if inner {
                place_world_in_chunk(chunk, cx + dx, base_y - 1, cz + dz, BlockId::Water);
                place_world_in_chunk(chunk, cx + dx, base_y, cz + dz, BlockId::Water);
                for cy in 1..=3_i32 {
                    place_world_in_chunk(chunk, cx + dx, base_y + cy, cz + dz, BlockId::Air);
                }
            } else if rim {
                place_world_in_chunk(chunk, cx + dx, base_y + 1, cz + dz, stone);
                if dx.abs() == 2 && dz.abs() == 2 {
                    place_world_in_chunk(chunk, cx + dx, base_y + 2, cz + dz, post);
                    place_world_in_chunk(chunk, cx + dx, base_y + 3, cz + dz, post);
                }
            }
            place_world_in_chunk(chunk, cx + dx, base_y + 4, cz + dz, roof);
        }
    }
    place_world_in_chunk(chunk, cx + 2, base_y + 2, cz, BlockId::Torch);
    place_world_in_chunk(chunk, cx - 2, base_y + 2, cz, BlockId::Torch);
}

/// Builds one cozy biome-styled village cottage with sloped roof, windows, torches, and functional stations.
///
/// # Arguments
///
/// - `&mut Chunk` - Target chunk receiving overlapping cottage blocks.
/// - `i32` - Cottage center world X coordinate.
/// - `i32` - Floor ground world Y coordinate.
/// - `i32` - Cottage center world Z coordinate.
/// - `BiomeId` - Village biome theme.
/// - `usize` - Cottage interior layout index in `0..4`.
fn build_village_cottage(
    chunk: &mut Chunk,
    cx: i32,
    base_y: i32,
    cz: i32,
    biome: BiomeId,
    variant: usize,
) {
    let (foundation, wall, corner_log, roof): (BlockId, BlockId, BlockId, BlockId) = match biome {
        BiomeId::Desert => (
            BlockId::Sandstone,
            BlockId::Sandstone,
            BlockId::Sandstone,
            BlockId::Sandstone,
        ),
        BiomeId::Taiga => (
            BlockId::Cobblestone,
            BlockId::SprucePlanks,
            BlockId::SpruceLog,
            BlockId::Deepslate,
        ),
        _ => (
            BlockId::Cobblestone,
            BlockId::OakPlanks,
            BlockId::OakLog,
            BlockId::OakPlanks,
        ),
    };
    let door_z: i32 = if variant < 2 { 3 } else { -3 };
    for dz in -3..=3_i32 {
        for dx in -3..=3_i32 {
            for fy in (base_y - 4)..=base_y {
                place_world_in_chunk(chunk, cx + dx, fy, cz + dz, foundation);
            }
            let on_edge: bool = dx.abs() == 3 || dz.abs() == 3;
            let is_corner: bool = dx.abs() == 3 && dz.abs() == 3;
            let is_door: bool = dz == door_z && dx == 0;
            for wy in 1..=4_i32 {
                let y: i32 = base_y + wy;
                if on_edge {
                    if is_door && wy <= 2 {
                        place_world_in_chunk(chunk, cx + dx, y, cz + dz, BlockId::Air);
                    } else if is_corner {
                        place_world_in_chunk(chunk, cx + dx, y, cz + dz, corner_log);
                    } else if wy == 2 && (dx == 0 || dz == 0) && !is_door {
                        place_world_in_chunk(chunk, cx + dx, y, cz + dz, BlockId::Glass);
                    } else {
                        place_world_in_chunk(chunk, cx + dx, y, cz + dz, wall);
                    }
                } else {
                    place_world_in_chunk(chunk, cx + dx, y, cz + dz, BlockId::Air);
                }
            }
        }
    }
    for layer in 0..=3_i32 {
        let rx_lim: i32 = 4 - layer;
        let ry: i32 = base_y + 5 + layer;
        for dz in -4..=4_i32 {
            for dx in -rx_lim..=rx_lim {
                let on_slope: bool = dx.abs() == rx_lim || layer == 3;
                if on_slope {
                    place_world_in_chunk(chunk, cx + dx, ry, cz + dz, roof);
                } else if dz.abs() == 3 {
                    place_world_in_chunk(chunk, cx + dx, ry, cz + dz, wall);
                } else {
                    place_world_in_chunk(chunk, cx + dx, ry, cz + dz, BlockId::Air);
                }
            }
        }
    }
    place_world_in_chunk(chunk, cx - 1, base_y + 3, cz + door_z, BlockId::Torch);
    place_world_in_chunk(chunk, cx + 1, base_y + 3, cz + door_z, BlockId::Torch);
    place_world_in_chunk(chunk, cx, base_y + 3, cz, BlockId::Torch);
    match variant % 4 {
        0 => {
            place_world_in_chunk(chunk, cx - 2, base_y + 1, cz - 2, BlockId::CraftingTable);
            place_world_in_chunk(chunk, cx + 2, base_y + 1, cz - 2, BlockId::Chest);
            place_world_in_chunk(chunk, cx - 2, base_y + 1, cz + 1, BlockId::Bed);
        }
        1 => {
            place_world_in_chunk(chunk, cx - 2, base_y + 1, cz - 2, BlockId::Furnace);
            place_world_in_chunk(chunk, cx - 1, base_y + 1, cz - 2, BlockId::LitFurnace);
            place_world_in_chunk(chunk, cx + 2, base_y + 1, cz - 2, BlockId::Chest);
        }
        2 => {
            place_world_in_chunk(chunk, cx - 2, base_y + 1, cz + 2, BlockId::Bed);
            place_world_in_chunk(chunk, cx + 2, base_y + 1, cz + 2, BlockId::CraftingTable);
            place_world_in_chunk(chunk, cx + 2, base_y + 1, cz - 1, BlockId::Furnace);
        }
        _ => {
            place_world_in_chunk(chunk, cx - 2, base_y + 1, cz + 2, BlockId::Chest);
            place_world_in_chunk(chunk, cx + 2, base_y + 1, cz + 2, BlockId::Furnace);
            place_world_in_chunk(chunk, cx - 2, base_y + 1, cz - 1, BlockId::Bed);
        }
    }
}

/// Applies all persistent gameplay deltas belonging to `coord` onto `chunk` and rebuilds metadata once.
///
/// # Arguments
///
/// - `&HashMap<[i32; 3], (BlockId, u8)>` - World-wide recorded block and fluid edits.
/// - `ChunkCoord` - Coordinate of `chunk`.
/// - `&mut Chunk` - Newly generated chunk receiving recorded edits.
///
/// # Returns
///
/// - `bool` - `true` when at least one delta was applied.
pub(crate) fn apply_recorded_deltas_to_chunk(
    modified: &HashMap<[i32; 3], (BlockId, u8)>,
    coord: ChunkCoord,
    chunk: &mut Chunk,
) -> bool {
    if modified.is_empty() {
        return false;
    }
    let (ox, oz): (i32, i32) = coord.world_origin();
    let mut applied: bool = false;
    for (&[wx, wy, wz], &(block, fluid_level)) in modified {
        let lx: i32 = wx - ox;
        let lz: i32 = wz - oz;
        if lx >= 0
            && lx < CHUNK_SIZE as i32
            && lz >= 0
            && lz < CHUNK_SIZE as i32
            && wy >= 0
            && wy < CHUNK_HEIGHT as i32
        {
            chunk.set_block_and_fluid_raw(
                lx as usize,
                wy as usize,
                lz as usize,
                block,
                fluid_level,
            );
            applied = true;
        }
    }
    if applied {
        chunk.rebuild_metadata();
        chunk.set_revision(chunk.get_revision().wrapping_add(1));
    }
    applied
}

/// Runs fast two-pass 3D BFS voxel skylight and block-light propagation over one chunk.
///
/// # Arguments
///
/// - `&[BlockId]` - Flat voxel block array of length `CHUNK_VOLUME`.
/// - `&[[u8; 3]]` - Local coordinates `[lx, y, lz]` of every emissive block in the chunk.
/// - `bool` - Whether skylight propagates downward from the sky in this chunk's dimension.
/// - `&mut [u8]` - Output packed light buffer (`sky << 4 | block`) of length `CHUNK_VOLUME`.
pub(crate) fn compute_chunk_light(
    blocks: &[BlockId],
    emissives: &[[u8; 3]],
    has_sky: bool,
    light_levels: &mut [u8],
) {
    light_levels.fill(0);
    let mut queue: VecDeque<u16> = VecDeque::with_capacity(2048);
    if has_sky {
        let mut col_blocker: [u8; CHUNK_SIZE * CHUNK_SIZE] = [0; CHUNK_SIZE * CHUNK_SIZE];
        for lz in 0..CHUNK_SIZE {
            for lx in 0..CHUNK_SIZE {
                let mut sky: u8 = LIGHT_MAX_LEVEL;
                let mut top_blocker: u8 = 0;
                for y in (0..CHUNK_HEIGHT).rev() {
                    let idx: usize = Chunk::idx(lx, y, lz);
                    let op: u8 = blocks[idx].light_opacity();
                    if op > 0 && top_blocker == 0 {
                        top_blocker = y as u8;
                    }
                    if op >= LIGHT_MAX_LEVEL {
                        break;
                    }
                    if op > 0 {
                        sky = sky.saturating_sub(op);
                        if sky == 0 {
                            break;
                        }
                    }
                    light_levels[idx] = sky << LIGHT_SKY_SHIFT;
                }
                col_blocker[lz * CHUNK_SIZE + lx] = top_blocker;
            }
        }
        for lz in 0..CHUNK_SIZE {
            for lx in 0..CHUNK_SIZE {
                let mut seed_top: usize = col_blocker[lz * CHUNK_SIZE + lx] as usize;
                if lx > 0 {
                    seed_top = seed_top.max(col_blocker[lz * CHUNK_SIZE + (lx - 1)] as usize);
                }
                if lx + 1 < CHUNK_SIZE {
                    seed_top = seed_top.max(col_blocker[lz * CHUNK_SIZE + (lx + 1)] as usize);
                }
                if lz > 0 {
                    seed_top = seed_top.max(col_blocker[(lz - 1) * CHUNK_SIZE + lx] as usize);
                }
                if lz + 1 < CHUNK_SIZE {
                    seed_top = seed_top.max(col_blocker[(lz + 1) * CHUNK_SIZE + lx] as usize);
                }
                let max_y: usize = (seed_top + 1).min(CHUNK_HEIGHT - 1);
                for y in 0..=max_y {
                    let idx: usize = Chunk::idx(lx, y, lz);
                    let cur_sky: u8 = light_levels[idx] >> LIGHT_SKY_SHIFT;
                    if cur_sky <= 1 {
                        continue;
                    }
                    let need_push: bool = (lx > 0
                        && blocks[idx - 1].light_opacity() < LIGHT_MAX_LEVEL
                        && (light_levels[idx - 1] >> LIGHT_SKY_SHIFT) + 1 < cur_sky)
                        || (lx + 1 < CHUNK_SIZE
                            && blocks[idx + 1].light_opacity() < LIGHT_MAX_LEVEL
                            && (light_levels[idx + 1] >> LIGHT_SKY_SHIFT) + 1 < cur_sky)
                        || (lz > 0
                            && blocks[idx - CHUNK_SIZE].light_opacity() < LIGHT_MAX_LEVEL
                            && (light_levels[idx - CHUNK_SIZE] >> LIGHT_SKY_SHIFT) + 1 < cur_sky)
                        || (lz + 1 < CHUNK_SIZE
                            && blocks[idx + CHUNK_SIZE].light_opacity() < LIGHT_MAX_LEVEL
                            && (light_levels[idx + CHUNK_SIZE] >> LIGHT_SKY_SHIFT) + 1 < cur_sky)
                        || (y > 0
                            && blocks[idx - 256].light_opacity() < LIGHT_MAX_LEVEL
                            && (light_levels[idx - 256] >> LIGHT_SKY_SHIFT) + 1 < cur_sky)
                        || (y + 1 < CHUNK_HEIGHT
                            && blocks[idx + 256].light_opacity() < LIGHT_MAX_LEVEL
                            && (light_levels[idx + 256] >> LIGHT_SKY_SHIFT) + 1 < cur_sky);
                    if need_push {
                        queue.push_back(idx as u16);
                    }
                }
            }
        }
        while let Some(raw_idx) = queue.pop_front() {
            let idx: usize = raw_idx as usize;
            let cur_sky: u8 = light_levels[idx] >> LIGHT_SKY_SHIFT;
            if cur_sky <= 1 {
                continue;
            }
            let lx: usize = idx & 15;
            let lz: usize = (idx >> 4) & 15;
            let y: usize = idx >> 8;
            let neighbors: [Option<usize>; 6] = [
                if lx > 0 { Some(idx - 1) } else { None },
                if lx + 1 < CHUNK_SIZE {
                    Some(idx + 1)
                } else {
                    None
                },
                if lz > 0 { Some(idx - 16) } else { None },
                if lz + 1 < CHUNK_SIZE {
                    Some(idx + 16)
                } else {
                    None
                },
                if y > 0 { Some(idx - 256) } else { None },
                if y + 1 < CHUNK_HEIGHT {
                    Some(idx + 256)
                } else {
                    None
                },
            ];
            for nidx in neighbors.into_iter().flatten() {
                let nb_op: u8 = blocks[nidx].light_opacity();
                if nb_op >= LIGHT_MAX_LEVEL {
                    continue;
                }
                let step: u8 = 1 + nb_op.min(14);
                let next_sky: u8 = cur_sky.saturating_sub(step);
                if next_sky > (light_levels[nidx] >> LIGHT_SKY_SHIFT) {
                    light_levels[nidx] =
                        (next_sky << LIGHT_SKY_SHIFT) | (light_levels[nidx] & LIGHT_LOW_MASK);
                    if next_sky > 1 {
                        queue.push_back(nidx as u16);
                    }
                }
            }
        }
    }
    for &[lx, y, lz] in emissives {
        let idx: usize = Chunk::idx(lx as usize, y as usize, lz as usize);
        let em: u8 = blocks[idx].light_emission().min(LIGHT_MAX_LEVEL);
        if em > (light_levels[idx] & LIGHT_LOW_MASK) {
            light_levels[idx] = (light_levels[idx] & 0xF0) | em;
            if em > 1 {
                queue.push_back(idx as u16);
            }
        }
    }
    while let Some(raw_idx) = queue.pop_front() {
        let idx: usize = raw_idx as usize;
        let cur_blk: u8 = light_levels[idx] & LIGHT_LOW_MASK;
        if cur_blk <= 1 {
            continue;
        }
        let next_blk: u8 = cur_blk - 1;
        let lx: usize = idx & 15;
        let lz: usize = (idx >> 4) & 15;
        let y: usize = idx >> 8;
        let neighbors: [Option<usize>; 6] = [
            if lx > 0 { Some(idx - 1) } else { None },
            if lx + 1 < CHUNK_SIZE {
                Some(idx + 1)
            } else {
                None
            },
            if lz > 0 { Some(idx - 16) } else { None },
            if lz + 1 < CHUNK_SIZE {
                Some(idx + 16)
            } else {
                None
            },
            if y > 0 { Some(idx - 256) } else { None },
            if y + 1 < CHUNK_HEIGHT {
                Some(idx + 256)
            } else {
                None
            },
        ];
        for nidx in neighbors.into_iter().flatten() {
            if blocks[nidx].light_opacity() >= LIGHT_MAX_LEVEL {
                continue;
            }
            if next_blk > (light_levels[nidx] & LIGHT_LOW_MASK) {
                light_levels[nidx] = (light_levels[nidx] & 0xF0) | next_blk;
                if next_blk > 1 {
                    queue.push_back(nidx as u16);
                }
            }
        }
    }
}

/// Reads a voxel block from a 3x3 chunk reference grid at center-relative `(lx, y, lz)`.
///
/// # Arguments
///
/// - `&[[Option<&Chunk>; 3]; 3]` - Three-by-three chunk neighborhood references.
/// - `i32` - Center-chunk-relative X coordinate.
/// - `i32` - World Y coordinate.
/// - `i32` - Center-chunk-relative Z coordinate.
///
/// # Returns
///
/// - `BlockId` - Block at `(lx, y, lz)` or `BlockId::Air`.
fn raw_block_from_grid(grid: &[[Option<&Chunk>; 3]; 3], lx: i32, y: i32, lz: i32) -> BlockId {
    if y < 0 || y >= CHUNK_HEIGHT as i32 {
        return BlockId::Air;
    }
    let gx: i32 = lx.div_euclid(CHUNK_SIZE as i32) + 1;
    let gz: i32 = lz.div_euclid(CHUNK_SIZE as i32) + 1;
    if !(0..=2).contains(&gx) || !(0..=2).contains(&gz) {
        return BlockId::Air;
    }
    let Some(chunk) = grid[gx as usize][gz as usize] else {
        return BlockId::Air;
    };
    let bx: usize = lx.rem_euclid(CHUNK_SIZE as i32) as usize;
    let bz: usize = lz.rem_euclid(CHUNK_SIZE as i32) as usize;
    chunk.get_block(bx, y as usize, bz)
}

/// Reads raw stored `(sky, block)` light directly from a 3x3 chunk reference grid.
///
/// # Arguments
///
/// - `&[[Option<&Chunk>; 3]; 3]` - Three-by-three chunk neighborhood references.
/// - `i32` - Center-chunk-relative X coordinate.
/// - `i32` - World Y coordinate.
/// - `i32` - Center-chunk-relative Z coordinate.
///
/// # Returns
///
/// - `(u8, u8)` - Raw stored skylight and block-light levels.
fn raw_light_from_grid(grid: &[[Option<&Chunk>; 3]; 3], lx: i32, y: i32, lz: i32) -> (u8, u8) {
    if y < 0 {
        return (0, 0);
    }
    let has_sky: bool = grid[1][1].is_none_or(|c: &Chunk| c.get_dimension().has_sky());
    if y >= CHUNK_HEIGHT as i32 {
        return (if has_sky { LIGHT_MAX_LEVEL } else { 0 }, 0);
    }
    let gx: i32 = lx.div_euclid(CHUNK_SIZE as i32) + 1;
    let gz: i32 = lz.div_euclid(CHUNK_SIZE as i32) + 1;
    if !(0..=2).contains(&gx) || !(0..=2).contains(&gz) {
        let fallback_sky: u8 = if has_sky && y > SEA_LEVEL {
            LIGHT_MAX_LEVEL
        } else {
            0
        };
        return (fallback_sky, 0);
    }
    let Some(chunk) = grid[gx as usize][gz as usize] else {
        let fallback_sky: u8 = if has_sky && y > SEA_LEVEL {
            LIGHT_MAX_LEVEL
        } else {
            0
        };
        return (fallback_sky, 0);
    };
    let bx: usize = lx.rem_euclid(CHUNK_SIZE as i32) as usize;
    let bz: usize = lz.rem_euclid(CHUNK_SIZE as i32) as usize;
    chunk.get_light_pair(bx, y as usize, bz)
}

/// Checks an unobstructed straight segment from `origin` toward a neighbor chunk border voxel.
///
/// # Arguments
///
/// - `&[[Option<&Chunk>; 3]; 3]` - Three-by-three chunk neighborhood references.
/// - `[i32; 3]` - Query voxel `[lx, y, lz]`.
/// - `[i32; 2]` - Cardinal step `[dx, dz]` toward the neighbor chunk border.
/// - `i32` - Distance in blocks to the neighbor chunk's border voxel (`1..=14`).
/// - `u8` - Light opacity of the query voxel itself.
///
/// # Returns
///
/// - `Option<(u8, u8)>` - Attenuated `(sky, block)` arriving from the border if unobstructed.
fn trace_border_light(
    grid: &[[Option<&Chunk>; 3]; 3],
    origin: [i32; 3],
    step: [i32; 2],
    dist: i32,
    cur_op: u8,
) -> Option<(u8, u8)> {
    let bx: i32 = origin[0] + step[0] * dist;
    let by: i32 = origin[1];
    let bz: i32 = origin[2] + step[1] * dist;
    let (b_sky, b_blk): (u8, u8) = raw_light_from_grid(grid, bx, by, bz);
    let dist_u8: u8 = dist as u8;
    if b_sky <= dist_u8 && b_blk <= dist_u8 {
        return None;
    }
    let mut sky_loss: u8 = dist_u8.saturating_add(cur_op.min(14));
    for s in 1..dist {
        let op: u8 =
            raw_block_from_grid(grid, origin[0] + step[0] * s, by, origin[2] + step[1] * s)
                .light_opacity();
        if op >= LIGHT_MAX_LEVEL {
            return None;
        }
        sky_loss = sky_loss.saturating_add(op.min(14));
    }
    Some((
        b_sky.saturating_sub(sky_loss),
        b_blk.saturating_sub(dist_u8),
    ))
}

/// Samples continuous `(skylight, block_light)` across chunk seams without ever bleeding through walls.
///
/// # Arguments
///
/// - `&[[Option<&Chunk>; 3]; 3]` - Three-by-three chunk neighborhood references.
/// - `i32` - Center-chunk-relative X coordinate.
/// - `i32` - World Y coordinate.
/// - `i32` - Center-chunk-relative Z coordinate.
///
/// # Returns
///
/// - `(u8, u8)` - Continuous skylight and block-light levels in `0..=15`.
pub(crate) fn sample_cross_chunk_light_refs(
    grid: &[[Option<&Chunk>; 3]; 3],
    lx: i32,
    y: i32,
    lz: i32,
) -> (u8, u8) {
    if y < 0 {
        return (0, 0);
    }
    if y >= CHUNK_HEIGHT as i32 {
        return (LIGHT_MAX_LEVEL, 0);
    }
    let (mut sky, mut blk): (u8, u8) = raw_light_from_grid(grid, lx, y, lz);
    let cur_op: u8 = raw_block_from_grid(grid, lx, y, lz).light_opacity();
    if cur_op >= LIGHT_MAX_LEVEL {
        return (sky, blk);
    }
    let gx: i32 = lx.div_euclid(CHUNK_SIZE as i32) + 1;
    let gz: i32 = lz.div_euclid(CHUNK_SIZE as i32) + 1;
    if !(0..=2).contains(&gx) || !(0..=2).contains(&gz) {
        return (sky, blk);
    }
    let bx: i32 = lx.rem_euclid(CHUNK_SIZE as i32);
    let bz: i32 = lz.rem_euclid(CHUNK_SIZE as i32);
    let cardinals: [(i32, i32, i32); 4] = [
        (-1, 0, bx + 1),
        (1, 0, CHUNK_SIZE as i32 - bx),
        (0, -1, bz + 1),
        (0, 1, CHUNK_SIZE as i32 - bz),
    ];
    for (sx, sz, dist) in cardinals {
        if dist > 14 {
            continue;
        }
        let ngx: i32 = gx + sx;
        let ngz: i32 = gz + sz;
        if !(0..=2).contains(&ngx) || !(0..=2).contains(&ngz) {
            continue;
        }
        let Some(nb_chunk) = grid[ngx as usize][ngz as usize] else {
            continue;
        };
        let need_sky: bool = sky + (dist as u8) < LIGHT_MAX_LEVEL;
        let need_blk: bool =
            !nb_chunk.get_emissives().is_empty() && blk + (dist as u8) < LIGHT_MAX_LEVEL;
        if !need_sky && !need_blk {
            continue;
        }
        if let Some((cs, cb)) = trace_border_light(grid, [lx, y, lz], [sx, sz], dist, cur_op) {
            if cs > sky {
                sky = cs;
            }
            if cb > blk {
                blk = cb;
            }
        }
    }
    let (dx_dir, dx_dist): (i32, i32) = if bx <= 5 {
        (-1, bx + 1)
    } else if bx >= 10 {
        (1, CHUNK_SIZE as i32 - bx)
    } else {
        (0, 16)
    };
    let (dz_dir, dz_dist): (i32, i32) = if bz <= 5 {
        (-1, bz + 1)
    } else if bz >= 10 {
        (1, CHUNK_SIZE as i32 - bz)
    } else {
        (0, 16)
    };
    let corner_dist: i32 = dx_dist + dz_dist;
    if dx_dir != 0 && dz_dir != 0 && corner_dist <= 8 {
        let ngx: i32 = gx + dx_dir;
        let ngz: i32 = gz + dz_dir;
        if (0..=2).contains(&ngx)
            && (0..=2).contains(&ngz)
            && let Some(corner_chunk) = grid[ngx as usize][ngz as usize]
        {
            let cx: i32 = lx + dx_dir * dx_dist;
            let cz: i32 = lz + dz_dir * dz_dist;
            let (c_sky, c_blk): (u8, u8) = raw_light_from_grid(grid, cx, y, cz);
            let c_dist_u8: u8 = corner_dist as u8;
            let can_improve: bool = c_sky > sky.saturating_add(c_dist_u8)
                || (!corner_chunk.get_emissives().is_empty()
                    && c_blk > blk.saturating_add(c_dist_u8));
            if can_improve {
                let mut x_first_clear: bool = true;
                for s in 1..=dx_dist {
                    if raw_block_from_grid(grid, lx + dx_dir * s, y, lz).light_opacity()
                        >= LIGHT_MAX_LEVEL
                    {
                        x_first_clear = false;
                        break;
                    }
                }
                if x_first_clear {
                    for s in 1..dz_dist {
                        if raw_block_from_grid(grid, cx, y, lz + dz_dir * s).light_opacity()
                            >= LIGHT_MAX_LEVEL
                        {
                            x_first_clear = false;
                            break;
                        }
                    }
                }
                let mut z_first_clear: bool = !x_first_clear;
                if z_first_clear {
                    for s in 1..=dz_dist {
                        if raw_block_from_grid(grid, lx, y, lz + dz_dir * s).light_opacity()
                            >= LIGHT_MAX_LEVEL
                        {
                            z_first_clear = false;
                            break;
                        }
                    }
                    if z_first_clear {
                        for s in 1..dx_dist {
                            if raw_block_from_grid(grid, lx + dx_dir * s, y, cz).light_opacity()
                                >= LIGHT_MAX_LEVEL
                            {
                                z_first_clear = false;
                                break;
                            }
                        }
                    }
                }
                if x_first_clear || z_first_clear {
                    let cs: u8 = c_sky.saturating_sub(c_dist_u8.saturating_add(cur_op.min(14)));
                    let cb: u8 = c_blk.saturating_sub(c_dist_u8);
                    if cs > sky {
                        sky = cs;
                    }
                    if cb > blk {
                        blk = cb;
                    }
                }
            }
        }
    }
    (sky, blk)
}

/// Converts smooth `(skylight, block_light)` levels into linear RGB lighting tailored to `dim`.
///
/// # Arguments
///
/// - `DimensionId` - Dimension supplying the ambient floor and color balance.
/// - `f32` - Smooth skylight level in `[0.0, 15.0]`.
/// - `f32` - Smooth block-light level in `[0.0, 15.0]`.
///
/// # Returns
///
/// - `[f32; 3]` - Linear RGB vertex lighting multiplier.
pub(crate) fn light_levels_to_rgb_for_dim(dim: DimensionId, sky: f32, blk: f32) -> [f32; 3] {
    match dim {
        DimensionId::Overworld | DimensionId::Heaven => light_levels_to_rgb(sky, blk),
        DimensionId::Nether => {
            let blk_n: f32 = (blk / 15.0).clamp(0.0, 1.0);
            let blk_curve: f32 = blk_n.powf(1.15);
            let br: f32 = 1.24 * blk_curve;
            let bg: f32 = 0.94 * blk_curve;
            let bb: f32 = 0.56 * blk_curve;
            [
                (0.44_f32.max(br) + 0.44_f32.min(br) * 0.14).min(1.24),
                (0.32_f32.max(bg) + 0.32_f32.min(bg) * 0.14).min(1.24),
                (0.28_f32.max(bb) + 0.28_f32.min(bb) * 0.14).min(1.24),
            ]
        }
        DimensionId::End => {
            let blk_n: f32 = (blk / 15.0).clamp(0.0, 1.0);
            let blk_curve: f32 = blk_n.powf(1.15);
            let br: f32 = 1.12 * blk_curve;
            let bg: f32 = 0.96 * blk_curve;
            let bb: f32 = 1.20 * blk_curve;
            [
                (0.50_f32.max(br) + 0.50_f32.min(br) * 0.14).min(1.24),
                (0.46_f32.max(bg) + 0.46_f32.min(bg) * 0.14).min(1.24),
                (0.58_f32.max(bb) + 0.58_f32.min(bb) * 0.14).min(1.24),
            ]
        }
    }
}

/// Converts smooth `(skylight, block_light)` levels in `[0.0, 15.0]` into natural linear RGB lighting.
///
/// # Arguments
///
/// - `f32` - Smooth skylight level in `[0.0, 15.0]`.
/// - `f32` - Smooth block-light level in `[0.0, 15.0]`.
///
/// # Returns
///
/// - `[f32; 3]` - Linear RGB vertex lighting multiplier combining cool daylight and warm amber light.
pub(crate) fn light_levels_to_rgb(sky: f32, blk: f32) -> [f32; 3] {
    let sky_n: f32 = (sky / 15.0).clamp(0.0, 1.0);
    let blk_n: f32 = (blk / 15.0).clamp(0.0, 1.0);
    let sky_curve: f32 = 0.20 + 0.80 * sky_n.powf(1.18);
    let blk_curve: f32 = blk_n.powf(1.20);
    let sr: f32 = 0.96 * sky_curve;
    let sg: f32 = 0.99 * sky_curve;
    let sb: f32 = 1.04 * sky_curve;
    let br: f32 = 1.26 * blk_curve;
    let bg: f32 = 0.94 * blk_curve;
    let bb: f32 = 0.52 * blk_curve;
    [
        (sr.max(br) + sr.min(br) * 0.16).min(1.24),
        (sg.max(bg) + sg.min(bg) * 0.16).min(1.24),
        (sb.max(bb) + sb.min(bb) * 0.16).min(1.24),
    ]
}
