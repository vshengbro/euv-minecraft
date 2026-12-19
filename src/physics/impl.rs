use super::*;

/// Default construction for [`FluidSimulator`].
impl Default for FluidSimulator {
    /// Creates an empty fluid simulator with pre-allocated queues.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized fluid simulator.
    fn default() -> Self {
        Self::new()
    }
}

/// Inherent implementation of [`FluidSimulator`].
impl FluidSimulator {
    /// Creates an empty fluid simulator with pre-allocated queues.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized fluid simulator.
    pub fn new() -> Self {
        Self {
            water_queue: VecDeque::with_capacity(256),
            water_set: HashSet::with_capacity(256),
            lava_queue: VecDeque::with_capacity(128),
            lava_set: HashSet::with_capacity(128),
            water_timer: 0.0,
            lava_timer: 0.0,
        }
    }

    /// Enqueues a world coordinate and its six cardinal neighbors for fluid updates.
    ///
    /// # Arguments
    ///
    /// - `&InfiniteWorld` - World used to inspect neighboring blocks.
    /// - `i32` - Center world X coordinate.
    /// - `i32` - Center world Y coordinate.
    /// - `i32` - Center world Z coordinate.
    pub fn notify_around(&mut self, world: &InfiniteWorld, x: i32, y: i32, z: i32) {
        for [dx, dy, dz] in FLUID_CARDINAL_OFFSETS {
            let nx: i32 = x + dx;
            let ny: i32 = y + dy;
            let nz: i32 = z + dz;
            if ny < 1 || ny >= CHUNK_HEIGHT as i32 - 1 {
                continue;
            }
            let b: BlockId = world.get_block(nx, ny, nz);
            match b {
                BlockId::Water => self.enqueue_water([nx, ny, nz]),
                BlockId::Lava => self.enqueue_lava([nx, ny, nz]),
                BlockId::Air => {
                    for [fx, fy, fz] in &FLUID_CARDINAL_OFFSETS[1..] {
                        let nb: BlockId = world.get_block(nx + fx, ny + fy, nz + fz);
                        if nb == BlockId::Water {
                            self.enqueue_water([nx + fx, ny + fy, nz + fz]);
                        } else if nb == BlockId::Lava {
                            self.enqueue_lava([nx + fx, ny + fy, nz + fz]);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Enqueues a water cell if capacity allows and it is not already queued.
    ///
    /// # Arguments
    ///
    /// - `[i32; 3]` - World block coordinates of the water cell.
    fn enqueue_water(&mut self, pos: [i32; 3]) {
        if self.get_water_set().len() < 4096 && self.get_mut_water_set().insert(pos) {
            self.get_mut_water_queue().push_back(pos);
        }
    }

    /// Enqueues a lava cell if capacity allows and it is not already queued.
    ///
    /// # Arguments
    ///
    /// - `[i32; 3]` - World block coordinates of the lava cell.
    fn enqueue_lava(&mut self, pos: [i32; 3]) {
        if self.get_lava_set().len() < 2048 && self.get_mut_lava_set().insert(pos) {
            self.get_mut_lava_queue().push_back(pos);
        }
    }

    /// Advances active water and lava cellular-automata ticks.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    /// - `&mut InfiniteWorld` - Mutable world to update fluid cells.
    pub fn update(&mut self, dt: f32, world: &mut InfiniteWorld) {
        let wt: f32 = self.get_water_timer() + dt;
        if wt >= WATER_TICK_INTERVAL {
            self.set_water_timer(wt - WATER_TICK_INTERVAL);
            self.step_fluid_kind(world, BlockId::Water, 7);
        } else {
            self.set_water_timer(wt);
        }
        let lt: f32 = self.get_lava_timer() + dt;
        if lt >= LAVA_TICK_INTERVAL {
            self.set_lava_timer(lt - LAVA_TICK_INTERVAL);
            self.step_fluid_kind(world, BlockId::Lava, 3);
        } else {
            self.set_lava_timer(lt);
        }
    }

    /// Processes up to one batch of queued cells for a single fluid species.
    ///
    /// # Arguments
    ///
    /// - `&mut InfiniteWorld` - Mutable world to update fluid cells.
    /// - `BlockId` - Fluid kind being stepped.
    /// - `u8` - Maximum horizontal spread distance in blocks.
    fn step_fluid_kind(&mut self, world: &mut InfiniteWorld, fluid: BlockId, max_spread: u8) {
        let mut batch: Vec<[i32; 3]> = Vec::with_capacity(MAX_FLUID_CELLS_PER_TICK);
        for _ in 0..MAX_FLUID_CELLS_PER_TICK {
            let popped: Option<[i32; 3]> = if fluid == BlockId::Water {
                self.get_mut_water_queue().pop_front()
            } else {
                self.get_mut_lava_queue().pop_front()
            };
            let Some(p) = popped else {
                break;
            };
            if fluid == BlockId::Water {
                self.get_mut_water_set().remove(&p);
            } else {
                self.get_mut_lava_set().remove(&p);
            }
            batch.push(p);
        }
        let other_fluid: BlockId = if fluid == BlockId::Water {
            BlockId::Lava
        } else {
            BlockId::Water
        };
        for [x, y, z] in batch {
            if y < 1 || y >= CHUNK_HEIGHT as i32 - 1 {
                continue;
            }
            let cur: BlockId = world.get_block(x, y, z);
            if cur != fluid {
                continue;
            }
            let raw_lvl: u8 = world.get_fluid_level(x, y, z);
            let is_falling: bool = (raw_lvl & FLUID_FALLING_BIT) != 0;
            let level: u8 = raw_lvl & FLUID_LEVEL_MASK;
            let is_source: bool = level == 0 && !is_falling;
            let mut reacted: bool = false;
            for [dx, dy, dz] in &FLUID_CARDINAL_OFFSETS[1..] {
                let nx: i32 = x + dx;
                let ny: i32 = y + dy;
                let nz: i32 = z + dz;
                if world.get_block(nx, ny, nz) == other_fluid {
                    if fluid == BlockId::Lava {
                        let stone: BlockId = if is_source {
                            BlockId::Obsidian
                        } else {
                            BlockId::Cobblestone
                        };
                        world.set_block(x, y, z, stone);
                        reacted = true;
                        break;
                    } else {
                        let nlvl: u8 = world.get_fluid_level(nx, ny, nz);
                        let stone: BlockId = if nlvl == 0 {
                            BlockId::Obsidian
                        } else {
                            BlockId::Cobblestone
                        };
                        world.set_block(nx, ny, nz, stone);
                    }
                }
            }
            if reacted {
                continue;
            }
            let mut effective_level: u8 = level;
            let mut effective_falling: bool = is_falling;
            if !is_source {
                let above_same: bool = world.get_block(x, y + 1, z) == fluid;
                let mut min_neighbor: u8 = 255;
                let mut adj_sources: u8 = 0;
                for [dx, dz] in FLUID_HORIZ_OFFSETS {
                    let nb: BlockId = world.get_block(x + dx, y, z + dz);
                    if nb == fluid {
                        let nl: u8 = world.get_fluid_level(x + dx, y, z + dz);
                        let n_falling: bool = (nl & FLUID_FALLING_BIT) != 0;
                        let n_dist: u8 = nl & FLUID_LEVEL_MASK;
                        if n_dist == 0 && !n_falling {
                            adj_sources += 1;
                        }
                        let feed_dist: u8 = if n_falling { 0 } else { n_dist };
                        if feed_dist < min_neighbor {
                            min_neighbor = feed_dist;
                        }
                    }
                }
                let below: BlockId = world.get_block(x, y - 1, z);
                if fluid == BlockId::Water
                    && adj_sources >= 2
                    && (below.is_solid() || below == BlockId::Water)
                {
                    world.set_fluid_block(x, y, z, BlockId::Water, 0);
                    effective_level = 0;
                    effective_falling = false;
                } else if above_same {
                    let new_raw: u8 = FLUID_FALLING_BIT;
                    if raw_lvl != new_raw {
                        world.set_fluid_block(x, y, z, fluid, new_raw);
                    }
                    effective_level = 0;
                    effective_falling = true;
                } else if min_neighbor < max_spread {
                    let expected: u8 = min_neighbor + 1;
                    if effective_level != expected || effective_falling {
                        world.set_fluid_block(x, y, z, fluid, expected);
                        self.enqueue_neighbors_same(world, fluid, x, y, z);
                    }
                    effective_level = expected;
                    effective_falling = false;
                } else {
                    world.set_block(x, y, z, BlockId::Air);
                    self.enqueue_neighbors_same(world, fluid, x, y, z);
                    continue;
                }
            }
            let below_b: BlockId = world.get_block(x, y - 1, z);
            if below_b == BlockId::Air {
                if world.set_fluid_block(x, y - 1, z, fluid, FLUID_FALLING_BIT) {
                    self.enqueue_cell(fluid, [x, y - 1, z]);
                }
                if !is_source {
                    continue;
                }
            } else if below_b == fluid {
                let blvl: u8 = world.get_fluid_level(x, y - 1, z);
                if blvl != 0 && (blvl & FLUID_FALLING_BIT) == 0 {
                    world.set_fluid_block(x, y - 1, z, fluid, FLUID_FALLING_BIT);
                    self.enqueue_cell(fluid, [x, y - 1, z]);
                }
                if !is_source {
                    continue;
                }
            } else if below_b == other_fluid {
                let stone: BlockId =
                    if world.get_fluid_level(x, y - 1, z) == 0 && other_fluid == BlockId::Lava {
                        BlockId::Obsidian
                    } else {
                        BlockId::Cobblestone
                    };
                world.set_block(x, y - 1, z, stone);
                continue;
            }
            let next_level: u8 = if effective_falling {
                1
            } else {
                effective_level + 1
            };
            if next_level > max_spread {
                continue;
            }
            for [dx, dz] in FLUID_HORIZ_OFFSETS {
                let nx: i32 = x + dx;
                let nz: i32 = z + dz;
                let nb: BlockId = world.get_block(nx, y, nz);
                if nb == BlockId::Air {
                    if world.set_fluid_block(nx, y, nz, fluid, next_level) {
                        self.enqueue_cell(fluid, [nx, y, nz]);
                    }
                } else if nb == fluid {
                    let nl: u8 = world.get_fluid_level(nx, y, nz);
                    let n_falling: bool = (nl & FLUID_FALLING_BIT) != 0;
                    let n_dist: u8 = nl & FLUID_LEVEL_MASK;
                    if !n_falling
                        && n_dist > next_level
                        && world.set_fluid_block(nx, y, nz, fluid, next_level)
                    {
                        self.enqueue_cell(fluid, [nx, y, nz]);
                    }
                } else if nb == other_fluid {
                    let stone: BlockId =
                        if world.get_fluid_level(nx, y, nz) == 0 && other_fluid == BlockId::Lava {
                            BlockId::Obsidian
                        } else {
                            BlockId::Cobblestone
                        };
                    world.set_block(nx, y, nz, stone);
                }
            }
        }
    }

    /// Dispatches a cell to the water or lava queue.
    ///
    /// # Arguments
    ///
    /// - `BlockId` - Fluid block kind.
    /// - `[i32; 3]` - World block coordinates.
    fn enqueue_cell(&mut self, fluid: BlockId, pos: [i32; 3]) {
        if fluid == BlockId::Water {
            self.enqueue_water(pos);
        } else {
            self.enqueue_lava(pos);
        }
    }

    /// Enqueues adjacent and lower neighbors matching the given fluid kind.
    ///
    /// # Arguments
    ///
    /// - `&InfiniteWorld` - World used to inspect neighbor blocks.
    /// - `BlockId` - Target fluid kind.
    /// - `i32` - Center world X coordinate.
    /// - `i32` - Center world Y coordinate.
    /// - `i32` - Center world Z coordinate.
    fn enqueue_neighbors_same(
        &mut self,
        world: &InfiniteWorld,
        fluid: BlockId,
        x: i32,
        y: i32,
        z: i32,
    ) {
        for [dx, dy, dz] in [[1, 0, 0], [-1, 0, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]] {
            let p: [i32; 3] = [x + dx, y + dy, z + dz];
            if world.get_block(p[0], p[1], p[2]) == fluid {
                self.enqueue_cell(fluid, p);
            }
        }
    }
}

/// Default construction for [`BallisticsSystem`].
impl Default for BallisticsSystem {
    /// Creates an empty ballistics system.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized ballistics system.
    fn default() -> Self {
        Self::new()
    }
}

/// Inherent implementation of [`BallisticsSystem`].
impl BallisticsSystem {
    /// Creates an empty ballistics system.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized ballistics system.
    pub fn new() -> Self {
        Self {
            wind_charges: Vec::new(),
            dropped_items: Vec::new(),
            arrows: Vec::new(),
        }
    }

    /// Launches a ballistic arrow with default damage from an origin along a direction vector.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - World-space launch position.
    /// - `[f32; 3]` - Launch direction vector.
    /// - `f32` - Initial arrow speed in blocks per second.
    /// - `bool` - Whether the arrow was shot by the player.
    pub fn spawn_arrow(&mut self, origin: [f32; 3], dir: [f32; 3], speed: f32, from_player: bool) {
        self.spawn_charged_arrow(origin, dir, speed, from_player, 8.5, false);
    }

    /// Launches a charged ballistic arrow with explicit damage and critical-hit flag.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - World-space launch position.
    /// - `[f32; 3]` - Launch direction vector.
    /// - `f32` - Initial arrow speed in blocks per second.
    /// - `bool` - Whether the arrow was shot by the player.
    /// - `f32` - Impact damage dealt to struck mobs.
    /// - `bool` - Whether the shot carries full-charge critical sparks.
    pub fn spawn_charged_arrow(
        &mut self,
        origin: [f32; 3],
        dir: [f32; 3],
        speed: f32,
        from_player: bool,
        damage: f32,
        is_crit: bool,
    ) {
        let len: f32 = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2])
            .sqrt()
            .max(1e-5);
        let pos: [f32; 3] = [
            origin[0] + dir[0] / len * 0.55,
            origin[1] + dir[1] / len * 0.55,
            origin[2] + dir[2] / len * 0.55,
        ];
        let vel: [f32; 3] = [
            dir[0] / len * speed,
            dir[1] / len * speed,
            dir[2] / len * speed,
        ];
        let arrows: &mut Vec<ArrowEntity> = self.get_mut_arrows();
        arrows.push(ArrowEntity::new(
            pos,
            vel,
            0.0,
            from_player,
            damage,
            is_crit,
        ));
        if arrows.len() > 64 {
            arrows.remove(0);
        }
    }

    /// Tests player-shot arrows against active mobs and removes arrows that strike.
    ///
    /// # Arguments
    ///
    /// - `&mut MobSystem` - Active mob system to check for arrow impacts.
    ///
    /// # Returns
    ///
    /// - `Vec<(MobHitResult, bool)>` - Hit result and critical flag for every mob struck.
    pub fn resolve_arrow_mob_hits(&mut self, mobs: &mut MobSystem) -> Vec<(MobHitResult, bool)> {
        let mut hits: Vec<(MobHitResult, bool)> = Vec::new();
        self.get_mut_arrows().retain(|arrow: &ArrowEntity| {
            if !arrow.get_from_player() {
                return true;
            }
            if let Some(hit) = mobs.try_arrow_hit(arrow.get_pos(), arrow.get_damage()) {
                hits.push((hit, arrow.get_is_crit()));
                return false;
            }
            true
        });
        hits
    }

    /// Launches a wind charge projectile from an origin along a direction vector.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - World-space launch position.
    /// - `[f32; 3]` - Launch direction vector.
    pub fn spawn_wind_charge(&mut self, origin: [f32; 3], dir: [f32; 3]) {
        let len: f32 = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2])
            .sqrt()
            .max(1e-5);
        let speed: f32 = 26.0;
        let pos: [f32; 3] = [
            origin[0] + dir[0] / len * 0.6,
            origin[1] + dir[1] / len * 0.6,
            origin[2] + dir[2] / len * 0.6,
        ];
        let vel: [f32; 3] = [
            dir[0] / len * speed,
            dir[1] / len * speed,
            dir[2] / len * speed,
        ];
        self.get_mut_wind_charges()
            .push(WindChargeEntity::new(pos, vel, 0.0));
    }

    /// Spawns a dropped item entity tossed forward from an origin.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Dropped item type.
    /// - `[f32; 3]` - World-space drop position.
    /// - `[f32; 3]` - Toss direction vector.
    pub fn spawn_dropped_item(&mut self, item: HotbarItem, origin: [f32; 3], dir: [f32; 3]) {
        let len: f32 = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2])
            .sqrt()
            .max(1e-5);
        let pos: [f32; 3] = [origin[0], origin[1] - 0.15, origin[2]];
        let vel: [f32; 3] = [
            dir[0] / len * 6.5,
            dir[1] / len * 4.5 + 2.2,
            dir[2] / len * 6.5,
        ];
        let items: &mut Vec<DroppedItemEntity> = self.get_mut_dropped_items();
        items.push(DroppedItemEntity::new(item, pos, vel, 0.0));
        if items.len() > 96 {
            items.remove(0);
        }
    }

