use super::*;

/// Active 3D mob entity with kinematic, companion, and boss AI state.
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
    #[get(type(copy))]
    pub(crate) tamed: bool,
    #[get(type(copy))]
    pub(crate) variant_scale: f32,
    #[get(type(copy))]
    pub(crate) burn_timer: f32,
    #[get(type(copy))]
    pub(crate) angry_timer: f32,
    #[get(type(copy))]
    pub(crate) orbit_angle: f32,
}

/// HUD Boss Health Bar telemetry snapshot for the closest active dimensional boss or mini-boss.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct BossBarSnapshot {
    #[get(type(copy))]
    pub(crate) kind: MobKind,
    #[get(type(copy))]
    pub(crate) name_zh: &'static str,
    #[get(type(copy))]
    pub(crate) health: f32,
    #[get(type(copy))]
    pub(crate) max_health: f32,
    #[get(type(copy))]
    pub(crate) style: BossBarStyle,
}

/// Ranged projectile or energy breath attack emitted by a mob or boss in one simulation tick.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct MobProjectileEvent {
    #[get(type(copy))]
    pub(crate) kind: MobProjectileKind,
    #[get(type(copy))]
    pub(crate) origin: [f32; 3],
    #[get(type(copy))]
    pub(crate) vel: [f32; 3],
    #[get(type(copy))]
    pub(crate) damage: f32,
}

/// Outcome of a melee raycast or arrow strike against a mob.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct MobHitResult {
    #[get(type(copy))]
    pub(crate) hit_pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) killed: bool,
    #[get(type(copy))]
    pub(crate) kind: MobKind,
    #[get(type(copy))]
    pub(crate) xp_reward: f32,
    pub(crate) bonus_loot: Option<(HotbarItem, u16)>,
    pub(crate) boss_defeated: Option<MobKind>,
}

/// Per-tick world-independent parameters for [`MobSystem::update_with_context`].
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct MobUpdateContext<'a> {
    #[get(type(copy))]
    pub(crate) dt: f32,
    #[get(type(copy))]
    pub(crate) player_pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) time_of_day: f32,
    #[get(type(copy))]
    pub(crate) allow_hostile: bool,
    #[get(type(copy))]
    pub(crate) end_crystals: &'a [[f32; 3]],
    #[get(type(copy))]
    pub(crate) player_invisible: bool,
}

/// Internal per-tick read-only snapshot shared across flying and ground mob step helpers.
#[derive(Clone, Copy, Getter)]
pub(crate) struct MobStepCtx<'a> {
    #[get(type(copy))]
    pub(crate) dt: f32,
    #[get(type(copy))]
    pub(crate) world: &'a InfiniteWorld,
    #[get(type(copy))]
    pub(crate) player_pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) allow_hostile: bool,
    #[get(type(copy))]
    pub(crate) detect_scale: f32,
    #[get(type(copy))]
    pub(crate) end_crystals: &'a [[f32; 3]],
    #[get(type(copy))]
    pub(crate) cat_positions: &'a [[f32; 3]],
    #[get(type(copy))]
    pub(crate) hostile_targets: &'a [(usize, [f32; 3])],
}

/// Player damage, knockback, detonations, projectiles, status effects, and End Crystal beams in one tick.
#[derive(Clone, CustomDebug, Data, New)]
pub struct MobUpdateOutcome {
    #[get(type(copy))]
    pub(crate) player_damage: f32,
    #[get(type(copy))]
    pub(crate) player_knockback: [f32; 3],
    pub(crate) creeper_blasts: Vec<[i32; 3]>,
    pub(crate) skeleton_shots: Vec<([f32; 3], [f32; 3])>,
    pub(crate) projectiles: Vec<MobProjectileEvent>,
    pub(crate) inflicted_effects: Vec<(PotionEffectKind, f32, u8)>,
    pub(crate) crystal_beams: Vec<([f32; 3], [f32; 3])>,
}

/// Manager for living passive, neutral, hostile, and boss 3D mobs across all four dimensions.
#[derive(Clone, CustomDebug, Data)]
pub struct MobSystem {
    pub(crate) mobs: Vec<Mob>,
    #[get(type(copy))]
    pub(crate) rng_state: u32,
    #[get(type(copy))]
    pub(crate) spawn_timer: f32,
    #[get(type(copy))]
    pub(crate) dragon_defeated: bool,
    #[get(type(copy))]
    pub(crate) sun_spirit_defeated: bool,
    #[get(type(copy))]
    pub(crate) wither_defeated: bool,
}

/// Packed transform, finish, and color specification for emitting one instanced articulated mob limb box.
#[derive(Clone, Copy, Getter)]
pub(crate) struct MobBoxSpec {
    #[get(type(copy))]
    pub(crate) mob_pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) cy: f32,
    #[get(type(copy))]
    pub(crate) sy: f32,
    #[get(type(copy))]
    pub(crate) scale: f32,
    #[get(type(copy))]
    pub(crate) center: [f32; 3],
    #[get(type(copy))]
    pub(crate) size: [f32; 3],
    #[get(type(copy))]
    pub(crate) pitch_x: f32,
    #[get(type(copy))]
    pub(crate) roll_z: f32,
    #[get(type(copy))]
    pub(crate) pivot: [f32; 3],
    #[get(type(copy))]
    pub(crate) color: [u8; 4],
    #[get(type(copy))]
    pub(crate) finish: [u8; 3],
}
