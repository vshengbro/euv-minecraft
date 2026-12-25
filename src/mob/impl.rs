use super::*;

/// Inherent implementation of [`MobKind`].
impl MobKind {
    /// Returns whether this mob species is hostile toward the player.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for hostile night mobs.
    pub const fn is_hostile(self) -> bool {
        matches!(
            self,
            Self::Zombie | Self::Skeleton | Self::Creeper | Self::Spider
        )
    }

    /// Returns the localized Chinese display name for this mob species.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Species name in Simplified Chinese.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Sheep => MOB_SHEEP_ZH,
            Self::Cow => MOB_COW_ZH,
            Self::Pig => MOB_PIG_ZH,
            Self::Chicken => MOB_CHICKEN_ZH,
            Self::Wolf => MOB_WOLF_ZH,
            Self::Zombie => MOB_ZOMBIE_ZH,
            Self::Skeleton => MOB_SKELETON_ZH,
            Self::Creeper => MOB_CREEPER_ZH,
            Self::Spider => MOB_SPIDER_ZH,
        }
    }

    /// Returns maximum health points for this species.
    ///
    /// # Returns
    ///
    /// - `f32` - Maximum health.
    pub const fn max_health(self) -> f32 {
        match self {
            Self::Chicken => 6.0,
            Self::Sheep | Self::Pig | Self::Wolf => 10.0,
            Self::Cow => 12.0,
            Self::Spider => 16.0,
            Self::Zombie | Self::Skeleton | Self::Creeper => 20.0,
        }
    }

    /// Returns horizontal collision half-width in blocks.
    ///
    /// # Returns
    ///
    /// - `f32` - Half-width in blocks.
    pub const fn half_width(self) -> f32 {
        match self {
            Self::Chicken => 0.26,
            Self::Wolf | Self::Pig => 0.36,
            Self::Sheep | Self::Cow => 0.44,
            Self::Spider => 0.56,
            Self::Zombie | Self::Skeleton | Self::Creeper => 0.35,
        }
    }

    /// Returns vertical collision height in blocks.
    ///
    /// # Returns
    ///
    /// - `f32` - Height in blocks.
    pub const fn height(self) -> f32 {
        match self {
            Self::Chicken => 0.72,
            Self::Spider => 0.80,
            Self::Wolf => 0.85,
            Self::Pig => 0.92,
            Self::Sheep => 1.25,
            Self::Cow => 1.38,
            Self::Creeper => 1.65,
            Self::Zombie | Self::Skeleton => 1.90,
        }
    }

    /// Returns base horizontal movement speed in blocks per second.
    ///
    /// # Returns
    ///
    /// - `f32` - Base movement speed.
    pub const fn move_speed(self) -> f32 {
        match self {
            Self::Chicken => 2.1,
            Self::Sheep | Self::Cow | Self::Pig => 2.3,
            Self::Wolf => 3.6,
            Self::Spider => 3.8,
            Self::Zombie | Self::Creeper => 3.1,
            Self::Skeleton => 2.8,
        }
    }

    /// Returns the 3D loot item dropped when this mob is defeated.
    ///
    /// # Returns
    ///
    /// - `HotbarItem` - Item entity spawned at the mob's defeat position.
    pub const fn loot_drop(self) -> HotbarItem {
        match self {
            Self::Sheep => HotbarItem::Wool,
            Self::Cow => HotbarItem::RawBeef,
            Self::Pig => HotbarItem::CookedPorkchop,
            Self::Chicken => HotbarItem::Apple,
            Self::Wolf => HotbarItem::Bone,
            Self::Zombie => HotbarItem::IronIngot,
            Self::Skeleton => HotbarItem::Arrow,
            Self::Creeper => HotbarItem::Gunpowder,
            Self::Spider => HotbarItem::StringItem,
        }
    }

    /// Returns survival hunger restored when hunting this mob.
    ///
    /// # Returns
    ///
    /// - `f32` - Hunger points restored (`0.0` for hostile mobs).
    pub const fn hunger_reward(self) -> f32 {
        match self {
            Self::Cow | Self::Pig => 5.0,
            Self::Sheep | Self::Chicken => 3.5,
            Self::Wolf | Self::Zombie | Self::Skeleton | Self::Creeper | Self::Spider => 0.0,
        }
    }
}

/// Default construction for [`MobSystem`].
impl Default for MobSystem {
    /// Creates an empty mob ecosystem with the default seed.
    ///
    /// # Returns
    ///
    /// - `Self` - Default mob manager.
    fn default() -> Self {
        Self::new(0)
    }
}

/// Inherent implementation of [`MobSystem`].
impl MobSystem {
    /// Creates an empty mob ecosystem seeded from the world seed.
    ///
    /// # Arguments
    ///
    /// - `u32` - Deterministic world seed.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized mob manager.
    pub fn new(seed: u32) -> Self {
        Self {
            mobs: Vec::with_capacity(32),
            rng_state: seed ^ 0x5A17_9C3B,
            spawn_timer: 0.2,
        }
    }

