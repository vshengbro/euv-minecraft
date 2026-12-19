use super::*;

/// Emits one articulated rotated 3D box for a mob body part as a zero-vertex GPU instance.
///
/// # Arguments
///
/// - `&mut DynamicPbrFrame<'_>` - Mutable per-frame instanced PBR buffers.
/// - `MobBoxSpec` - Transform, limb pivot, size, and color parameters.
pub(crate) fn emit_mob_box_instance(frame: &mut DynamicPbrFrame<'_>, spec: MobBoxSpec) {
    let size: [f32; 3] = spec.get_size();
    let cp: f32 = spec.get_pitch_x().cos();
    let sp: f32 = spec.get_pitch_x().sin();
    let center: [f32; 3] = spec.get_center();
    let pivot: [f32; 3] = spec.get_pivot();
    let mob_pos: [f32; 3] = spec.get_mob_pos();
    let cy: f32 = spec.get_cy();
    let sy: f32 = spec.get_sy();
    let color: [u8; 4] = spec.get_color();
    let rel_x: f32 = center[0] - pivot[0];
    let rel_y: f32 = center[1] - pivot[1];
    let rel_z: f32 = center[2] - pivot[2];
    let rx: f32 = rel_x + pivot[0];
    let ry: f32 = (rel_y * cp - rel_z * sp) + pivot[1];
    let rz: f32 = (rel_y * sp + rel_z * cp) + pivot[2];
    let tx: f32 = mob_pos[0] + rx * cy + rz * sy;
    let ty: f32 = mob_pos[1] + ry;
    let tz: f32 = mob_pos[2] - rx * sy + rz * cy;
    let c0: [f32; 4] = [cy * size[0], 0.0, -sy * size[0], 0.0];
    let c1: [f32; 4] = [sp * sy * size[1], cp * size[1], sp * cy * size[1], 0.0];
    let c2: [f32; 4] = [cp * sy * size[2], -sp * size[2], cp * cy * size[2], 0.0];
    let c3: [f32; 4] = [tx, ty, tz, 1.0];
    let model: [f32; 16] = [
        c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0],
        c3[1], c3[2], c3[3],
    ];
    let mat_idx: u32 = frame.resolve_solid_material([color[0], color[1], color[2]], [10, 168, 0]);
    frame.emit_unit_cube_instance(model, mat_idx, false, None);
}

/// Checks whether a mob bounding box collides with solid terrain.
///
/// # Arguments
///
/// - `f32` - World X center coordinate.
/// - `f32` - World Y feet coordinate.
/// - `f32` - World Z center coordinate.
/// - `f32` - Mob half-width in blocks.
/// - `f32` - Mob height in blocks.
/// - `&InfiniteWorld` - World used for solidity queries.
///
/// # Returns
///
/// - `bool` - `true` if any overlapped voxel is solid.
pub(crate) fn mob_collides(
    px: f32,
    py: f32,
    pz: f32,
    hw: f32,
    h: f32,
    world: &InfiniteWorld,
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
                if world.is_solid(x, y, z) {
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