    /// Spawns a dropped item entity popping out of a broken block or defeated mob.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Dropped item type.
    /// - `[f32; 3]` - World-space drop origin.
    /// - `u32` - Deterministic hash seed for lateral scatter velocity.
    pub fn spawn_block_drop(&mut self, item: HotbarItem, origin: [f32; 3], seed: u32) {
        let h1: u32 = seed.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
        let h2: u32 = h1.wrapping_mul(277_803_737).wrapping_add(1_013_904_223);
        let angle: f32 = ((h1 & 0xFFFF) as f32 / 65535.0) * TAU;
        let speed: f32 = 1.4 + ((h2 & 0xFF) as f32 / 255.0) * 1.3;
        let up: f32 = 3.8 + (((h2 >> 8) & 0xFF) as f32 / 255.0) * 1.4;
        let vel: [f32; 3] = [angle.cos() * speed, up, angle.sin() * speed];
        let items: &mut Vec<DroppedItemEntity> = self.get_mut_dropped_items();
        items.push(DroppedItemEntity::new(item, origin, vel, 0.0));
        if items.len() > 96 {
            items.remove(0);
        }
    }

    /// Advances wind charges and dropped items, returning bursts, impulse, and collected items.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    /// - `&InfiniteWorld` - World used for collision checks.
    /// - `[f32; 3]` - Current player feet position.
    ///
    /// # Returns
    ///
    /// - `BallisticsStepResult` - Detonated bursts, player impulse, and picked-up items.
    pub fn update(
        &mut self,
        dt: f32,
        world: &InfiniteWorld,
        player_pos: [f32; 3],
    ) -> BallisticsStepResult {
        let mut bursts: Vec<[f32; 3]> = Vec::new();
        let mut player_impulse: [f32; 3] = [0.0; 3];
        let mut picked_up: Vec<HotbarItem> = Vec::new();
        let mut arrow_player_damage: f32 = 0.0;
        self.get_mut_wind_charges()
            .retain_mut(|wc: &mut WindChargeEntity| {
                let age: f32 = wc.get_age() + dt;
                wc.set_age(age);
                if age > 3.0 {
                    return false;
                }
                let pos: [f32; 3] = wc.get_pos();
                let vel: [f32; 3] = wc.get_vel();
                let nx: f32 = pos[0] + vel[0] * dt;
                let ny: f32 = pos[1] + vel[1] * dt;
                let nz: f32 = pos[2] + vel[2] * dt;
                if world.is_solid(nx.floor() as i32, ny.floor() as i32, nz.floor() as i32) {
                    bursts.push(pos);
                    let dx: f32 = player_pos[0] - pos[0];
                    let dy: f32 = (player_pos[1] + 0.9) - pos[1];
                    let dz: f32 = player_pos[2] - pos[2];
                    let d: f32 = (dx * dx + dy * dy + dz * dz).sqrt();
                    if d < 5.5 {
                        let falloff: f32 = (1.0 - d / 5.5).clamp(0.15, 1.0);
                        let inv: f32 = if d > 0.1 { 1.0 / d } else { 0.0 };
                        player_impulse[0] += dx * inv * 9.5 * falloff;
                        player_impulse[1] += (dy * inv * 6.0 + 9.2) * falloff;
                        player_impulse[2] += dz * inv * 9.5 * falloff;
                    }
                    false
                } else {
                    wc.set_pos([nx, ny, nz]);
                    true
                }
            });
        let target: [f32; 3] = [player_pos[0], player_pos[1] + 0.75, player_pos[2]];
        self.get_mut_dropped_items()
            .retain_mut(|item: &mut DroppedItemEntity| {
                let age: f32 = item.get_age() + dt;
                item.set_age(age);
                if age > 120.0 {
                    return false;
                }
                let mut pos: [f32; 3] = item.get_pos();
                let mut vel: [f32; 3] = item.get_vel();
                let to_x: f32 = target[0] - pos[0];
                let to_y: f32 = target[1] - pos[1];
                let to_z: f32 = target[2] - pos[2];
                let dist: f32 = (to_x * to_x + to_y * to_y + to_z * to_z).sqrt();
                if age > 0.45 && dist < 1.15 {
                    picked_up.push(item.get_item());
                    return false;
                }
                let ix: i32 = pos[0].floor() as i32;
                let iz: i32 = pos[2].floor() as i32;
                let below_y: i32 = (pos[1] - 0.02).floor() as i32;
                let on_ground: bool = vel[1] <= 0.0
                    && world.is_solid(ix, below_y, iz)
                    && pos[1] <= below_y as f32 + 1.02;
                let pulling: bool = age > 0.45 && dist < 2.8 && dist > 1e-4;
                if pulling {
                    let pull: f32 = 10.5 * (1.0 - dist / 2.8).clamp(0.3, 1.0);
                    let inv: f32 = 1.0 / dist;
                    vel[0] = to_x * inv * pull;
                    vel[1] = to_y * inv * pull + 1.2;
                    vel[2] = to_z * inv * pull;
                } else if on_ground {
                    pos[1] = below_y as f32 + 1.0;
                    vel[1] = 0.0;
                    let drag: f32 = (1.0 - 9.0 * dt).clamp(0.0, 1.0);
                    vel[0] *= drag;
                    vel[2] *= drag;
                    if vel[0].abs() < 0.02 {
                        vel[0] = 0.0;
                    }
                    if vel[2].abs() < 0.02 {
                        vel[2] = 0.0;
                    }
                } else {
                    vel[1] = (vel[1] - 18.0 * dt).max(-22.0);
                }
                let nx: f32 = pos[0] + vel[0] * dt;
                let ny: f32 = pos[1] + vel[1] * dt;
                let nz: f32 = pos[2] + vel[2] * dt;
                let check_y: i32 = (pos[1] + 0.12).floor() as i32;
                if world.is_solid(nx.floor() as i32, check_y, pos[2].floor() as i32) {
                    vel[0] *= -0.35;
                } else {
                    pos[0] = nx;
                }
                if world.is_solid(pos[0].floor() as i32, check_y, nz.floor() as i32) {
                    vel[2] *= -0.35;
                } else {
                    pos[2] = nz;
                }
                if !on_ground || pulling {
                    if vel[1] < 0.0
                        && world.is_solid(
                            pos[0].floor() as i32,
                            ny.floor() as i32,
                            pos[2].floor() as i32,
                        )
                    {
                        pos[1] = ny.floor() + 1.0;
                        vel[1] = 0.0;
                        vel[0] *= 0.65;
                        vel[2] *= 0.65;
                    } else if vel[1] > 0.0
                        && world.is_solid(
                            pos[0].floor() as i32,
                            (ny + 0.28).floor() as i32,
                            pos[2].floor() as i32,
                        )
                    {
                        vel[1] = 0.0;
                    } else {
                        pos[1] = ny;
                    }
                }
                item.set_pos(pos);
                item.set_vel(vel);
                true
            });
        self.get_mut_arrows().retain_mut(|arrow: &mut ArrowEntity| {
            let age: f32 = arrow.get_age() + dt;
            arrow.set_age(age);
            if age > 6.0 {
                return false;
            }
            let pos: [f32; 3] = arrow.get_pos();
            let mut vel: [f32; 3] = arrow.get_vel();
            vel[1] = (vel[1] - 14.0 * dt).max(-40.0);
            let nx: f32 = pos[0] + vel[0] * dt;
            let ny: f32 = pos[1] + vel[1] * dt;
            let nz: f32 = pos[2] + vel[2] * dt;
            if !arrow.get_from_player() {
                let dx: f32 = nx - player_pos[0];
                let dy: f32 = ny - (player_pos[1] + 0.9);
                let dz: f32 = nz - player_pos[2];
                if dx * dx + dy * dy + dz * dz < 0.85 * 0.85 {
                    arrow_player_damage += 3.0;
                    let hlen: f32 = vel[0].hypot(vel[2]).max(0.1);
                    player_impulse[0] += vel[0] / hlen * 4.5;
                    player_impulse[1] += 2.8;
                    player_impulse[2] += vel[2] / hlen * 4.5;
                    return false;
                }
            }
            if world.is_solid(nx.floor() as i32, ny.floor() as i32, nz.floor() as i32) {
                return false;
            }
            arrow.set_pos([nx, ny, nz]);
            arrow.set_vel(vel);
            true
        });
        BallisticsStepResult::new(bursts, player_impulse, picked_up, arrow_player_damage)
    }
}