    /// Generates the next pseudo-random scalar in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `f32` - Normalized pseudo-random value.
    fn rand01(&mut self) -> f32 {
        let mut x: u32 = self.get_rng_state();
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.set_rng_state(x);
        (x & 0x00FF_FFFF) as f32 / 16_777_215.0
    }

    /// Returns the number of currently active mobs.
    ///
    /// # Returns
    ///
    /// - `usize` - Active mob count.
    pub fn count(&self) -> usize {
        self.get_mobs().len()
    }

    /// Populates initial passive wildlife around the spawn point.
    ///
    /// # Arguments
    ///
    /// - `&InfiniteWorld` - World used to locate dry ground surfaces.
    /// - `[f32; 3]` - Spawn center position.
    pub fn populate_initial(&mut self, world: &InfiniteWorld, center: [f32; 3]) {
        let starters: [MobKind; 8] = [
            MobKind::Sheep,
            MobKind::Sheep,
            MobKind::Cow,
            MobKind::Pig,
            MobKind::Chicken,
            MobKind::Chicken,
            MobKind::Wolf,
            MobKind::Cow,
        ];
        for (i, kind) in starters.into_iter().enumerate() {
            let base_ang: f32 = (i as f32 / 8.0) * TAU + 0.4;
            let base_dist: f32 = 10.0 + (i as f32 * 2.5);
            for attempt in 0..8_u32 {
                let ang: f32 = base_ang + (attempt as f32) * 0.48;
                let dist: f32 = base_dist + (attempt as f32) * 2.0;
                let wx: i32 = (center[0] + ang.cos() * dist).floor() as i32;
                let wz: i32 = (center[2] + ang.sin() * dist).floor() as i32;
                let sy: i32 = world.surface_y(wx, wz);
                let ground: BlockId = world.get_block(wx, sy, wz);
                let natural_ground: bool = matches!(
                    ground,
                    BlockId::Grass | BlockId::Dirt | BlockId::Sand | BlockId::Snow
                );
                if sy > SEA_LEVEL
                    && natural_ground
                    && world.get_block(wx, sy + 1, wz).is_air()
                    && world.get_block(wx, sy + 2, wz).is_air()
                {
                    let yaw: f32 = self.rand01() * TAU;
                    let target_yaw: f32 = self.rand01() * TAU;
                    let walk_phase: f32 = self.rand01() * TAU;
                    let ai_timer: f32 = 1.0 + self.rand01() * 3.0;
                    self.get_mut_mobs().push(Mob {
                        kind,
                        pos: [wx as f32 + 0.5, sy as f32 + 1.02, wz as f32 + 0.5],
                        vel: [0.0; 3],
                        yaw,
                        target_yaw,
                        walk_phase,
                        health: kind.max_health(),
                        hurt_timer: 0.0,
                        ai_timer,
                        moving: true,
                        flee_timer: 0.0,
                        attack_cooldown: 0.0,
                        fuse_timer: 0.0,
                        on_ground: true,
                    });
                    break;
                }
            }
        }
    }

    /// Spawns a specific mob species at the given world position.
    ///
    /// # Arguments
    ///
    /// - `MobKind` - Species to spawn.
    /// - `[f32; 3]` - World-space feet position.
    pub fn spawn_kind_at(&mut self, kind: MobKind, pos: [f32; 3]) {
        let yaw: f32 = self.rand01() * TAU;
        self.get_mut_mobs().push(Mob {
            kind,
            pos,
            vel: [0.0; 3],
            yaw,
            target_yaw: yaw,
            walk_phase: 0.0,
            health: kind.max_health(),
            hurt_timer: 0.0,
            ai_timer: 1.5,
            moving: true,
            flee_timer: 0.0,
            attack_cooldown: 0.0,
            fuse_timer: 0.0,
            on_ground: true,
        });
    }

