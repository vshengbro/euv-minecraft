use super::*;

/// Computes photorealistic cerulean daytime, fiery rose-gold sunset, sapphire blue-hour twilight, and moonlit night lighting.
///
/// # Arguments
/// - `f32` - Normalized time of day in `[0.0, 1.0]`.
/// - `bool` - Whether rain weather is active.
/// - `bool` - Whether the camera eye is submerged underwater.
///
/// # Returns
/// - `AtmosphereParams` - Computed atmospheric lighting and SH9 IBL parameters.
pub(crate) fn compute_atmosphere(
    time_of_day: f32,
    raining: bool,
    underwater: bool,
) -> AtmosphereParams {
    let sun_angle: f32 = time_of_day * TAU;
    let raw_sun: [f32; 3] = [sun_angle.cos() * 0.72, sun_angle.sin(), 0.42];
    let len: f32 =
        (raw_sun[0] * raw_sun[0] + raw_sun[1] * raw_sun[1] + raw_sun[2] * raw_sun[2]).sqrt();
    let true_sun: [f32; 3] = [raw_sun[0] / len, raw_sun[1] / len, raw_sun[2] / len];
    let moon_dir: [f32; 3] = [-true_sun[0], -true_sun[1], -true_sun[2]];
    let day_factor: f32 = ((true_sun[1] + 0.14) * 2.55).clamp(0.0, 1.0);
    let night_factor: f32 = 1.0 - day_factor;
    let sunset: f32 = (1.0 - (true_sun[1].abs() * 4.2).clamp(0.0, 1.0)) * 0.96;
    let blue_hour: f32 = (1.0 - ((true_sun[1] + 0.16).abs() * 5.0).clamp(0.0, 1.0)) * 0.95;
    let rain_dim: f32 = if raining { 0.68 } else { 1.0 };
    let light_dir: [f32; 3] = if true_sun[1] >= -0.02 {
        true_sun
    } else {
        moon_dir
    };
    let day_sun_col: [f32; 3] = [
        (2.85 + sunset * 1.25) * rain_dim,
        (2.68 + sunset * 0.42) * rain_dim,
        (2.42 - sunset * 0.48) * rain_dim,
    ];
    let night_moon_col: [f32; 3] = [
        (0.56 + blue_hour * 0.22) * rain_dim,
        (0.68 + blue_hour * 0.16) * rain_dim,
        (0.98 + blue_hour * 0.12) * rain_dim,
    ];
    let sun_color: [f32; 3] = [
        night_moon_col[0] * night_factor + day_sun_col[0] * day_factor,
        night_moon_col[1] * night_factor + day_sun_col[1] * day_factor,
        night_moon_col[2] * night_factor + day_sun_col[2] * day_factor,
    ];
    let ambient_strength: f32 = if underwater {
        0.40
    } else {
        (0.36 + day_factor * 0.14 + blue_hour * 0.04) * if raining { 0.88 } else { 1.0 }
    };
    let mut sky_zenith: [f32; 3] = [
        (0.036 + day_factor * 0.038 + sunset * 0.16 + blue_hour * 0.04) * rain_dim,
        (0.072 + day_factor * 0.28 + sunset * 0.07 + blue_hour * 0.08) * rain_dim,
        (0.215 + day_factor * 0.72 + sunset * 0.06 + blue_hour * 0.22) * rain_dim,
    ];
    let mut sky_horizon: [f32; 3] = [
        (0.095 + day_factor * 0.36 + sunset * 0.86 + blue_hour * 0.26) * rain_dim,
        (0.135 + day_factor * 0.58 + sunset * 0.38 + blue_hour * 0.16) * rain_dim,
        (0.295 + day_factor * 0.74 + sunset * 0.12 + blue_hour * 0.26) * rain_dim,
    ];
    let mut fog_density: f32 = if raining { 0.0036 } else { 0.0012 };
    let exposure: f32 = if underwater {
        0.94
    } else if raining {
        1.06
    } else {
        0.98 + sunset * 0.08 + night_factor * 0.20
    };
    if underwater {
        sky_zenith = [0.02, 0.18, 0.36];
        sky_horizon = [0.06, 0.32, 0.54];
        fog_density = 0.034;
    }
    let ground: [f32; 3] = [
        0.12 + day_factor * 0.11 + sunset * 0.06,
        0.15 + day_factor * 0.12 + sunset * 0.02,
        0.20 + day_factor * 0.07,
    ];
    let l0: [f32; 4] = [
        sky_zenith[0] * 0.34 + sky_horizon[0] * 0.46 + ground[0] * 0.20 + sun_color[0] * 0.05,
        sky_zenith[1] * 0.34 + sky_horizon[1] * 0.46 + ground[1] * 0.20 + sun_color[1] * 0.05,
        sky_zenith[2] * 0.34 + sky_horizon[2] * 0.46 + ground[2] * 0.20 + sun_color[2] * 0.05,
        0.0,
    ];
    let l1_y: [f32; 4] = [
        (sky_zenith[0] - ground[0]) * 0.56,
        (sky_zenith[1] - ground[1]) * 0.56,
        (sky_zenith[2] - ground[2]) * 0.56,
        0.0,
    ];
    let l1_x: [f32; 4] = [
        light_dir[0] * sun_color[0] * 0.18,
        light_dir[0] * sun_color[1] * 0.18,
        light_dir[0] * sun_color[2] * 0.18,
        0.0,
    ];
    let l1_z: [f32; 4] = [
        light_dir[2] * sun_color[0] * 0.18,
        light_dir[2] * sun_color[1] * 0.18,
        light_dir[2] * sun_color[2] * 0.18,
        0.0,
    ];
    let ibl_sh: [[f32; 4]; 9] = [
        l0, l1_y, l1_z, l1_x, [0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4],
    ];
    AtmosphereParams {
        sun_dir: light_dir,
        sun_color,
        ambient_strength,
        sky_zenith,
        sky_horizon,
        fog_density,
        exposure,
        ibl_sh,
    }
}