/// Default construction for [`WorldPhysics`].
impl Default for WorldPhysics {
    /// Creates an empty world physics state.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized world physics state.
    fn default() -> Self {
        Self::new()
    }
}

/// Inherent implementation of [`WorldPhysics`].
impl WorldPhysics {
    /// Creates an empty world physics state.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized world physics state.
    pub fn new() -> Self {
        Self {
            falling_blocks: Vec::new(),
        }
    }

    /// Checks whether a newly exposed sand column should begin falling.
    ///
    /// # Arguments
    ///
    /// - `&mut InfiniteWorld` - Mutable world containing the column.
    /// - `i32` - Column world X coordinate.
    /// - `i32` - Starting world Y coordinate.
    /// - `i32` - Column world Z coordinate.
    pub fn check_gravity_column(
        &mut self,
        world: &mut InfiniteWorld,
        x: i32,
        start_y: i32,
        z: i32,
    ) {
        let mut cy: i32 = start_y;
        while cy < 126 {
            let b: BlockId = world.get_block(x, cy, z);
            if b == BlockId::Sand && !world.is_solid(x, cy - 1, z) {
                world.set_block(x, cy, z, BlockId::Air);
                self.get_mut_falling_blocks()
                    .push(FallingBlock::new(b, x, cy as f32, z, 0.0));
                cy += 1;
            } else {
                break;
            }
        }
    }