    /// Advances mob spawning, despawning, terrain and fluid physics, and combat AI.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    /// - `&InfiniteWorld` - World used for terrain and fluid checks.
    /// - `[f32; 3]` - Current player feet position.
    /// - `f32` - Normalized time of day in `[0.0, 1.0)`.
    /// - `bool` - Whether hostile mobs deal damage to the player.
    ///
    /// # Returns
    ///
    /// - `MobUpdateOutcome` - Damage and knockback inflicted on the player this tick.
    pub fn update(
        &mut self,
        dt: f32,
        world: &InfiniteWorld,
        player_pos: [f32; 3],
        time_of_day: f32,
        survival_mode: bool,
    ) -> MobUpdateOutcome {
        let sun_y: f32 = (time_of_day * TAU).sin();
        let is_night: bool = sun_y < -0.08;
        self.get_mut_mobs().retain_mut(|m: &mut Mob| {
            let pos: [f32; 3] = m.get_pos();
            let d: f32 = (pos[0] - player_pos[0]).hypot(pos[2] - player_pos[2]);
            if d > 72.0 || pos[1] < 2.0 {
                return false;
            }
            let undead_burns: bool = matches!(m.get_kind(), MobKind::Zombie | MobKind::Skeleton);
            if !is_night && undead_burns && sun_y > 0.25 {
                let hp: f32 = m.get_health() - dt * 3.0;
                m.set_health(hp);
                m.set_hurt_timer(0.25);
                if hp <= 0.0 {
                    return false;
                }
            }
            true
        });
        let st: f32 = self.get_spawn_timer() - dt;
        if st <= 0.0 {
            self.set_spawn_timer(1.8);
            let passive_count: usize = self
                .get_mobs()
                .iter()
                .filter(|m: &&Mob| !m.get_kind().is_hostile())
                .count();
            let hostile_count: usize = self
                .get_mobs()
                .iter()
                .filter(|m: &&Mob| m.get_kind().is_hostile())
                .count();
            if passive_count < 16 {
                self.try_spawn_near(world, player_pos, false);
            }
            if is_night && hostile_count < 8 {
                self.try_spawn_near(world, player_pos, true);
            }
        } else {
            self.set_spawn_timer(st);
        }
        let mut player_damage: f32 = 0.0;
        let mut player_knockback: [f32; 3] = [0.0; 3];
        let mut creeper_blasts: Vec<[i32; 3]> = Vec::new();
        let mut skeleton_shots: Vec<([f32; 3], [f32; 3])> = Vec::new();
        for m in self.get_mut_mobs() {
            m.set_hurt_timer((m.get_hurt_timer() - dt).max(0.0));
            m.set_flee_timer((m.get_flee_timer() - dt).max(0.0));
            m.set_attack_cooldown((m.get_attack_cooldown() - dt).max(0.0));
            let ai_timer: f32 = m.get_ai_timer() - dt;
            m.set_ai_timer(ai_timer);
            let mut pos: [f32; 3] = m.get_pos();
            let mut vel: [f32; 3] = m.get_vel();
            let kind: MobKind = m.get_kind();
            let dx_p: f32 = player_pos[0] - pos[0];
            let dz_p: f32 = player_pos[2] - pos[2];
            let dist_p: f32 = dx_p.hypot(dz_p);
            let speed_mul: f32 = if kind == MobKind::Skeleton && (5.0..=16.0).contains(&dist_p) {
                m.set_target_yaw(dx_p.atan2(dz_p));
                m.set_moving(false);
                0.0
            } else if kind.is_hostile() && dist_p < 20.0 && dist_p > 0.8 {
                m.set_target_yaw(dx_p.atan2(dz_p));
                m.set_moving(true);
                1.18
            } else if m.get_flee_timer() > 0.0 {
                m.set_target_yaw((-dx_p).atan2(-dz_p));
                m.set_moving(true);
                1.65
            } else {
                if ai_timer <= 0.0 {
                    let r1: f32 = fast_mob_hash(pos[0], pos[2], m.get_walk_phase());
                    let r2: f32 = fast_mob_hash(pos[2], pos[0], ai_timer);
                    m.set_ai_timer(2.0 + r1 * 4.5);
                    let mv: bool = r2 > 0.34;
                    m.set_moving(mv);
                    if mv {
                        m.set_target_yaw((m.get_yaw() + (r1 - 0.5) * 2.6).rem_euclid(TAU));
                    }
                }
                1.0
            };
            let cur_yaw: f32 = m.get_yaw();
            let diff: f32 = ((m.get_target_yaw() - cur_yaw + PI).rem_euclid(TAU) - PI)
                .clamp(-5.0 * dt, 5.0 * dt);
            let yaw: f32 = (cur_yaw + diff).rem_euclid(TAU);
            m.set_yaw(yaw);
            let in_water: bool = world.get_block(
                pos[0].floor() as i32,
                (pos[1] + 0.35).floor() as i32,
                pos[2].floor() as i32,
            ) == BlockId::Water;
            let spd: f32 = kind.move_speed() * speed_mul * if in_water { 0.58 } else { 1.0 };
            let wish_x: f32 = if m.get_moving() { yaw.sin() * spd } else { 0.0 };
            let wish_z: f32 = if m.get_moving() { yaw.cos() * spd } else { 0.0 };
            let blend: f32 = (8.0 * dt).clamp(0.0, 1.0);
            vel[0] += (wish_x - vel[0]) * blend;
            vel[2] += (wish_z - vel[2]) * blend;
            if in_water {
                let flow: [f32; 3] = fluid_flow_vector(
                    world,
                    pos[0].floor() as i32,
                    (pos[1] + 0.35).floor() as i32,
                    pos[2].floor() as i32,
                );
                vel[0] += flow[0] * dt * 2.0;
                vel[2] += flow[2] * dt * 2.0;
                vel[1] = (vel[1] + 12.0 * dt).min(2.6);
            } else {
                vel[1] = (vel[1] - 24.0 * dt).max(-36.0);
            }
            let hw: f32 = kind.half_width();
            let h: f32 = kind.height();
            let old_x: f32 = pos[0];
            let old_z: f32 = pos[2];
            let mut blocked: bool = false;
            let try_x: f32 = pos[0] + vel[0] * dt;
            if !mob_collides(try_x, pos[1], pos[2], hw, h, world) {
                pos[0] = try_x;
            } else {
                vel[0] = 0.0;
                blocked = true;
            }
            let try_z: f32 = pos[2] + vel[2] * dt;
            if !mob_collides(pos[0], pos[1], try_z, hw, h, world) {
                pos[2] = try_z;
            } else {
                vel[2] = 0.0;
                blocked = true;
            }
            if blocked && m.get_moving() {
                if kind == MobKind::Spider {
                    vel[1] = 5.4;
                } else if m.get_on_ground() {
                    vel[1] = 7.8;
                }
            }
            if kind == MobKind::Spider
                && survival_mode
                && m.get_on_ground()
                && dist_p > 1.8
                && dist_p < 5.2
                && m.get_attack_cooldown() <= 0.0
            {
                let inv_d: f32 = 1.0 / dist_p.max(0.2);
                vel[0] = dx_p * inv_d * 7.2;
                vel[1] = 6.2;
                vel[2] = dz_p * inv_d * 7.2;
                m.set_attack_cooldown(1.4);
            }
            let try_y: f32 = pos[1] + vel[1] * dt;
            let mut on_ground: bool = false;
            if !mob_collides(pos[0], try_y, pos[2], hw, h, world) {
                pos[1] = try_y;
            } else {
                if vel[1] < 0.0 {
                    on_ground = true;
                    pos[1] = try_y.floor() + 1.0 + 1e-4;
                }
                vel[1] = 0.0;
            }
            m.set_pos(pos);
            m.set_vel(vel);
            m.set_on_ground(on_ground);
            let moved: f32 = (pos[0] - old_x).hypot(pos[2] - old_z);
            if moved > 1e-4 {
                m.set_walk_phase(m.get_walk_phase() + moved * 4.2);
            }
            if kind == MobKind::Creeper {
                if survival_mode && dist_p < 3.2 && (player_pos[1] - pos[1]).abs() < 2.2 {
                    let fuse: f32 = m.get_fuse_timer() + dt;
                    m.set_fuse_timer(fuse);
                    if fuse >= 1.5 {
                        creeper_blasts.push([
                            pos[0].floor() as i32,
                            (pos[1] + 0.5).floor() as i32,
                            pos[2].floor() as i32,
                        ]);
                        m.set_health(0.0);
                    }
                } else if dist_p > 5.0 || !survival_mode {
                    m.set_fuse_timer((m.get_fuse_timer() - dt * 1.5).max(0.0));
                }
            } else if survival_mode
                && kind == MobKind::Skeleton
                && (4.5..=18.0).contains(&dist_p)
                && m.get_attack_cooldown() <= 0.0
            {
                m.set_attack_cooldown(2.2);
                let shoot_from: [f32; 3] = [pos[0], pos[1] + 1.45, pos[2]];
                let aim_dy: f32 = (player_pos[1] + 1.15 - shoot_from[1]) + dist_p * 0.08;
                skeleton_shots.push((shoot_from, [dx_p, aim_dy, dz_p]));
            } else if survival_mode
                && kind.is_hostile()
                && dist_p < 1.55
                && (player_pos[1] - pos[1]).abs() < 1.6
                && m.get_attack_cooldown() <= 0.0
            {
                m.set_attack_cooldown(1.25);
                player_damage += 2.5;
                let inv: f32 = 1.0 / dist_p.max(0.2);
                player_knockback[0] += dx_p * inv * 6.0;
                player_knockback[1] += 4.2;
                player_knockback[2] += dz_p * inv * 6.0;
            }
        }
        self.get_mut_mobs().retain(|m: &Mob| m.get_health() > 0.0);
        MobUpdateOutcome::new(
            player_damage,
            player_knockback,
            creeper_blasts,
            skeleton_shots,
        )
    }