/// Collects up to 32 nearest dynamic point lights around the camera eye for PBR shading and water reflections.
///
/// # Arguments
/// - `&InfiniteWorld` - Active infinite world reference.
/// - `[f32; 3]` - Camera eye world position.
/// - `f32` - Continuous animation clock in seconds.
///
/// # Returns
/// - `Vec<GpuPackedLocalLight>` - Nearest active local lights sorted by distance.
pub(crate) fn collect_dynamic_lights(
    world: &InfiniteWorld,
    eye: [f32; 3],
    anim_time: f32,
) -> Vec<GpuPackedLocalLight> {
    let mut candidates: Vec<LightCandidate> = Vec::new();
    for ([bx, by, bz], block) in world.collect_nearby_emissives(eye, LOCAL_LIGHT_SEARCH_RADIUS) {
        let cx: f32 = bx as f32 + 0.5;
        let cy: f32 = by as f32 + 0.5;
        let cz: f32 = bz as f32 + 0.5;
        let d2: f32 = (cx - eye[0]).powi(2) + (cy - eye[1]).powi(2) + (cz - eye[2]).powi(2);
        let flicker: f32 = 1.0 + (anim_time * 4.6 + (bx * 7 + bz * 13) as f32).sin() * 0.05;
        let (col, range, intensity): ([f32; 3], f32, f32) = match block {
            BlockId::Lantern => ([1.0, 0.72, 0.28], 22.0, 12.5 * flicker),
            BlockId::Glowstone => ([1.0, 0.88, 0.54], 24.0, 13.5),
            BlockId::Lava => ([1.0, 0.34, 0.08], 16.0, 8.5 * flicker),
            BlockId::Amethyst => ([0.62, 0.28, 0.96], 10.0, 3.8),
            _ => continue,
        };
        candidates.push((d2, [cx, cy, cz], col, range, intensity));
    }
    for tnt in world.get_primed_tnt() {
        let [bx, by, bz]: [i32; 3] = *tnt.get_pos();
        if world.is_tnt_flashing(bx, by, bz) {
            let cx: f32 = bx as f32 + 0.5;
            let cy: f32 = by as f32 + 0.5;
            let cz: f32 = bz as f32 + 0.5;
            let d2: f32 = (cx - eye[0]).powi(2) + (cy - eye[1]).powi(2) + (cz - eye[2]).powi(2);
            candidates.push((d2, [cx, cy, cz], [1.0, 0.95, 0.85], 14.0, 15.0));
        }
    }
    candidates.sort_by(|a: &LightCandidate, b: &LightCandidate| a.0.total_cmp(&b.0));
    candidates.truncate(MAX_DYNAMIC_LIGHTS);
    candidates
        .into_iter()
        .map(|(_, pos, col, range, intensity): LightCandidate| {
            GpuPackedLocalLight::new(
                [pos[0], pos[1], pos[2], range],
                [col[0], col[1], col[2], intensity],
                [0.0, -1.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 0.0],
            )
        })
        .collect()
}