    /// Advances falling gravity blocks until they impact solid ground.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    /// - `&mut InfiniteWorld` - Mutable world to place landed blocks.
    pub fn update_falling(&mut self, dt: f32, world: &mut InfiniteWorld) {
        self.get_mut_falling_blocks()
            .retain_mut(|fb: &mut FallingBlock| {
                let vy: f32 = (fb.get_vy() - 24.0 * dt).max(-32.0);
                let y: f32 = fb.get_y() + vy * dt;
                fb.set_vy(vy);
                fb.set_y(y);
                let below_y: i32 = (y - 0.05).floor() as i32;
                if below_y <= 0 || world.is_solid(fb.get_x(), below_y, fb.get_z()) {
                    let land_y: i32 = (below_y + 1).clamp(1, 126);
                    world.set_block(fb.get_x(), land_y, fb.get_z(), fb.get_block());
                    false
                } else {
                    true
                }
            });
    }

    /// Detonates a TNT block, carving a crater, chain-igniting nearby TNT, and collecting drops.
    ///
    /// # Arguments
    ///
    /// - `&mut InfiniteWorld` - Mutable world to carve.
    /// - `[i32; 3]` - World block coordinates of the TNT blast center.
    /// - `[f32; 3]` - Current player position for radial impulse calculation.
    ///
    /// # Returns
    ///
    /// - `TntBlastResult` - Radial player impulse and list of destroyed blocks for drops.
    pub fn detonate_tnt(
        &mut self,
        world: &mut InfiniteWorld,
        center: [i32; 3],
        player_pos: [f32; 3],
    ) -> TntBlastResult {
        let [cx, cy, cz]: [i32; 3] = center;
        let mut broken_blocks: Vec<([i32; 3], BlockId)> = Vec::new();
        world.set_block(cx, cy, cz, BlockId::Air);
        let r: i32 = 3;
        for dy in -r..=r {
            for dz in -r..=r {
                for dx in -r..=r {
                    let d2: i32 = dx * dx + dy * dy + dz * dz;
                    if d2 > 11 {
                        continue;
                    }
                    let bx: i32 = cx + dx;
                    let by: i32 = cy + dy;
                    let bz: i32 = cz + dz;
                    let b: BlockId = world.get_block(bx, by, bz);
                    if b == BlockId::Air || b == BlockId::Bedrock || b == BlockId::Obsidian {
                        continue;
                    }
                    if b == BlockId::Tnt {
                        world.ignite_tnt(bx, by, bz);
                    } else {
                        world.set_block(bx, by, bz, BlockId::Air);
                        broken_blocks.push(([bx, by, bz], b));
                        self.check_gravity_column(world, bx, by + 1, bz);
                    }
                }
            }
        }
        let dx: f32 = player_pos[0] - (cx as f32 + 0.5);
        let dy: f32 = (player_pos[1] + 0.9) - (cy as f32 + 0.5);
        let dz: f32 = player_pos[2] - (cz as f32 + 0.5);
        let d: f32 = (dx * dx + dy * dy + dz * dz).sqrt();
        let player_impulse: [f32; 3] = if d < 7.5 {
            let power: f32 = (1.0 - d / 7.5).clamp(0.1, 1.0) * 14.0;
            let inv: f32 = if d > 0.1 { 1.0 / d } else { 0.0 };
            [
                dx * inv * power,
                (dy * inv * 0.6 + 0.65) * power,
                dz * inv * power,
            ]
        } else {
            [0.0; 3]
        };
        TntBlastResult::new(player_impulse, broken_blocks)
    }
}