    /// Attempts to spawn one biome-appropriate mob near the player.
    ///
    /// # Arguments
    ///
    /// - `&InfiniteWorld` - World used for biome and surface lookup.
    /// - `[f32; 3]` - Current player position.
    /// - `bool` - Whether to spawn a hostile night mob.
    fn try_spawn_near(&mut self, world: &InfiniteWorld, player_pos: [f32; 3], hostile: bool) {
        let ang: f32 = self.rand01() * TAU;
        let dist: f32 = 16.0 + self.rand01() * 24.0;
        let wx: i32 = (player_pos[0] + ang.cos() * dist).floor() as i32;
        let wz: i32 = (player_pos[2] + ang.sin() * dist).floor() as i32;
        let sy: i32 = world.surface_y(wx, wz);
        if sy <= SEA_LEVEL
            || !world.get_block(wx, sy, wz).is_solid()
            || !world.get_block(wx, sy + 1, wz).is_air()
        {
            return;
        }
        let biome: BiomeId = world.biome_at(wx, wz);
        let r: f32 = self.rand01();
        let kind: MobKind = if hostile {
            if r < 0.32 {
                MobKind::Zombie
            } else if r < 0.58 {
                MobKind::Skeleton
            } else if r < 0.80 {
                MobKind::Creeper
            } else {
                MobKind::Spider
            }
        } else {
            match biome {
                BiomeId::OakForest | BiomeId::CherryGrove => {
                    if r < 0.30 {
                        MobKind::Wolf
                    } else if r < 0.58 {
                        MobKind::Sheep
                    } else if r < 0.80 {
                        MobKind::Pig
                    } else {
                        MobKind::Chicken
                    }
                }
                BiomeId::SnowyPeaks => {
                    if r < 0.55 {
                        MobKind::Wolf
                    } else {
                        MobKind::Sheep
                    }
                }
                _ => {
                    if r < 0.30 {
                        MobKind::Sheep
                    } else if r < 0.56 {
                        MobKind::Cow
                    } else if r < 0.80 {
                        MobKind::Pig
                    } else {
                        MobKind::Chicken
                    }
                }
            }
        };
        let yaw: f32 = self.rand01() * TAU;
        let target_yaw: f32 = self.rand01() * TAU;
        let ai_timer: f32 = 1.5 + self.rand01() * 3.0;
        self.get_mut_mobs().push(Mob {
            kind,
            pos: [wx as f32 + 0.5, sy as f32 + 1.02, wz as f32 + 0.5],
            vel: [0.0; 3],
            yaw,
            target_yaw,
            walk_phase: 0.0,
            health: kind.max_health(),
            hurt_timer: 0.0,
            ai_timer,
            moving: true,
            flee_timer: 0.0,
            attack_cooldown: 0.0,
            fuse_timer: 0.0,
            on_ground: true,
        });
    }

