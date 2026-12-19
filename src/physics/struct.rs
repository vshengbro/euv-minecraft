use super::*;

/// Cellular-automata fluid simulator for water and lava propagation and reactions.
#[derive(Clone, CustomDebug, Data)]
pub struct FluidSimulator {
    pub(crate) water_queue: VecDeque<[i32; 3]>,
    pub(crate) water_set: HashSet<[i32; 3]>,
    pub(crate) lava_queue: VecDeque<[i32; 3]>,
    pub(crate) lava_set: HashSet<[i32; 3]>,
    #[get(type(copy))]
    pub(crate) water_timer: f32,
    #[get(type(copy))]
    pub(crate) lava_timer: f32,
}

/// Active wind charge projectile entity in flight.
#[derive(Clone, Copy, CustomDebug, Data, New)]
pub struct WindChargeEntity {
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) vel: [f32; 3],
    #[get(type(copy))]
    pub(crate) age: f32,
}

/// Active dropped item entity bouncing on terrain.
#[derive(Clone, Copy, CustomDebug, Data, New)]
pub struct DroppedItemEntity {
    #[get(type(copy))]
    pub(crate) item: HotbarItem,
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) vel: [f32; 3],
    #[get(type(copy))]
    pub(crate) age: f32,
}

/// Active ballistic arrow entity launched by a player bow or hostile skeleton.
#[derive(Clone, Copy, CustomDebug, Data, New)]
pub struct ArrowEntity {
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) vel: [f32; 3],
    #[get(type(copy))]
    pub(crate) age: f32,
    #[get(type(copy))]
    pub(crate) from_player: bool,
    #[get(type(copy))]
    pub(crate) damage: f32,
    #[get(type(copy))]
    pub(crate) is_crit: bool,
}

/// Container for active ballistic projectiles and dropped items.
#[derive(Clone, CustomDebug, Data)]
pub struct BallisticsSystem {
    pub(crate) wind_charges: Vec<WindChargeEntity>,
    pub(crate) dropped_items: Vec<DroppedItemEntity>,
    pub(crate) arrows: Vec<ArrowEntity>,
}

/// Per-frame player motion inputs for rigid-body kinematics.
#[derive(Clone, Copy, CustomDebug, Getter)]
pub struct PlayerMotionInput {
    #[get(type(copy))]
    pub(crate) wish_dir: [f32; 3],
    #[get(type(copy))]
    pub(crate) jump: bool,
    #[get(type(copy))]
    pub(crate) jump_buffered: bool,
    #[get(type(copy))]
    pub(crate) coyote_active: bool,
    #[get(type(copy))]
    pub(crate) sneak: bool,
    #[get(type(copy))]
    pub(crate) sprint: bool,
    #[get(type(copy))]
    pub(crate) flying: bool,
    #[get(type(copy))]
    pub(crate) in_water: bool,
    #[get(type(copy))]
    pub(crate) fly_up: bool,
    #[get(type(copy))]
    pub(crate) fly_down: bool,
}

/// Output summary from one player rigid-body physics step.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct PlayerMotionResult {
    #[get(type(copy))]
    pub(crate) on_ground: bool,
    #[get(type(copy))]
    pub(crate) fall_impact_speed: f32,
    #[get(type(copy))]
    pub(crate) stepped_block: BlockId,
    #[get(type(copy))]
    pub(crate) moved_dist: f32,
    #[get(type(copy))]
    pub(crate) entered_water: bool,
    #[get(type(copy))]
    pub(crate) jumped: bool,
    #[get(type(copy))]
    pub(crate) is_sprinting: bool,
}

/// Gravity-affected falling block entity (such as unsupported sand).
#[derive(Clone, Copy, CustomDebug, Data, New)]
pub struct FallingBlock {
    #[get(type(copy))]
    pub(crate) block: BlockId,
    #[get(type(copy))]
    pub(crate) x: i32,
    #[get(type(copy))]
    pub(crate) y: f32,
    #[get(type(copy))]
    pub(crate) z: i32,
    #[get(type(copy))]
    pub(crate) vy: f32,
}

/// Output summary from one ballistics and dropped-item simulation step.
#[derive(Clone, CustomDebug, Getter, New)]
pub struct BallisticsStepResult {
    pub(crate) bursts: Vec<[f32; 3]>,
    #[get(type(copy))]
    pub(crate) player_impulse: [f32; 3],
    pub(crate) picked_up: Vec<HotbarItem>,
    #[get(type(copy))]
    pub(crate) arrow_player_damage: f32,
}

/// Output summary from a TNT detonation including player knockback and blasted blocks.
#[derive(Clone, CustomDebug, Getter, New)]
pub struct TntBlastResult {
    #[get(type(copy))]
    pub(crate) player_impulse: [f32; 3],
    pub(crate) broken_blocks: Vec<([i32; 3], BlockId)>,
}

/// World-level gravity and TNT blast physics state.
#[derive(Clone, CustomDebug, Data)]
pub struct WorldPhysics {
    pub(crate) falling_blocks: Vec<FallingBlock>,
}
