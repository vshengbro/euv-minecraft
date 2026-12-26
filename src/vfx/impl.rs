use super::*;

/// Default construction for [`VfxSystem`].
impl Default for VfxSystem {
    /// Creates an empty particle system with a deterministic seed.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized particle system.
    fn default() -> Self {
        Self::new()
    }
}

/// Inherent implementation of [`VfxSystem`].
impl VfxSystem {
    /// Creates an empty particle system with a deterministic seed.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized particle system.
    pub fn new() -> Self {
        Self {
            particles: Vec::with_capacity(512),
            rng_state: 0x9E37_79B9,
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

    /// Spawns block-break debris particles colored by the broken block.
    ///
    /// # Arguments
    ///
    /// - `[i32; 3]` - World coordinates of the broken block.
    /// - `BlockId` - Block type that was broken.
    pub fn spawn_block_break(&mut self, block_pos: [i32; 3], block: BlockId) {
        let col: [u8; 3] = block_particle_rgb(block);
        let cx: f32 = block_pos[0] as f32 + 0.5;
        let cy: f32 = block_pos[1] as f32 + 0.5;
        let cz: f32 = block_pos[2] as f32 + 0.5;
        for _ in 0..16 {
            let rx: f32 = (self.rand01() - 0.5) * 0.8;
            let ry: f32 = (self.rand01() - 0.5) * 0.8;
            let rz: f32 = (self.rand01() - 0.5) * 0.8;
            let vx: f32 = (self.rand01() - 0.5) * 4.5;
            let vy: f32 = 1.5 + self.rand01() * 3.8;
            let vz: f32 = (self.rand01() - 0.5) * 4.5;
            let size: f32 = 0.08 + self.rand01() * 0.07;
            let life: f32 = 0.45 + self.rand01() * 0.35;
            self.push(Particle::new(
                [cx + rx, cy + ry, cz + rz],
                [vx, vy, vz],
                col,
                size,
                0.0,
                life,
                16.0,
            ));
        }
    }

    /// Spawns fiery smoke and ember particles for a TNT blast.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - World-space blast center.
    pub fn spawn_explosion(&mut self, center: [f32; 3]) {
        for _ in 0..44 {
            let d0: f32 = self.rand01() * 2.0 - 1.0;
            let d1: f32 = self.rand01() * 1.4 - 0.2;
            let d2: f32 = self.rand01() * 2.0 - 1.0;
            let speed: f32 = 3.5 + self.rand01() * 9.5;
            let hot: bool = self.rand01() > 0.42;
            let life: f32 = 0.55 + self.rand01() * 0.65;
            self.push(Particle::new(
                center,
                [d0 * speed, d1 * speed, d2 * speed],
                if hot { [255, 168, 48] } else { [76, 78, 84] },
                if hot { 0.18 } else { 0.26 },
                0.0,
                life,
                if hot { 4.5 } else { -1.2 },
            ));
        }
    }

    /// Spawns an expanding radial ring of particles for a wind charge burst.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - World-space burst origin.
    pub fn spawn_wind_burst(&mut self, center: [f32; 3]) {
        for i in 0..24 {
            let ang: f32 = (i as f32 / 24.0) * TAU;
            let speed: f32 = 5.5 + self.rand01() * 3.0;
            let vy: f32 = 1.2 + self.rand01() * 2.0;
            let life: f32 = 0.32 + self.rand01() * 0.18;
            self.push(Particle::new(
                center,
                [ang.cos() * speed, vy, ang.sin() * speed],
                [215, 242, 255],
                0.14,
                0.0,
                life,
                -0.5,
            ));
        }
    }

    /// Spawns water droplet splash particles at a world position.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - World-space splash origin.
    pub fn spawn_water_splash(&mut self, pos: [f32; 3]) {
        for _ in 0..14 {
            let vx: f32 = (self.rand01() - 0.5) * 3.4;
            let vy: f32 = 2.2 + self.rand01() * 2.8;
            let vz: f32 = (self.rand01() - 0.5) * 3.4;
            let life: f32 = 0.42 + self.rand01() * 0.22;
            self.push(Particle::new(
                pos,
                [vx, vy, vz],
                [118, 198, 255],
                0.09,
                0.0,
                life,
                14.0,
            ));
        }
    }

    /// Spawns sprint footstep dust puffs from the ground block.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Player feet position.
    /// - `BlockId` - Block beneath the player's feet.
    pub fn spawn_sprint_dust(&mut self, pos: [f32; 3], block: BlockId) {
        let col: [u8; 3] = block_particle_rgb(block);
        for _ in 0..3 {
            let rx: f32 = (self.rand01() - 0.5) * 0.35;
            let rz: f32 = (self.rand01() - 0.5) * 0.35;
            let vx: f32 = (self.rand01() - 0.5) * 1.4;
            let vy: f32 = 0.6 + self.rand01() * 1.2;
            let vz: f32 = (self.rand01() - 0.5) * 1.4;
            let life: f32 = 0.28 + self.rand01() * 0.16;
            self.push(Particle::new(
                [pos[0] + rx, pos[1] + 0.08, pos[2] + rz],
                [vx, vy, vz],
                col,
                0.07,
                0.0,
                life,
                6.5,
            ));
        }
    }

    /// Spawns a radial dust ring scaled by fall landing impact speed.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Player landing position.
    /// - `BlockId` - Ground block impacted.
    /// - `f32` - Downward impact speed in blocks per second.
    pub fn spawn_landing_dust(&mut self, pos: [f32; 3], block: BlockId, impact: f32) {
        let col: [u8; 3] = block_particle_rgb(block);
        let count: usize = ((impact * 1.3) as usize).clamp(6, 18);
        for i in 0..count {
            let ang: f32 = (i as f32 / count as f32) * TAU + self.rand01() * 0.3;
            let spd: f32 = 1.4 + (impact * 0.14).min(2.6) * self.rand01();
            let vy: f32 = 0.8 + self.rand01() * 1.6;
            let life: f32 = 0.32 + self.rand01() * 0.22;
            self.push(Particle::new(
                [pos[0], pos[1] + 0.1, pos[2]],
                [ang.cos() * spd, vy, ang.sin() * spd],
                col,
                0.085,
                0.0,
                life,
                10.0,
            ));
        }
    }

    /// Spawns mining chip particles off a targeted block face.
    ///
    /// # Arguments
    ///
    /// - `[i32; 3]` - Target block coordinates.
    /// - `[i32; 3]` - Hit face outward normal.
    /// - `BlockId` - Block currently being mined.
    pub fn spawn_mining_chip(&mut self, block_pos: [i32; 3], normal: [i32; 3], block: BlockId) {
        let col: [u8; 3] = block_particle_rgb(block);
        let cx: f32 = block_pos[0] as f32 + 0.5 + normal[0] as f32 * 0.52;
        let cy: f32 = block_pos[1] as f32 + 0.5 + normal[1] as f32 * 0.52;
        let cz: f32 = block_pos[2] as f32 + 0.5 + normal[2] as f32 * 0.52;
        for _ in 0..2 {
            let vx: f32 = normal[0] as f32 * 1.6 + (self.rand01() - 0.5) * 2.2;
            let vy: f32 = normal[1] as f32 * 1.4 + 1.0 + self.rand01() * 1.8;
            let vz: f32 = normal[2] as f32 * 1.6 + (self.rand01() - 0.5) * 2.2;
            let life: f32 = 0.25 + self.rand01() * 0.18;
            self.push(Particle::new(
                [cx, cy, cz],
                [vx, vy, vz],
                col,
                0.06,
                0.0,
                life,
                14.0,
            ));
        }
    }

    /// Spawns combat impact sparks at a melee hit location.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - World-space hit position.
    /// - `bool` - Whether the hit was a critical strike.
    pub fn spawn_hit_sparks(&mut self, pos: [f32; 3], critical: bool) {
        let col: [u8; 3] = if critical {
            [255, 214, 92]
        } else {
            [248, 86, 86]
        };
        for _ in 0..12 {
            let vx: f32 = (self.rand01() - 0.5) * 4.8;
            let vy: f32 = 1.4 + self.rand01() * 3.0;
            let vz: f32 = (self.rand01() - 0.5) * 4.8;
            let life: f32 = 0.30 + self.rand01() * 0.22;
            self.push(Particle::new(pos, [vx, vy, vz], col, 0.09, 0.0, life, 12.0));
        }
    }

    /// Pushes a particle into the bounded particle pool.
    ///
    /// # Arguments
    ///
    /// - `Particle` - Particle to append.
    fn push(&mut self, p: Particle) {
        let list: &mut Vec<Particle> = self.get_mut_particles();
        if list.len() >= 900 {
            list.swap_remove(0);
        }
        list.push(p);
    }

    /// Spawns ambient atmospheric particles tailored to the active dimension around the camera eye.
    ///
    /// # Arguments
    ///
    /// - `DimensionId` - Active sandbox dimension (`Nether`, `Heaven`, `End`, or `Overworld`).
    /// - `[f32; 3]` - World-space camera eye position.
    /// - `f32` - Frame delta time in seconds.
    pub fn spawn_dimension_ambient(&mut self, dim: DimensionId, eye: [f32; 3], dt: f32) {
        let rate: f32 = (dt * 60.0).clamp(0.25, 3.0);
        match dim {
            DimensionId::Overworld => {}
            DimensionId::Nether => {
                let count: usize = (2.0 * rate).round().clamp(1.0, 5.0) as usize;
                for _ in 0..count {
                    let rx: f32 = eye[0] + (self.rand01() - 0.5) * 26.0;
                    let ry: f32 = eye[1] + (self.rand01() - 0.5) * 14.0;
                    let rz: f32 = eye[2] + (self.rand01() - 0.5) * 26.0;
                    let is_ember: bool = self.rand01() < 0.56;
                    if is_ember {
                        let vx: f32 = (self.rand01() - 0.5) * 0.85;
                        let vy: f32 = 0.75 + self.rand01() * 1.25;
                        let vz: f32 = (self.rand01() - 0.5) * 0.85;
                        let col: [u8; 3] = if self.rand01() < 0.5 {
                            [255, 164, 42]
                        } else {
                            [255, 108, 28]
                        };
                        let size: f32 = 0.055 + self.rand01() * 0.05;
                        let life: f32 = 1.6 + self.rand01() * 1.4;
                        self.push(Particle::new(
                            [rx, ry, rz],
                            [vx, vy, vz],
                            col,
                            size,
                            0.0,
                            life,
                            -0.35,
                        ));
                    } else {
                        let vx: f32 = (self.rand01() - 0.5) * 1.1;
                        let vy: f32 = -0.35 + self.rand01() * 0.60;
                        let vz: f32 = (self.rand01() - 0.5) * 1.1;
                        let size: f32 = 0.05 + self.rand01() * 0.045;
                        let life: f32 = 2.2 + self.rand01() * 1.6;
                        self.push(Particle::new(
                            [rx, ry, rz],
                            [vx, vy, vz],
                            [78, 66, 70],
                            size,
                            0.0,
                            life,
                            0.0,
                        ));
                    }
                }
            }
            DimensionId::Heaven => {
                let count: usize = (2.0 * rate).round().clamp(1.0, 5.0) as usize;
                for _ in 0..count {
                    let rx: f32 = eye[0] + (self.rand01() - 0.5) * 28.0;
                    let ry: f32 = eye[1] + (self.rand01() - 0.4) * 14.0;
                    let rz: f32 = eye[2] + (self.rand01() - 0.5) * 28.0;
                    let is_gold: bool = self.rand01() < 0.58;
                    if is_gold {
                        let vx: f32 = (self.rand01() - 0.5) * 0.65;
                        let vy: f32 = 0.25 + self.rand01() * 0.60;
                        let vz: f32 = (self.rand01() - 0.5) * 0.65;
                        let col: [u8; 3] = if self.rand01() < 0.5 {
                            [255, 232, 132]
                        } else {
                            [255, 246, 188]
                        };
                        let size: f32 = 0.055 + self.rand01() * 0.045;
                        let life: f32 = 2.4 + self.rand01() * 1.8;
                        self.push(Particle::new(
                            [rx, ry, rz],
                            [vx, vy, vz],
                            col,
                            size,
                            0.0,
                            life,
                            -0.08,
                        ));
                    } else {
                        let vx: f32 = 0.85 + self.rand01() * 0.95;
                        let vy: f32 = -0.15 + self.rand01() * 0.35;
                        let vz: f32 = (self.rand01() - 0.5) * 0.6;
                        let size: f32 = 0.11 + self.rand01() * 0.07;
                        let life: f32 = 2.6 + self.rand01() * 1.8;
                        self.push(Particle::new(
                            [rx, ry, rz],
                            [vx, vy, vz],
                            [214, 244, 255],
                            size,
                            0.0,
                            life,
                            0.0,
                        ));
                    }
                }
            }
            DimensionId::End => {
                let count: usize = (2.0 * rate).round().clamp(1.0, 5.0) as usize;
                for _ in 0..count {
                    let rx: f32 = eye[0] + (self.rand01() - 0.5) * 28.0;
                    let ry: f32 = eye[1] + (self.rand01() - 0.5) * 14.0;
                    let rz: f32 = eye[2] + (self.rand01() - 0.5) * 28.0;
                    let is_spore: bool = self.rand01() < 0.62;
                    let vx: f32 = (self.rand01() - 0.5) * 0.55;
                    let vy: f32 = -0.25 + self.rand01() * 0.65;
                    let vz: f32 = (self.rand01() - 0.5) * 0.55;
                    let (col, size, life): ([u8; 3], f32, f32) = if is_spore {
                        (
                            if self.rand01() < 0.5 {
                                [184, 92, 248]
                            } else {
                                [142, 64, 226]
                            },
                            0.06 + self.rand01() * 0.05,
                            2.4 + self.rand01() * 2.0,
                        )
                    } else {
                        (
                            [234, 218, 255],
                            0.045 + self.rand01() * 0.035,
                            1.8 + self.rand01() * 1.5,
                        )
                    };
                    self.push(Particle::new(
                        [rx, ry, rz],
                        [vx, vy, vz],
                        col,
                        size,
                        0.0,
                        life,
                        0.0,
                    ));
                }
            }
        }
    }

    /// Spawns a swirling 3D portal vortex burst colored for Nether, Heaven, or End portals.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - World-space portal vortex center.
    /// - `BlockId` - Portal block type determining vortex palette.
    pub fn spawn_portal_vortex(&mut self, center: [f32; 3], portal_block: BlockId) {
        let (col_a, col_b): ([u8; 3], [u8; 3]) = match portal_block {
            BlockId::NetherPortal => ([176, 62, 248], [232, 132, 255]),
            BlockId::HeavenPortal => ([86, 226, 255], [255, 228, 114]),
            BlockId::EndPortal => ([68, 38, 168], [214, 116, 255]),
            _ => ([168, 86, 246], [218, 184, 255]),
        };
        for i in 0..20 {
            let ang: f32 = (i as f32 / 20.0) * TAU + self.rand01() * 0.25;
            let rad: f32 = 0.45 + self.rand01() * 0.85;
            let px: f32 = center[0] + ang.cos() * rad;
            let py: f32 = center[1] + (self.rand01() - 0.5) * 1.6;
            let pz: f32 = center[2] + ang.sin() * rad;
            let swirl_spd: f32 = 1.8 + self.rand01() * 1.6;
            let vx: f32 = -ang.sin() * swirl_spd - ang.cos() * 0.7;
            let vy: f32 = 0.45 + self.rand01() * 1.15;
            let vz: f32 = ang.cos() * swirl_spd - ang.sin() * 0.7;
            let col: [u8; 3] = if i % 2 == 0 { col_a } else { col_b };
            let size: f32 = 0.075 + self.rand01() * 0.055;
            let life: f32 = 0.55 + self.rand01() * 0.45;
            self.push(Particle::new(
                [px, py, pz],
                [vx, vy, vz],
                col,
                size,
                0.0,
                life,
                -0.25,
            ));
        }
    }

    /// Spawns a dramatic 3D radial ring and dome shockwave for boss attacks and crystal shatters.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - World-space shockwave origin.
    /// - `[u8; 3]` - Primary shockwave RGB tint.
    pub fn spawn_boss_shockwave(&mut self, center: [f32; 3], color: [u8; 3]) {
        let bright: [u8; 3] = [
            color[0].saturating_add(72),
            color[1].saturating_add(72),
            color[2].saturating_add(72),
        ];
        for i in 0..28 {
            let ang: f32 = (i as f32 / 28.0) * TAU;
            let speed: f32 = 7.5 + self.rand01() * 4.0;
            let vy: f32 = (self.rand01() - 0.35) * 2.2;
            let col: [u8; 3] = if i % 3 == 0 { bright } else { color };
            let size: f32 = 0.14 + self.rand01() * 0.09;
            let life: f32 = 0.48 + self.rand01() * 0.32;
            self.push(Particle::new(
                center,
                [ang.cos() * speed, vy, ang.sin() * speed],
                col,
                size,
                0.0,
                life,
                1.2,
            ));
        }
        for i in 0..12 {
            let ang: f32 = (i as f32 / 12.0) * TAU + 0.2;
            let elev: f32 = 0.35 + self.rand01() * 0.85;
            let speed: f32 = 4.2 + self.rand01() * 3.8;
            let life: f32 = 0.55 + self.rand01() * 0.35;
            self.push(Particle::new(
                center,
                [
                    ang.cos() * speed * (1.0 - elev * 0.4),
                    elev * speed,
                    ang.sin() * speed * (1.0 - elev * 0.4),
                ],
                bright,
                0.16,
                0.0,
                life,
                3.0,
            ));
        }
    }

    /// Spawns warm drifting ember sparks above torches, lanterns, or active furnaces.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - World-space emitter origin.
    pub fn spawn_torch_ember(&mut self, pos: [f32; 3]) {
        let vx: f32 = (self.rand01() - 0.5) * 0.45;
        let vy: f32 = 0.55 + self.rand01() * 0.65;
        let vz: f32 = (self.rand01() - 0.5) * 0.45;
        let life: f32 = 0.55 + self.rand01() * 0.45;
        self.push(Particle::new(
            pos,
            [vx, vy, vz],
            [255, 188, 72],
            0.055,
            0.0,
            life,
            -0.3,
        ));
    }

    /// Advances all active particles and spawns ambient rain, snowflakes, or drifting cherry petals.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    /// - `[f32; 3]` - Current player position for ambient spawn radius.
    /// - `bool` - Whether precipitation (rain or snow) is active.
    /// - `BiomeId` - Active biome around the player.
    pub fn update(&mut self, dt: f32, player_pos: [f32; 3], raining: bool, biome: BiomeId) {
        if raining {
            let cold_snow: bool = matches!(biome, BiomeId::SnowyPeaks | BiomeId::Taiga);
            let count: usize = if cold_snow { 4 } else { 5 };
            for _ in 0..count {
                let rx: f32 = player_pos[0] + (self.rand01() - 0.5) * 26.0;
                let ry: f32 = player_pos[1] + 9.0 + self.rand01() * 6.0;
                let rz: f32 = player_pos[2] + (self.rand01() - 0.5) * 26.0;
                if cold_snow {
                    let wx: f32 = (self.rand01() - 0.5) * 1.4;
                    let wy: f32 = -2.2 - self.rand01() * 1.1;
                    let wz: f32 = (self.rand01() - 0.5) * 1.4;
                    self.push(Particle::new(
                        [rx, ry, rz],
                        [wx, wy, wz],
                        [242, 248, 255],
                        0.075,
                        0.0,
                        3.2,
                        0.0,
                    ));
                } else {
                    self.push(Particle::new(
                        [rx, ry, rz],
                        [-0.8, -18.0, -0.4],
                        [176, 206, 238],
                        0.05,
                        0.0,
                        0.85,
                        0.0,
                    ));
                }
            }
        } else if (biome == BiomeId::CherryGrove || biome == BiomeId::Plains)
            && self.rand01() < 0.45
        {
            let rx: f32 = player_pos[0] + (self.rand01() - 0.5) * 22.0;
            let ry: f32 = player_pos[1] + 5.0 + self.rand01() * 5.0;
            let rz: f32 = player_pos[2] + (self.rand01() - 0.5) * 22.0;
            let vx: f32 = 0.65 + self.rand01() * 0.6;
            let vz: f32 = (self.rand01() - 0.5) * 0.8;
            self.push(Particle::new(
                [rx, ry, rz],
                [vx, -0.95, vz],
                [252, 184, 210],
                0.085,
                0.0,
                3.4,
                0.0,
            ));
        }
        self.get_mut_particles().retain_mut(|p: &mut Particle| {
            let age: f32 = p.get_age() + dt;
            if age >= p.get_life() {
                return false;
            }
            p.set_age(age);
            let mut vel: [f32; 3] = p.get_vel();
            vel[1] -= p.get_gravity() * dt;
            let mut pos: [f32; 3] = p.get_pos();
            pos[0] += vel[0] * dt;
            pos[1] += vel[1] * dt;
            pos[2] += vel[2] * dt;
            p.set_vel(vel);
            p.set_pos(pos);
            true
        });
    }

    /// Projects and draws all active particles onto the 2D overlay context.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active frame render context.
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    /// - `&[f32; 16]` - Current camera view-projection matrix.
    pub fn render(
        &self,
        ctx: &mut GameRenderContext<'_>,
        vp_w: f32,
        vp_h: f32,
        view_proj: &[f32; 16],
    ) {
        for p in self.get_particles() {
            let pos: [f32; 3] = p.get_pos();
            let cx: f32 = view_proj[0] * pos[0]
                + view_proj[4] * pos[1]
                + view_proj[8] * pos[2]
                + view_proj[12];
            let cy: f32 = view_proj[1] * pos[0]
                + view_proj[5] * pos[1]
                + view_proj[9] * pos[2]
                + view_proj[13];
            let cz: f32 = view_proj[2] * pos[0]
                + view_proj[6] * pos[1]
                + view_proj[10] * pos[2]
                + view_proj[14];
            let cw: f32 = view_proj[3] * pos[0]
                + view_proj[7] * pos[1]
                + view_proj[11] * pos[2]
                + view_proj[15];
            let out_of_clip: bool = cw <= 0.15 || cz < 0.0;
            if out_of_clip || cz > cw {
                continue;
            }
            let sx: f32 = (cx / cw * 0.5 + 0.5) * vp_w;
            let sy: f32 = (0.5 - cy / cw * 0.5) * vp_h;
            let px: f32 = ((p.get_size() * vp_h) / cw).clamp(2.0, 20.0);
            let alpha: u8 = ((1.0 - p.get_age() / p.get_life()).clamp(0.0, 1.0) * 225.0) as u8;
            let c: [u8; 3] = p.get_color();
            let col: Color = Color::rgba(c[0], c[1], c[2], alpha);
            if p.get_vel()[1] < -12.0 {
                ctx.draw_line(
                    Point::new(sx, sy),
                    Point::new(sx - 1.5, sy + px * 3.0),
                    1.2,
                    col,
                );
            } else {
                ctx.fill_rect(Rect::new(sx - px * 0.5, sy - px * 0.5, px, px), col);
            }
        }
    }
}