/// Extracts six normalized Gribb-Hartmann frustum planes from a column-major view-projection matrix.
///
/// # Arguments
/// - `&[f32; 16]` - Column-major view-projection matrix.
///
/// # Returns
/// - `[[f32; 4]; 6]` - Normalized frustum planes (Left, Right, Bottom, Top, Near, Far).
pub(crate) fn extract_frustum_planes(vp: &[f32; 16]) -> [[f32; 4]; 6] {
    let r0: [f32; 4] = [vp[0], vp[4], vp[8], vp[12]];
    let r1: [f32; 4] = [vp[1], vp[5], vp[9], vp[13]];
    let r2: [f32; 4] = [vp[2], vp[6], vp[10], vp[14]];
    let r3: [f32; 4] = [vp[3], vp[7], vp[11], vp[15]];
    [
        normalize_plane4([r3[0] + r0[0], r3[1] + r0[1], r3[2] + r0[2], r3[3] + r0[3]]),
        normalize_plane4([r3[0] - r0[0], r3[1] - r0[1], r3[2] - r0[2], r3[3] - r0[3]]),
        normalize_plane4([r3[0] + r1[0], r3[1] + r1[1], r3[2] + r1[2], r3[3] + r1[3]]),
        normalize_plane4([r3[0] - r1[0], r3[1] - r1[1], r3[2] - r1[2], r3[3] - r1[3]]),
        normalize_plane4(r2),
        normalize_plane4([r3[0] - r2[0], r3[1] - r2[1], r3[2] - r2[2], r3[3] - r2[3]]),
    ]
}

/// Normalizes a frustum plane equation `ax + by + cz + d = 0`.
///
/// # Arguments
/// - `[f32; 4]` - Unnormalized plane coefficients.
///
/// # Returns
/// - `[f32; 4]` - Unit-normal plane coefficients.
fn normalize_plane4(p: [f32; 4]) -> [f32; 4] {
    let len: f32 = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
    if len > 1e-6 {
        [p[0] / len, p[1] / len, p[2] / len, p[3] / len]
    } else {
        p
    }
}

/// Tests whether a square `span_chunks x span_chunks` super-region AABB intersects the view frustum.
///
/// # Arguments
/// - `ChunkCoord` - Minimum chunk coordinate of the region.
/// - `i32` - Number of chunks per horizontal side of the region.
/// - `&[[f32; 4]; 6]` - Six normalized frustum planes.
///
/// # Returns
/// - `bool` - `true` when the region intersects or lies inside the view frustum.
pub(crate) fn region_in_frustum(
    coord: ChunkCoord,
    span_chunks: i32,
    planes: &[[f32; 4]; 6],
) -> bool {
    let (ox, oz): (i32, i32) = coord.world_origin();
    let span_blocks: i32 = CHUNK_SIZE as i32 * span_chunks.max(1);
    let min_x: f32 = ox as f32;
    let max_x: f32 = (ox + span_blocks) as f32;
    let min_y: f32 = 0.0;
    let max_y: f32 = CHUNK_HEIGHT as f32;
    let min_z: f32 = oz as f32;
    let max_z: f32 = (oz + span_blocks) as f32;
    for p in planes {
        let px: f32 = if p[0] >= 0.0 { max_x } else { min_x };
        let py: f32 = if p[1] >= 0.0 { max_y } else { min_y };
        let pz: f32 = if p[2] >= 0.0 { max_z } else { min_z };
        if p[0] * px + p[1] * py + p[2] * pz + p[3] < 0.0 {
            return false;
        }
    }
    true
}