    /// Raycasts against active mob bounding boxes and damages the closest hit mob.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Ray origin in world space.
    /// - `[f32; 3]` - Normalized ray direction.
    /// - `f32` - Maximum melee reach in blocks.
    /// - `f32` - Melee damage to apply on hit.
    ///
    /// # Returns
    ///
    /// - `Option<MobHitResult>` - Hit details if a mob was struck.
    pub fn try_melee_hit(
        &mut self,
        origin: [f32; 3],
        dir: [f32; 3],
        max_dist: f32,
        damage: f32,
    ) -> Option<MobHitResult> {
        let mut best: Option<(usize, f32, [f32; 3])> = None;
        for (i, m) in self.get_mobs().iter().enumerate() {
            let pos: [f32; 3] = m.get_pos();
            let hw: f32 = m.get_kind().half_width() + 0.14;
            let h: f32 = m.get_kind().height() + 0.08;
            let bmin: [f32; 3] = [pos[0] - hw, pos[1], pos[2] - hw];
            let bmax: [f32; 3] = [pos[0] + hw, pos[1] + h, pos[2] + hw];
            if let Some(t) = ray_aabb_intersect(origin, dir, bmin, bmax, max_dist)
                && best.is_none_or(|(_, bt, _): (usize, f32, [f32; 3])| t < bt)
            {
                let hit_p: [f32; 3] = [
                    origin[0] + dir[0] * t,
                    origin[1] + dir[1] * t,
                    origin[2] + dir[2] * t,
                ];
                best = Some((i, t, hit_p));
            }
        }
        let (idx, _, hit_pos): (usize, f32, [f32; 3]) = best?;
        let mobs: &mut Vec<Mob> = self.get_mut_mobs();
        let m: &mut Mob = &mut mobs[idx];
        let hp: f32 = m.get_health() - damage;
        m.set_health(hp);
        m.set_hurt_timer(0.35);
        m.set_flee_timer(5.5);
        let len: f32 = dir[0].hypot(dir[2]).max(0.01);
        let mut vel: [f32; 3] = m.get_vel();
        vel[0] += (dir[0] / len) * 6.8;
        vel[1] = 4.6;
        vel[2] += (dir[2] / len) * 6.8;
        m.set_vel(vel);
        let kind: MobKind = m.get_kind();
        let killed: bool = hp <= 0.0;
        if killed {
            mobs.swap_remove(idx);
        }
        Some(MobHitResult::new(hit_pos, killed, kind))
    }

