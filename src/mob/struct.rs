use super::*;

/// Active 3D mob entity with kinematic and AI state.
#[derive(Clone, CustomDebug, Data)]
pub struct Mob {
    #[get(type(copy))]
    pub(crate) kind: MobKind,
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) vel: [f32; 3],
    #[get(type(copy))]
    pub(crate) yaw: f32,
    #[get(type(copy))]
    pub(crate) target_yaw: f32,
    #[get(type(copy))]
    pub(crate) walk_phase: f32,
    #[get(type(copy))]
    pub(crate) health: f32,
    #[get(type(copy))]
    pub(crate) hurt_timer: f32,
    #[get(type(copy))]
    pub(crate) ai_timer: f32,
    #[get(type(copy))]
    pub(crate) moving: bool,
    #[get(type(copy))]
    pub(crate) flee_timer: f32,
    #[get(type(copy))]
    pub(crate) attack_cooldown: f32,
    #[get(type(copy))]
    pub(crate) fuse_timer: f32,
    #[get(type(copy))]
    pub(crate) on_ground: bool,
}

/// Outcome of a melee raycast strike against a mob.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct MobHitResult {
    #[get(type(copy))]
    pub(crate) hit_pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) killed: bool,
    #[get(type(copy))]
    pub(crate) kind: MobKind,
}

/// Player damage, knockback, creeper detonations, and skeleton shots in one tick.
#[derive(Clone, CustomDebug, Data, New)]
pub struct MobUpdateOutcome {
    #[get(type(copy))]
    pub(crate) player_damage: f32,
    #[get(type(copy))]
    pub(crate) player_knockback: [f32; 3],
    pub(crate) creeper_blasts: Vec<[i32; 3]>,
    pub(crate) skeleton_shots: Vec<([f32; 3], [f32; 3])>,
}

/// Manager for living passive and hostile 3D mobs.
#[derive(Clone, CustomDebug, Data)]
pub struct MobSystem {
    pub(crate) mobs: Vec<Mob>,
    #[get(type(copy))]
    pub(crate) rng_state: u32,
    #[get(type(copy))]
    pub(crate) spawn_timer: f32,
}

/// Packed transform and color specification for emitting one instanced articulated mob limb box.
#[derive(Clone, Copy, Getter)]
pub(crate) struct MobBoxSpec {
    #[get(type(copy))]
    pub(crate) mob_pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) cy: f32,
    #[get(type(copy))]
    pub(crate) sy: f32,
    #[get(type(copy))]
    pub(crate) center: [f32; 3],
    #[get(type(copy))]
    pub(crate) size: [f32; 3],
    #[get(type(copy))]
    pub(crate) pitch_x: f32,
    #[get(type(copy))]
    pub(crate) pivot: [f32; 3],
    #[get(type(copy))]
    pub(crate) color: [u8; 4],
}
