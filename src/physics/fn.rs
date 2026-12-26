use super::*;

/// Computes the fluid surface height in `[0.12, 1.0]` for a fluid level byte.
///
/// # Arguments
/// - `u8` - Packed fluid level and falling-flag byte.
///
/// # Returns
/// - `f32` - Normalized fluid surface height within the block.
pub(crate) fn fluid_surface_height(level_byte: u8) -> f32 {
    if (level_byte & FLUID_FALLING_BIT) != 0 {
        return 1.0;
    }
    let dist: u8 = (level_byte & FLUID_LEVEL_MASK).min(7);
    (8 - dist) as f32 / 9.0
}

/// Computes the 3D fluid current push vector at a world block coordinate.
///
/// # Arguments
/// - `&InfiniteWorld` - World used to sample neighboring fluid levels.
/// - `i32` - World X coordinate.
/// - `i32` - World Y coordinate.
/// - `i32` - World Z coordinate.
///
/// # Returns
/// - `[f32; 3]` - Fluid current velocity vector in blocks per second.
pub(crate) fn fluid_flow_vector(world: &InfiniteWorld, x: i32, y: i32, z: i32) -> [f32; 3] {
    let b: BlockId = world.get_block(x, y, z);
    if !b.is_liquid() {
        return [0.0; 3];
    }
    let my_lvl: u8 = world.get_fluid_level(x, y, z);
    let my_h: f32 = fluid_surface_height(my_lvl);
    let mut fx: f32 = 0.0;
    let mut fz: f32 = 0.0;
    let mut fy: f32 = if (my_lvl & FLUID_FALLING_BIT) != 0 {
        -1.2
    } else {
        0.0
    };
    for [dx, dz] in FLUID_HORIZ_OFFSETS {
        let nb: BlockId = world.get_block(x + dx, y, z + dz);
        let nh: f32 = if nb == b {
            fluid_surface_height(world.get_fluid_level(x + dx, y, z + dz))
        } else if nb.is_air() {
            if world.get_block(x + dx, y - 1, z + dz) == b {
                0.0
            } else {
                my_h
            }
        } else {
            my_h
        };
        let diff: f32 = my_h - nh;
        fx += dx as f32 * diff;
        fz += dz as f32 * diff;
    }
    let len: f32 = (fx * fx + fy * fy + fz * fz).sqrt();
    if len > 1e-4 {
        let strength: f32 = if b == BlockId::Water { 2.8 } else { 1.1 };
        [
            fx / len * strength,
            fy / len * strength,
            fz / len * strength,
        ]
    } else {
        if fy < 0.0 {
            fy = -1.6;
        }
        [0.0, fy, 0.0]
    }
}

/// Returns per-material horizontal traction slipperiness for ground movement.
///
/// # Arguments
/// - `BlockId` - Block directly beneath the player's feet.
///
/// # Returns
/// - `f32` - Slipperiness factor in `[0.60, 0.982]`.
pub(crate) fn surface_slipperiness(block: BlockId) -> f32 {
    match block {
        BlockId::Ice => 0.982,
        BlockId::Snow | BlockId::BlueAercloud | BlockId::GoldAercloud => 0.78,
        BlockId::Sand | BlockId::SoulSand => 0.74,
        BlockId::Glass | BlockId::Amethyst | BlockId::AetherMarble => 0.72,
        _ => 0.60,
    }
}