    /// Checks whether a flying arrow point intersects any active mob and applies damage.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Current world-space position of the arrow.
    /// - `f32` - Damage to apply on impact.
    ///
    /// # Returns
    ///
    /// - `Option<MobHitResult>` - Hit details if a mob was struck.
    pub fn try_arrow_hit(&mut self, arrow_pos: [f32; 3], damage: f32) -> Option<MobHitResult> {
        let mut hit_idx: Option<usize> = None;
        for (i, m) in self.get_mobs().iter().enumerate() {
            let pos: [f32; 3] = m.get_pos();
            let hw: f32 = m.get_kind().half_width() + 0.25;
            let h: f32 = m.get_kind().height() + 0.15;
            if (arrow_pos[0] - pos[0]).abs() <= hw
                && (arrow_pos[2] - pos[2]).abs() <= hw
                && arrow_pos[1] >= pos[1] - 0.1
                && arrow_pos[1] <= pos[1] + h
            {
                hit_idx = Some(i);
                break;
            }
        }
        let idx: usize = hit_idx?;
        let mobs: &mut Vec<Mob> = self.get_mut_mobs();
        let m: &mut Mob = &mut mobs[idx];
        let hp: f32 = m.get_health() - damage;
        m.set_health(hp);
        m.set_hurt_timer(0.35);
        m.set_flee_timer(5.5);
        let mut vel: [f32; 3] = m.get_vel();
        vel[1] = 3.6;
        m.set_vel(vel);
        let kind: MobKind = m.get_kind();
        let killed: bool = hp <= 0.0;
        if killed {
            mobs.swap_remove(idx);
        }
        Some(MobHitResult::new(arrow_pos, killed, kind))
    }

