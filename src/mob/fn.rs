use super::*;

/// Emits one articulated rotated 3D box for a mob body part as a zero-vertex GPU instance.
///
/// # Arguments
///
/// - `&mut DynamicPbrFrame<'_>` - Mutable per-frame instanced PBR buffers.
/// - `MobBoxSpec` - Transform, limb pivot, size, scale, finish, and color parameters.
pub(crate) fn emit_mob_box_instance(frame: &mut DynamicPbrFrame<'_>, spec: MobBoxSpec) {
    let scale: f32 = spec.get_scale();
    let size: [f32; 3] = spec.get_size();
    let sx: f32 = size[0] * scale;
    let sy_sz: f32 = size[1] * scale;
    let sz: f32 = size[2] * scale;
    let cp: f32 = spec.get_pitch_x().cos();
    let sp: f32 = spec.get_pitch_x().sin();
    let cr: f32 = spec.get_roll_z().cos();
    let sr: f32 = spec.get_roll_z().sin();
    let center: [f32; 3] = spec.get_center();
    let pivot: [f32; 3] = spec.get_pivot();
    let mob_pos: [f32; 3] = spec.get_mob_pos();
    let cy: f32 = spec.get_cy();
    let sy: f32 = spec.get_sy();
    let color: [u8; 4] = spec.get_color();
    let finish: [u8; 3] = spec.get_finish();
    let rel_x: f32 = center[0] - pivot[0];
    let rel_y: f32 = center[1] - pivot[1];
    let rel_z: f32 = center[2] - pivot[2];
    let r1x: f32 = rel_x * cr - rel_y * sr;
    let r1y: f32 = rel_x * sr + rel_y * cr;
    let rx: f32 = (r1x + pivot[0]) * scale;
    let ry: f32 = (r1y * cp - rel_z * sp + pivot[1]) * scale;
    let rz: f32 = (r1y * sp + rel_z * cp + pivot[2]) * scale;
    let tx: f32 = mob_pos[0] + rx * cy + rz * sy;
    let ty: f32 = mob_pos[1] + ry;
    let tz: f32 = mob_pos[2] - rx * sy + rz * cy;
    let c0: [f32; 4] = [
        (cy * cr + sy * sp * sr) * sx,
        cp * sr * sx,
        (-sy * cr + cy * sp * sr) * sx,
        0.0,
    ];
    let c1: [f32; 4] = [
        (-cy * sr + sy * sp * cr) * sy_sz,
        cp * cr * sy_sz,
        (sy * sr + cy * sp * cr) * sy_sz,
        0.0,
    ];
    let c2: [f32; 4] = [sy * cp * sz, -sp * sz, cy * cp * sz, 0.0];
    let c3: [f32; 4] = [tx, ty, tz, 1.0];
    let model: [f32; 16] = [
        c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0],
        c3[1], c3[2], c3[3],
    ];
    let mat_idx: u32 = frame.resolve_solid_material([color[0], color[1], color[2]], finish);
    frame.emit_unit_cube_instance(model, mat_idx, false, None);
}

/// Checks whether a mob bounding box collides with solid terrain or lava when walking on magma.
///
/// # Arguments
///
/// - `f32` - World X center coordinate.
/// - `f32` - World Y feet coordinate.
/// - `f32` - World Z center coordinate.
/// - `f32` - Mob half-width in blocks.
/// - `f32` - Mob height in blocks.
/// - `&InfiniteWorld` - World used for solidity queries.
/// - `bool` - Whether lava voxels count as walkable solid support.
///
/// # Returns
///
/// - `bool` - `true` if any overlapped voxel blocks movement.
pub(crate) fn mob_collides_with_lava(
    px: f32,
    py: f32,
    pz: f32,
    hw: f32,
    h: f32,
    world: &InfiniteWorld,
    lava_solid: bool,
) -> bool {
    let min_x: i32 = (px - hw).floor() as i32;
    let max_x: i32 = (px + hw).floor() as i32;
    let min_y: i32 = py.floor() as i32;
    let max_y: i32 = (py + h - 0.04).floor() as i32;
    let min_z: i32 = (pz - hw).floor() as i32;
    let max_z: i32 = (pz + hw).floor() as i32;
    for y in min_y..=max_y {
        for z in min_z..=max_z {
            for x in min_x..=max_x {
                let blk: BlockId = world.get_block(x, y, z);
                if blk.is_solid() || (lava_solid && blk == BlockId::Lava) {
                    return true;
                }
            }
        }
    }
    false
}