/// Steps realistic player velocity and exact 1:1 voxel AABB collision against `InfiniteWorld`.
///
/// # Arguments
/// - `&mut [f32; 3]` - Mutable player feet position.
/// - `&mut [f32; 3]` - Mutable player velocity vector.
/// - `bool` - Whether the player stood on ground in the previous frame.
/// - `bool` - Whether the player was submerged in the previous frame.
/// - `f32` - Frame delta time in seconds.
/// - `&PlayerMotionInput` - Per-frame movement intentions and flags.
/// - `&InfiniteWorld` - World used for voxel solidity and fluid queries.
///
/// # Returns
/// - `PlayerMotionResult` - Updated ground contact, fall impact, and movement flags.
pub(crate) fn step_player_physics(
    pos: &mut [f32; 3],
    vel: &mut [f32; 3],
    was_on_ground: bool,
    was_in_water: bool,
    dt: f32,
    inp: &PlayerMotionInput,
    world: &InfiniteWorld,
) -> PlayerMotionResult {
    let foot_block: BlockId = world.get_block(
        pos[0].floor() as i32,
        (pos[1] - 0.12).floor() as i32,
        pos[2].floor() as i32,
    );
    let slip: f32 = if was_on_ground {
        surface_slipperiness(foot_block)
    } else {
        0.91
    };
    let wish_dir: [f32; 3] = inp.get_wish_dir();
    let has_wish: bool = wish_dir[0].abs() > 1e-3 || wish_dir[2].abs() > 1e-3;
    let is_sprinting: bool = inp.get_sprint() && has_wish && !inp.get_sneak();
    let raw_speed: f32 = if inp.get_flying() {
        if is_sprinting { 19.5 } else { 10.5 }
    } else if inp.get_in_water() {
        if is_sprinting { 4.8 } else { 3.2 }
    } else if inp.get_sneak() {
        2.1
    } else if is_sprinting {
        7.4
    } else {
        4.6
    };
    let base_speed: f32 = if !inp.get_flying() && foot_block == BlockId::SoulSand {
        raw_speed * 0.68
    } else {
        raw_speed
    };
    let accel: f32 = if inp.get_flying() {
        28.0
    } else if inp.get_in_water() {
        11.5
    } else if was_on_ground {
        let grip: f32 = ((1.0 - slip) / 0.40).clamp(0.14, 1.35);
        (if is_sprinting { 34.0 } else { 28.0 }) * grip
    } else {
        8.5
    };
    let target_vx: f32 = wish_dir[0] * base_speed;
    let target_vz: f32 = wish_dir[2] * base_speed;
    let blend: f32 = (accel * dt).clamp(0.0, 1.0);
    vel[0] += (target_vx - vel[0]) * blend;
    vel[2] += (target_vz - vel[2]) * blend;
    if inp.get_in_water() && !inp.get_flying() {
        let flow: [f32; 3] = fluid_flow_vector(
            world,
            pos[0].floor() as i32,
            (pos[1] + 0.4).floor() as i32,
            pos[2].floor() as i32,
        );
        vel[0] += flow[0] * dt * 2.4;
        vel[1] += flow[1] * dt * 1.4;
        vel[2] += flow[2] * dt * 2.4;
    }
    if !has_wish {
        let drag: f32 = if inp.get_flying() {
            (-10.0 * dt).exp()
        } else if inp.get_in_water() {
            (-4.2 * dt).exp()
        } else if was_on_ground {
            slip.powf(dt * 20.0)
        } else {
            (-1.2 * dt).exp()
        };
        vel[0] *= drag;
        vel[2] *= drag;
    }
    let mut jumped: bool = false;
    if inp.get_flying() {
        let vy_target: f32 = if inp.get_fly_up() {
            9.0
        } else if inp.get_fly_down() {
            -9.0
        } else {
            0.0
        };
        vel[1] += (vy_target - vel[1]) * (14.0 * dt).clamp(0.0, 1.0);
    } else if inp.get_in_water() {
        let net_grav: f32 = 5.0;
        vel[1] -= net_grav * dt;
        if inp.get_jump() {
            vel[1] = (vel[1] + 19.5 * dt).min(4.8);
        } else if inp.get_sneak() {
            vel[1] = (vel[1] - 14.0 * dt).max(-4.2);
        }
        vel[1] *= (-3.2 * dt).exp();
    } else {
        let can_jump: bool = was_on_ground || inp.get_coyote_active();
        if (inp.get_jump() || inp.get_jump_buffered()) && can_jump {
            vel[1] = 8.55;
            if is_sprinting {
                vel[0] += wish_dir[0] * 1.45;
                vel[2] += wish_dir[2] * 1.45;
            }
            jumped = true;
        }
        vel[1] = (vel[1] - 25.0 * dt).max(-48.0);
    }
    let old_x: f32 = pos[0];
    let old_z: f32 = pos[2];
    let try_x: f32 = pos[0] + vel[0] * dt;
    let ledge_blocked_x: bool = inp.get_sneak()
        && was_on_ground
        && !inp.get_flying()
        && !has_ground_support(try_x, pos[1], pos[2], world);
    if !ledge_blocked_x && !collides_aabb(try_x, pos[1], pos[2], world) {
        pos[0] = try_x;
    } else {
        vel[0] = 0.0;
    }
    let try_z: f32 = pos[2] + vel[2] * dt;
    let ledge_blocked_z: bool = inp.get_sneak()
        && was_on_ground
        && !inp.get_flying()
        && !has_ground_support(pos[0], pos[1], try_z, world);
    if !ledge_blocked_z && !collides_aabb(pos[0], pos[1], try_z, world) {
        pos[2] = try_z;
    } else {
        vel[2] = 0.0;
    }
    let try_y: f32 = pos[1] + vel[1] * dt;
    let mut on_ground: bool = false;
    let mut fall_impact_speed: f32 = 0.0;
    if !collides_aabb(pos[0], try_y, pos[2], world) {
        pos[1] = try_y;
    } else {
        if vel[1] < 0.0 {
            let landing_block: BlockId = world.get_block(
                pos[0].floor() as i32,
                try_y.floor() as i32,
                pos[2].floor() as i32,
            );
            pos[1] = try_y.floor() + 1.0 + 1e-4;
            if landing_block == BlockId::BlueAercloud && !inp.get_sneak() && !inp.get_flying() {
                vel[1] = 14.5;
                on_ground = false;
                fall_impact_speed = 0.0;
                jumped = true;
            } else {
                on_ground = true;
                if !was_on_ground
                    && !inp.get_in_water()
                    && !inp.get_flying()
                    && landing_block != BlockId::GoldAercloud
                    && landing_block != BlockId::BlueAercloud
                {
                    fall_impact_speed = -vel[1];
                }
                vel[1] = 0.0;
            }
        } else {
            vel[1] = 0.0;
        }
    }
    if !on_ground && vel[1] <= 0.0 && collides_aabb(pos[0], pos[1] - 0.06, pos[2], world) {
        on_ground = true;
    }
    let now_in_water: bool = world.get_block(
        pos[0].floor() as i32,
        (pos[1] + 0.4).floor() as i32,
        pos[2].floor() as i32,
    ) == BlockId::Water;
    PlayerMotionResult::new(
        on_ground,
        fall_impact_speed,
        foot_block,
        (pos[0] - old_x).hypot(pos[2] - old_z),
        now_in_water && !was_in_water,
        jumped,
        is_sprinting,
    )
}