    /// Appends instanced articulated 3D boxy PBR limbs for all nearby mobs with zero vertex uploads.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Current camera world position for distance culling.
    /// - `&mut DynamicPbrFrame<'_>` - Mutable frame instance, material, and batch buffers.
    pub fn append_pbr_meshes(&self, cam_pos: [f32; 3], frame: &mut DynamicPbrFrame<'_>) {
        for m in self.get_mobs() {
            let pos: [f32; 3] = m.get_pos();
            let d2: f32 = (pos[0] - cam_pos[0]).powi(2) + (pos[2] - cam_pos[2]).powi(2);
            if d2 > 68.0 * 68.0 {
                continue;
            }
            let hurt: bool = m.get_hurt_timer() > 0.02;
            let fuse_flash: bool = m.get_kind() == MobKind::Creeper
                && m.get_fuse_timer() > 0.05
                && ((m.get_fuse_timer() * 12.0) as i32 % 2 == 0);
            let swing: f32 = m.get_walk_phase().sin() * 0.48;
            let cy: f32 = m.get_yaw().cos();
            let sy: f32 = m.get_yaw().sin();
            let add_part: MobPartFn<'_> =
                &mut |center: [f32; 3],
                      size: [f32; 3],
                      pitch_x: f32,
                      pivot: [f32; 3],
                      rgb: [u8; 3]| {
                    let col: [u8; 4] = if fuse_flash {
                        [255, 255, 255, 255]
                    } else if hurt {
                        [
                            (rgb[0] as u16 + 140).min(255) as u8,
                            (rgb[1] / 2).max(20),
                            (rgb[2] / 2).max(20),
                            255,
                        ]
                    } else {
                        [rgb[0], rgb[1], rgb[2], 255]
                    };
                    let spec: MobBoxSpec = MobBoxSpec {
                        mob_pos: pos,
                        cy,
                        sy,
                        center,
                        size,
                        pitch_x,
                        pivot,
                        color: col,
                    };
                    emit_mob_box_instance(frame, spec);
                };
            match m.get_kind() {
                MobKind::Sheep => {
                    add_part(
                        [0.0, 0.72, 0.0],
                        [0.68, 0.56, 1.05],
                        0.0,
                        [0.0; 3],
                        [238, 236, 228],
                    );
                    add_part(
                        [0.0, 0.92, 0.62],
                        [0.42, 0.42, 0.44],
                        0.0,
                        [0.0; 3],
                        [214, 186, 162],
                    );
                    add_part(
                        [0.0, 1.02, 0.56],
                        [0.44, 0.22, 0.36],
                        0.0,
                        [0.0; 3],
                        [242, 240, 234],
                    );
                    for &(lx, lz, sgn) in &[
                        (-0.20, 0.34, 1.0),
                        (0.20, 0.34, -1.0),
                        (-0.20, -0.34, -1.0),
                        (0.20, -0.34, 1.0),
                    ] {
                        add_part(
                            [lx, 0.24, lz],
                            [0.18, 0.48, 0.18],
                            swing * sgn,
                            [lx, 0.48, lz],
                            [186, 160, 138],
                        );
                    }
                }
                MobKind::Cow => {
                    add_part(
                        [0.0, 0.80, 0.0],
                        [0.72, 0.60, 1.18],
                        0.0,
                        [0.0; 3],
                        [92, 62, 42],
                    );
                    add_part(
                        [0.16, 0.88, 0.18],
                        [0.44, 0.32, 0.42],
                        0.0,
                        [0.0; 3],
                        [228, 224, 214],
                    );
                    add_part(
                        [0.0, 0.98, 0.72],
                        [0.46, 0.44, 0.42],
                        0.0,
                        [0.0; 3],
                        [86, 58, 40],
                    );
                    add_part(
                        [-0.24, 1.22, 0.66],
                        [0.08, 0.18, 0.08],
                        0.0,
                        [0.0; 3],
                        [204, 198, 184],
                    );
                    add_part(
                        [0.24, 1.22, 0.66],
                        [0.08, 0.18, 0.08],
                        0.0,
                        [0.0; 3],
                        [204, 198, 184],
                    );
                    for &(lx, lz, sgn) in &[
                        (-0.22, 0.40, 1.0),
                        (0.22, 0.40, -1.0),
                        (-0.22, -0.40, -1.0),
                        (0.22, -0.40, 1.0),
                    ] {
                        add_part(
                            [lx, 0.27, lz],
                            [0.19, 0.54, 0.19],
                            swing * sgn,
                            [lx, 0.54, lz],
                            [76, 52, 36],
                        );
                    }
                }
                MobKind::Pig => {
                    add_part(
                        [0.0, 0.54, 0.0],
                        [0.62, 0.48, 0.94],
                        0.0,
                        [0.0; 3],
                        [242, 166, 174],
                    );
                    add_part(
                        [0.0, 0.68, 0.56],
                        [0.44, 0.42, 0.42],
                        0.0,
                        [0.0; 3],
                        [246, 174, 182],
                    );
                    add_part(
                        [0.0, 0.62, 0.80],
                        [0.22, 0.16, 0.10],
                        0.0,
                        [0.0; 3],
                        [228, 134, 146],
                    );
                    for &(lx, lz, sgn) in &[
                        (-0.19, 0.30, 1.0),
                        (0.19, 0.30, -1.0),
                        (-0.19, -0.30, -1.0),
                        (0.19, -0.30, 1.0),
                    ] {
                        add_part(
                            [lx, 0.17, lz],
                            [0.17, 0.34, 0.17],
                            swing * sgn,
                            [lx, 0.34, lz],
                            [234, 152, 162],
                        );
                    }
                }
                MobKind::Chicken => {
                    add_part(
                        [0.0, 0.40, 0.0],
                        [0.36, 0.32, 0.48],
                        0.0,
                        [0.0; 3],
                        [246, 246, 242],
                    );
                    add_part(
                        [0.0, 0.64, 0.24],
                        [0.24, 0.26, 0.24],
                        0.0,
                        [0.0; 3],
                        [248, 248, 244],
                    );
                    add_part(
                        [0.0, 0.62, 0.40],
                        [0.12, 0.08, 0.14],
                        0.0,
                        [0.0; 3],
                        [242, 198, 62],
                    );
                    add_part(
                        [0.0, 0.54, 0.36],
                        [0.08, 0.10, 0.08],
                        0.0,
                        [0.0; 3],
                        [218, 44, 44],
                    );
                    add_part(
                        [-0.10, 0.12, 0.0],
                        [0.07, 0.24, 0.07],
                        swing,
                        [-0.10, 0.24, 0.0],
                        [228, 184, 52],
                    );
                    add_part(
                        [0.10, 0.12, 0.0],
                        [0.07, 0.24, 0.07],
                        -swing,
                        [0.10, 0.24, 0.0],
                        [228, 184, 52],
                    );
                }
                MobKind::Wolf => {
                    add_part(
                        [0.0, 0.52, -0.02],
                        [0.42, 0.38, 0.82],
                        0.0,
                        [0.0; 3],
                        [214, 212, 206],
                    );
                    add_part(
                        [0.0, 0.62, 0.48],
                        [0.34, 0.32, 0.34],
                        0.0,
                        [0.0; 3],
                        [202, 198, 192],
                    );
                    add_part(
                        [0.0, 0.56, 0.70],
                        [0.18, 0.14, 0.18],
                        0.0,
                        [0.0; 3],
                        [164, 158, 152],
                    );
                    add_part(
                        [0.0, 0.58, -0.54],
                        [0.12, 0.12, 0.34],
                        -0.4,
                        [0.0, 0.58, -0.40],
                        [188, 186, 180],
                    );
                    for &(lx, lz, sgn) in &[
                        (-0.14, 0.26, 1.0),
                        (0.14, 0.26, -1.0),
                        (-0.14, -0.26, -1.0),
                        (0.14, -0.26, 1.0),
                    ] {
                        add_part(
                            [lx, 0.18, lz],
                            [0.13, 0.36, 0.13],
                            swing * sgn,
                            [lx, 0.36, lz],
                            [192, 188, 182],
                        );
                    }
                }
                MobKind::Zombie => {
                    add_part(
                        [-0.14, 0.36, 0.0],
                        [0.22, 0.72, 0.22],
                        swing,
                        [-0.14, 0.72, 0.0],
                        [64, 62, 148],
                    );
                    add_part(
                        [0.14, 0.36, 0.0],
                        [0.22, 0.72, 0.22],
                        -swing,
                        [0.14, 0.72, 0.0],
                        [64, 62, 148],
                    );
                    add_part(
                        [0.0, 1.06, 0.0],
                        [0.48, 0.68, 0.26],
                        0.0,
                        [0.0; 3],
                        [44, 154, 158],
                    );
                    add_part(
                        [0.0, 1.62, 0.0],
                        [0.44, 0.44, 0.44],
                        0.0,
                        [0.0; 3],
                        [92, 148, 76],
                    );
                    add_part(
                        [-0.36, 1.24, 0.28],
                        [0.20, 0.20, 0.66],
                        0.0,
                        [0.0; 3],
                        [84, 138, 70],
                    );
                    add_part(
                        [0.36, 1.24, 0.28],
                        [0.20, 0.20, 0.66],
                        0.0,
                        [0.0; 3],
                        [84, 138, 70],
                    );
                }
                MobKind::Skeleton => {
                    add_part(
                        [-0.14, 0.36, 0.0],
                        [0.12, 0.72, 0.12],
                        swing,
                        [-0.14, 0.72, 0.0],
                        [220, 218, 210],
                    );
                    add_part(
                        [0.14, 0.36, 0.0],
                        [0.12, 0.72, 0.12],
                        -swing,
                        [0.14, 0.72, 0.0],
                        [220, 218, 210],
                    );
                    add_part(
                        [0.0, 1.06, 0.0],
                        [0.40, 0.66, 0.20],
                        0.0,
                        [0.0; 3],
                        [210, 208, 200],
                    );
                    add_part(
                        [0.0, 1.62, 0.0],
                        [0.42, 0.42, 0.42],
                        0.0,
                        [0.0; 3],
                        [232, 230, 224],
                    );
                    add_part(
                        [-0.30, 1.18, 0.18],
                        [0.11, 0.11, 0.56],
                        0.0,
                        [0.0; 3],
                        [216, 214, 206],
                    );
                    add_part(
                        [0.30, 1.18, 0.18],
                        [0.11, 0.11, 0.56],
                        0.0,
                        [0.0; 3],
                        [216, 214, 206],
                    );
                }
                MobKind::Creeper => {
                    add_part(
                        [0.0, 0.88, 0.0],
                        [0.46, 0.82, 0.30],
                        0.0,
                        [0.0; 3],
                        [68, 178, 56],
                    );
                    add_part(
                        [0.0, 1.50, 0.0],
                        [0.46, 0.46, 0.46],
                        0.0,
                        [0.0; 3],
                        [76, 192, 62],
                    );
                    add_part(
                        [0.0, 1.48, 0.24],
                        [0.28, 0.24, 0.04],
                        0.0,
                        [0.0; 3],
                        [22, 32, 20],
                    );
                    for &(lx, lz, sgn) in &[
                        (-0.15, 0.18, 1.0),
                        (0.15, 0.18, -1.0),
                        (-0.15, -0.18, -1.0),
                        (0.15, -0.18, 1.0),
                    ] {
                        add_part(
                            [lx, 0.24, lz],
                            [0.20, 0.48, 0.20],
                            swing * sgn,
                            [lx, 0.48, lz],
                            [58, 158, 48],
                        );
                    }
                }
                MobKind::Spider => {
                    add_part(
                        [0.0, 0.42, 0.34],
                        [0.44, 0.36, 0.42],
                        0.0,
                        [0.0; 3],
                        [38, 34, 42],
                    );
                    add_part(
                        [0.0, 0.44, 0.0],
                        [0.34, 0.30, 0.32],
                        0.0,
                        [0.0; 3],
                        [46, 40, 50],
                    );
                    add_part(
                        [0.0, 0.48, -0.44],
                        [0.62, 0.48, 0.68],
                        0.0,
                        [0.0; 3],
                        [32, 28, 36],
                    );
                    add_part(
                        [-0.12, 0.46, 0.56],
                        [0.10, 0.08, 0.04],
                        0.0,
                        [0.0; 3],
                        [218, 32, 36],
                    );
                    add_part(
                        [0.12, 0.46, 0.56],
                        [0.10, 0.08, 0.04],
                        0.0,
                        [0.0; 3],
                        [218, 32, 36],
                    );
                    for &(lx, lz, sgn) in &[
                        (-0.46, 0.24, 1.0),
                        (0.46, 0.24, -1.0),
                        (-0.52, 0.06, -1.0),
                        (0.52, 0.06, 1.0),
                        (-0.52, -0.14, 1.0),
                        (0.52, -0.14, -1.0),
                        (-0.46, -0.34, -1.0),
                        (0.46, -0.34, 1.0),
                    ] {
                        add_part(
                            [lx, 0.20, lz],
                            [0.46, 0.11, 0.11],
                            swing * sgn * 0.75,
                            [lx * 0.4, 0.36, lz],
                            [42, 38, 46],
                        );
                    }
                }
            }
        }
    }
}