/// Computes ray-AABB intersection distance within a maximum reach.
///
/// # Arguments
///
/// - `[f32; 3]` - Ray origin.
/// - `[f32; 3]` - Ray direction.
/// - `[f32; 3]` - Box minimum corner.
/// - `[f32; 3]` - Box maximum corner.
/// - `f32` - Maximum ray length.
///
/// # Returns
///
/// - `Option<f32>` - Entry distance along the ray if hit.
pub(crate) fn ray_aabb_intersect(
    o: [f32; 3],
    d: [f32; 3],
    bmin: [f32; 3],
    bmax: [f32; 3],
    max_dist: f32,
) -> Option<f32> {
    let mut tmin: f32 = 0.0;
    let mut tmax: f32 = max_dist;
    for a in 0..3 {
        if d[a].abs() < 1e-6 {
            if o[a] < bmin[a] || o[a] > bmax[a] {
                return None;
            }
        } else {
            let inv: f32 = 1.0 / d[a];
            let mut t1: f32 = (bmin[a] - o[a]) * inv;
            let mut t2: f32 = (bmax[a] - o[a]) * inv;
            if t1 > t2 {
                swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }
    Some(tmin)
}

/// Deterministic floating-point hash in `[0.0, 1.0)` for mob wandering AI.
///
/// # Arguments
///
/// - `f32` - First coordinate seed.
/// - `f32` - Second coordinate seed.
/// - `f32` - Third phase seed.
///
/// # Returns
///
/// - `f32` - Fractional hash value in `[0.0, 1.0)`.
pub(crate) fn fast_mob_hash(a: f32, b: f32, c: f32) -> f32 {
    let v: f32 = (a * 12.9898 + b * 78.233 + c * 37.719).sin() * 43_758.547;
    v - v.floor()
}

/// Computes Euclidean 3D distance between two world positions.
///
/// # Arguments
///
/// - `[f32; 3]` - First world position.
/// - `[f32; 3]` - Second world position.
///
/// # Returns
///
/// - `f32` - Straight-line 3D distance in blocks.
pub(crate) fn mob_dist3(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx: f32 = a[0] - b[0];
    let dy: f32 = a[1] - b[1];
    let dz: f32 = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// Computes an aimed 3D projectile velocity vector with optional vertical arc compensation.
///
/// # Arguments
///
/// - `[f32; 3]` - Projectile launch origin.
/// - `[f32; 3]` - Target world position.
/// - `f32` - Launch speed in blocks per second.
/// - `f32` - Vertical arc lift factor proportional to distance.
///
/// # Returns
///
/// - `[f32; 3]` - World-space projectile velocity vector.
pub(crate) fn mob_aim_velocity(from: [f32; 3], target: [f32; 3], speed: f32, arc: f32) -> [f32; 3] {
    let dx: f32 = target[0] - from[0];
    let dz: f32 = target[2] - from[2];
    let horiz: f32 = dx.hypot(dz);
    let dy: f32 = (target[1] - from[1]) + horiz * arc;
    let len: f32 = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-4);
    [(dx / len) * speed, (dy / len) * speed, (dz / len) * speed]
}

/// Normalizes a user-supplied mob name token to lowercase snake_case while keeping Unicode glyphs.
///
/// # Arguments
///
/// - `&str` - Raw species name token from a slash command or lookup.
///
/// # Returns
///
/// - `String` - Trimmed normalized lookup key.
pub(crate) fn normalize_mob_token(token: &str) -> String {
    let trimmed: &str = token.trim();
    let mut out: String = String::with_capacity(trimmed.len());
    let mut prev_sep: bool = false;
    for ch in trimmed.chars() {
        if ch == ' ' || ch == '-' || ch == '_' {
            if !prev_sep && !out.is_empty() {
                out.push('_');
                prev_sep = true;
            }
        } else {
            out.push(ch.to_ascii_lowercase());
            prev_sep = false;
        }
    }
    while out.ends_with('_') {
        let _: Option<char> = out.pop();
    }
    out
}

/// Locates a valid standing or water surface elevation near a column for a target dimension.
///
/// # Arguments
///
/// - `&InfiniteWorld` - World queried for voxel solidity and water columns.
/// - `i32` - World X block coordinate.
/// - `i32` - World Z block coordinate.
/// - `i32` - Reference player elevation used for Nether cavern floor scanning.
/// - `DimensionId` - Target realm governing cavern vs open-sky scan rules.
/// - `bool` - Whether aquatic placement inside water is requested.
///
/// # Returns
///
/// - `Option<i32>` - Floor Y coordinate where feet can rest at `y + 1`.
pub(crate) fn find_spawn_floor_y(
    world: &InfiniteWorld,
    wx: i32,
    wz: i32,
    ref_y: i32,
    dim: DimensionId,
    aquatic: bool,
) -> Option<i32> {
    if aquatic {
        let top_y: i32 = SEA_LEVEL;
        if world.get_block(wx, top_y, wz) == BlockId::Water
            && world.get_block(wx, top_y - 1, wz) == BlockId::Water
        {
            return Some(top_y - 2);
        }
        return None;
    }
    if dim == DimensionId::Nether {
        let hi: i32 = (ref_y + 18).clamp(8, CHUNK_HEIGHT as i32 - 4);
        let lo: i32 = (ref_y - 18).clamp(4, hi);
        for y in (lo..=hi).rev() {
            let blk: BlockId = world.get_block(wx, y, wz);
            if (blk.is_solid() || blk == BlockId::Lava)
                && world.get_block(wx, y + 1, wz).is_air()
                && world.get_block(wx, y + 2, wz).is_air()
            {
                return Some(y);
            }
        }
    }
    let sy: i32 = world.surface_y(wx, wz);
    let min_y: i32 = match dim {
        DimensionId::Overworld => SEA_LEVEL,
        DimensionId::Nether | DimensionId::Heaven | DimensionId::End => 6,
    };
    if sy > min_y
        && world.get_block(wx, sy, wz).is_solid()
        && world.get_block(wx, sy + 1, wz).is_air()
        && world.get_block(wx, sy + 2, wz).is_air()
    {
        return Some(sy);
    }
    None
}