/// Checks whether the player AABB at `(px, py, pz)` intersects any solid voxel in `world`.
///
/// # Arguments
/// - `f32` - World X center coordinate.
/// - `f32` - World Y feet coordinate.
/// - `f32` - World Z center coordinate.
/// - `&InfiniteWorld` - World used for exact 1:1 voxel solidity queries.
///
/// # Returns
/// - `bool` - `true` if any overlapped voxel is solid.
pub(crate) fn collides_aabb(px: f32, py: f32, pz: f32, world: &InfiniteWorld) -> bool {
    let min_x: i32 = (px - PLAYER_HALF_W).floor() as i32;
    let max_x: i32 = (px + PLAYER_HALF_W).floor() as i32;
    let min_y: i32 = py.floor() as i32;
    let max_y: i32 = (py + PLAYER_HEIGHT - 0.02).floor() as i32;
    let min_z: i32 = (pz - PLAYER_HALF_W).floor() as i32;
    let max_z: i32 = (pz + PLAYER_HALF_W).floor() as i32;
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

/// Checks whether the player footprint has solid voxel support immediately below.
///
/// # Arguments
/// - `f32` - World X center coordinate.
/// - `f32` - World Y feet coordinate.
/// - `f32` - World Z center coordinate.
/// - `&InfiniteWorld` - World used for solidity queries.
///
/// # Returns
/// - `bool` - `true` if at least one solid voxel supports the player footprint.
fn has_ground_support(px: f32, py: f32, pz: f32, world: &InfiniteWorld) -> bool {
    let y_below: i32 = (py - 0.15).floor() as i32;
    let min_x: i32 = (px - PLAYER_HALF_W * 0.85).floor() as i32;
    let max_x: i32 = (px + PLAYER_HALF_W * 0.85).floor() as i32;
    let min_z: i32 = (pz - PLAYER_HALF_W * 0.85).floor() as i32;
    let max_z: i32 = (pz + PLAYER_HALF_W * 0.85).floor() as i32;
    for z in min_z..=max_z {
        for x in min_x..=max_x {
            if world.is_solid(x, y_below, z) {
                return true;
            }
        }
    }
    false
}

/// Checks whether a candidate block coordinate overlaps the player's AABB.
///
/// # Arguments
/// - `i32` - Candidate block X coordinate.
/// - `i32` - Candidate block Y coordinate.
/// - `i32` - Candidate block Z coordinate.
/// - `[f32; 3]` - Current player feet position.
///
/// # Returns
/// - `bool` - `true` if the block overlaps the player volume.
pub(crate) fn block_intersects_player(bx: i32, by: i32, bz: i32, pos: [f32; 3]) -> bool {
    let p_min: [f32; 3] = [pos[0] - PLAYER_HALF_W, pos[1], pos[2] - PLAYER_HALF_W];
    let p_max: [f32; 3] = [
        pos[0] + PLAYER_HALF_W,
        pos[1] + PLAYER_HEIGHT,
        pos[2] + PLAYER_HALF_W,
    ];
    let b_min: [f32; 3] = [bx as f32, by as f32, bz as f32];
    let b_max: [f32; 3] = [bx as f32 + 1.0, by as f32 + 1.0, bz as f32 + 1.0];
    p_min[0] < b_max[0]
        && p_max[0] > b_min[0]
        && p_min[1] < b_max[1]
        && p_max[1] > b_min[1]
        && p_min[2] < b_max[2]
        && p_max[2] > b_min[2]
}

/// Steps unrestricted no-clip camera flight for Spectator mode.
///
/// # Arguments
///
/// - `&mut [f32; 3]` - Mutable player position.
/// - `&mut [f32; 3]` - Mutable velocity vector.
/// - `f32` - Frame delta time in seconds.
/// - `[f32; 3]` - Desired horizontal movement direction.
/// - `bool` - Whether sprint boost is held.
/// - `bool` - Whether upward flight is held.
/// - `bool` - Whether downward flight is held.
pub(crate) fn step_spectator_motion(
    pos: &mut [f32; 3],
    vel: &mut [f32; 3],
    dt: f32,
    wish_dir: [f32; 3],
    sprint: bool,
    fly_up: bool,
    fly_down: bool,
) {
    let speed: f32 = if sprint { 24.0 } else { 12.0 };
    let vy_target: f32 = if fly_up {
        11.0
    } else if fly_down {
        -11.0
    } else {
        0.0
    };
    let blend: f32 = (14.0 * dt).clamp(0.0, 1.0);
    vel[0] += (wish_dir[0] * speed - vel[0]) * blend;
    vel[1] += (vy_target - vel[1]) * blend;
    vel[2] += (wish_dir[2] * speed - vel[2]) * blend;
    pos[0] += vel[0] * dt;
    pos[1] = (pos[1] + vel[1] * dt).clamp(2.0, (CHUNK_HEIGHT as f32) + 24.0);
    pos[2] += vel[2] * dt;
}
