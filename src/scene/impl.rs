use super::*;

/// Inherent implementation of [`MinecraftScene`].
impl MinecraftScene {
    /// Creates a new playable voxel sandbox scene starting at the Cherry Blossom Mirror Lake.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether running in headless software verification mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized sandbox scene ready for `GameEngineHost`.
    pub fn create(headless: bool) -> Self {
        Self::create_with_mobile(headless, false)
    }

    /// Creates a new playable voxel sandbox scene with optional mobile touch preview defaults.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether running in headless software verification mode.
    /// - `bool` - Whether launching in mobile touch preview mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized sandbox scene ready for `GameEngineHost`.
    pub fn create_with_mobile(headless: bool, mobile_preview: bool) -> Self {
        let is_mobile_os: bool = IS_MOBILE_OS;
        let preload_r: i32 = if headless {
            1
        } else if is_mobile_os || mobile_preview {
            2
        } else if cfg!(target_arch = "wasm32") {
            5
        } else {
            10
        };
        let storage: PersistentWorldStore = if headless {
            PersistentWorldStore::in_memory()
        } else {
            PersistentWorldStore::platform_default()
        };
        let saved_settings: GameSettings = storage.load_settings();
        let cached_worlds: Vec<WorldMeta> = storage.list_worlds();
        let active_world: WorldMeta = cached_worlds.first().cloned().unwrap_or_else(|| WorldMeta {
            id: DEFAULT_WORLD_ID.to_string(),
            name: DEFAULT_WORLD_NAME_ZH.to_string(),
            seed: WORLD_SEED,
            mode: GameMode::Survival,
            gen_type: WorldGenType::Normal,
            playtime_secs: 0,
            hardcore_dead: false,
            modified_blocks: 0,
        });
        let mut world: InfiniteWorld = InfiniteWorld::new_with_gen(
            active_world.get_seed(),
            active_world.get_gen_type(),
            preload_r,
        );
        if !headless && (mobile_preview || is_mobile_os) {
            world.set_render_radius(5);
        } else if !headless {
            world.set_render_radius(saved_settings.get_render_radius().clamp(4, 28));
        }
        let spawn: [f32; 3] = world.spawn_position();
        let mut mobs: MobSystem = MobSystem::new(active_world.get_seed());
        mobs.populate_initial(&world, spawn);
        let inventory: PlayerInventory = PlayerInventory::starter_creative();
        let inventory_ui: InventoryUi = InventoryUi::new(build_item_icon);
        let gpu_renderer: GpuVoxelRenderer = GpuVoxelRenderer::new(headless);
        let headless_pool: Option<RenderBufferPool> = if headless {
            let pool: RenderBufferPool = RenderBufferPool::with_capacity(2);
            pool.preallocate(640, 360);
            Some(pool)
        } else {
            None
        };
        let touch_mode: TouchControlMode = if mobile_preview {
            TouchControlMode::Enabled
        } else {
            TouchControlMode::decode_u8(saved_settings.get_touch_mode_raw())
        };
        let (init_w, init_h): (f32, f32) = if mobile_preview {
            (844.0, 390.0)
        } else {
            (1280.0, 720.0)
        };
        let base_fov: f32 = saved_settings.get_fov_deg().clamp(55.0, 105.0);
        let audio: SpatialAudio = SpatialAudio::create(headless);
        let audio_muted: bool = saved_settings.get_audio_muted();
        if audio_muted {
            let _: bool = audio.toggle_mute();
        }
        Self {
            world,
            headless_pool,
            headless,
            headless_fence: 0,
            pos: spawn,
            vel: [0.0; 3],
            yaw: PI,
            pitch: -0.05,
            on_ground: true,
            in_water: false,
            eyes_in_water: false,
            sneaking: false,
            is_sprinting: false,
            fly_mode: false,
            mode: GameMode::Creative,
            hardcore_dead: false,
            health: 20.0,
            hunger: 20.0,
            saturation: 5.0,
            oxygen: 10.0,
            xp_progress: 0.0,
            xp_level: 0,
            drown_timer: 0.0,
            burn_timer: 0.0,
            starve_timer: 0.0,
            custom_spawn: None,
            hurt_flash: 0.0,
            walk_phase: 0.0,
            step_accum: 0.0,
            landing_dip: 0.0,
            camera_punch: 0.0,
            swing_t: 0.0,
            equip_t: 0.0,
            coyote_timer: 0.0,
            jump_buffer_timer: 0.0,
            base_fov_deg: base_fov,
            current_fov: base_fov,
            sprint_dust_timer: 0.0,
            mining_chip_timer: 0.0,
            inventory,
            block_entities: BlockEntityStore::default(),
            storage,
            active_world,
            cached_worlds,
            selected_world_idx: 0,
            world_draft: WorldCreateDraft::new_default(WORLD_SEED),
            autosave_timer: AUTOSAVE_INTERVAL_SECS,
            playtime_accum: 0.0,
            target_hit: None,
            mining_block: None,
            mining_progress: 0.0,
            place_cooldown: 0.0,
            blocks_broken: 0,
            blocks_placed: 0,
            items_crafted: 0,
            mobs_slain: 0,
            treasures_found: 0,
            max_explore_dist: 0.0,
            quests_completed: 0,
            gpu_renderer,
            input_mc: McInputTracker::create(),
            perspective: CameraPerspective::FirstPerson,
            ballistics: BallisticsSystem::new(),
            world_physics: WorldPhysics::new(),
            fluid_sim: FluidSimulator::new(),
            mobs,
            vfx: VfxSystem::new(),
            inventory_ui,
            command_bar: CommandBar::new(),
            mouse_lock: MouseLock::create(headless),
            audio,
            time_of_day: 0.185,
            anim_time: 0.0,
            ambient_timer: 5.0,
            weather: WeatherKind::Clear,
            lightning_flash: 0.0,
            thunder_timer: 11.0,
            shader_preset: saved_settings.get_shader_preset(),
            minimap_enabled: saved_settings.get_minimap_enabled(),
            show_hud: true,
            show_f3: false,
            ui_screen: UiScreen::MainMenu,
            menu_return_screen: UiScreen::MainMenu,
            mouse_sens_scale: saved_settings.get_mouse_sens_scale().clamp(0.4, 2.5),
            audio_muted,
            bow_charge: 0.0,
            bow_drawing: false,
            last_pointer: Point::new(0.0, 0.0),
            using_metal_gpu: !headless,
            fps: 120.0,
            last_render_stats: RenderStats::default(),
            #[cfg(not(target_arch = "wasm32"))]
            last_frame_instant: Instant::now(),
            #[cfg(target_arch = "wasm32")]
            last_frame_ms: 0.0,
            last_vp_w: init_w,
            last_vp_h: init_h,
            safe_area_signal: None,
            safe_top: 0.0,
            safe_bottom: 0.0,
            touch_mode,
            touch_ctrl: TouchController::new(),
            status_effects: StatusEffectManager::default(),
            dragon_defeated: false,
            wither_defeated: false,
            sun_spirit_defeated: false,
            portal_cooldown: 0.0,
            active_crystal_beams: Vec::new(),
            showcase_mode: false,
        }
    }

    /// Binds the live OS or browser safe-area signal to keep top HUD chrome clear of system bars.
    ///
    /// # Arguments
    ///
    /// - `Signal<SafeAreaInsets>` - Live signal from `App::safe_area_signal()`.
    pub fn bind_safe_area_signal(&mut self, sig: Signal<SafeAreaInsets>) {
        self.set_safe_area_signal(Some(sig));
    }

    /// Computes effective top inset in logical points, falling back to mobile safe minimums when OS reports zero.
    ///
    /// # Arguments
    ///
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    ///
    /// # Returns
    ///
    /// - `f32` - Sanitized top inset clamped to avoid compressing playable space.
    pub fn effective_safe_top(&self, vp_w: f32, vp_h: f32) -> f32 {
        let live: f32 = self
            .try_get_safe_area_signal()
            .map(|sig: Signal<SafeAreaInsets>| sig.get_untracked().get_top())
            .filter(|v: &f32| v.is_finite() && *v > 0.0)
            .unwrap_or(0.0);
        resolve_safe_top_inset(live, vp_w, vp_h, self.is_touch_active())
    }

    /// Computes effective bottom inset in logical points from the live OS or browser safe-area signal.
    ///
    /// # Arguments
    ///
    /// - `f32` - Viewport height in logical points.
    ///
    /// # Returns
    ///
    /// - `f32` - Sanitized bottom safe-area inset clamped to 14% of viewport height.
    pub fn effective_safe_bottom(&self, vp_h: f32) -> f32 {
        let live: f32 = self
            .try_get_safe_area_signal()
            .map(|sig: Signal<SafeAreaInsets>| sig.get_untracked().get_bottom())
            .filter(|v: &f32| v.is_finite() && *v > 0.0)
            .unwrap_or(0.0);
        resolve_safe_bottom_inset(live, vp_h)
    }

    /// Persists the current graphics, FOV, sensitivity, audio, shader, and touch settings.
    fn persist_settings(&self) {
        let gs: GameSettings = GameSettings {
            render_radius: self.get_world().get_render_radius(),
            fov_deg: self.get_base_fov_deg(),
            mouse_sens_scale: self.get_mouse_sens_scale(),
            audio_muted: self.get_audio_muted(),
            shader_preset: self.get_shader_preset(),
            minimap_enabled: self.get_minimap_enabled(),
            touch_mode_raw: self.get_touch_mode().encode_u8(),
        };
        let _: Result<(), StorageError> = self.get_storage().save_settings(&gs);
    }

    /// Captures the full active world state into a serializable [`WorldSaveSnapshot`].
    ///
    /// # Returns
    ///
    /// - `WorldSaveSnapshot` - Complete atomic snapshot ready for persistence.
    fn build_world_snapshot(&self) -> WorldSaveSnapshot {
        let raw_deltas: Vec<(DimensionId, [i32; 3], BlockId, u8)> =
            self.get_world().export_all_dimension_deltas();
        let deltas: Vec<BlockDelta> = raw_deltas
            .into_iter()
            .map(|(dim, p, b, lvl): (DimensionId, [i32; 3], BlockId, u8)| {
                BlockDelta::new_in_dimension(dim, p[0], p[1], p[2], b, lvl)
            })
            .collect();
        let mut meta: WorldMeta = self.get_active_world().clone();
        meta.set_mode(self.get_mode());
        meta.set_hardcore_dead(self.get_hardcore_dead());
        meta.set_modified_blocks(deltas.len() as u32);
        meta.set_playtime_secs(
            meta.get_playtime_secs()
                .saturating_add(self.get_playtime_accum().floor() as u64),
        );
        WorldSaveSnapshot {
            meta,
            player_pos: self.get_pos(),
            yaw: self.get_yaw(),
            pitch: self.get_pitch(),
            health: self.get_health(),
            hunger: self.get_hunger(),
            saturation: self.get_saturation(),
            oxygen: self.get_oxygen(),
            xp_level: self.get_xp_level(),
            xp_progress: self.get_xp_progress(),
            fly_mode: self.get_fly_mode(),
            time_of_day: self.get_time_of_day(),
            weather: self.get_weather(),
            custom_spawn: self.get_custom_spawn(),
            inventory: self.get_inventory().clone(),
            entities: self.get_block_entities().clone(),
            deltas,
            blocks_broken: self.get_blocks_broken(),
            blocks_placed: self.get_blocks_placed(),
            items_crafted: self.get_items_crafted(),
            mobs_slain: self.get_mobs_slain(),
            treasures_found: self.get_treasures_found(),
            quests_completed: self.get_quests_completed(),
            current_dimension: self.get_world().active_dimension(),
            status_effects: self.get_status_effects().clone(),
            dragon_defeated: self.get_dragon_defeated(),
            wither_defeated: self.get_wither_defeated(),
            sun_spirit_defeated: self.get_sun_spirit_defeated(),
        }
    }

    /// Switches the active world, GPU mesh cache, mob ecosystem, and player position to `target`.
    ///
    /// # Arguments
    ///
    /// - `DimensionId` - Destination realm (`Overworld`, `Nether`, `Heaven`, or `End`).
    pub fn switch_to_dimension(&mut self, target: DimensionId) {
        let preload_r: i32 = if self.get_headless() {
            1
        } else if cfg!(target_arch = "wasm32") || self.is_touch_active() {
            3
        } else {
            5
        };
        let spawn: [f32; 3] = self.get_mut_world().switch_dimension(target, preload_r);
        self.get_mut_gpu_renderer().clear_world_meshes();
        self.set_pos(spawn);
        self.set_vel([0.0; 3]);
        self.set_yaw(match target {
            DimensionId::End => 0.0,
            DimensionId::Nether => -1.57,
            DimensionId::Heaven => -2.14,
            DimensionId::Overworld => 0.92,
        });
        self.set_pitch(if target == DimensionId::End {
            0.14
        } else {
            -0.04
        });
        self.set_ballistics(BallisticsSystem::new());
        self.set_world_physics(WorldPhysics::new());
        self.set_fluid_sim(FluidSimulator::new());
        self.set_vfx(VfxSystem::new());
        self.get_mut_active_crystal_beams().clear();
        self.set_portal_cooldown(3.0);
        let dragon_done: bool = self.get_dragon_defeated();
        let wither_done: bool = self.get_wither_defeated();
        let sun_done: bool = self.get_sun_spirit_defeated();
        let mut mobs: MobSystem = take(self.get_mut_mobs());
        mobs.set_dragon_defeated(dragon_done);
        mobs.set_wither_defeated(wither_done);
        mobs.set_sun_spirit_defeated(sun_done);
        mobs.clear_all();
        mobs.populate_for_dimension(self.get_world(), spawn, target);
        self.set_mobs(mobs);
        let portal_blk: BlockId = match target {
            DimensionId::Nether => BlockId::NetherPortal,
            DimensionId::Heaven => BlockId::HeavenPortal,
            DimensionId::End => BlockId::EndPortal,
            DimensionId::Overworld => BlockId::HeavenPortal,
        };
        self.get_mut_vfx().spawn_portal_vortex(spawn, portal_blk);
        self.get_mut_audio().play(SoundEvent::PortalWhoosh);
        let toast: &str = match target {
            DimensionId::Overworld => TOAST_ENTER_OVERWORLD_ZH,
            DimensionId::Nether => TOAST_ENTER_NETHER_ZH,
            DimensionId::Heaven => TOAST_ENTER_HEAVEN_ZH,
            DimensionId::End => TOAST_ENTER_END_ZH,
        };
        self.get_mut_command_bar().show_toast(toast);
    }

    /// Configures the scene directly into a deterministic visual showcase preset for QA verification.
    ///
    /// # Arguments
    ///
    /// - `&str` - Showcase preset key (`overworld`, `nether`, `heaven`, `end`, `enchant`, `brewing`, `crafting`).
    pub fn apply_showcase_preset(&mut self, preset: &str) {
        self.set_showcase_mode(true);
        self.set_ui_screen(UiScreen::Playing);
        self.set_mode(GameMode::Survival);
        self.set_health(20.0);
        self.set_hunger(20.0);
        self.set_fly_mode(false);
        self.set_xp_level(30);
        self.get_mut_status_effects().clear();
        match preset {
            SHOWCASE_NETHER => {
                self.switch_to_dimension(DimensionId::Nether);
                self.set_pos([13.5, 45.05, 0.5]);
                self.set_yaw(-1.57);
                self.set_pitch(0.04);
                self.get_mut_mobs()
                    .spawn_kind_at(MobKind::Blaze, [20.5, 46.8, -0.4]);
                self.get_mut_mobs()
                    .spawn_kind_at(MobKind::WitherSkeleton, [23.5, 45.1, 1.0]);
                self.get_mut_mobs()
                    .spawn_kind_at(MobKind::Ghast, [27.5, 51.0, 0.0]);
                self.get_mut_status_effects()
                    .apply(PotionEffectKind::FireResistance, 180.0, 1);
            }
            SHOWCASE_HEAVEN => {
                self.switch_to_dimension(DimensionId::Heaven);
                self.set_pos([-3.5, 75.05, -2.5]);
                self.set_yaw(-2.14);
                self.set_pitch(0.04);
                self.get_mut_mobs()
                    .spawn_kind_at(MobKind::Aerwhale, [18.0, 84.0, 12.0]);
                self.get_mut_mobs()
                    .spawn_kind_at(MobKind::SunSpirit, [20.0, 79.0, 11.0]);
                self.get_mut_status_effects()
                    .apply(PotionEffectKind::SlowFalling, 120.0, 1);
                self.get_mut_status_effects()
                    .apply(PotionEffectKind::Swiftness, 120.0, 2);
            }
            SHOWCASE_END => {
                self.switch_to_dimension(DimensionId::End);
                self.set_pos([0.5, 57.05, 36.5]);
                self.set_yaw(0.0);
                self.set_pitch(0.16);
                self.get_mut_mobs()
                    .spawn_kind_at(MobKind::Enderman, [4.5, 56.5, 22.0]);
                self.get_mut_status_effects()
                    .apply(PotionEffectKind::Strength, 150.0, 2);
                self.get_mut_status_effects()
                    .apply(PotionEffectKind::Regeneration, 90.0, 1);
            }
            SHOWCASE_ENCHANT => {
                self.set_time_of_day(0.22);
                self.set_fly_mode(true);
                self.set_pos([31.7, 54.6, 37.7]);
                self.set_yaw(0.922);
                self.set_pitch(-0.263);
                let pos: [i32; 3] = [0, 64, 0];
                let table: &mut EnchantingState = self
                    .get_mut_block_entities()
                    .get_or_create_enchanting_table(pos);
                table.set_bookshelf_count(15);
                table.set_target(Some(ItemStack::new_full(HotbarItem::NetheriteSword, 1)));
                table.set_lapis(Some(ItemStack::new_full(HotbarItem::LapisLazuli, 16)));
                self.get_mut_inventory_ui()
                    .open_container(ContainerScreen::EnchantingTable(pos));
            }
            SHOWCASE_BREWING => {
                self.set_time_of_day(0.22);
                self.set_fly_mode(true);
                self.set_pos([31.7, 54.6, 37.7]);
                self.set_yaw(0.922);
                self.set_pitch(-0.263);
                let pos: [i32; 3] = [1, 64, 0];
                let stand: &mut BrewingStandState = self
                    .get_mut_block_entities()
                    .get_or_create_brewing_stand(pos);
                stand.set_fuel(Some(ItemStack::new_full(HotbarItem::BlazePowder, 8)));
                stand.set_fuel_charges(18);
                stand.set_reagent(Some(ItemStack::new_full(HotbarItem::GlisteringMelon, 4)));
                stand.get_mut_bottles()[0] =
                    Some(ItemStack::new_full(HotbarItem::AwkwardPotion, 1));
                stand.get_mut_bottles()[1] =
                    Some(ItemStack::new_full(HotbarItem::PotionSwiftness, 1));
                stand.get_mut_bottles()[2] =
                    Some(ItemStack::new_full(HotbarItem::PotionFireResistance, 1));
                stand.set_brew_progress(0.0);
                self.get_mut_inventory_ui()
                    .open_container(ContainerScreen::BrewingStand(pos));
            }
            SHOWCASE_CRAFTING => {
                self.set_time_of_day(0.22);
                self.set_fly_mode(true);
                self.set_pos([31.7, 54.6, 37.7]);
                self.set_yaw(0.922);
                self.set_pitch(-0.263);
                let grid: &mut [Option<ItemStack>; CRAFT_GRID_SLOTS] =
                    self.get_mut_inventory().get_mut_craft_grid();
                *grid = [None; CRAFT_GRID_SLOTS];
                grid[0] = Some(ItemStack::new_full(HotbarItem::Diamond, 1));
                grid[1] = Some(ItemStack::new_full(HotbarItem::Diamond, 1));
                grid[2] = Some(ItemStack::new_full(HotbarItem::Diamond, 1));
                grid[4] = Some(ItemStack::new_full(HotbarItem::Stick, 1));
                grid[7] = Some(ItemStack::new_full(HotbarItem::Stick, 1));
                self.get_mut_inventory_ui()
                    .open_container(ContainerScreen::CraftingTable3x3);
            }
            _ => {
                self.set_time_of_day(0.20);
                self.set_weather(WeatherKind::Clear);
                self.set_fly_mode(true);
                self.set_pos([31.7, 54.6, 37.7]);
                self.set_yaw(0.922);
                self.set_pitch(-0.263);
                self.get_mut_status_effects()
                    .apply(PotionEffectKind::Swiftness, 180.0, 1);
            }
        }
    }

    /// Saves the active world snapshot atomically and refreshes the cached world catalog.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether to display a confirmation toast banner.
    fn save_active_world(&mut self, show_toast: bool) {
        self.get_mut_inventory().return_cursor_to_inventory();
        let snap: WorldSaveSnapshot = self.build_world_snapshot();
        let res: Result<(), StorageError> = self.get_storage().save_world(&snap);
        self.set_playtime_accum(0.0);
        self.set_autosave_timer(AUTOSAVE_INTERVAL_SECS);
        if res.is_ok() {
            self.set_active_world(snap.get_meta().clone());
            self.set_cached_worlds(self.get_storage().list_worlds());
            if show_toast {
                self.get_mut_command_bar().show_toast(TOAST_WORLD_SAVED_ZH);
            }
        } else if show_toast {
            self.get_mut_command_bar()
                .show_toast(TOAST_WORLD_SAVE_ERR_ZH);
        }
    }

    /// Loads an existing persisted world snapshot or starts a fresh world from `meta`.
    ///
    /// # Arguments
    ///
    /// - `WorldMeta` - Metadata of the world to open.
    /// - `Option<GameMode>` - Optional quick-play mode override.
    fn load_or_start_world(&mut self, meta: WorldMeta, force_mode: Option<GameMode>) {
        let preload_r: i32 = if self.get_headless() {
            1
        } else if cfg!(target_arch = "wasm32") {
            5
        } else if IS_MOBILE_OS {
            3
        } else {
            8
        };
        let keep_radius: i32 = self.get_world().get_render_radius();
        let mut world: InfiniteWorld =
            InfiniteWorld::new_with_gen(meta.get_seed(), meta.get_gen_type(), preload_r);
        world.set_render_radius(keep_radius);
        let loaded_opt: Option<WorldSaveSnapshot> =
            self.get_storage().load_world(meta.get_id()).ok();
        let effective_mode: GameMode = force_mode.unwrap_or(meta.get_mode());
        let mut mobs: MobSystem = MobSystem::new(meta.get_seed());
        self.get_mut_gpu_renderer().clear_world_meshes();
        self.set_ballistics(BallisticsSystem::new());
        self.set_world_physics(WorldPhysics::new());
        self.set_fluid_sim(FluidSimulator::new());
        self.set_vfx(VfxSystem::new());
        self.get_mut_inventory_ui().close();
        self.set_mining_block(None);
        self.set_mining_progress(0.0);
        if let Some(snap) = loaded_opt {
            let delta_tuples: Vec<(DimensionId, [i32; 3], BlockId, u8)> = snap
                .get_deltas()
                .iter()
                .map(|d: &BlockDelta| {
                    (
                        d.get_dimension(),
                        [d.get_x(), d.get_y(), d.get_z()],
                        d.get_block(),
                        d.get_fluid_level(),
                    )
                })
                .collect();
            world.apply_dimension_deltas(&delta_tuples);
            let target_dim: DimensionId = snap.get_current_dimension();
            if target_dim != DimensionId::Overworld {
                let _: [f32; 3] = world.switch_dimension(target_dim, preload_r);
            }
            let ppos: [f32; 3] = snap.get_player_pos();
            mobs.set_dragon_defeated(snap.get_dragon_defeated());
            mobs.set_wither_defeated(snap.get_wither_defeated());
            mobs.set_sun_spirit_defeated(snap.get_sun_spirit_defeated());
            mobs.populate_for_dimension(&world, ppos, target_dim);
            let dead_hc: bool = snap.get_meta().get_hardcore_dead();
            let final_mode: GameMode = if dead_hc {
                GameMode::Spectator
            } else {
                force_mode.unwrap_or(snap.get_meta().get_mode())
            };
            self.set_world(world);
            self.set_mobs(mobs);
            self.set_active_world(snap.get_meta().clone());
            self.set_pos(ppos);
            self.set_vel([0.0; 3]);
            self.set_yaw(snap.get_yaw());
            self.set_pitch(snap.get_pitch());
            self.set_mode(final_mode);
            self.set_hardcore_dead(dead_hc);
            self.set_health(snap.get_health().clamp(1.0, 20.0));
            self.set_hunger(snap.get_hunger().clamp(0.0, 20.0));
            self.set_saturation(snap.get_saturation().clamp(0.0, 20.0));
            self.set_oxygen(snap.get_oxygen().clamp(0.0, 10.0));
            self.set_xp_level(snap.get_xp_level());
            self.set_xp_progress(snap.get_xp_progress().clamp(0.0, 1.0));
            self.set_fly_mode(dead_hc || final_mode.can_fly_free() && snap.get_fly_mode());
            self.set_time_of_day(snap.get_time_of_day().rem_euclid(1.0));
            self.set_weather(snap.get_weather());
            self.set_custom_spawn(snap.get_custom_spawn());
            self.set_inventory(snap.get_inventory().clone());
            self.set_block_entities(snap.get_entities().clone());
            self.set_blocks_broken(snap.get_blocks_broken());
            self.set_blocks_placed(snap.get_blocks_placed());
            self.set_items_crafted(snap.get_items_crafted());
            self.set_mobs_slain(snap.get_mobs_slain());
            self.set_treasures_found(snap.get_treasures_found());
            self.set_quests_completed(snap.get_quests_completed());
            self.set_status_effects(snap.get_status_effects().clone());
            self.set_dragon_defeated(snap.get_dragon_defeated());
            self.set_wither_defeated(snap.get_wither_defeated());
            self.set_sun_spirit_defeated(snap.get_sun_spirit_defeated());
            if dead_hc {
                self.get_mut_command_bar()
                    .show_toast(TOAST_HARDCORE_LOCKED_ZH);
            } else {
                self.get_mut_command_bar()
                    .show_toast(format!("已载入存档: {}", meta.get_name()));
            }
        } else {
            let spawn: [f32; 3] = world.spawn_position();
            mobs.populate_initial(&world, spawn);
            let starter_inv: PlayerInventory = match effective_mode {
                GameMode::Creative | GameMode::Spectator => PlayerInventory::starter_creative(),
                GameMode::Survival | GameMode::Hardcore => PlayerInventory::starter_survival(),
            };
            self.set_world(world);
            self.set_mobs(mobs);
            self.set_active_world(meta.clone());
            self.set_pos(spawn);
            self.set_vel([0.0; 3]);
            self.set_yaw(PI);
            self.set_pitch(-0.05);
            self.set_mode(effective_mode);
            self.set_hardcore_dead(false);
            self.set_health(20.0);
            self.set_hunger(20.0);
            self.set_saturation(5.0);
            self.set_oxygen(10.0);
            self.set_xp_level(0);
            self.set_xp_progress(0.0);
            self.set_fly_mode(effective_mode == GameMode::Spectator);
            self.set_time_of_day(0.185);
            self.set_weather(WeatherKind::Clear);
            self.set_custom_spawn(None);
            self.set_inventory(starter_inv);
            self.set_block_entities(BlockEntityStore::default());
            self.set_blocks_broken(0);
            self.set_blocks_placed(0);
            self.set_items_crafted(0);
            self.set_mobs_slain(0);
            self.set_treasures_found(0);
            self.set_quests_completed(0);
            let toast_msg: &str = match effective_mode {
                GameMode::Creative => TOAST_CREATIVE_ZH,
                GameMode::Survival => TOAST_SURVIVAL_ZH,
                GameMode::Hardcore => TOAST_HARDCORE_ZH,
                GameMode::Spectator => TOAST_SPECTATOR_ZH,
            };
            self.get_mut_command_bar().show_toast(toast_msg);
        }
        self.set_playtime_accum(0.0);
        self.set_autosave_timer(AUTOSAVE_INTERVAL_SECS);
        self.set_ui_screen(UiScreen::Playing);
        self.get_mut_touch_ctrl().reset();
        if !self.is_touch_active() {
            self.get_mut_mouse_lock().lock();
        }
    }

    /// Returns the currently selected hotbar stack if non-empty.
    ///
    /// # Returns
    ///
    /// - `Option<ItemStack>` - Active hotbar stack.
    fn selected_stack(&self) -> Option<ItemStack> {
        self.get_inventory().selected_stack()
    }

    /// Returns the currently held item or a bare-hand stick fallback for speed/damage queries.
    ///
    /// # Returns
    ///
    /// - `HotbarItem` - Active held item or bare-hand equivalent.
    fn held_item_or_hand(&self) -> HotbarItem {
        self.selected_stack()
            .map_or(HotbarItem::Stick, |s: ItemStack| s.get_item())
    }

    /// Replaces the currently selected hotbar slot with a full-durability stack of `item`.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Item to equip into the selected hotbar slot.
    /// - `u16` - Stack count to assign.
    fn set_selected_slot_item(&mut self, item: HotbarItem, count: u16) {
        let idx: usize = self.get_inventory().get_selected_hotbar() % HOTBAR_SLOTS;
        self.get_mut_inventory().get_mut_slots()[idx] = Some(ItemStack::new_full(item, count));
        self.set_equip_t(1.0);
    }

    /// Consumes one item from the currently selected hotbar slot in resource-consuming modes.
    fn consume_selected_one(&mut self) {
        if !self.get_mode().is_survival_like() {
            return;
        }
        let idx: usize = self.get_inventory().get_selected_hotbar() % HOTBAR_SLOTS;
        if let Some(mut stack) = self.get_inventory().get_slots()[idx] {
            if stack.get_count() <= 1 {
                self.get_mut_inventory().get_mut_slots()[idx] = None;
            } else {
                stack.set_count(stack.get_count() - 1);
                self.get_mut_inventory().get_mut_slots()[idx] = Some(stack);
            }
        }
    }

    /// Adds experience progress and advances the player XP level when crossing 1.0.
    ///
    /// # Arguments
    ///
    /// - `f32` - Fractional XP progress to add.
    fn add_xp(&mut self, amount: f32) {
        let total: f32 = self.get_xp_progress() + amount;
        if total >= 1.0 {
            let levels: u32 = total.floor() as u32;
            self.set_xp_level(self.get_xp_level().saturating_add(levels));
            self.set_xp_progress(total.fract());
        } else {
            self.set_xp_progress(total.max(0.0));
        }
    }

    /// Collects `amount` units of `item` into the 36-slot inventory and returns how many were added.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Item kind being collected.
    /// - `u16` - Number of items to add.
    ///
    /// # Returns
    ///
    /// - `u16` - Total quantity actually inserted.
    fn collect_item(&mut self, item: HotbarItem, amount: u16) -> u16 {
        let leftover: u16 = self.get_mut_inventory().add_item(item, amount);
        amount.saturating_sub(leftover)
    }

    /// Applies player damage with armor reduction, armor durability wear, and Hardcore permadeath handling.
    ///
    /// # Arguments
    ///
    /// - `f32` - Incoming raw damage points.
    /// - `&str` - Localized death/respawn toast message.
    /// - `bool` - Whether this damage source bypasses armor (e.g. drowning/starvation).
    fn apply_player_damage(&mut self, raw_dmg: f32, death_toast: &str, ignore_armor: bool) {
        if !self.get_mode().is_survival_like() || self.get_showcase_mode() || raw_dmg <= 0.0 {
            return;
        }
        let mult: f32 = if ignore_armor {
            1.0
        } else {
            self.get_inventory().armor_damage_multiplier()
                * self.get_status_effects().damage_reduction_mult()
        };
        let final_dmg: f32 = (raw_dmg * mult).max(0.5);
        if !ignore_armor && self.get_inventory().total_armor_points() > 0.1 {
            self.get_mut_inventory().damage_armor(1);
        }
        let hp: f32 = (self.get_health() - final_dmg).max(0.0);
        if hp <= 0.0 {
            let has_totem_offhand: bool = self
                .get_inventory()
                .get_offhand()
                .is_some_and(|st: ItemStack| st.get_item() == HotbarItem::TotemOfUndying);
            let has_totem_main: bool = self
                .selected_stack()
                .is_some_and(|st: ItemStack| st.get_item() == HotbarItem::TotemOfUndying);
            if has_totem_offhand || has_totem_main {
                if has_totem_offhand {
                    self.get_mut_inventory().set_offhand(None);
                } else {
                    self.consume_selected_one();
                }
                self.set_health(12.0);
                self.get_mut_status_effects()
                    .apply(PotionEffectKind::Regeneration, 30.0, 2);
                self.get_mut_status_effects()
                    .apply(PotionEffectKind::FireResistance, 40.0, 1);
                self.get_mut_audio().play(SoundEvent::LevelUp);
                self.get_mut_command_bar().show_toast(TOAST_TOTEM_SAVED_ZH);
                return;
            }
        }
        self.set_health(hp);
        self.set_hurt_flash(1.0);
        self.get_mut_audio().play(SoundEvent::Hurt);
        if hp <= 0.0 {
            if self.get_mode().is_hardcore() {
                self.set_hardcore_dead(true);
                self.set_mode(GameMode::Spectator);
                self.set_fly_mode(true);
                self.set_health(20.0);
                self.set_burn_timer(0.0);
                self.set_drown_timer(0.0);
                self.set_starve_timer(0.0);
                self.save_active_world(false);
                self.get_mut_command_bar()
                    .show_toast(TOAST_HARDCORE_DEATH_ZH);
            } else {
                self.respawn_player(death_toast);
            }
        }
    }

    /// Executes a quick recipe book craft from the open inventory or crafting table modal.
    ///
    /// # Arguments
    ///
    /// - `usize` - Index into [`CraftRecipe::all`].
    fn try_craft_recipe(&mut self, recipe_idx: usize) {
        let Some(recipe) = CraftRecipe::all().get(recipe_idx) else {
            return;
        };
        let table_open: bool = matches!(
            self.get_inventory_ui().get_container(),
            ContainerScreen::CraftingTable3x3
        );
        let creative: bool = !self.get_mode().is_survival_like();
        if !self
            .get_mut_inventory()
            .craft_recipe(recipe_idx, table_open, creative)
        {
            self.get_mut_command_bar()
                .show_toast(TOAST_CRAFT_MISSING_ZH);
            return;
        }
        let out_item: HotbarItem = recipe.get_output_item();
        let out_cnt: u16 = recipe.get_output_count();
        self.set_items_crafted(self.get_items_crafted().saturating_add(1));
        if self.get_mode().is_survival_like() {
            self.add_xp(0.08);
        }
        self.get_mut_command_bar().show_toast(format!(
            "已合成: {} x{}",
            out_item.name_zh(),
            out_cnt
        ));
        self.get_mut_audio().play(SoundEvent::HotbarClick);
        self.check_quests();
    }

    /// Applies an interactive slot click (`Left`, `Right`, or `Shift`) against player inventory, chest, or furnace.
    ///
    /// # Arguments
    ///
    /// - `InventoryAction` - Dispatched container UI click action.
    fn apply_inventory_action(&mut self, action: InventoryAction) {
        let container: ContainerScreen = self.get_inventory_ui().get_container();
        match action {
            InventoryAction::Equip(chosen) => {
                let qty: u16 = if !self.get_mode().is_survival_like() {
                    chosen.max_stack()
                } else {
                    1
                };
                self.set_selected_slot_item(chosen, qty);
                self.get_mut_audio().play(SoundEvent::HotbarClick);
            }
            InventoryAction::Craft(idx) => {
                self.try_craft_recipe(idx);
            }
            InventoryAction::SelectCategory(cat) => {
                self.get_mut_inventory_ui().set_recipe_category(cat);
                self.get_mut_audio().play(SoundEvent::HotbarClick);
            }
            InventoryAction::ToggleSidePanel => {
                let next: bool = !self.get_inventory_ui().get_mobile_side_open();
                self.get_mut_inventory_ui().set_mobile_side_open(next);
                self.get_mut_audio().play(SoundEvent::HotbarClick);
            }
            InventoryAction::SlotLeft(slot_ref) => {
                let mut inv: PlayerInventory = take(self.get_mut_inventory());
                let mut xp: u32 = self.get_xp_level();
                let creative: bool = !self.get_mode().is_survival_like();
                inv.click_workstation_left(
                    slot_ref,
                    self.get_mut_block_entities(),
                    container,
                    &mut xp,
                    creative,
                );
                self.set_xp_level(xp);
                self.set_inventory(inv);
                if matches!(
                    slot_ref,
                    ContainerSlotRef::CraftOutput
                        | ContainerSlotRef::AnvilOutput
                        | ContainerSlotRef::SmithOutput
                ) {
                    self.set_items_crafted(self.get_items_crafted().saturating_add(1));
                    self.check_quests();
                    if matches!(
                        slot_ref,
                        ContainerSlotRef::AnvilOutput | ContainerSlotRef::SmithOutput
                    ) {
                        self.get_mut_audio().play(SoundEvent::AnvilClang);
                        return;
                    }
                }
                self.get_mut_audio().play(SoundEvent::HotbarClick);
            }
            InventoryAction::SlotRight(slot_ref) => {
                let mut inv: PlayerInventory = take(self.get_mut_inventory());
                let mut xp: u32 = self.get_xp_level();
                let creative: bool = !self.get_mode().is_survival_like();
                inv.click_workstation_right(
                    slot_ref,
                    self.get_mut_block_entities(),
                    container,
                    &mut xp,
                    creative,
                );
                self.set_xp_level(xp);
                self.set_inventory(inv);
                self.get_mut_audio().play(SoundEvent::HotbarClick);
            }
            InventoryAction::SlotShift(slot_ref) => {
                let mut inv: PlayerInventory = take(self.get_mut_inventory());
                let mut xp: u32 = self.get_xp_level();
                let creative: bool = !self.get_mode().is_survival_like();
                inv.click_workstation_shift(
                    slot_ref,
                    self.get_mut_block_entities(),
                    container,
                    &mut xp,
                    creative,
                );
                self.set_xp_level(xp);
                self.set_inventory(inv);
                self.get_mut_audio().play(SoundEvent::HotbarClick);
            }
            InventoryAction::ApplyEnchantOffer(tier) => {
                if let ContainerScreen::EnchantingTable(pos) = container {
                    let mut xp: u32 = self.get_xp_level();
                    let creative: bool = !self.get_mode().is_survival_like();
                    let ok: bool = self
                        .get_mut_block_entities()
                        .get_or_create_enchanting_table(pos)
                        .apply_offer(tier, &mut xp, creative);
                    self.set_xp_level(xp);
                    if ok {
                        self.get_mut_audio().play(SoundEvent::EnchantChime);
                        self.get_mut_command_bar().show_toast(TOAST_ENCHANT_OK_ZH);
                    } else {
                        self.get_mut_command_bar().show_toast(TOAST_ENCHANT_FAIL_ZH);
                    }
                }
            }
            InventoryAction::SelectStonecutter(idx) => {
                if let ContainerScreen::Stonecutter(pos) = container {
                    let mut inv: PlayerInventory = take(self.get_mut_inventory());
                    let ok: bool = inv.carve_stonecutter(pos, idx, self.get_mut_block_entities());
                    self.set_inventory(inv);
                    if ok {
                        self.set_items_crafted(self.get_items_crafted().saturating_add(1));
                        self.get_mut_audio().play(SoundEvent::AnvilClang);
                    }
                }
            }
            InventoryAction::ExecuteVillagerTrade(idx) => {
                if self.get_mut_inventory().execute_villager_trade(idx) {
                    self.get_mut_audio().play(SoundEvent::LevelUp);
                    self.get_mut_command_bar().show_toast(TOAST_TRADE_OK_ZH);
                } else {
                    self.get_mut_command_bar().show_toast(TOAST_TRADE_FAIL_ZH);
                }
            }
            InventoryAction::Close => {
                self.get_mut_inventory().return_cursor_to_inventory();
                self.get_mut_inventory_ui().close();
                self.get_mut_audio().play(SoundEvent::HotbarClick);
            }
        }
    }

    /// Returns the active advancement quest label and whether all 6 quests are completed.
    ///
    /// # Returns
    ///
    /// - `(String, bool)` - Formatted quest objective string and completion flag.
    fn current_quest_label(&self) -> (String, bool) {
        match self.get_quests_completed() {
            0 => (
                format!(
                    "{QUEST_HEADER_ZH} 1/6: 挖掘 6 个方块 ({}/6)",
                    self.get_blocks_broken().min(6)
                ),
                false,
            ),
            1 => (
                format!(
                    "{QUEST_HEADER_ZH} 2/6: 按E或工作台合成 1 次 ({}/1)",
                    self.get_items_crafted().min(1)
                ),
                false,
            ),
            2 => (
                format!(
                    "{QUEST_HEADER_ZH} 3/6: 远行探索遗迹 ({:.0}/65m)",
                    self.get_max_explore_dist().min(65.0)
                ),
                false,
            ),
            3 => (
                format!(
                    "{QUEST_HEADER_ZH} 4/6: 击败 2 只生物 ({}/2)",
                    self.get_mobs_slain().min(2)
                ),
                false,
            ),
            4 => (
                format!(
                    "{QUEST_HEADER_ZH} 5/6: 挖掘 1 处珍稀宝藏矿 ({}/1)",
                    self.get_treasures_found().min(1)
                ),
                false,
            ),
            5 => (
                format!(
                    "{QUEST_HEADER_ZH} 6/6: 放置 12 个方块建造 ({}/12)",
                    self.get_blocks_placed().min(12)
                ),
                false,
            ),
            _ => (QUEST_ALL_DONE_ZH.to_string(), true),
        }
    }

    /// Evaluates active advancement milestones and awards loot, XP, and toast feedback.
    fn check_quests(&mut self) {
        let stage: u8 = self.get_quests_completed();
        let done: bool = match stage {
            0 => self.get_blocks_broken() >= 6,
            1 => self.get_items_crafted() >= 1,
            2 => self.get_max_explore_dist() >= 65.0,
            3 => self.get_mobs_slain() >= 2,
            4 => self.get_treasures_found() >= 1,
            5 => self.get_blocks_placed() >= 12,
            _ => false,
        };
        if !done {
            return;
        }
        self.set_quests_completed(stage.saturating_add(1));
        self.add_xp(1.0);
        self.get_mut_audio().play(SoundEvent::AmbientNote);
        let reward_msg: &str = match stage {
            0 => {
                let _: u16 = self.collect_item(HotbarItem::Apple, 4);
                QUEST_REWARD_0_ZH
            }
            1 => {
                let _: u16 = self.collect_item(HotbarItem::CookedSteak, 4);
                QUEST_REWARD_1_ZH
            }
            2 => {
                let _: u16 = self.collect_item(HotbarItem::Block(BlockId::Torch), 16);
                let _: u16 = self.collect_item(HotbarItem::WindCharge, 8);
                QUEST_REWARD_2_ZH
            }
            3 => {
                let _: u16 = self.collect_item(HotbarItem::Block(BlockId::Lantern), 8);
                QUEST_REWARD_3_ZH
            }
            4 => {
                let _: u16 = self.collect_item(HotbarItem::Diamond, 4);
                self.add_xp(1.0);
                QUEST_REWARD_4_ZH
            }
            _ => {
                self.set_health(20.0);
                self.set_hunger(20.0);
                self.set_saturation(10.0);
                self.add_xp(2.0);
                QUEST_REWARD_5_ZH
            }
        };
        self.get_mut_command_bar().show_toast(reward_msg);
    }

    /// Computes the world-space player eye position accounting for sneaking.
    ///
    /// # Returns
    ///
    /// - `[f32; 3]` - World-space eye position.
    fn eye_position(&self) -> [f32; 3] {
        let h: f32 = if self.get_sneaking() && !self.get_fly_mode() {
            PLAYER_EYE_SNEAK
        } else {
            PLAYER_EYE_STAND
        };
        let pos: [f32; 3] = self.get_pos();
        [pos[0], pos[1] + h, pos[2]]
    }

    /// Computes the normalized world-space look vector from yaw and pitch.
    ///
    /// # Returns
    ///
    /// - `[f32; 3]` - Normalized look direction.
    fn look_dir(&self) -> [f32; 3] {
        let cp: f32 = self.get_pitch().cos();
        [
            -self.get_yaw().sin() * cp,
            self.get_pitch().sin(),
            -self.get_yaw().cos() * cp,
        ]
    }

    /// Returns the localized cardinal facing label.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Cardinal direction label in Simplified Chinese.
    fn facing_label_zh(&self) -> &'static str {
        let d: [f32; 3] = self.look_dir();
        if d[0].abs() > d[2].abs() {
            if d[0] > 0.0 { DIR_EAST_ZH } else { DIR_WEST_ZH }
        } else if d[2] > 0.0 {
            DIR_SOUTH_ZH
        } else {
            DIR_NORTH_ZH
        }
    }

    /// Returns the localized time-of-day period label.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Period label in Simplified Chinese.
    fn time_label_zh(&self) -> &'static str {
        match self.get_time_of_day() {
            t if !(0.12..0.88).contains(&t) => TIME_DAWN_ZH,
            t if (0.12..0.42).contains(&t) => TIME_DAY_ZH,
            t if (0.42..0.56).contains(&t) => TIME_DUSK_ZH,
            _ => TIME_NIGHT_ZH,
        }
    }

    /// Returns whether the mobile touch HUD and touch input mode are currently active.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when touch controls are active for the current mode and viewport.
    fn is_touch_active(&self) -> bool {
        resolve_touch_active(
            self.get_touch_mode(),
            self.get_last_vp_w(),
            self.get_last_vp_h(),
        )
    }

    /// Builds a read-only snapshot of live settings and telemetry for menu overlays.
    ///
    /// # Returns
    ///
    /// - `MenuStateSnapshot` - Snapshot passed to menu hit-testing and rendering.
    fn menu_snapshot(&self) -> MenuStateSnapshot {
        MenuStateSnapshot {
            screen: self.get_ui_screen(),
            return_screen: self.get_menu_return_screen(),
            mode: self.get_mode(),
            dimension: self.get_world().active_dimension(),
            render_radius: self.get_world().get_render_radius(),
            fov_deg: self.get_base_fov_deg(),
            shader_preset: self.get_shader_preset(),
            mouse_sens_scale: self.get_mouse_sens_scale(),
            muted: self.get_audio_muted(),
            weather: self.get_weather(),
            time_label: self.time_label_zh(),
            minimap_enabled: self.get_minimap_enabled(),
            touch_mode: self.get_touch_mode(),
            touch_active: self.is_touch_active(),
            fps: self.get_fps(),
            loaded_chunks: self.get_world().loaded_chunk_count(),
            selected_world_idx: self.get_selected_world_idx(),
            world_count: self.get_cached_worlds().len(),
        }
    }

    /// Returns whether the live orbital title-screen camera should be active.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` on the main title screen and its sub-panels.
    fn is_title_camera(&self) -> bool {
        let screen: UiScreen = self.get_ui_screen();
        let on_sub_from_main: bool =
            screen != UiScreen::Playing && self.get_menu_return_screen() == UiScreen::MainMenu;
        matches!(
            screen,
            UiScreen::MainMenu | UiScreen::WorldSelect | UiScreen::CreateWorld
        ) || on_sub_from_main
    }

    /// Computes the cinematic orbital camera rig circling the Cherry Blossom Mirror Lake.
    ///
    /// # Returns
    ///
    /// - `CameraRig` - Animated title-screen orbital camera rig.
    fn title_orbital_rig(&self) -> CameraRig {
        let angle: f32 = self.get_anim_time() * 0.14 + 0.65;
        let radius: f32 = 26.0;
        let target: [f32; 3] = [11.0, SEA_LEVEL as f32 + 5.2, 22.0];
        let eye: [f32; 3] = [
            target[0] + angle.cos() * radius,
            SEA_LEVEL as f32 + 12.2 + (angle * 0.5).sin() * 2.0,
            target[2] + angle.sin() * radius,
        ];
        let dx: f32 = target[0] - eye[0];
        let dy: f32 = target[1] - eye[1];
        let dz: f32 = target[2] - eye[2];
        let len: f32 = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-5);
        CameraRig::new(
            eye,
            [dx / len, dy / len, dz / len],
            CameraPerspective::ThirdPersonBack,
        )
    }

    /// Executes an interactive button action emitted by the title, world select, pause, or settings menus.
    ///
    /// # Arguments
    ///
    /// - `MenuAction` - Clicked menu action.
    fn apply_menu_action(&mut self, action: MenuAction) {
        match action {
            MenuAction::OpenWorldSelect => {
                let worlds: Vec<WorldMeta> = self.get_storage().list_worlds();
                let count: usize = worlds.len();
                self.set_cached_worlds(worlds);
                if self.get_selected_world_idx() >= count {
                    self.set_selected_world_idx(0);
                }
                self.set_menu_return_screen(UiScreen::MainMenu);
                self.set_ui_screen(UiScreen::WorldSelect);
            }
            MenuAction::OpenCreateWorld => {
                let salt: u32 = (self.get_anim_time() * 1000.0) as u32 ^ WORLD_SEED;
                let mut draft: WorldCreateDraft = WorldCreateDraft::new_default(WORLD_SEED);
                draft.randomize_seed(salt);
                self.set_world_draft(draft);
                self.set_menu_return_screen(UiScreen::WorldSelect);
                self.set_ui_screen(UiScreen::CreateWorld);
            }
            MenuAction::SelectWorldRow(idx) => {
                let count: usize = self.get_cached_worlds().len();
                if idx < count {
                    self.set_selected_world_idx(idx);
                }
            }
            MenuAction::PlaySelectedWorld => {
                let idx: usize = self.get_selected_world_idx();
                if let Some(meta) = self.get_cached_worlds().get(idx).cloned() {
                    self.load_or_start_world(meta, None);
                } else {
                    self.apply_menu_action(MenuAction::OpenCreateWorld);
                    return;
                }
            }
            MenuAction::RenameSelectedWorld => {
                let idx: usize = self.get_selected_world_idx();
                if let Some(meta) = self.get_cached_worlds().get(idx).cloned() {
                    self.set_world_draft(WorldCreateDraft::new_rename(&meta));
                    self.set_menu_return_screen(UiScreen::WorldSelect);
                    self.set_ui_screen(UiScreen::CreateWorld);
                }
            }
            MenuAction::DeleteSelectedWorld => {
                let idx: usize = self.get_selected_world_idx();
                if let Some(meta) = self.get_cached_worlds().get(idx).cloned() {
                    let _: Result<(), StorageError> =
                        self.get_storage().delete_world(meta.get_id());
                    let worlds: Vec<WorldMeta> = self.get_storage().list_worlds();
                    let new_len: usize = worlds.len();
                    self.set_cached_worlds(worlds);
                    self.set_selected_world_idx(if new_len == 0 {
                        0
                    } else {
                        idx.min(new_len - 1)
                    });
                    self.get_mut_command_bar()
                        .show_toast(TOAST_WORLD_DELETED_ZH);
                }
            }
            MenuAction::CreateWorldCycleMode => {
                self.get_mut_world_draft().cycle_mode();
            }
            MenuAction::CreateWorldCycleGen => {
                self.get_mut_world_draft().cycle_gen_type();
            }
            MenuAction::CreateWorldRandomSeed => {
                let salt: u32 = (self.get_anim_time() * 4096.0) as u32 ^ 0x9E37_79B9;
                self.get_mut_world_draft().randomize_seed(salt);
            }
            MenuAction::CreateWorldConfirm => {
                let draft: WorldCreateDraft = self.get_world_draft().clone();
                if let Some(rename_id) = draft.try_get_renaming_world_id().as_deref() {
                    let _: Result<(), StorageError> =
                        self.get_storage().rename_world(rename_id, draft.get_name());
                    self.set_cached_worlds(self.get_storage().list_worlds());
                    self.set_ui_screen(UiScreen::WorldSelect);
                    self.get_mut_command_bar()
                        .show_toast(TOAST_WORLD_RENAMED_ZH);
                } else if let Ok(meta) = self.get_storage().create_world(
                    draft.get_name(),
                    draft.get_seed(),
                    draft.get_mode(),
                    draft.get_gen_type(),
                ) {
                    self.set_cached_worlds(self.get_storage().list_worlds());
                    self.load_or_start_world(meta, None);
                    self.save_active_world(false);
                }
            }
            MenuAction::StartSurvival => {
                let meta: WorldMeta = self.get_active_world().clone();
                self.load_or_start_world(meta, Some(GameMode::Survival));
            }
            MenuAction::StartCreative => {
                let meta: WorldMeta = self.get_active_world().clone();
                self.load_or_start_world(meta, Some(GameMode::Creative));
            }
            MenuAction::ResumeGame => {
                self.set_ui_screen(UiScreen::Playing);
                self.get_mut_touch_ctrl().reset();
                if !self.is_touch_active() {
                    self.get_mut_mouse_lock().lock();
                }
            }
            MenuAction::SaveWorldNow => {
                self.save_active_world(true);
            }
            MenuAction::ToggleGameMode => {
                let next_mode: GameMode = self.get_mode().next();
                self.set_mode(next_mode);
                if !next_mode.can_fly_free() {
                    self.set_fly_mode(false);
                } else if next_mode == GameMode::Spectator {
                    self.set_fly_mode(true);
                }
                self.get_mut_command_bar()
                    .show_toast(format!("模式: {}", next_mode.name_zh()));
            }
            MenuAction::OpenSettings => {
                self.set_menu_return_screen(self.get_ui_screen());
                self.set_ui_screen(UiScreen::Settings);
            }
            MenuAction::OpenControls => {
                self.set_menu_return_screen(self.get_ui_screen());
                self.set_ui_screen(UiScreen::Controls);
            }
            MenuAction::BackFromSubmenu => {
                let ret: UiScreen = self.get_menu_return_screen();
                self.set_ui_screen(ret);
                self.get_mut_touch_ctrl().reset();
                if ret == UiScreen::Playing && !self.is_touch_active() {
                    self.get_mut_mouse_lock().lock();
                }
            }
            MenuAction::ReturnToMainMenu => {
                self.save_active_world(false);
                self.set_ui_screen(UiScreen::MainMenu);
                self.set_menu_return_screen(UiScreen::MainMenu);
                self.set_bow_drawing(false);
                self.set_bow_charge(0.0);
                self.get_mut_touch_ctrl().reset();
                self.get_mut_mouse_lock().unlock();
            }
            MenuAction::RadiusDown => {
                let r: i32 = (self.get_world().get_render_radius() - 2).max(4);
                self.get_mut_world().set_render_radius(r);
                self.persist_settings();
            }
            MenuAction::RadiusUp => {
                let r: i32 = (self.get_world().get_render_radius() + 2).min(28);
                self.get_mut_world().set_render_radius(r);
                self.persist_settings();
            }
            MenuAction::FovDown => {
                let next: f32 = (self.get_base_fov_deg() - 5.0).clamp(55.0, 105.0);
                self.set_base_fov_deg(next);
                self.set_current_fov(next);
                self.persist_settings();
            }
            MenuAction::FovUp => {
                let next: f32 = (self.get_base_fov_deg() + 5.0).clamp(55.0, 105.0);
                self.set_base_fov_deg(next);
                self.set_current_fov(next);
                self.persist_settings();
            }
            MenuAction::CycleShaderPreset => {
                let next: ShaderPreset = self.get_shader_preset().next();
                self.set_shader_preset(next);
                self.persist_settings();
                self.get_mut_command_bar()
                    .show_toast(format!("光影预设: {}", next.name_zh()));
            }
            MenuAction::SensDown => {
                let next: f32 = ((self.get_mouse_sens_scale() - 0.1) * 10.0).round() / 10.0;
                self.set_mouse_sens_scale(next.clamp(0.4, 2.5));
                self.persist_settings();
            }
            MenuAction::SensUp => {
                let next: f32 = ((self.get_mouse_sens_scale() + 0.1) * 10.0).round() / 10.0;
                self.set_mouse_sens_scale(next.clamp(0.4, 2.5));
                self.persist_settings();
            }
            MenuAction::ToggleMute => {
                let muted: bool = self.get_mut_audio().toggle_mute();
                self.set_audio_muted(muted);
                self.persist_settings();
            }
            MenuAction::ToggleWeather => {
                self.set_weather(self.get_weather().next());
            }
            MenuAction::SwitchDimension(dim) => {
                self.switch_to_dimension(dim);
                self.set_ui_screen(UiScreen::Playing);
                if !self.is_touch_active() {
                    self.get_mut_mouse_lock().lock();
                }
            }
            MenuAction::CycleTime => {
                self.set_time_of_day((self.get_time_of_day() + 0.25).rem_euclid(1.0));
            }
            MenuAction::ToggleMinimap => {
                self.set_minimap_enabled(!self.get_minimap_enabled());
                self.persist_settings();
            }
            MenuAction::CycleTouchMode => {
                let next: TouchControlMode = self.get_touch_mode().next();
                self.set_touch_mode(next);
                self.get_mut_touch_ctrl().reset();
                if self.is_touch_active() && self.get_mouse_lock().is_locked() {
                    self.get_mut_mouse_lock().unlock();
                }
                self.persist_settings();
            }
            MenuAction::QuitGame => {
                self.save_active_world(false);
                self.persist_settings();
                #[cfg(not(target_arch = "wasm32"))]
                exit(0);
                #[cfg(target_arch = "wasm32")]
                {
                    self.set_ui_screen(UiScreen::MainMenu);
                    self.get_mut_mouse_lock().unlock();
                }
            }
        }
        self.get_mut_audio().play(SoundEvent::HotbarClick);
    }

    /// Applies a parsed slash command to the active scene state.
    ///
    /// # Arguments
    ///
    /// - `SlashCommand` - Parsed command action.
    fn execute_command(&mut self, cmd: SlashCommand) {
        match cmd {
            SlashCommand::GamemodeCreative => {
                self.set_mode(GameMode::Creative);
                self.set_hardcore_dead(false);
                self.get_mut_command_bar().show_toast(TOAST_CREATIVE_ZH);
            }
            SlashCommand::GamemodeSurvival => {
                self.set_mode(GameMode::Survival);
                self.set_fly_mode(false);
                self.set_hardcore_dead(false);
                self.get_mut_command_bar().show_toast(TOAST_SURVIVAL_ZH);
            }
            SlashCommand::GamemodeHardcore => {
                self.set_mode(GameMode::Hardcore);
                self.set_fly_mode(false);
                self.set_hardcore_dead(false);
                self.get_mut_command_bar().show_toast(TOAST_HARDCORE_ZH);
            }
            SlashCommand::GamemodeSpectator => {
                self.set_mode(GameMode::Spectator);
                self.set_fly_mode(true);
                self.get_mut_command_bar().show_toast(TOAST_SPECTATOR_ZH);
            }
            SlashCommand::TimeSet(t) => {
                self.set_time_of_day(t);
                let label: &'static str = self.time_label_zh();
                self.get_mut_command_bar()
                    .show_toast(format!("时间已设为 {label}"));
            }
            SlashCommand::WeatherClear => {
                self.set_weather(WeatherKind::Clear);
                self.get_mut_command_bar()
                    .show_toast(TOAST_WEATHER_CLEAR_ZH);
            }
            SlashCommand::WeatherRain => {
                self.set_weather(WeatherKind::Rain);
                self.get_mut_command_bar().show_toast(TOAST_WEATHER_RAIN_ZH);
            }
            SlashCommand::WeatherThunder => {
                self.set_weather(WeatherKind::Thunder);
                self.get_mut_command_bar()
                    .show_toast(TOAST_WEATHER_THUNDER_ZH);
            }
            SlashCommand::Teleport(x, y, z) => {
                self.set_pos([x, y.clamp(2.0, 124.0), z]);
                self.set_vel([0.0; 3]);
                self.get_mut_command_bar()
                    .show_toast(format!("已传送至 ({x:.1}, {y:.1}, {z:.1})"));
            }
            SlashCommand::ToggleFly => {
                let next: bool = !self.get_fly_mode();
                self.set_fly_mode(next);
                let mut vel: [f32; 3] = self.get_vel();
                vel[1] = 0.0;
                self.set_vel(vel);
                self.get_mut_command_bar().show_toast(if next {
                    TOAST_FLY_ON_ZH
                } else {
                    TOAST_FLY_OFF_ZH
                });
            }
            SlashCommand::ShowSeed => {
                let seed: u32 = self.get_world().get_seed();
                self.get_mut_command_bar()
                    .show_toast(format!("世界种子: {seed}"));
            }
            SlashCommand::SetRadius(r) => {
                self.get_mut_world().set_render_radius(r);
                self.persist_settings();
                self.get_mut_command_bar().show_toast(format!(
                    "视距区块半径: {r} ({}x{} 区块)",
                    r * 2 + 1,
                    r * 2 + 1
                ));
            }
            SlashCommand::Give(item, count) => {
                let qty: u16 = u16::from(count).clamp(1, item.max_stack());
                let added: u16 = self.collect_item(item, qty);
                if added == 0 {
                    self.set_selected_slot_item(item, qty);
                }
                self.get_mut_command_bar()
                    .show_toast(format!("已获得 {} x{qty}", item.name_zh()));
            }
            SlashCommand::Heal => {
                self.set_health(20.0);
                self.set_hunger(20.0);
                self.set_saturation(10.0);
                self.set_oxygen(10.0);
                self.set_burn_timer(0.0);
                self.set_starve_timer(0.0);
                self.get_mut_command_bar().show_toast(TOAST_HEALED_ZH);
            }
            SlashCommand::SetSpawn => {
                let p: [f32; 3] = self.get_pos();
                self.set_custom_spawn(Some(p));
                self.get_mut_command_bar().show_toast(format!(
                    "重生点已设为 ({:.1}, {:.1}, {:.1})",
                    p[0], p[1], p[2]
                ));
            }
            SlashCommand::Summon(kind) => {
                let p: [f32; 3] = self.get_pos();
                let d: [f32; 3] = self.look_dir();
                let sp: [f32; 3] = [p[0] + d[0] * 3.5, p[1] + 0.5, p[2] + d[2] * 3.5];
                self.get_mut_mobs().spawn_kind_at(kind, sp);
                self.get_mut_command_bar()
                    .show_toast(format!("已召唤 {}", kind.name_zh()));
            }
            SlashCommand::SaveWorld => {
                self.save_active_world(true);
            }
            SlashCommand::ClearInventory => {
                for slot in self.get_mut_inventory().get_mut_slots().iter_mut() {
                    if let Some(st) = slot
                        && st.get_item().max_stack() > 1
                    {
                        *slot = None;
                    }
                }
                self.get_mut_command_bar().show_toast(TOAST_CLEARED_ZH);
            }
            SlashCommand::KillSelf => {
                self.respawn_player(TOAST_RESPAWN_ZH);
            }
            SlashCommand::TeleportDimension(dim) => {
                self.switch_to_dimension(dim);
            }
            SlashCommand::Message(msg) => {
                self.get_mut_command_bar().show_toast(msg);
            }
        }
        self.get_mut_audio().play(SoundEvent::HotbarClick);
    }

    /// Respawns the player at the custom or world spawn point and resets survival vitals.
    ///
    /// # Arguments
    ///
    /// - `&str` - Localized toast message describing the respawn reason.
    fn respawn_player(&mut self, toast: &str) {
        let sp: [f32; 3] = self
            .get_custom_spawn()
            .unwrap_or_else(|| self.get_world().spawn_position());
        self.set_pos(sp);
        self.set_vel([0.0; 3]);
        self.set_health(20.0);
        self.set_hunger(20.0);
        self.set_saturation(5.0);
        self.set_oxygen(10.0);
        self.set_drown_timer(0.0);
        self.set_burn_timer(0.0);
        self.set_starve_timer(0.0);
        self.get_mut_command_bar().show_toast(toast);
    }

    /// Raycasts for the nearest water or lava block along the player's view ray.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Ray origin in world space.
    /// - `[f32; 3]` - Normalized ray direction.
    /// - `f32` - Maximum reach distance in blocks.
    ///
    /// # Returns
    ///
    /// - `Option<([i32; 3], BlockId)>` - Hit fluid coordinates and block id when found.
    fn raycast_fluid(
        &self,
        eye: [f32; 3],
        dir: [f32; 3],
        max_dist: f32,
    ) -> Option<([i32; 3], BlockId)> {
        let mut t: f32 = 0.4;
        while t <= max_dist {
            let bx: i32 = (eye[0] + dir[0] * t).floor() as i32;
            let by: i32 = (eye[1] + dir[1] * t).floor() as i32;
            let bz: i32 = (eye[2] + dir[2] * t).floor() as i32;
            let b: BlockId = self.get_world().get_block(bx, by, bz);
            if b == BlockId::Water || b == BlockId::Lava {
                return Some(([bx, by, bz], b));
            }
            if b.is_solid() {
                return None;
            }
            t += 0.15;
        }
        None
    }

    /// Applies VFX, audio, loot drops, XP, and toast notifications for a mob hit.
    ///
    /// # Arguments
    ///
    /// - `MobHitResult` - Outcome of the melee or arrow strike.
    /// - `bool` - Whether the strike was a critical hit.
    fn handle_mob_hit_reward(&mut self, hit: MobHitResult, is_crit: bool) {
        let hp: [f32; 3] = hit.get_hit_pos();
        self.get_mut_vfx().spawn_hit_sparks(hp, is_crit);
        let ppos: [f32; 3] = self.get_pos();
        self.get_mut_audio()
            .play_at(SoundEvent::Hurt, hp, ppos, 24.0);
        if hit.get_killed() {
            self.set_mobs_slain(self.get_mobs_slain().saturating_add(1));
            let loot: HotbarItem = hit.get_kind().loot_drop();
            let drop_seed: u32 = self.get_blocks_broken() ^ 0x5A17_3109;
            self.get_mut_ballistics().spawn_block_drop(
                loot,
                [hp[0], hp[1] + 0.35, hp[2]],
                drop_seed,
            );
            if let Some((bonus_item, bonus_cnt)) = hit.bonus_loot() {
                for k in 0..bonus_cnt.min(6) {
                    self.get_mut_ballistics().spawn_block_drop(
                        bonus_item,
                        [hp[0], hp[1] + 0.45, hp[2]],
                        drop_seed.wrapping_add(u32::from(k) * 19 + 7),
                    );
                }
            }
            self.add_xp(hit.get_xp_reward().max(0.22));
            let feed: f32 = hit.get_kind().hunger_reward();
            if self.get_mode().is_survival_like() && feed > 0.0 {
                self.set_hunger((self.get_hunger() + feed).min(20.0));
            }
            if let Some(boss_kind) = hit.boss_defeated() {
                self.get_mut_vfx().spawn_boss_shockwave(hp, [242, 128, 255]);
                self.get_mut_audio().play(SoundEvent::BossRoar);
                match boss_kind {
                    MobKind::EnderDragon => {
                        self.set_dragon_defeated(true);
                        self.get_mut_world().activate_end_exit_portal();
                        self.get_mut_command_bar()
                            .show_toast(TOAST_DRAGON_DEFEATED_ZH);
                    }
                    MobKind::Wither => {
                        self.set_wither_defeated(true);
                        self.get_mut_command_bar()
                            .show_toast(TOAST_WITHER_DEFEATED_ZH);
                    }
                    MobKind::SunSpirit => {
                        self.set_sun_spirit_defeated(true);
                        self.get_mut_command_bar()
                            .show_toast(TOAST_SUN_SPIRIT_DEFEATED_ZH);
                    }
                    _ => {
                        self.get_mut_command_bar().show_toast(format!(
                            "击败了 {} · 掉落 {}",
                            hit.get_kind().name_zh(),
                            loot.name_zh()
                        ));
                    }
                }
            } else {
                self.get_mut_command_bar().show_toast(format!(
                    "击败了 {} · 掉落 {}",
                    hit.get_kind().name_zh(),
                    loot.name_zh()
                ));
            }
            self.check_quests();
        }
    }

    /// Handles right-clicking interactive world stations (Crafting Table, Furnace, Chest, Bed).
    ///
    /// # Arguments
    ///
    /// - `RaycastHit` - Targeted block raycast hit.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the right-click was consumed by an interactive block.
    fn try_interact_station(&mut self, hit: RaycastHit) -> bool {
        let blk: [i32; 3] = hit.get_block();
        match hit.get_block_id() {
            BlockId::CraftingTable => {
                self.get_mut_inventory_ui()
                    .open_container(ContainerScreen::CraftingTable3x3);
                if self.get_mouse_lock().is_locked() {
                    self.get_mut_mouse_lock().unlock();
                }
                self.get_mut_audio().play(SoundEvent::HotbarClick);
                true
            }
            BlockId::Furnace | BlockId::LitFurnace => {
                let _: &mut FurnaceState = self
                    .get_mut_block_entities()
                    .get_or_create_furnace_with_kind(blk, FurnaceKind::Standard);
                self.get_mut_inventory_ui()
                    .open_container(ContainerScreen::Furnace(blk));
                if self.get_mouse_lock().is_locked() {
                    self.get_mut_mouse_lock().unlock();
                }
                self.get_mut_audio().play(SoundEvent::HotbarClick);
                true
            }
            BlockId::BlastFurnace => {
                let _: &mut FurnaceState = self
                    .get_mut_block_entities()
                    .get_or_create_furnace_with_kind(blk, FurnaceKind::BlastFurnace);
                self.get_mut_inventory_ui()
                    .open_container(ContainerScreen::Furnace(blk));
                if self.get_mouse_lock().is_locked() {
                    self.get_mut_mouse_lock().unlock();
                }
                self.get_mut_audio().play(SoundEvent::HotbarClick);
                true
            }
            BlockId::Smoker => {
                let _: &mut FurnaceState = self
                    .get_mut_block_entities()
                    .get_or_create_furnace_with_kind(blk, FurnaceKind::Smoker);
                self.get_mut_inventory_ui()
                    .open_container(ContainerScreen::Furnace(blk));
                if self.get_mouse_lock().is_locked() {
                    self.get_mut_mouse_lock().unlock();
                }
                self.get_mut_audio().play(SoundEvent::HotbarClick);
                true
            }
            BlockId::Chest | BlockId::EnderChest | BlockId::ShulkerBox => {
                let _: &mut ChestState = self.get_mut_block_entities().get_or_create_chest(blk);
                self.get_mut_inventory_ui()
                    .open_container(ContainerScreen::Chest(blk));
                if self.get_mouse_lock().is_locked() {
                    self.get_mut_mouse_lock().unlock();
                }
                self.get_mut_audio().play(SoundEvent::HotbarClick);
                true
            }
            BlockId::BrewingStand => {
                let _: &mut BrewingStandState = self
                    .get_mut_block_entities()
                    .get_or_create_brewing_stand(blk);
                self.get_mut_inventory_ui()
                    .open_container(ContainerScreen::BrewingStand(blk));
                if self.get_mouse_lock().is_locked() {
                    self.get_mut_mouse_lock().unlock();
                }
                self.get_mut_audio().play(SoundEvent::HotbarClick);
                true
            }
            BlockId::EnchantingTable => {
                let shelves: u8 = self.get_world().count_nearby_bookshelves(blk);
                let table: &mut EnchantingState = self
                    .get_mut_block_entities()
                    .get_or_create_enchanting_table(blk);
                table.set_bookshelf_count(shelves);
                self.get_mut_inventory_ui()
                    .open_container(ContainerScreen::EnchantingTable(blk));
                if self.get_mouse_lock().is_locked() {
                    self.get_mut_mouse_lock().unlock();
                }
                self.get_mut_audio().play(SoundEvent::EnchantChime);
                true
            }
            BlockId::Anvil => {
                let _: &mut AnvilState = self.get_mut_block_entities().get_or_create_anvil(blk);
                self.get_mut_inventory_ui()
                    .open_container(ContainerScreen::Anvil(blk));
                if self.get_mouse_lock().is_locked() {
                    self.get_mut_mouse_lock().unlock();
                }
                self.get_mut_audio().play(SoundEvent::AnvilClang);
                true
            }
            BlockId::SmithingTable => {
                let _: &mut SmithingState = self
                    .get_mut_block_entities()
                    .get_or_create_smithing_table(blk);
                self.get_mut_inventory_ui()
                    .open_container(ContainerScreen::SmithingTable(blk));
                if self.get_mouse_lock().is_locked() {
                    self.get_mut_mouse_lock().unlock();
                }
                self.get_mut_audio().play(SoundEvent::AnvilClang);
                true
            }
            BlockId::Stonecutter => {
                let _: &mut Option<ItemStack> =
                    self.get_mut_block_entities().get_or_create_stonecutter(blk);
                self.get_mut_inventory_ui()
                    .open_container(ContainerScreen::Stonecutter(blk));
                if self.get_mouse_lock().is_locked() {
                    self.get_mut_mouse_lock().unlock();
                }
                self.get_mut_audio().play(SoundEvent::HotbarClick);
                true
            }
            BlockId::EndPortalFrame => {
                if self.held_item_or_hand() == HotbarItem::EyeOfEnder
                    && self.get_mut_world().try_activate_end_portal(blk)
                {
                    self.consume_selected_one();
                    let mut lit_portal: bool = false;
                    for dz in -3..=3_i32 {
                        for dx in -3..=3_i32 {
                            if self.get_world().get_block(blk[0] + dx, blk[1], blk[2] + dz)
                                == BlockId::EndPortal
                            {
                                lit_portal = true;
                            }
                        }
                    }
                    let c3: [f32; 3] = [
                        blk[0] as f32 + 0.5,
                        blk[1] as f32 + 1.0,
                        blk[2] as f32 + 0.5,
                    ];
                    if lit_portal {
                        self.get_mut_vfx()
                            .spawn_portal_vortex(c3, BlockId::EndPortal);
                        self.get_mut_audio().play(SoundEvent::PortalWhoosh);
                        self.get_mut_command_bar()
                            .show_toast(TOAST_END_PORTAL_LIT_ZH);
                    } else {
                        self.get_mut_audio().play(SoundEvent::EnchantChime);
                        self.get_mut_command_bar()
                            .show_toast(TOAST_END_EYE_PLACED_ZH);
                    }
                    return true;
                }
                false
            }
            BlockId::Bed => {
                self.set_custom_spawn(Some([
                    blk[0] as f32 + 0.5,
                    blk[1] as f32 + 1.0,
                    blk[2] as f32 + 0.5,
                ]));
                let tod: f32 = self.get_time_of_day();
                let is_night: bool = !(0.10..0.48).contains(&tod);
                if is_night || self.get_weather() != WeatherKind::Clear {
                    self.set_time_of_day(0.185);
                    self.set_weather(WeatherKind::Clear);
                    self.set_health(20.0);
                    self.get_mut_command_bar().show_toast(TOAST_BED_SLEEP_ZH);
                } else {
                    self.get_mut_command_bar().show_toast(TOAST_BED_SPAWN_ZH);
                }
                self.save_active_world(false);
                self.get_mut_audio().play(SoundEvent::AmbientNote);
                true
            }
            _ => false,
        }
    }

    /// Processes primary melee/mining and secondary placement/station/tool interactions.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    /// - `bool` - Whether primary attack/mine input is held down.
    /// - `bool` - Whether primary attack/mine input was pressed this frame.
    /// - `bool` - Whether secondary use/place/bow-draw input is held down.
    /// - `bool` - Whether secondary use/place input was pressed this frame.
    fn handle_block_interaction(
        &mut self,
        dt: f32,
        primary_down: bool,
        primary_just: bool,
        secondary_down: bool,
        secondary_just: bool,
    ) {
        let eye: [f32; 3] = self.eye_position();
        let dir: [f32; 3] = self.look_dir();
        let hit_opt: Option<RaycastHit> = self.get_world().raycast_target(eye, dir, REACH_DISTANCE);
        self.set_target_hit(hit_opt);
        if self.get_place_cooldown() > 0.0 {
            self.set_place_cooldown((self.get_place_cooldown() - dt).max(0.0));
        }
        if !self.get_mode().can_edit_blocks() {
            self.set_mining_block(None);
            self.set_mining_progress(0.0);
            return;
        }
        let held_tool: HotbarItem = self.held_item_or_hand();
        let held_stack_opt: Option<ItemStack> = self.selected_stack();
        if primary_just {
            let base_dmg: f32 = held_stack_opt.map_or_else(
                || held_tool.melee_damage(),
                |s: ItemStack| s.effective_melee_damage(),
            );
            let dmg: f32 = base_dmg + self.get_status_effects().melee_damage_bonus();
            let is_crit: bool = !self.get_on_ground() && self.get_vel()[1] < -0.5;
            let final_dmg: f32 = if is_crit { dmg * 1.5 } else { dmg };
            if let Some(hit) = self.get_mut_mobs().try_melee_hit(eye, dir, 5.2, final_dmg) {
                self.set_swing_t(1.0);
                self.set_camera_punch(0.075);
                if self.get_mode().is_survival_like()
                    && self.get_mut_inventory().damage_selected_tool()
                {
                    self.get_mut_command_bar().show_toast(TOAST_TOOL_BROKE_ZH);
                }
                self.handle_mob_hit_reward(hit, is_crit);
                self.set_place_cooldown(0.20);
                return;
            }
        }
        if primary_down {
            if let Some(hit) = self.get_target_hit() {
                if hit.get_block_id().is_breakable() {
                    if !self.get_mode().is_survival_like() {
                        if primary_just || self.get_place_cooldown() <= 0.0 {
                            self.break_block(hit.get_block(), hit.get_block_id());
                            self.set_place_cooldown(0.16);
                        }
                    } else {
                        if self.get_mining_block() != Some(hit.get_block()) {
                            self.set_mining_block(Some(hit.get_block()));
                            self.set_mining_progress(0.0);
                        }
                        let eff_mult: f32 = held_stack_opt
                            .map_or(1.0, |s: ItemStack| s.effective_mining_speed_mult());
                        let duration: f32 =
                            (hit.get_block_id().mining_time_secs(held_tool) / eff_mult).max(0.06);
                        let prog: f32 = self.get_mining_progress() + dt / duration;
                        self.set_mining_progress(prog);
                        if self.get_swing_t() <= 0.01 {
                            self.set_swing_t(1.0);
                        }
                        let chip_t: f32 = self.get_mining_chip_timer() - dt;
                        if chip_t <= 0.0 {
                            self.set_mining_chip_timer(0.09);
                            self.get_mut_vfx().spawn_mining_chip(
                                hit.get_block(),
                                hit.get_normal(),
                                hit.get_block_id(),
                            );
                        } else {
                            self.set_mining_chip_timer(chip_t);
                        }
                        if prog >= 1.0 {
                            self.break_block(hit.get_block(), hit.get_block_id());
                            self.set_mining_block(None);
                            self.set_mining_progress(0.0);
                        }
                    }
                }
            } else {
                self.set_mining_block(None);
                self.set_mining_progress(0.0);
            }
        } else {
            self.set_mining_block(None);
            self.set_mining_progress(0.0);
        }
        let selected_opt: Option<ItemStack> = self.selected_stack();
        let is_bow: bool = selected_opt.is_some_and(|s: ItemStack| s.get_item() == HotbarItem::Bow);
        if is_bow {
            if secondary_down {
                self.set_bow_drawing(true);
                let next_charge: f32 = (self.get_bow_charge() + dt * BOW_CHARGE_RATE).min(1.0);
                self.set_bow_charge(next_charge);
            } else if self.get_bow_drawing() {
                let charge: f32 = self.get_bow_charge();
                self.set_bow_drawing(false);
                self.set_bow_charge(0.0);
                if charge >= 0.08 {
                    let has_arrow: bool = !self.get_mode().is_survival_like()
                        || self.get_mut_inventory().consume_item(HotbarItem::Arrow, 1);
                    if !has_arrow {
                        self.get_mut_command_bar().show_toast(TOAST_NO_ARROWS_ZH);
                    } else {
                        let speed: f32 = 16.0 + 36.0 * charge;
                        let dmg: f32 = 3.0 + 9.0 * charge;
                        let is_crit: bool = charge >= 0.85;
                        self.get_mut_ballistics()
                            .spawn_charged_arrow(eye, dir, speed, true, dmg, is_crit);
                        if self.get_mode().is_survival_like()
                            && self.get_mut_inventory().damage_selected_tool()
                        {
                            self.get_mut_command_bar().show_toast(TOAST_TOOL_BROKE_ZH);
                        }
                        self.set_swing_t(1.0);
                        self.set_camera_punch(0.025 + charge * 0.045);
                        self.get_mut_audio().play(SoundEvent::WindCharge);
                        self.set_place_cooldown(0.18);
                    }
                }
            }
        } else if self.get_bow_drawing() || self.get_bow_charge() > 0.0 {
            self.set_bow_drawing(false);
            self.set_bow_charge(0.0);
        }
        if secondary_just && self.get_place_cooldown() <= 0.0 {
            if !self.get_sneaking()
                && let Some(hit) = self.get_target_hit()
                && hit.get_block_id().is_interactive()
                && self.try_interact_station(hit)
            {
                self.set_place_cooldown(0.22);
                return;
            }
            let ppos: [f32; 3] = self.get_pos();
            if !self.get_sneaking() && self.get_mobs().find_nearest_villager(ppos, 4.2) {
                self.get_mut_inventory_ui()
                    .open_container(ContainerScreen::VillagerTrade);
                if self.get_mouse_lock().is_locked() {
                    self.get_mut_mouse_lock().unlock();
                }
                self.get_mut_audio().play(SoundEvent::HotbarClick);
                self.set_place_cooldown(0.25);
                return;
            }
            if selected_opt.is_some_and(|s: ItemStack| s.get_item() == HotbarItem::Bone)
                && self.get_mut_mobs().try_tame_nearest_wolf(ppos, 4.5)
            {
                self.consume_selected_one();
                self.get_mut_audio().play(SoundEvent::LevelUp);
                self.get_mut_command_bar().show_toast(TOAST_WOLF_TAMED_ZH);
                self.set_place_cooldown(0.28);
                return;
            }
            if !self.get_sneaking()
                && selected_opt
                    .is_none_or(|s: ItemStack| !matches!(s.get_item(), HotbarItem::Block(_)))
                && self.get_mut_mobs().try_mount_nearest_horse(ppos, 3.8)
            {
                self.get_mut_status_effects()
                    .apply(PotionEffectKind::Swiftness, 20.0, 2);
                self.get_mut_audio().play(SoundEvent::HotbarClick);
                self.get_mut_command_bar().show_toast(TOAST_HORSE_BOOST_ZH);
                self.set_place_cooldown(0.35);
                return;
            }
            let Some(sel_stack) = selected_opt else {
                return;
            };
            let sel_item: HotbarItem = sel_stack.get_item();
            if sel_item != HotbarItem::Bow {
                self.set_swing_t(1.0);
            }
            if sel_item.is_potion() {
                if sel_item == HotbarItem::SplashPotionHarming {
                    let splash_origin: [f32; 3] = [
                        eye[0] + dir[0] * 3.0,
                        eye[1] + dir[1] * 3.0,
                        eye[2] + dir[2] * 3.0,
                    ];
                    if let Some(hit) = self.get_mut_mobs().try_melee_hit(eye, dir, 7.5, 10.0) {
                        self.handle_mob_hit_reward(hit, false);
                    }
                    self.get_mut_vfx()
                        .spawn_boss_shockwave(splash_origin, [142, 34, 96]);
                    self.consume_selected_one();
                } else {
                    let heal_hp: f32 = self.get_mut_status_effects().apply_potion_item(sel_item);
                    if heal_hp > 0.0 {
                        self.set_health((self.get_health() + heal_hp).min(20.0));
                    }
                    self.consume_selected_one();
                    let _: u16 = self.collect_item(HotbarItem::GlassBottle, 1);
                }
                self.get_mut_audio().play(SoundEvent::EnchantChime);
                self.get_mut_command_bar().show_toast(TOAST_POTION_DRUNK_ZH);
                self.set_place_cooldown(0.30);
                return;
            }
            if let Some(armor_slot) = sel_item.armor_slot() {
                let a_idx: usize = match armor_slot {
                    ArmorSlot::Helmet => 0,
                    ArmorSlot::Chestplate => 1,
                    ArmorSlot::Leggings => 2,
                    ArmorSlot::Boots => 3,
                };
                let h_idx: usize = self.get_inventory().get_selected_hotbar() % HOTBAR_SLOTS;
                let prev_armor: Option<ItemStack> = self.get_inventory().get_armor()[a_idx];
                self.get_mut_inventory().get_mut_armor()[a_idx] = Some(sel_stack);
                self.get_mut_inventory().get_mut_slots()[h_idx] = prev_armor;
                self.get_mut_audio().play(SoundEvent::HotbarClick);
                self.set_place_cooldown(0.20);
                return;
            }
            if let Some((feed, heal)) = sel_item.food_stats() {
                self.consume_selected_one();
                let next_hunger: f32 = (self.get_hunger() + feed).min(20.0);
                self.set_hunger(next_hunger);
                let next_sat: f32 =
                    (self.get_saturation() + sel_item.food_saturation()).min(next_hunger);
                self.set_saturation(next_sat);
                self.set_health((self.get_health() + heal).min(20.0));
                if sel_item == HotbarItem::GoldenApple {
                    self.get_mut_status_effects()
                        .apply(PotionEffectKind::Regeneration, 12.0, 2);
                    self.get_mut_status_effects()
                        .apply(PotionEffectKind::Resistance, 30.0, 1);
                } else if sel_item == HotbarItem::EnchantedGoldenApple {
                    self.get_mut_status_effects()
                        .apply(PotionEffectKind::Regeneration, 30.0, 2);
                    self.get_mut_status_effects()
                        .apply(PotionEffectKind::FireResistance, 180.0, 1);
                    self.get_mut_status_effects()
                        .apply(PotionEffectKind::Resistance, 120.0, 2);
                } else if sel_item == HotbarItem::ChorusFruit {
                    let tp: [f32; 3] = [
                        self.get_pos()[0] + dir[0] * 6.0,
                        self.get_pos()[1] + 1.0,
                        self.get_pos()[2] + dir[2] * 6.0,
                    ];
                    if !collides_aabb(tp[0], tp[1], tp[2], self.get_world()) {
                        self.set_pos(tp);
                        self.get_mut_vfx()
                            .spawn_portal_vortex(tp, BlockId::EndPortal);
                    }
                }
                self.get_mut_command_bar().show_toast(format!(
                    "食用了 {} (饥饿+{:.0} 生命+{:.0})",
                    sel_item.name_zh(),
                    feed,
                    heal
                ));
                self.get_mut_audio().play(SoundEvent::HotbarClick);
                self.set_place_cooldown(0.30);
                return;
            }
            match sel_item {
                HotbarItem::Crossbow | HotbarItem::Trident => {
                    let is_trident: bool = sel_item == HotbarItem::Trident;
                    let has_ammo: bool = is_trident
                        || !self.get_mode().is_survival_like()
                        || self.get_mut_inventory().consume_item(HotbarItem::Arrow, 1);
                    if !has_ammo {
                        self.get_mut_command_bar().show_toast(TOAST_NO_ARROWS_ZH);
                    } else {
                        let dmg: f32 = if is_trident { 13.0 } else { 11.0 };
                        self.get_mut_ballistics()
                            .spawn_charged_arrow(eye, dir, 48.0, true, dmg, true);
                        if self.get_mode().is_survival_like()
                            && self.get_mut_inventory().damage_selected_tool()
                        {
                            self.get_mut_command_bar().show_toast(TOAST_TOOL_BROKE_ZH);
                        }
                        self.set_camera_punch(0.055);
                        self.get_mut_audio().play(SoundEvent::WindCharge);
                        self.set_place_cooldown(0.32);
                    }
                }
                HotbarItem::EnderPearl => {
                    let tp_dist: f32 = self
                        .get_world()
                        .raycast_target(eye, dir, 18.0)
                        .map_or(14.0, |h: RaycastHit| (h.get_dist() - 1.2).max(1.5));
                    let dst: [f32; 3] = [
                        eye[0] + dir[0] * tp_dist,
                        (eye[1] + dir[1] * tp_dist).max(4.0),
                        eye[2] + dir[2] * tp_dist,
                    ];
                    if !collides_aabb(dst[0], dst[1], dst[2], self.get_world()) {
                        self.set_pos(dst);
                        self.set_vel([0.0; 3]);
                        self.consume_selected_one();
                        self.get_mut_vfx()
                            .spawn_portal_vortex(dst, BlockId::EndPortal);
                        self.get_mut_audio().play(SoundEvent::PortalWhoosh);
                        self.set_place_cooldown(0.35);
                    }
                }
                HotbarItem::FlintAndSteel | HotbarItem::FireCharge => {
                    if let Some(hit) = self.get_target_hit() {
                        let blk: [i32; 3] = hit.get_block();
                        if hit.get_block_id() == BlockId::Tnt {
                            if self.get_mut_world().ignite_tnt(blk[0], blk[1], blk[2]) {
                                self.get_mut_audio().play(SoundEvent::WindCharge);
                                self.set_place_cooldown(0.22);
                            }
                        } else {
                            let nrm: [i32; 3] = hit.get_normal();
                            let target: [i32; 3] =
                                [blk[0] + nrm[0], blk[1] + nrm[1], blk[2] + nrm[2]];
                            if self.get_mut_world().try_ignite_nether_portal(target) {
                                let c3: [f32; 3] = [
                                    target[0] as f32 + 0.5,
                                    target[1] as f32 + 1.0,
                                    target[2] as f32 + 0.5,
                                ];
                                self.get_mut_vfx()
                                    .spawn_portal_vortex(c3, BlockId::NetherPortal);
                                self.get_mut_audio().play(SoundEvent::PortalWhoosh);
                                self.get_mut_command_bar()
                                    .show_toast(TOAST_NETHER_PORTAL_LIT_ZH);
                                if sel_item == HotbarItem::FireCharge {
                                    self.consume_selected_one();
                                }
                                self.set_place_cooldown(0.35);
                            }
                        }
                    }
                }
                HotbarItem::WindCharge => {
                    self.get_mut_ballistics().spawn_wind_charge(eye, dir);
                    self.consume_selected_one();
                    self.set_camera_punch(0.06);
                    self.get_mut_audio().play(SoundEvent::WindCharge);
                    self.set_place_cooldown(0.28);
                }
                HotbarItem::Block(block_to_place) => {
                    if let Some(hit) = self.get_target_hit() {
                        let blk: [i32; 3] = hit.get_block();
                        if hit.get_block_id() == BlockId::Tnt {
                            if self.get_mut_world().ignite_tnt(blk[0], blk[1], blk[2]) {
                                self.get_mut_audio().play(SoundEvent::WindCharge);
                                self.set_place_cooldown(0.22);
                            }
                        } else {
                            let nrm: [i32; 3] = hit.get_normal();
                            let px: i32 = blk[0] + nrm[0];
                            let py: i32 = blk[1] + nrm[1];
                            let pz: i32 = blk[2] + nrm[2];
                            let allow_overlap: bool = !block_to_place.is_solid()
                                || !block_intersects_player(px, py, pz, self.get_pos());
                            if allow_overlap
                                && self.get_mut_world().set_block(px, py, pz, block_to_place)
                            {
                                self.consume_selected_one();
                                if block_to_place == BlockId::Chest {
                                    let _: &mut ChestState = self
                                        .get_mut_block_entities()
                                        .get_or_create_chest([px, py, pz]);
                                } else if block_to_place == BlockId::Furnace {
                                    let _: &mut FurnaceState = self
                                        .get_mut_block_entities()
                                        .get_or_create_furnace([px, py, pz]);
                                }
                                self.set_blocks_placed(self.get_blocks_placed().saturating_add(1));
                                self.check_quests();
                                self.set_camera_punch(0.03);
                                self.get_mut_audio()
                                    .play(SoundEvent::Place(block_to_place.sound_material()));
                                let mut sim: FluidSimulator = take(self.get_mut_fluid_sim());
                                sim.notify_around(self.get_world(), px, py, pz);
                                self.set_fluid_sim(sim);
                                if block_to_place.is_gravity() {
                                    let mut wp: WorldPhysics = take(self.get_mut_world_physics());
                                    wp.check_gravity_column(self.get_mut_world(), px, py, pz);
                                    self.set_world_physics(wp);
                                }
                                self.set_place_cooldown(0.16);
                            }
                        }
                    }
                }
                HotbarItem::EmptyBucket => {
                    if let Some((fpos, fblock)) = self.raycast_fluid(eye, dir, REACH_DISTANCE)
                        && self
                            .get_mut_world()
                            .set_block(fpos[0], fpos[1], fpos[2], BlockId::Air)
                    {
                        let mut sim: FluidSimulator = take(self.get_mut_fluid_sim());
                        sim.notify_around(self.get_world(), fpos[0], fpos[1], fpos[2]);
                        self.set_fluid_sim(sim);
                        let filled: HotbarItem = if fblock == BlockId::Water {
                            HotbarItem::WaterBucket
                        } else {
                            HotbarItem::LavaBucket
                        };
                        self.set_selected_slot_item(filled, 1);
                        self.get_mut_audio().play(SoundEvent::Splash);
                        self.set_place_cooldown(0.25);
                    }
                }
                HotbarItem::WaterBucket | HotbarItem::LavaBucket => {
                    let fluid: BlockId = if sel_item == HotbarItem::WaterBucket {
                        BlockId::Water
                    } else {
                        BlockId::Lava
                    };
                    if let Some(hit) = self.get_target_hit() {
                        let blk: [i32; 3] = hit.get_block();
                        let nrm: [i32; 3] = hit.get_normal();
                        let px: i32 = blk[0] + nrm[0];
                        let py: i32 = blk[1] + nrm[1];
                        let pz: i32 = blk[2] + nrm[2];
                        if sel_item == HotbarItem::WaterBucket
                            && self.get_mut_world().try_ignite_heaven_portal([px, py, pz])
                        {
                            let c3: [f32; 3] = [px as f32 + 0.5, py as f32 + 1.0, pz as f32 + 0.5];
                            self.get_mut_vfx()
                                .spawn_portal_vortex(c3, BlockId::HeavenPortal);
                            self.get_mut_audio().play(SoundEvent::PortalWhoosh);
                            self.get_mut_command_bar()
                                .show_toast(TOAST_HEAVEN_PORTAL_LIT_ZH);
                            if self.get_mode().is_survival_like() {
                                self.set_selected_slot_item(HotbarItem::EmptyBucket, 1);
                            }
                            self.set_place_cooldown(0.35);
                        } else if self.get_mut_world().set_block(px, py, pz, fluid) {
                            let mut sim: FluidSimulator = take(self.get_mut_fluid_sim());
                            sim.notify_around(self.get_world(), px, py, pz);
                            self.set_fluid_sim(sim);
                            if self.get_mode().is_survival_like() {
                                self.set_selected_slot_item(HotbarItem::EmptyBucket, 1);
                            }
                            self.get_mut_audio().play(SoundEvent::Splash);
                            self.set_place_cooldown(0.25);
                        }
                    }
                }
                _ => {
                    if let Some(hit) = self.get_target_hit() {
                        let blk: [i32; 3] = hit.get_block();
                        if hit.get_block_id() == BlockId::Tnt
                            && self.get_mut_world().ignite_tnt(blk[0], blk[1], blk[2])
                        {
                            self.get_mut_audio().play(SoundEvent::WindCharge);
                            self.set_place_cooldown(0.22);
                        }
                    }
                }
            }
        }
    }

    /// Breaks a block at world coordinates and spawns 3D dropped items, container contents, debris, and physics updates.
    ///
    /// # Arguments
    ///
    /// - `[i32; 3]` - World coordinates of the block to remove.
    /// - `BlockId` - Block type being broken.
    fn break_block(&mut self, pos: [i32; 3], block: BlockId) {
        if self
            .get_mut_world()
            .set_block(pos[0], pos[1], pos[2], BlockId::Air)
        {
            self.set_blocks_broken(self.get_blocks_broken().saturating_add(1));
            self.set_swing_t(1.0);
            self.set_camera_punch(0.055);
            self.get_mut_vfx().spawn_block_break(pos, block);
            let seed: u32 = (pos[0] as u32).wrapping_mul(73856093)
                ^ (pos[1] as u32).wrapping_mul(19349663)
                ^ (pos[2] as u32).wrapping_mul(83492791)
                ^ self.get_blocks_broken();
            let drop_center: [f32; 3] = [
                pos[0] as f32 + 0.5,
                pos[1] as f32 + 0.5,
                pos[2] as f32 + 0.5,
            ];
            let held: HotbarItem = self.held_item_or_hand();
            let can_harvest: bool =
                !self.get_mode().is_survival_like() || block.can_harvest_with(held);
            if block == BlockId::EndCrystal {
                self.get_mut_vfx()
                    .spawn_boss_shockwave(drop_center, [242, 92, 255]);
                let p_listen: [f32; 3] = self.get_pos();
                self.get_mut_audio()
                    .play_at(SoundEvent::Explosion, drop_center, p_listen, 72.0);
                self.get_mut_mobs()
                    .damage_ender_dragon_crystal_shock(drop_center);
                self.get_mut_command_bar()
                    .show_toast(TOAST_CRYSTAL_SHATTERED_ZH);
            } else if can_harvest && let Some(drop_item) = block.drop_item_with_seed(seed) {
                let extra_drops: u16 = self
                    .selected_stack()
                    .map_or(0, |st: ItemStack| st.fortune_extra_rolls(seed));
                for k in 0..=extra_drops.min(3) {
                    self.get_mut_ballistics().spawn_block_drop(
                        drop_item,
                        drop_center,
                        seed.wrapping_add(u32::from(k) * 29),
                    );
                }
            }
            if matches!(
                block,
                BlockId::Chest
                    | BlockId::Furnace
                    | BlockId::LitFurnace
                    | BlockId::BlastFurnace
                    | BlockId::Smoker
                    | BlockId::BrewingStand
                    | BlockId::EnchantingTable
                    | BlockId::Anvil
                    | BlockId::SmithingTable
                    | BlockId::Stonecutter
            ) {
                let stored: Vec<ItemStack> = self.get_mut_block_entities().remove_at(pos);
                for (i, st) in stored.into_iter().enumerate() {
                    for k in 0..st.get_count().min(8) {
                        self.get_mut_ballistics().spawn_block_drop(
                            st.get_item(),
                            drop_center,
                            seed.wrapping_add((i as u32) * 31 + u32::from(k)),
                        );
                    }
                }
            }
            if self.get_mode().is_survival_like() && self.get_mut_inventory().damage_selected_tool()
            {
                self.get_mut_command_bar().show_toast(TOAST_TOOL_BROKE_ZH);
            }
            let is_treasure: bool = matches!(
                block,
                BlockId::DiamondOre | BlockId::GoldOre | BlockId::Amethyst | BlockId::LapisOre
            );
            if is_treasure && can_harvest {
                self.set_treasures_found(self.get_treasures_found().saturating_add(1));
                self.add_xp(0.35);
                self.get_mut_command_bar()
                    .show_toast(format!("发现稀有矿脉 {} · 获得大量经验", block.name_zh()));
            }
            self.get_mut_audio()
                .play(SoundEvent::Break(block.sound_material()));
            let mut sim: FluidSimulator = take(self.get_mut_fluid_sim());
            sim.notify_around(self.get_world(), pos[0], pos[1], pos[2]);
            self.set_fluid_sim(sim);
            let mut wp: WorldPhysics = take(self.get_mut_world_physics());
            wp.check_gravity_column(self.get_mut_world(), pos[0], pos[1] + 1, pos[2]);
            self.set_world_physics(wp);
            if self.get_mode().is_survival_like() {
                self.add_xp(0.06);
            }
            self.check_quests();
        }
    }

    /// Draws the crosshair, compass strip, minimap, status panel, hotbar, armor/survival vitals, and F3 overlay.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active frame render context.
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    fn draw_hud(&self, ctx: &mut GameRenderContext<'_>, vp_w: f32, vp_h: f32) {
        let touch_active: bool = resolve_touch_active(self.get_touch_mode(), vp_w, vp_h);
        let locked: bool = self.get_mouse_lock().is_locked() || touch_active;
        let hud_body: Color = Color::rgba(36, 40, 46, 206);
        let hud_hl: Color = Color::rgba(104, 112, 122, 184);
        let hud_sh: Color = Color::rgba(20, 22, 26, 224);
        let hud_out: Color = Color::rgba(14, 16, 18, 244);
        let cx: f32 = vp_w * 0.5;
        let cy: f32 = vp_h * 0.5;
        let cross_color: Color = if locked {
            Color::rgba(255, 255, 255, 240)
        } else {
            Color::rgba(255, 255, 255, 115)
        };
        let shadow_color: Color = Color::rgba(0, 0, 0, 150);
        ctx.fill_rect(Rect::new(cx - 9.0, cy - 1.5, 18.0, 3.0), shadow_color);
        ctx.fill_rect(Rect::new(cx - 1.5, cy - 9.0, 3.0, 18.0), shadow_color);
        ctx.fill_rect(Rect::new(cx - 8.0, cy - 1.0, 16.0, 2.0), cross_color);
        ctx.fill_rect(Rect::new(cx - 1.0, cy - 8.0, 2.0, 16.0), cross_color);
        let charge: f32 = self.get_bow_charge();
        if charge > 0.02 {
            let gw: f32 = 64.0;
            let gh: f32 = 7.0;
            let gx: f32 = cx - gw * 0.5;
            let gy: f32 = cy + 18.0;
            ctx.fill_rect(Rect::new(gx, gy, gw, gh), Color::rgba(16, 18, 22, 224));
            let fill_col: Color = if charge >= 0.85 {
                Color::rgba(255, 224, 96, 255)
            } else {
                Color::rgba(104, 232, 118, 245)
            };
            ctx.fill_rect(
                Rect::new(
                    gx + 1.5,
                    gy + 1.5,
                    (gw - 3.0) * charge.clamp(0.0, 1.0),
                    gh - 3.0,
                ),
                fill_col,
            );
            ctx.stroke_rect(Rect::new(gx, gy, gw, gh), 1.0, hud_out);
        }
        if self.get_hurt_flash() > 0.02 {
            let a: u8 = (self.get_hurt_flash() * 92.0).clamp(0.0, 92.0) as u8;
            ctx.stroke_rect(
                Rect::new(0.0, 0.0, vp_w, vp_h),
                12.0,
                Color::rgba(220, 32, 32, a),
            );
        }
        if self.get_burn_timer() > 0.05 {
            let pulse: f32 = 0.65 + 0.35 * (self.get_anim_time() * 12.0).sin().abs();
            let a: u8 = (pulse * 110.0).clamp(0.0, 120.0) as u8;
            ctx.stroke_rect(
                Rect::new(0.0, 0.0, vp_w, vp_h),
                14.0,
                Color::rgba(255, 118, 22, a),
            );
        }
        let fly_tag: &str = if self.get_fly_mode() {
            TAG_FLY_ZH
        } else if self.get_is_sprinting() {
            TAG_SPRINT_ZH
        } else {
            ""
        };
        let pos: [f32; 3] = self.get_pos();
        let bx: i32 = pos[0].floor() as i32;
        let by: i32 = (pos[1] + 1.0).floor() as i32;
        let bz: i32 = pos[2].floor() as i32;
        let biome: BiomeId = self.get_world().biome_at(bx, bz);
        let safe_top: f32 = if cfg!(target_os = "macos") && !touch_active {
            self.get_safe_top().max(26.0)
        } else {
            self.get_safe_top()
        };
        let safe_bottom: f32 = self.get_safe_bottom();
        let compact_hud: bool = touch_active || vp_w < 820.0;
        let status_rect: Rect = if compact_hud {
            let line: String = format!(
                "{:.0} FPS | {}{} | {} | {:.0},{:.0},{:.0}",
                self.get_fps(),
                self.get_mode().name_zh(),
                fly_tag,
                biome.name_zh(),
                pos[0],
                pos[1],
                pos[2]
            );
            let fs: f32 = if vp_w < 430.0 { 10.5 } else { 11.5 };
            let pad_x: f32 = if vp_w < 430.0 { 7.0 } else { 10.0 };
            let ph: f32 = 28.0;
            let max_w: f32 = if touch_active {
                let tlay: TouchHudLayout =
                    compute_touch_hud_layout(vp_w, vp_h, safe_top, safe_bottom);
                (tlay.get_page_btn().get_x() - 18.0).max(120.0)
            } else {
                (vp_w - 28.0).max(120.0)
            };
            let pw: f32 = (estimate_scene_text_width(&line, fs) + pad_x * 2.0).min(max_w);
            let sy: f32 = safe_top + 10.0;
            let r: Rect = Rect::new(10.0, sy, pw, ph);
            draw_voxel_panel(ctx, r, hud_body, hud_hl, hud_sh, hud_out);
            ctx.draw_text(
                Point::new(10.0 + pad_x, sy + (ph - fs * 1.25) * 0.5),
                line,
                fs,
                Color::rgba(242, 248, 244, 245),
            );
            r
        } else {
            let line1: String = format!(
                "{} [{}] | {:.0} FPS | {}{} | {} | {} | {}",
                self.get_active_world().get_name(),
                self.get_world().active_dimension().name_zh(),
                self.get_fps(),
                self.get_mode().name_zh(),
                fly_tag,
                self.time_label_zh(),
                self.get_weather().name_zh(),
                self.get_shader_preset().name_zh()
            );
            let line2: String = format!(
                "X:{:.1} Y:{:.1} Z:{:.1} | {} | {} | 生物:{} | 区块:{}/{} | E背包 P存档",
                pos[0],
                pos[1],
                pos[2],
                self.facing_label_zh(),
                biome.name_zh(),
                self.get_mobs().count(),
                self.get_last_render_stats().get_visible_chunks(),
                self.get_world().loaded_chunk_count()
            );
            let f1: f32 = 12.5;
            let f2: f32 = 11.5;
            let pad_x: f32 = 12.0;
            let pad_y: f32 = 8.0;
            let panel_w: f32 = estimate_scene_text_width(&line1, f1)
                .max(estimate_scene_text_width(&line2, f2))
                + pad_x * 2.0;
            let panel_h: f32 = pad_y * 2.0 + f1 * 1.25 + 5.0 + f2 * 1.25;
            let sy: f32 = safe_top + 14.0;
            let r: Rect = Rect::new(14.0, sy, panel_w.min(vp_w * 0.44), panel_h);
            draw_voxel_panel(ctx, r, hud_body, hud_hl, hud_sh, hud_out);
            ctx.draw_text(
                Point::new(14.0 + pad_x, sy + pad_y),
                line1,
                f1,
                Color::rgba(246, 250, 246, 248),
            );
            ctx.draw_text(
                Point::new(14.0 + pad_x, sy + pad_y + f1 * 1.25 + 5.0),
                line2,
                f2,
                Color::rgba(202, 214, 208, 240),
            );
            r
        };
        let mobile_bounds: Option<MobileHudRects> = if touch_active {
            let tlay: TouchHudLayout = compute_touch_hud_layout(vp_w, vp_h, safe_top, safe_bottom);
            let mhud: MobileHudRects =
                compute_mobile_hud_rects(vp_w, vp_h, safe_top, status_rect, tlay);
            if self.get_minimap_enabled() {
                draw_compass_strip_in_rect(ctx, mhud.get_compass_rect(), self.get_yaw());
                draw_minimap_in_rect(
                    ctx,
                    mhud.get_minimap_rect(),
                    mhud.get_minimap_cells(),
                    self.get_world(),
                    pos,
                    self.get_yaw(),
                );
            }
            let (quest_label, all_done): (String, bool) = self.current_quest_label();
            let qf: f32 = 10.0;
            let q_bounds: Rect = mhud.get_quest_rect();
            let qw: f32 =
                (estimate_scene_text_width(&quest_label, qf) + 16.0).min(q_bounds.get_width());
            let qrect: Rect = Rect::new(
                q_bounds.get_x(),
                q_bounds.get_y(),
                qw,
                q_bounds.get_height(),
            );
            let (q_body, q_hl, q_sh): (Color, Color, Color) = if all_done {
                (
                    Color::rgba(88, 66, 36, 224),
                    Color::rgba(204, 168, 92, 220),
                    Color::rgba(46, 34, 18, 236),
                )
            } else {
                (
                    Color::rgba(36, 54, 38, 220),
                    Color::rgba(104, 178, 96, 205),
                    Color::rgba(20, 32, 22, 232),
                )
            };
            draw_voxel_panel(ctx, qrect, q_body, q_hl, q_sh, hud_out);
            ctx.draw_text(
                Point::new(
                    qrect.get_x() + 8.0,
                    qrect.get_y() + (qrect.get_height() - qf * 1.25) * 0.5,
                ),
                quest_label,
                qf,
                if all_done {
                    Color::rgba(255, 238, 152, 252)
                } else {
                    Color::rgba(196, 248, 188, 250)
                },
            );
            if let Some(hit) = self.get_target_hit() {
                let label: String = if self.get_mining_progress() > 0.02 {
                    format!(
                        "挖掘: {} ({:.0}%)",
                        hit.get_block_id().name_zh(),
                        (self.get_mining_progress() * 100.0).min(100.0)
                    )
                } else {
                    format!("瞄准: {}", hit.get_block_id().name_zh())
                };
                let tf: f32 = 10.5;
                let a_bounds: Rect = mhud.get_aim_rect();
                let aw: f32 =
                    (estimate_scene_text_width(&label, tf) + 16.0).min(a_bounds.get_width());
                let arect: Rect = Rect::new(
                    a_bounds.get_x(),
                    a_bounds.get_y(),
                    aw,
                    a_bounds.get_height(),
                );
                draw_voxel_panel(ctx, arect, hud_body, hud_hl, hud_sh, hud_out);
                ctx.draw_text(
                    Point::new(
                        arect.get_x() + 8.0,
                        arect.get_y() + (arect.get_height() - tf * 1.25) * 0.5,
                    ),
                    label,
                    tf,
                    Color::rgba(255, 242, 186, 250),
                );
            }
            Some(mhud)
        } else {
            if self.get_minimap_enabled() {
                draw_compass_strip(ctx, vp_w, safe_top, self.get_yaw());
                draw_minimap(ctx, vp_w, safe_top, self.get_world(), pos, self.get_yaw());
            }
            if let Some(hit) = self.get_target_hit() {
                let label: String = if self.get_mining_progress() > 0.02 {
                    format!(
                        "挖掘: {} ({:.0}%)",
                        hit.get_block_id().name_zh(),
                        (self.get_mining_progress() * 100.0).min(100.0)
                    )
                } else {
                    format!("瞄准: {}", hit.get_block_id().name_zh())
                };
                let tf: f32 = 12.5;
                let pw: f32 = estimate_scene_text_width(&label, tf) + 26.0;
                let ph: f32 = 30.0;
                let px: f32 = vp_w - pw - 14.0;
                let py: f32 = safe_top + 14.0;
                if px > status_rect.get_x() + status_rect.get_width() + 12.0 {
                    let pill: Rect = Rect::new(px, py, pw, ph);
                    draw_voxel_panel(ctx, pill, hud_body, hud_hl, hud_sh, hud_out);
                    ctx.draw_text(
                        Point::new(px + 13.0, py + (ph - tf * 1.25) * 0.5),
                        label,
                        tf,
                        Color::rgba(255, 242, 186, 250),
                    );
                }
            }
            let (quest_label, all_done): (String, bool) = self.current_quest_label();
            let qf: f32 = 11.5;
            let qw: f32 = estimate_scene_text_width(&quest_label, qf) + 24.0;
            let qh: f32 = 26.0;
            let qx: f32 = vp_w - qw - 14.0;
            let qy: f32 = safe_top + 52.0;
            if qx > status_rect.get_x() + status_rect.get_width() + 12.0 {
                let qrect: Rect = Rect::new(qx, qy, qw, qh);
                let (q_body, q_hl, q_sh): (Color, Color, Color) = if all_done {
                    (
                        Color::rgba(88, 66, 36, 224),
                        Color::rgba(204, 168, 92, 220),
                        Color::rgba(46, 34, 18, 236),
                    )
                } else {
                    (
                        Color::rgba(36, 54, 38, 220),
                        Color::rgba(104, 178, 96, 205),
                        Color::rgba(20, 32, 22, 232),
                    )
                };
                draw_voxel_panel(ctx, qrect, q_body, q_hl, q_sh, hud_out);
                ctx.draw_text(
                    Point::new(qx + 12.0, qy + (qh - qf * 1.25) * 0.5),
                    quest_label,
                    qf,
                    if all_done {
                        Color::rgba(255, 238, 152, 252)
                    } else {
                        Color::rgba(196, 248, 188, 250)
                    },
                );
            }
            None
        };
        if self.get_show_f3() {
            let stats: RenderStats = self.get_last_render_stats();
            let (sky_light, block_light): (u8, u8) = self.get_world().light_at(bx, by, bz);
            let t: F3Telemetry<'_> = F3Telemetry {
                fps: self.get_fps(),
                pos,
                vel: self.get_vel(),
                yaw_deg: self.get_yaw().to_degrees().rem_euclid(360.0),
                pitch_deg: self.get_pitch().to_degrees(),
                facing_zh: self.facing_label_zh(),
                biome,
                dimension: self.get_world().active_dimension(),
                sky_light,
                block_light,
                loaded_chunks: self.get_world().loaded_chunk_count(),
                visible_chunks: stats.get_visible_chunks(),
                total_triangles: stats.get_total_triangles(),
                draw_batches: stats.get_draw_batches(),
                render_radius: self.get_world().get_render_radius(),
                seed: self.get_world().get_seed(),
                mode: self.get_mode(),
                shader_preset: self.get_shader_preset(),
                perspective: self.get_perspective(),
                target_name: self
                    .try_get_target_hit()
                    .map(|h: RaycastHit| h.get_block_id().name_zh()),
            };
            draw_f3_overlay(ctx, vp_w, &t);
        }
        let active_boss: Option<BossBarSnapshot> = self.get_mobs().active_boss_bar(pos);
        let boss_drawn_bot: f32 = if let Some(bar) = active_boss {
            let boss_y: f32 = if let Some(mhud) = mobile_bounds {
                if vp_w < 640.0 {
                    let map_bot: f32 =
                        mhud.get_minimap_rect().get_y() + mhud.get_minimap_rect().get_height();
                    let aim_bot: f32 =
                        mhud.get_aim_rect().get_y() + mhud.get_aim_rect().get_height();
                    map_bot.max(aim_bot) + 8.0
                } else {
                    mhud.get_compass_rect().get_y() + mhud.get_compass_rect().get_height() + 8.0
                }
            } else {
                safe_top + 68.0
            };
            draw_boss_bar_hud(
                ctx,
                vp_w,
                boss_y,
                bar.get_name_zh(),
                bar.health_ratio(),
                bar.get_style(),
            );
            boss_y + 38.0
        } else {
            0.0
        };
        if !self.get_status_effects().get_effects().is_empty() {
            let badges: Vec<(String, [u8; 3], f32, u8)> = self
                .get_status_effects()
                .get_effects()
                .iter()
                .map(|ef: &ActivePotionEffect| {
                    (
                        ef.get_kind().name_zh().to_string(),
                        ef.get_kind().badge_rgb(),
                        ef.get_remaining_secs(),
                        ef.get_amplifier(),
                    )
                })
                .collect();
            let toast_visible: bool = self.get_command_bar().get_toast_timer() > 0.0
                && !self.get_command_bar().get_toast_text().is_empty();
            let badge_y: f32 = if let Some(mhud) = mobile_bounds {
                if vp_w < 640.0 {
                    let base: f32 = if boss_drawn_bot > 0.0 {
                        boss_drawn_bot + 6.0
                    } else {
                        let map_bot: f32 =
                            mhud.get_minimap_rect().get_y() + mhud.get_minimap_rect().get_height();
                        let aim_bot: f32 =
                            mhud.get_aim_rect().get_y() + mhud.get_aim_rect().get_height();
                        map_bot.max(aim_bot) + 8.0
                    };
                    if toast_visible { base + 34.0 } else { base }
                } else {
                    mhud.get_minimap_rect().get_y() + mhud.get_minimap_rect().get_height() + 6.0
                }
            } else {
                safe_top + 220.0
            };
            draw_status_effects_hud(ctx, vp_w, badge_y, &badges);
        }
        let (bar_x, bar_y, bar_w, bar_h, slot_size, slot_gap): (f32, f32, f32, f32, f32, f32) =
            compute_hotbar_layout(vp_w, vp_h, safe_bottom);
        let pad_in: f32 = (bar_h - slot_size) * 0.5;
        let mut vitals_top_y: f32 = bar_y - 8.0;
        if self.get_mode().is_survival_like() {
            let xp_y: f32 = bar_y - 12.0;
            ctx.fill_rect(
                Rect::new(bar_x, xp_y, bar_w, 6.0),
                Color::rgba(16, 20, 18, 224),
            );
            ctx.fill_rect(
                Rect::new(
                    bar_x + 1.0,
                    xp_y + 1.0,
                    (bar_w - 2.0) * self.get_xp_progress().clamp(0.0, 1.0),
                    4.0,
                ),
                Color::rgba(126, 232, 74, 248),
            );
            ctx.stroke_rect(Rect::new(bar_x, xp_y, bar_w, 6.0), 1.0, hud_out);
            let lvl_text: String = format!("Lv.{}", self.get_xp_level());
            draw_scene_centered_text(
                ctx,
                bar_x + 1.0,
                bar_w,
                xp_y - 16.5,
                &lvl_text,
                11.5,
                Color::rgba(10, 14, 12, 240),
            );
            draw_scene_centered_text(
                ctx,
                bar_x,
                bar_w,
                xp_y - 17.5,
                &lvl_text,
                11.5,
                Color::rgba(154, 252, 102, 255),
            );
            let icon_step: f32 = if bar_w < 380.0 {
                (bar_w * 0.44 / 10.0).clamp(9.0, 14.0)
            } else {
                16.0
            };
            let icon_box: f32 = (icon_step - 3.0).clamp(7.0, 12.0);
            let stat_y: f32 = xp_y - icon_box - 5.0;
            let hearts: usize = (self.get_health() / 2.0).ceil() as usize;
            let is_hc: bool = self.get_mode().is_hardcore();
            for i in 0..10_usize {
                let hx: f32 = bar_x + i as f32 * icon_step;
                let r: Rect = Rect::new(hx, stat_y, icon_box, icon_box);
                let h_fill: Color = if i < hearts {
                    if is_hc {
                        Color::rgba(186, 18, 36, 252)
                    } else {
                        Color::rgba(220, 44, 52, 248)
                    }
                } else {
                    Color::rgba(42, 46, 52, 208)
                };
                ctx.fill_rect(r, h_fill);
                if i < hearts {
                    ctx.fill_rect(
                        Rect::new(hx + 1.5, stat_y + 1.5, (icon_box * 0.35).max(2.0), 2.0),
                        if is_hc {
                            Color::rgba(255, 208, 92, 240)
                        } else {
                            Color::rgba(255, 168, 172, 235)
                        },
                    );
                }
                ctx.stroke_rect(r, 1.0, hud_out);
            }
            let armor_pts: f32 = self.get_inventory().total_armor_points();
            if armor_pts > 0.1 {
                draw_armor_bar(
                    ctx,
                    bar_x,
                    stat_y - icon_box - 3.0,
                    icon_step,
                    icon_box,
                    armor_pts,
                );
            }
            let hungers: usize = (self.get_hunger() / 2.0).ceil() as usize;
            for i in 0..10_usize {
                let fx: f32 = bar_x + bar_w - icon_box - i as f32 * icon_step;
                let r: Rect = Rect::new(fx, stat_y, icon_box, icon_box);
                ctx.fill_rect(
                    r,
                    if i < hungers {
                        Color::rgba(210, 128, 48, 248)
                    } else {
                        Color::rgba(42, 46, 52, 208)
                    },
                );
                if i < hungers {
                    ctx.fill_rect(
                        Rect::new(fx + 1.5, stat_y + 1.5, (icon_box * 0.35).max(2.0), 2.0),
                        Color::rgba(252, 208, 148, 230),
                    );
                }
                ctx.stroke_rect(r, 1.0, hud_out);
            }
            if self.get_oxygen() < 9.95 {
                let oxy_y: f32 = stat_y - 14.0;
                let bubbles: usize = self.get_oxygen().ceil() as usize;
                for i in 0..10_usize {
                    let ox: f32 = bar_x + bar_w - icon_box - i as f32 * (icon_step - 1.0);
                    if i < bubbles {
                        ctx.fill_circle(
                            Point::new(ox + icon_box * 0.5, oxy_y + 5.0),
                            4.5,
                            Color::rgba(92, 198, 255, 240),
                        );
                    }
                }
                vitals_top_y = oxy_y - 8.0;
            } else if armor_pts > 0.1 {
                vitals_top_y = stat_y - icon_box - 11.0;
            } else {
                vitals_top_y = stat_y - 10.0;
            }
        }
        if !self.get_inventory_ui().get_open() {
            let item_title: String = match self.selected_stack() {
                Some(st) if self.get_mode().is_survival_like() && st.get_count() > 1 => {
                    format!("{} x{}", st.get_item().name_zh(), st.get_count())
                }
                Some(st) => st.get_item().name_zh().to_string(),
                None => EMPTY_HAND_ZH.to_string(),
            };
            let it_font: f32 = if compact_hud { 11.5 } else { 12.5 };
            let it_w: f32 = estimate_scene_text_width(&item_title, it_font) + 24.0;
            let it_h: f32 = if compact_hud { 22.0 } else { 26.0 };
            let it_x: f32 = (vp_w - it_w) * 0.5;
            let it_y: f32 = vitals_top_y - it_h;
            draw_voxel_panel(
                ctx,
                Rect::new(it_x, it_y, it_w, it_h),
                Color::rgba(36, 40, 46, 192),
                Color::rgba(98, 106, 116, 168),
                Color::rgba(18, 20, 24, 214),
                hud_out,
            );
            ctx.draw_text(
                Point::new(it_x + 12.0, it_y + (it_h - it_font * 1.25) * 0.5),
                item_title,
                it_font,
                Color::rgba(252, 252, 246, 250),
            );
        }
        let bar_rect: Rect = Rect::new(bar_x, bar_y, bar_w, bar_h);
        draw_voxel_panel(
            ctx,
            bar_rect,
            Color::rgba(46, 50, 56, 228),
            Color::rgba(112, 118, 128, 210),
            Color::rgba(26, 28, 34, 238),
            hud_out,
        );
        let show_counts: bool = self.get_mode().is_survival_like();
        let sel_hotbar: usize = self.get_inventory().get_selected_hotbar() % HOTBAR_SLOTS;
        for idx in 0..HOTBAR_SLOTS {
            let sx: f32 = bar_x + pad_in + idx as f32 * (slot_size + slot_gap);
            let sy: f32 = bar_y + pad_in;
            let is_selected: bool = idx == sel_hotbar;
            let slot_rect: Rect = Rect::new(sx, sy, slot_size, slot_size);
            draw_voxel_slot(
                ctx,
                slot_rect,
                is_selected,
                if is_selected {
                    Color::rgba(66, 74, 82, 242)
                } else {
                    Color::rgba(30, 34, 40, 228)
                },
            );
            if let Some(stack) = self.get_inventory().get_slots()[idx] {
                let icon: ImageBuffer = self.get_inventory_ui().icon_for(stack.get_item());
                draw_item_stack_overlay(ctx, slot_rect, stack, &icon, show_counts);
            }
            if slot_size >= 28.0 {
                let digit_font: f32 = if slot_size < 38.0 { 8.5 } else { 10.0 };
                ctx.draw_text(
                    Point::new(sx + 2.5, sy + 1.5),
                    format!("{}", idx + 1),
                    digit_font,
                    Color::rgba(232, 238, 240, 236),
                );
            }
        }
        if let Some(off_stack) = self.get_inventory().get_offhand() {
            let ox: f32 = bar_x - slot_size - 12.0;
            if ox >= 8.0 {
                let oy: f32 = bar_y + pad_in;
                let r: Rect = Rect::new(ox, oy, slot_size, slot_size);
                draw_voxel_panel(
                    ctx,
                    Rect::new(ox - 4.0, oy - 4.0, slot_size + 8.0, slot_size + 8.0),
                    Color::rgba(46, 50, 56, 226),
                    Color::rgba(112, 118, 128, 208),
                    Color::rgba(26, 28, 34, 236),
                    hud_out,
                );
                draw_voxel_slot(ctx, r, false, Color::rgba(30, 34, 40, 232));
                let off_icon: ImageBuffer = self.get_inventory_ui().icon_for(off_stack.get_item());
                draw_item_stack_overlay(ctx, r, off_stack, &off_icon, show_counts);
                ctx.draw_text(
                    Point::new(ox + 4.0, oy + 2.0),
                    "F".to_string(),
                    10.0,
                    Color::rgba(216, 236, 224, 235),
                );
            }
        }
        if !touch_active
            && !locked
            && !self.get_inventory_ui().get_open()
            && !self.get_command_bar().get_open()
        {
            let hf: f32 = 12.0;
            let hw: f32 = estimate_scene_text_width(UNLOCK_HINT_ZH, hf) + 24.0;
            let hh: f32 = 28.0;
            let hx: f32 = vp_w - hw - 14.0;
            let hy: f32 = vp_h - hh - 16.0;
            let pill: Rect = Rect::new(hx, hy, hw, hh);
            draw_voxel_panel(ctx, pill, hud_body, hud_hl, hud_sh, hud_out);
            ctx.draw_text(
                Point::new(hx + 12.0, hy + (hh - hf * 1.25) * 0.5),
                UNLOCK_HINT_ZH.to_string(),
                hf,
                Color::rgba(228, 236, 232, 235),
            );
        }
        if touch_active && !self.get_inventory_ui().get_open() && !self.get_command_bar().get_open()
        {
            let holding_bow: bool = self
                .selected_stack()
                .is_some_and(|s: ItemStack| s.get_item() == HotbarItem::Bow);
            draw_touch_hud(
                ctx,
                [vp_w, vp_h],
                [safe_top, safe_bottom],
                self.get_touch_ctrl(),
                self.get_fly_mode(),
                holding_bow,
            );
        }
    }
}

/// Implements [`GameScene`] for [`MinecraftScene`].
impl GameScene for MinecraftScene {
    /// Advances simulation, fluid physics, furnaces, infinite chunk streaming, mobs, VFX, and controls.
    ///
    /// # Arguments
    ///
    /// - `f32` - Fixed simulation timestep in seconds.
    /// - `&InputState` - Current frame input snapshot.
    fn fixed_update(&mut self, dt: f32, input: &InputState) {
        let safe_dt: f32 = if dt.is_finite() {
            dt.clamp(1e-4, 0.05)
        } else {
            1.0 / 60.0
        };
        self.set_last_pointer(input.get_pointer_position());
        self.set_anim_time(self.get_anim_time() + safe_dt);
        self.set_time_of_day(
            (self.get_time_of_day() + safe_dt / DAY_CYCLE_SECONDS).rem_euclid(1.0),
        );
        self.get_mut_command_bar().tick_toast(safe_dt);
        if self.get_lightning_flash() > 0.0 {
            self.set_lightning_flash((self.get_lightning_flash() - safe_dt * 2.4).max(0.0));
        }
        if self.get_weather().is_thunder() {
            let tt: f32 = self.get_thunder_timer() - safe_dt;
            if tt <= 0.0 {
                self.set_thunder_timer(9.5 + (self.get_anim_time() * 3.7).sin().abs() * 6.5);
                self.set_lightning_flash(1.0);
                self.get_mut_audio().play(SoundEvent::Explosion);
            } else {
                self.set_thunder_timer(tt);
            }
        }
        #[cfg(target_arch = "wasm32")]
        let web_touch_events: Vec<TouchPointerEvent> = drain_web_touch_events();
        #[cfg(not(target_arch = "wasm32"))]
        let web_touch_events: Vec<TouchPointerEvent> = Vec::new();
        if self.get_ui_screen() != UiScreen::Playing {
            drop(web_touch_events);
            self.set_bow_drawing(false);
            self.set_bow_charge(0.0);
            let stream_anchor: [f32; 3] = self.get_pos();
            let updated: Vec<ChunkCoord> = self.get_mut_world().update_streaming(stream_anchor);
            if !updated.is_empty() {
                self.get_mut_gpu_renderer().mark_chunks_dirty(&updated);
            }
            let biome_now: BiomeId = self.get_world().biome_at(
                stream_anchor[0].floor() as i32,
                stream_anchor[2].floor() as i32,
            );
            let precip_now: bool = self.get_weather().is_precipitating();
            self.get_mut_vfx()
                .update(safe_dt, stream_anchor, precip_now, biome_now);
            if self.get_ui_screen() == UiScreen::CreateWorld {
                self.get_mut_world_draft().update_typing(input);
                if input.is_key_just_pressed(KeyCode::Enter) {
                    self.apply_menu_action(MenuAction::CreateWorldConfirm);
                    return;
                }
            }
            if input.is_key_just_pressed(KeyCode::Escape) {
                match self.get_ui_screen() {
                    UiScreen::PauseMenu => self.apply_menu_action(MenuAction::ResumeGame),
                    UiScreen::WorldSelect
                    | UiScreen::CreateWorld
                    | UiScreen::Settings
                    | UiScreen::Controls => {
                        self.apply_menu_action(MenuAction::BackFromSubmenu);
                    }
                    UiScreen::MainMenu | UiScreen::Playing => {}
                }
                return;
            }
            if self.get_ui_screen() == UiScreen::MainMenu
                && input.is_key_just_pressed(KeyCode::Enter)
            {
                self.apply_menu_action(MenuAction::StartSurvival);
                return;
            }
            let snap: MenuStateSnapshot = self.menu_snapshot();
            let vp_w: f32 = self.get_last_vp_w();
            let vp_h: f32 = self.get_last_vp_h();
            if let Some(action) = poll_menu_click(input, vp_w, vp_h, &snap) {
                self.apply_menu_action(action);
            }
            return;
        }
        self.set_playtime_accum(self.get_playtime_accum() + safe_dt);
        let auto_t: f32 = self.get_autosave_timer() - safe_dt;
        if auto_t <= 0.0 {
            self.save_active_world(false);
        } else {
            self.set_autosave_timer(auto_t);
        }
        let toggled_furnaces: Vec<([i32; 3], bool)> =
            self.get_mut_block_entities().tick_all_furnaces(safe_dt);
        for (fpos, lit) in toggled_furnaces {
            let cur_b: BlockId = self.get_world().get_block(fpos[0], fpos[1], fpos[2]);
            if matches!(cur_b, BlockId::Furnace | BlockId::LitFurnace) {
                let target_b: BlockId = if lit {
                    BlockId::LitFurnace
                } else {
                    BlockId::Furnace
                };
                if cur_b != target_b {
                    let _: bool = self
                        .get_mut_world()
                        .set_block(fpos[0], fpos[1], fpos[2], target_b);
                }
            }
        }
        self.set_hurt_flash((self.get_hurt_flash() - safe_dt * 2.5).max(0.0));
        self.set_landing_dip((self.get_landing_dip() - safe_dt * 1.6).max(0.0));
        self.set_camera_punch((self.get_camera_punch() - safe_dt * 0.85).max(0.0));
        self.set_swing_t((self.get_swing_t() - safe_dt * 4.5).max(0.0));
        self.set_equip_t((self.get_equip_t() - safe_dt * 4.2).max(0.0));
        self.set_coyote_timer((self.get_coyote_timer() - safe_dt).max(0.0));
        self.set_jump_buffer_timer((self.get_jump_buffer_timer() - safe_dt).max(0.0));
        let base_fov: f32 = if self.get_eyes_in_water() {
            (self.get_base_fov_deg() - 6.0).max(52.0)
        } else if self.get_is_sprinting() {
            (self.get_base_fov_deg() + 8.0).min(110.0)
        } else {
            self.get_base_fov_deg()
        };
        let target_fov: f32 = (base_fov - self.get_bow_charge() * 12.0).clamp(48.0, 110.0);
        let fov: f32 = self.get_current_fov();
        self.set_current_fov(fov + (target_fov - fov) * (safe_dt * 10.0).clamp(0.0, 1.0));
        let mut sim: FluidSimulator = take(self.get_mut_fluid_sim());
        sim.update(safe_dt, self.get_mut_world());
        self.set_fluid_sim(sim);
        let pos_now: [f32; 3] = self.get_pos();
        let look: [f32; 3] = self.look_dir();
        let updated_chunks: Vec<ChunkCoord> = self
            .get_mut_world()
            .update_streaming_with_look(pos_now, [look[0], look[2]]);
        if !updated_chunks.is_empty() {
            self.get_mut_gpu_renderer()
                .mark_chunks_dirty(&updated_chunks);
        }
        let _: bool = self
            .get_mut_block_entities()
            .tick_all_brewing_stands(safe_dt);
        if self.get_portal_cooldown() > 0.0 {
            self.set_portal_cooldown((self.get_portal_cooldown() - safe_dt).max(0.0));
        }
        let (eff_heal, eff_dmg): (f32, f32) = self.get_mut_status_effects().tick(safe_dt);
        if eff_heal > 0.0 {
            self.set_health((self.get_health() + eff_heal).min(20.0));
        }
        if eff_dmg > 0.0 && self.get_mode().is_survival_like() {
            self.apply_player_damage(eff_dmg, TOAST_KILLED_MOB_DEATH_ZH, true);
        }
        let active_dim: DimensionId = self.get_world().active_dimension();
        let eye_now: [f32; 3] = self.eye_position();
        self.get_mut_vfx()
            .spawn_dimension_ambient(active_dim, eye_now, safe_dt);
        let end_crystals: Vec<[f32; 3]> = if active_dim == DimensionId::End {
            self.get_world().active_end_crystal_positions()
        } else {
            Vec::new()
        };
        let invisible: bool = self.get_status_effects().has_invisibility();
        let mut mobs: MobSystem = take(self.get_mut_mobs());
        let mob_ctx: MobUpdateContext<'_> = MobUpdateContext::new(
            safe_dt,
            pos_now,
            self.get_time_of_day(),
            self.get_mode().is_survival_like() && !self.get_showcase_mode(),
            &end_crystals,
            invisible,
        );
        let mob_outcome: MobUpdateOutcome = mobs.update_with_context(self.get_world(), mob_ctx);
        self.set_mobs(mobs);
        self.set_active_crystal_beams(mob_outcome.get_crystal_beams().clone());
        if !self.get_showcase_mode() {
            for &(eff_kind, eff_dur, eff_amp) in mob_outcome.get_inflicted_effects() {
                self.get_mut_status_effects()
                    .apply(eff_kind, eff_dur, eff_amp);
            }
        }
        for proj in mob_outcome.get_projectiles() {
            let p_vel: [f32; 3] = proj.get_vel();
            let spd: f32 = (p_vel[0] * p_vel[0] + p_vel[1] * p_vel[1] + p_vel[2] * p_vel[2])
                .sqrt()
                .max(1.0);
            let p_dir: [f32; 3] = [p_vel[0] / spd, p_vel[1] / spd, p_vel[2] / spd];
            self.get_mut_ballistics().spawn_charged_arrow(
                proj.get_origin(),
                p_dir,
                spd,
                false,
                proj.get_damage(),
                false,
            );
            if matches!(
                proj.get_kind(),
                MobProjectileKind::GhastFireball
                    | MobProjectileKind::WitherSkull
                    | MobProjectileKind::DragonBreath
                    | MobProjectileKind::SolarFlare
                    | MobProjectileKind::SonicBoom
            ) {
                let burst_col: [u8; 3] = match proj.get_kind() {
                    MobProjectileKind::DragonBreath => [216, 78, 255],
                    MobProjectileKind::SolarFlare => [255, 206, 62],
                    MobProjectileKind::SonicBoom => [52, 224, 236],
                    _ => [255, 118, 42],
                };
                self.get_mut_vfx()
                    .spawn_boss_shockwave(proj.get_origin(), burst_col);
            }
        }
        for &(origin, dir) in mob_outcome.get_skeleton_shots() {
            self.get_mut_ballistics()
                .spawn_arrow(origin, dir, 22.0, false);
        }
        for &center in mob_outcome.get_creeper_blasts() {
            let mut wp_c: WorldPhysics = take(self.get_mut_world_physics());
            let blast: TntBlastResult = wp_c.detonate_tnt(self.get_mut_world(), center, pos_now);
            self.set_world_physics(wp_c);
            let imp: [f32; 3] = blast.get_player_impulse();
            let mut vel: [f32; 3] = self.get_vel();
            vel[0] += imp[0];
            vel[1] += imp[1];
            vel[2] += imp[2];
            self.set_vel(vel);
            let c3: [f32; 3] = [
                center[0] as f32 + 0.5,
                center[1] as f32 + 0.5,
                center[2] as f32 + 0.5,
            ];
            self.get_mut_vfx().spawn_explosion(c3);
            self.get_mut_audio()
                .play_at(SoundEvent::Explosion, c3, pos_now, 48.0);
            if self.get_mode().is_survival_like() {
                let dx: f32 = pos_now[0] - c3[0];
                let dy: f32 = (pos_now[1] + 0.9) - c3[1];
                let dz: f32 = pos_now[2] - c3[2];
                let dist: f32 = (dx * dx + dy * dy + dz * dz).sqrt();
                if dist < 6.0 {
                    let dmg: f32 = ((1.0 - dist / 6.0) * 14.0).max(2.0);
                    self.apply_player_damage(dmg, TOAST_CREEPER_DEATH_ZH, false);
                }
            }
        }
        if mob_outcome.get_player_damage() > 0.0 {
            let mut vel: [f32; 3] = self.get_vel();
            let kb: [f32; 3] = mob_outcome.get_player_knockback();
            vel[0] += kb[0];
            vel[1] += kb[1];
            vel[2] += kb[2];
            self.set_vel(vel);
            self.apply_player_damage(
                mob_outcome.get_player_damage(),
                TOAST_KILLED_MOB_DEATH_ZH,
                false,
            );
        }
        let amb: f32 = self.get_ambient_timer() - safe_dt;
        if amb <= 0.0 {
            self.set_ambient_timer(11.5 + ((self.get_anim_time() * 7.3).sin().abs() * 7.0));
            self.get_mut_audio().play(SoundEvent::AmbientNote);
        } else {
            self.set_ambient_timer(amb);
        }
        let mut wp: WorldPhysics = take(self.get_mut_world_physics());
        wp.update_falling(safe_dt, self.get_mut_world());
        let booms: Vec<[i32; 3]> = self.get_mut_world().take_detonated_tnt(safe_dt);
        for center in booms {
            let cur_p: [f32; 3] = self.get_pos();
            let blast: TntBlastResult = wp.detonate_tnt(self.get_mut_world(), center, cur_p);
            let imp: [f32; 3] = blast.get_player_impulse();
            let mut vel: [f32; 3] = self.get_vel();
            vel[0] += imp[0];
            vel[1] += imp[1];
            vel[2] += imp[2];
            self.set_vel(vel);
            for (idx, &(bpos, bid)) in blast.get_broken_blocks().iter().enumerate() {
                if idx % 3 == 0
                    && let Some(drop_item) = bid.drop_item()
                {
                    self.get_mut_ballistics().spawn_block_drop(
                        drop_item,
                        [
                            bpos[0] as f32 + 0.5,
                            bpos[1] as f32 + 0.5,
                            bpos[2] as f32 + 0.5,
                        ],
                        idx as u32 ^ (bpos[0] as u32).wrapping_mul(31),
                    );
                }
            }
            let mut fsim: FluidSimulator = take(self.get_mut_fluid_sim());
            fsim.notify_around(self.get_world(), center[0], center[1], center[2]);
            self.set_fluid_sim(fsim);
            let c3: [f32; 3] = [
                center[0] as f32 + 0.5,
                center[1] as f32 + 0.5,
                center[2] as f32 + 0.5,
            ];
            self.get_mut_vfx().spawn_explosion(c3);
            self.get_mut_audio()
                .play_at(SoundEvent::Explosion, c3, cur_p, 48.0);
        }
        self.set_world_physics(wp);
        let mut ballistics: BallisticsSystem = take(self.get_mut_ballistics());
        let cur_p: [f32; 3] = self.get_pos();
        let step: BallisticsStepResult = ballistics.update(safe_dt, self.get_world(), cur_p);
        let mut mobs_hit: MobSystem = take(self.get_mut_mobs());
        let arrow_hits: Vec<(MobHitResult, bool)> =
            ballistics.resolve_arrow_mob_hits(&mut mobs_hit);
        self.set_mobs(mobs_hit);
        self.set_ballistics(ballistics);
        for (ahit, is_crit) in arrow_hits {
            self.handle_mob_hit_reward(ahit, is_crit);
        }
        if step.get_arrow_player_damage() > 0.0 {
            self.apply_player_damage(
                step.get_arrow_player_damage(),
                TOAST_KILLED_MOB_DEATH_ZH,
                false,
            );
        }
        for &b in step.get_bursts() {
            self.get_mut_vfx().spawn_wind_burst(b);
            self.get_mut_audio()
                .play_at(SoundEvent::WindCharge, b, cur_p, 32.0);
        }
        for &picked in step.get_picked_up() {
            let added: u16 = self.collect_item(picked, 1);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
            if added > 0 || !self.get_mode().is_survival_like() {
                self.get_mut_command_bar()
                    .show_toast(format!("拾取 {} (+1)", picked.name_zh()));
            }
        }
        let wc_impulse: [f32; 3] = step.get_player_impulse();
        let mut vel: [f32; 3] = self.get_vel();
        vel[0] += wc_impulse[0];
        vel[1] += wc_impulse[1];
        vel[2] += wc_impulse[2];
        self.set_vel(vel);
        let biome: BiomeId = self
            .get_world()
            .biome_at(cur_p[0].floor() as i32, cur_p[2].floor() as i32);
        let precip: bool = self.get_weather().is_precipitating();
        self.get_mut_vfx().update(safe_dt, cur_p, precip, biome);
        if input.is_key_just_pressed(KeyCode::Escape) {
            if self.get_command_bar().get_open() {
                self.get_mut_command_bar().set_open(false);
                return;
            }
            if self.get_inventory_ui().get_open() {
                self.get_mut_inventory().return_cursor_to_inventory();
                self.get_mut_inventory_ui().close();
                return;
            }
            self.set_bow_drawing(false);
            self.set_bow_charge(0.0);
            if self.get_mouse_lock().is_locked() {
                self.get_mut_mouse_lock().unlock();
            }
            self.save_active_world(false);
            self.set_ui_screen(UiScreen::PauseMenu);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
            return;
        }
        if self.get_command_bar().get_open() {
            if let Some(cmd) = self.get_mut_command_bar().update_input(input) {
                self.execute_command(cmd);
            }
            return;
        }
        if self.get_inventory_ui().get_open() {
            if key_just_ch(input, 'e') {
                self.get_mut_inventory().return_cursor_to_inventory();
                self.get_mut_inventory_ui().close();
                self.get_mut_audio().play(SoundEvent::HotbarClick);
                return;
            }
            let vp_w: f32 = self.get_last_vp_w();
            let vp_h: f32 = self.get_last_vp_h();
            let mode_now: GameMode = self.get_mode();
            if let Some(action) = self
                .get_inventory_ui()
                .handle_click(input, vp_w, vp_h, mode_now)
            {
                self.apply_inventory_action(action);
            }
            return;
        }
        let act: McFrameActions = self.get_mut_input_mc().poll(safe_dt, input, false);
        if act.get_toggle_hud() {
            self.set_show_hud(!self.get_show_hud());
        }
        if act.get_toggle_f3() {
            self.set_show_f3(!self.get_show_f3());
        }
        if act.get_toggle_minimap() {
            self.set_minimap_enabled(!self.get_minimap_enabled());
            self.persist_settings();
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if act.get_quick_save() {
            self.save_active_world(true);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if act.get_cycle_f5() {
            self.set_perspective(self.get_perspective().next());
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if act.get_toggle_help() {
            self.set_bow_drawing(false);
            self.set_bow_charge(0.0);
            if self.get_mouse_lock().is_locked() {
                self.get_mut_mouse_lock().unlock();
            }
            self.set_menu_return_screen(UiScreen::Playing);
            self.set_ui_screen(UiScreen::Controls);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
            return;
        }
        if act.get_toggle_mute() {
            let muted: bool = self.get_mut_audio().toggle_mute();
            self.set_audio_muted(muted);
            self.persist_settings();
        }
        if act.get_toggle_weather() {
            let next_w: WeatherKind = self.get_weather().next();
            self.set_weather(next_w);
            self.get_mut_command_bar()
                .show_toast(format!("天气: {}", next_w.name_zh()));
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if act.get_cycle_time() {
            self.set_time_of_day((self.get_time_of_day() + 0.25).rem_euclid(1.0));
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if act.get_increase_radius() {
            let r: i32 = (self.get_world().get_render_radius() + 1).min(28);
            self.get_mut_world().set_render_radius(r);
            self.persist_settings();
            self.get_mut_command_bar()
                .show_toast(format!("视距半径: {r} 区块"));
        }
        if act.get_decrease_radius() {
            let r: i32 = (self.get_world().get_render_radius() - 1).max(4);
            self.get_mut_world().set_render_radius(r);
            self.persist_settings();
            self.get_mut_command_bar()
                .show_toast(format!("视距半径: {r} 区块"));
        }
        if act.get_toggle_inventory() {
            self.set_bow_drawing(false);
            self.set_bow_charge(0.0);
            self.get_mut_inventory_ui()
                .open_container(ContainerScreen::Inventory2x2);
            if self.get_mouse_lock().is_locked() {
                self.get_mut_mouse_lock().unlock();
            }
            self.get_mut_audio().play(SoundEvent::HotbarClick);
            return;
        }
        if act.get_open_command_slash() {
            self.set_bow_drawing(false);
            self.set_bow_charge(0.0);
            self.get_mut_command_bar().open_with("/");
            if self.get_mouse_lock().is_locked() {
                self.get_mut_mouse_lock().unlock();
            }
            return;
        }
        if act.get_open_command_chat() {
            self.set_bow_drawing(false);
            self.set_bow_charge(0.0);
            self.get_mut_command_bar().open_with("");
            if self.get_mouse_lock().is_locked() {
                self.get_mut_mouse_lock().unlock();
            }
            return;
        }
        let touch_active: bool = self.is_touch_active();
        let touch_act: TouchFrameActions = if touch_active {
            if self.get_mouse_lock().is_locked() {
                self.get_mut_mouse_lock().unlock();
            }
            let vp_w: f32 = self.get_last_vp_w();
            let vp_h: f32 = self.get_last_vp_h();
            let safe_top: f32 = self.effective_safe_top(vp_w, vp_h);
            let safe_bottom: f32 = self.effective_safe_bottom(vp_h);
            let fly_now: bool = self.get_fly_mode();
            self.get_mut_touch_ctrl().poll_with_pointers(
                safe_dt,
                input,
                &web_touch_events,
                [vp_w, vp_h],
                [safe_top, safe_bottom],
                fly_now,
            )
        } else {
            if !self.get_mouse_lock().is_locked() {
                self.set_bow_drawing(false);
                self.set_bow_charge(0.0);
                if input.is_button_just_pressed(PointerButton::Primary) {
                    self.get_mut_mouse_lock().lock();
                    self.get_mut_audio().play(SoundEvent::HotbarClick);
                }
                return;
            }
            TouchFrameActions::default()
        };
        if touch_act.get_open_pause() {
            self.set_bow_drawing(false);
            self.set_bow_charge(0.0);
            self.get_mut_touch_ctrl().reset();
            self.save_active_world(false);
            self.set_ui_screen(UiScreen::PauseMenu);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
            return;
        }
        if touch_act.get_open_inventory() {
            self.set_bow_drawing(false);
            self.set_bow_charge(0.0);
            self.get_mut_touch_ctrl().reset();
            self.get_mut_inventory_ui()
                .open_container(ContainerScreen::Inventory2x2);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
            return;
        }
        if touch_act.get_cycle_camera() {
            self.set_perspective(self.get_perspective().next());
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if touch_act.get_cycle_page() {
            let next_preset: ShaderPreset = self.get_shader_preset().next();
            self.set_shader_preset(next_preset);
            self.persist_settings();
            self.get_mut_command_bar()
                .show_toast(format!("光影预设: {}", next_preset.name_zh()));
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if let Some(slot) = touch_act.get_hotbar_slot() {
            self.get_mut_inventory()
                .set_selected_hotbar(slot % HOTBAR_SLOTS);
            self.set_equip_t(1.0);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if act.get_toggle_gamemode() {
            let next_mode: GameMode = self.get_mode().next();
            self.set_mode(next_mode);
            if !next_mode.can_fly_free() {
                self.set_fly_mode(false);
            } else if next_mode == GameMode::Spectator {
                self.set_fly_mode(true);
            }
            self.get_mut_command_bar()
                .show_toast(format!("模式: {}", next_mode.name_zh()));
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if (act.get_double_tap_space() || touch_act.get_double_tap_jump())
            && self.get_mode().can_fly_free()
        {
            self.set_fly_mode(!self.get_fly_mode());
            let mut v: [f32; 3] = self.get_vel();
            v[1] = 0.0;
            self.set_vel(v);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if act.get_cycle_hotbar_page() {
            let next_preset: ShaderPreset = self.get_shader_preset().next();
            self.set_shader_preset(next_preset);
            self.persist_settings();
            self.get_mut_command_bar()
                .show_toast(format!("光影预设: {}", next_preset.name_zh()));
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if let Some(slot) = act.get_hotbar_slot() {
            self.get_mut_inventory()
                .set_selected_hotbar(slot % HOTBAR_SLOTS);
            self.set_equip_t(1.0);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if act.get_scroll_delta() != 0 {
            let cur: i32 = self.get_inventory().get_selected_hotbar() as i32;
            let next_slot: usize = (cur + act.get_scroll_delta()).rem_euclid(9) as usize;
            self.get_mut_inventory().set_selected_hotbar(next_slot);
            self.set_equip_t(1.0);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if act.get_swap_offhand() {
            self.get_mut_inventory().swap_offhand();
            self.set_equip_t(1.0);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if act.get_drop_item() {
            if let Some(st) = self.selected_stack() {
                let item: HotbarItem = st.get_item();
                self.consume_selected_one();
                let eye_p: [f32; 3] = self.eye_position();
                let look_d: [f32; 3] = self.look_dir();
                self.get_mut_ballistics()
                    .spawn_dropped_item(item, eye_p, look_d);
                self.set_swing_t(1.0);
                self.get_mut_audio().play(SoundEvent::HotbarClick);
            } else {
                self.get_mut_command_bar().show_toast(TOAST_NO_BLOCKS_ZH);
            }
        }
        if act.get_pick_block()
            && let Some(hit) = self.get_target_hit()
            && hit.get_block_id().is_breakable()
        {
            let picked: HotbarItem = HotbarItem::Block(hit.get_block_id());
            if !self.get_mode().is_survival_like() {
                self.set_selected_slot_item(picked, picked.max_stack());
            } else {
                let found_idx: Option<usize> = self
                    .get_inventory()
                    .get_slots()
                    .iter()
                    .take(HOTBAR_SLOTS)
                    .position(|s: &Option<ItemStack>| {
                        s.is_some_and(|st: ItemStack| st.get_item() == picked)
                    });
                if let Some(i) = found_idx {
                    self.get_mut_inventory().set_selected_hotbar(i);
                    self.set_equip_t(1.0);
                }
            }
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if act.get_respawn() && !self.get_hardcore_dead() {
            self.respawn_player(TOAST_RESPAWN_ZH);
        }
        if touch_active {
            let touch_sens: f32 = 0.0042 * self.get_mouse_sens_scale();
            self.set_yaw((self.get_yaw() - touch_act.get_look_dx() * touch_sens).rem_euclid(TAU));
            self.set_pitch(
                (self.get_pitch() - touch_act.get_look_dy() * touch_sens).clamp(-1.52, 1.52),
            );
        } else {
            let (dx, dy): (f32, f32) = self.get_mut_mouse_lock().poll_raw_delta();
            let sens: f32 = 0.0022 * self.get_mouse_sens_scale();
            self.set_yaw((self.get_yaw() - dx * sens).rem_euclid(TAU));
            self.set_pitch((self.get_pitch() - dy * sens).clamp(-1.52, 1.52));
        }
        let yaw_now: f32 = self.get_yaw();
        let fwd_x: f32 = -yaw_now.sin();
        let fwd_z: f32 = -yaw_now.cos();
        let right_x: f32 = yaw_now.cos();
        let right_z: f32 = -yaw_now.sin();
        let mut wx: f32 = 0.0;
        let mut wz: f32 = 0.0;
        if key_down_ch(input, 'w') {
            wx += fwd_x;
            wz += fwd_z;
        }
        if key_down_ch(input, 's') {
            wx -= fwd_x;
            wz -= fwd_z;
        }
        if key_down_ch(input, 'd') {
            wx += right_x;
            wz += right_z;
        }
        if key_down_ch(input, 'a') {
            wx -= right_x;
            wz -= right_z;
        }
        let virt_axis: Point = input.get_virtual_axis();
        let stick_x: f32 = if touch_act.get_stick_x().abs() > 0.05 {
            touch_act.get_stick_x()
        } else if touch_active {
            virt_axis.get_x()
        } else {
            0.0
        };
        let stick_y: f32 = if touch_act.get_stick_y().abs() > 0.05 {
            touch_act.get_stick_y()
        } else if touch_active {
            virt_axis.get_y()
        } else {
            0.0
        };
        if stick_x.hypot(stick_y) > 0.08 {
            wx += right_x * stick_x - fwd_x * stick_y;
            wz += right_z * stick_x - fwd_z * stick_y;
        }
        let wlen: f32 = wx.hypot(wz);
        let wish_dir: [f32; 3] = if wlen > 1e-4 {
            [wx / wlen, 0.0, wz / wlen]
        } else {
            [0.0; 3]
        };
        let stick_sprint: bool = touch_active && stick_y <= -0.75 && stick_x.hypot(stick_y) >= 0.85;
        let shift: bool = input.get_modifiers().get_shift();
        let ctrl: bool = input.get_modifiers().get_ctrl() || touch_act.get_sneak_down();
        let space: bool = input.is_key_down(KeyCode::Space) || touch_act.get_jump_down();
        if input.is_key_just_pressed(KeyCode::Space) || touch_act.get_jump_just() {
            self.set_jump_buffer_timer(0.12);
        }
        if self.get_on_ground() {
            self.set_coyote_timer(0.12);
        }
        self.set_sneaking(ctrl && !self.get_fly_mode());
        let mut pos_mut: [f32; 3] = self.get_pos();
        let mut vel_mut: [f32; 3] = self.get_vel();
        let body_block: BlockId = self.get_world().get_block(
            pos_mut[0].floor() as i32,
            (pos_mut[1] + 0.4).floor() as i32,
            pos_mut[2].floor() as i32,
        );
        let in_water: bool = body_block == BlockId::Water;
        self.set_in_water(in_water);
        let eye: [f32; 3] = self.eye_position();
        let eyes_in_water: bool = self.get_world().get_block(
            eye[0].floor() as i32,
            eye[1].floor() as i32,
            eye[2].floor() as i32,
        ) == BlockId::Water;
        self.set_eyes_in_water(eyes_in_water);
        let motion_in: PlayerMotionInput = PlayerMotionInput {
            wish_dir,
            jump: space,
            jump_buffered: self.get_jump_buffer_timer() > 0.0,
            coyote_active: self.get_coyote_timer() > 0.0,
            sneak: self.get_sneaking(),
            sprint: shift || self.get_input_mc().get_sprinting_latch() || stick_sprint,
            flying: self.get_fly_mode() || self.get_mode().is_spectator(),
            in_water,
            fly_up: space,
            fly_down: ctrl,
        };
        let motion: PlayerMotionResult = if self.get_mode().is_spectator() {
            step_spectator_motion(
                &mut pos_mut,
                &mut vel_mut,
                safe_dt,
                motion_in.get_wish_dir(),
                motion_in.get_sprint(),
                motion_in.get_fly_up(),
                motion_in.get_fly_down(),
            );
            PlayerMotionResult::new(
                false,
                0.0,
                BlockId::Air,
                0.0,
                false,
                false,
                motion_in.get_sprint(),
            )
        } else {
            step_player_physics(
                &mut pos_mut,
                &mut vel_mut,
                self.get_on_ground(),
                in_water,
                safe_dt,
                &motion_in,
                self.get_world(),
            )
        };
        let speed_mul: f32 = self.get_status_effects().speed_multiplier();
        let lev_vy: f32 = self.get_status_effects().levitation_vy();
        let slow_fall: bool = self.get_status_effects().has_slow_falling();
        if (speed_mul - 1.0).abs() > 0.01 {
            vel_mut[0] *= speed_mul.min(1.45);
            vel_mut[2] *= speed_mul.min(1.45);
        }
        if lev_vy > 0.0 && !self.get_fly_mode() {
            vel_mut[1] = lev_vy;
        } else if slow_fall && vel_mut[1] < -2.2 && !self.get_fly_mode() {
            vel_mut[1] = -2.2;
        }
        if pos_mut[1] < -12.0 {
            let safe_sp: [f32; 3] = self
                .get_world()
                .spawn_position_for(self.get_world().active_dimension());
            pos_mut = safe_sp;
            vel_mut = [0.0; 3];
            self.get_mut_command_bar().show_toast(TOAST_VOID_RESCUE_ZH);
        }
        self.set_pos(pos_mut);
        let standing_block: BlockId = self.get_world().get_block(
            pos_mut[0].floor() as i32,
            (pos_mut[1] + 0.5).floor() as i32,
            pos_mut[2].floor() as i32,
        );
        if standing_block.is_portal() && self.get_portal_cooldown() <= 0.0 {
            let cur_dim: DimensionId = self.get_world().active_dimension();
            let dest_dim: DimensionId = match standing_block {
                BlockId::NetherPortal => {
                    if cur_dim == DimensionId::Nether {
                        DimensionId::Overworld
                    } else {
                        DimensionId::Nether
                    }
                }
                BlockId::HeavenPortal => {
                    if cur_dim == DimensionId::Heaven {
                        DimensionId::Overworld
                    } else {
                        DimensionId::Heaven
                    }
                }
                BlockId::EndPortal => {
                    if cur_dim == DimensionId::End {
                        DimensionId::Overworld
                    } else {
                        DimensionId::End
                    }
                }
                _ => cur_dim,
            };
            if dest_dim != cur_dim {
                self.switch_to_dimension(dest_dim);
                return;
            }
        }
        let dist_spawn: f32 = (pos_mut[0] - 12.5).hypot(pos_mut[2] - 5.5);
        if dist_spawn > self.get_max_explore_dist() {
            self.set_max_explore_dist(dist_spawn);
            if dist_spawn >= 65.0 && self.get_quests_completed() == 2 {
                self.check_quests();
            }
        }
        self.set_vel(vel_mut);
        self.set_on_ground(motion.get_on_ground());
        self.set_is_sprinting(motion.get_is_sprinting());
        if motion.get_jumped() {
            self.set_coyote_timer(0.0);
            self.set_jump_buffer_timer(0.0);
            self.get_mut_audio().play(SoundEvent::Step(
                motion.get_stepped_block().sound_material(),
            ));
        }
        if motion.get_entered_water() {
            self.get_mut_vfx().spawn_water_splash(pos_mut);
            self.get_mut_audio().play(SoundEvent::Splash);
        }
        if motion.get_fall_impact_speed() > 5.5 {
            let impact: f32 = motion.get_fall_impact_speed();
            self.set_landing_dip((impact * 0.016).min(0.24));
            self.get_mut_vfx()
                .spawn_landing_dust(pos_mut, motion.get_stepped_block(), impact);
            self.get_mut_audio().play(SoundEvent::Step(
                motion.get_stepped_block().sound_material(),
            ));
            if self.get_mode().is_survival_like()
                && impact > 12.5
                && !self.get_status_effects().has_slow_falling()
            {
                let ff_red: f32 = self.get_inventory().total_feather_falling_reduction();
                let dmg: f32 = (((impact - 11.5) * 0.75).min(12.0) * (1.0 - ff_red)).max(0.0);
                if dmg > 0.25 {
                    self.apply_player_damage(dmg, TOAST_FALL_DEATH_ZH, false);
                }
            }
        }
        if motion.get_on_ground() && motion.get_moved_dist() > 1e-4 {
            let phase_mul: f32 = if motion.get_is_sprinting() { 2.7 } else { 2.2 };
            self.set_walk_phase(self.get_walk_phase() + motion.get_moved_dist() * phase_mul);
            let accum: f32 = self.get_step_accum() + motion.get_moved_dist();
            let step_stride: f32 = if motion.get_is_sprinting() { 1.7 } else { 2.1 };
            if accum >= step_stride {
                self.set_step_accum(0.0);
                self.get_mut_audio().play(SoundEvent::Step(
                    motion.get_stepped_block().sound_material(),
                ));
            } else {
                self.set_step_accum(accum);
            }
            if motion.get_is_sprinting() {
                let sd: f32 = self.get_sprint_dust_timer() - safe_dt;
                if sd <= 0.0 {
                    self.set_sprint_dust_timer(0.08);
                    self.get_mut_vfx()
                        .spawn_sprint_dust(pos_mut, motion.get_stepped_block());
                } else {
                    self.set_sprint_dust_timer(sd);
                }
            }
        }
        if self.get_mode().is_survival_like() {
            let mut hunger_drain: f32 = 0.0;
            if motion.get_is_sprinting() && motion.get_moved_dist() > 1e-4 {
                hunger_drain += safe_dt * 0.14;
            }
            if motion.get_jumped() {
                hunger_drain += 0.08;
            }
            if eyes_in_water && !self.get_status_effects().has_water_breathing() {
                let oxy: f32 = (self.get_oxygen() - safe_dt * 1.1).max(0.0);
                self.set_oxygen(oxy);
                if oxy <= 0.0 {
                    let dt_drown: f32 = self.get_drown_timer() + safe_dt;
                    if dt_drown >= 1.0 {
                        self.set_drown_timer(dt_drown - 1.0);
                        self.apply_player_damage(2.0, TOAST_DROWN_DEATH_ZH, true);
                    } else {
                        self.set_drown_timer(dt_drown);
                    }
                }
            } else {
                self.set_oxygen((self.get_oxygen() + safe_dt * 3.0).min(10.0));
                self.set_drown_timer(0.0);
            }
            let feet_block: BlockId = self.get_world().get_block(
                pos_mut[0].floor() as i32,
                pos_mut[1].floor() as i32,
                pos_mut[2].floor() as i32,
            );
            let in_lava: bool = body_block == BlockId::Lava || feet_block == BlockId::Lava;
            let fire_res: bool = self.get_status_effects().has_fire_resistance();
            if in_water || fire_res {
                self.set_burn_timer(0.0);
            } else if in_lava {
                self.set_burn_timer(4.5);
            }
            if self.get_burn_timer() > 0.0 {
                self.set_burn_timer((self.get_burn_timer() - safe_dt).max(0.0));
                let burn_dps: f32 = if in_lava { 4.5 } else { 2.0 };
                self.apply_player_damage(burn_dps * safe_dt, TOAST_BURN_DEATH_ZH, false);
            }
            if self.get_health() < 20.0 && self.get_hunger() > 14.0 {
                let regen_rate: f32 = if self.get_saturation() > 0.5 {
                    0.85
                } else {
                    0.45
                };
                self.set_health((self.get_health() + safe_dt * regen_rate).min(20.0));
                hunger_drain += safe_dt * 0.10;
            }
            if hunger_drain > 0.0 {
                let sat: f32 = self.get_saturation();
                if sat >= hunger_drain {
                    self.set_saturation(sat - hunger_drain);
                } else {
                    let rem: f32 = hunger_drain - sat;
                    self.set_saturation(0.0);
                    self.set_hunger((self.get_hunger() - rem).max(0.0));
                }
            }
            if self.get_hunger() <= 0.05 {
                let st: f32 = self.get_starve_timer() + safe_dt;
                if st >= 2.0 {
                    self.set_starve_timer(st - 2.0);
                    self.apply_player_damage(1.0, TOAST_STARVE_DEATH_ZH, true);
                } else {
                    self.set_starve_timer(st);
                }
            } else {
                self.set_starve_timer(0.0);
            }
        }
        let primary_down: bool = if touch_active {
            touch_act.get_attack_down()
        } else {
            input.is_button_down(PointerButton::Primary)
        };
        let primary_just: bool = if touch_active {
            touch_act.get_attack_just()
        } else {
            input.is_button_just_pressed(PointerButton::Primary)
        };
        let secondary_down: bool = if touch_active {
            touch_act.get_use_down()
        } else {
            input.is_button_down(PointerButton::Secondary)
        };
        let secondary_just: bool = if touch_active {
            touch_act.get_use_just()
        } else {
            input.is_button_just_pressed(PointerButton::Secondary)
        };
        self.handle_block_interaction(
            safe_dt,
            primary_down,
            primary_just,
            secondary_down,
            secondary_just,
        );
    }

    /// Renders the Metal PBR 3D scene (or headless sky preview), particles, avatar, HUD, and modals.
    ///
    /// # Arguments
    ///
    /// - `f32` - Interpolation alpha between simulation ticks.
    /// - `&mut GameRenderContext<'_>` - Active frame render context.
    fn render(&mut self, _alpha: f32, ctx: &mut GameRenderContext<'_>) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let now: Instant = Instant::now();
            let elapsed: f32 = now
                .duration_since(self.get_last_frame_instant())
                .as_secs_f32();
            self.set_last_frame_instant(now);
            if elapsed > 1e-4 && elapsed < 1.0 {
                let inst_fps: f32 = 1.0 / elapsed;
                self.set_fps(self.get_fps() * 0.90 + inst_fps * 0.10);
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(perf) = window().and_then(|w: Window| w.performance()) {
                let now_ms: f64 = perf.now();
                let prev_ms: f64 = self.get_last_frame_ms();
                self.set_last_frame_ms(now_ms);
                if prev_ms > 0.0 && now_ms > prev_ms {
                    let elapsed: f32 = ((now_ms - prev_ms) / 1000.0) as f32;
                    if elapsed > 1e-4 && elapsed < 1.0 {
                        let inst_fps: f32 = 1.0 / elapsed;
                        self.set_fps(self.get_fps() * 0.90 + inst_fps * 0.10);
                    }
                }
            }
        }
        let vp: Size = ctx.viewport_size();
        let vp_w: f32 = vp.get_width().max(64.0);
        let vp_h: f32 = vp.get_height().max(64.0);
        self.set_last_vp_w(vp_w);
        self.set_last_vp_h(vp_h);
        let top_inset: f32 = self.effective_safe_top(vp_w, vp_h);
        let bottom_inset: f32 = self.effective_safe_bottom(vp_h);
        self.set_safe_top(top_inset);
        self.set_safe_bottom(bottom_inset);
        let metal_active: bool = ctx.is_direct_gpu_active();
        self.set_using_metal_gpu(metal_active);
        let title_cam: bool = self.is_title_camera();
        if metal_active {
            let rig: CameraRig = if title_cam {
                self.title_orbital_rig()
            } else {
                let bob: f32 = if self.get_on_ground() && !self.get_fly_mode() {
                    self.get_walk_phase().sin()
                        * if self.get_is_sprinting() {
                            0.062
                        } else {
                            0.045
                        }
                } else {
                    0.0
                };
                compute_camera_rig(
                    self.eye_position(),
                    self.look_dir(),
                    self.get_perspective(),
                    bob,
                    self.get_landing_dip() + self.get_camera_punch(),
                    self.get_world(),
                )
            };
            let held_item_3d: Option<(HotbarItem, HeldItemAnim)> = if !title_cam
                && self.get_perspective() == CameraPerspective::FirstPerson
                && self.get_show_hud()
                && !self.get_mode().is_spectator()
            {
                self.selected_stack().map(|st: ItemStack| {
                    (
                        st.get_item(),
                        HeldItemAnim::new(
                            self.get_walk_phase(),
                            self.get_swing_t(),
                            self.get_is_sprinting(),
                            self.get_anim_time(),
                            self.get_bow_charge(),
                            self.get_equip_t(),
                        ),
                    )
                })
            } else {
                None
            };
            let params: SceneRenderParams = SceneRenderParams {
                vp_w,
                vp_h,
                rig,
                fov_deg: if title_cam {
                    62.0
                } else {
                    self.get_current_fov()
                },
                underwater: !title_cam && self.get_eyes_in_water(),
                target_hit: if title_cam {
                    None
                } else {
                    self.get_target_hit()
                },
                mining_progress: if title_cam {
                    0.0
                } else {
                    self.get_mining_progress()
                },
                time_of_day: self.get_time_of_day(),
                anim_time: self.get_anim_time(),
                weather: self.get_weather(),
                shader_preset: self.get_shader_preset(),
                lightning_flash: self.get_lightning_flash(),
                held_item_3d,
            };
            let mut gpu: GpuVoxelRenderer = take(self.get_mut_gpu_renderer());
            let stats: RenderStats = gpu.submit(
                ctx,
                self.get_world(),
                self.get_mobs(),
                self.get_ballistics(),
                params,
            );
            let vp_mat: [f32; 16] = gpu.last_view_proj();
            self.set_gpu_renderer(gpu);
            self.set_last_render_stats(stats);
            self.get_vfx().render(ctx, vp_w, vp_h, &vp_mat);
            if !title_cam
                && self.get_perspective() != CameraPerspective::FirstPerson
                && !self.get_mode().is_spectator()
            {
                draw_third_person_avatar(
                    ctx,
                    [vp_w, vp_h],
                    &vp_mat,
                    self.get_pos(),
                    [self.get_yaw(), self.get_walk_phase(), self.get_swing_t()],
                    self.get_sneaking(),
                );
            }
        } else {
            let rw: u32 = (vp_w.round() as u32).clamp(64, 640);
            let rh: u32 = (vp_h.round() as u32).clamp(64, 360);
            let fence: u64 = self.get_headless_fence().saturating_add(1);
            self.set_headless_fence(fence);
            let tod: f32 = self.get_time_of_day();
            let rain: bool = self.get_weather().is_precipitating();
            let pool: &mut RenderBufferPool =
                self.get_mut_headless_pool().get_or_insert_with(|| {
                    let p: RenderBufferPool = RenderBufferPool::with_capacity(2);
                    p.preallocate(rw, rh);
                    p
                });
            if let Some(mut lease) = pool.acquire(rw, rh, fence) {
                let needed: usize = (rw as usize) * (rh as usize) * 4;
                let pixels: &mut Vec<u8> = lease.get_mut_pixels();
                pixels.resize(needed, 255);
                render_headless_sky_preview(pixels, rw, rh, tod, rain);
                ctx.blit_pooled_frame(Rect::new(0.0, 0.0, vp_w, vp_h), &lease);
                lease.submit_in_flight();
                let _: usize = pool.retire_fence(fence);
            }
        }
        if !title_cam && self.get_show_hud() {
            self.draw_hud(ctx, vp_w, vp_h);
        }
        if self.get_ui_screen() != UiScreen::Playing {
            let snap: MenuStateSnapshot = self.menu_snapshot();
            draw_game_menu(
                ctx,
                vp_w,
                vp_h,
                self.get_last_pointer(),
                &snap,
                self.get_cached_worlds(),
                self.get_world_draft(),
            );
        }
        self.get_inventory_ui().draw(
            ctx,
            [vp_w, vp_h],
            self.get_last_pointer(),
            self.get_mode(),
            self.get_inventory(),
            self.get_block_entities(),
        );
        let toast_top: f32 = if cfg!(target_os = "macos") && !self.is_touch_active() {
            self.get_safe_top().max(26.0)
        } else {
            self.get_safe_top()
        };
        let boss_active: bool = !title_cam
            && self.get_show_hud()
            && self.get_mobs().active_boss_bar(self.get_pos()).is_some();
        if !title_cam && self.get_show_hud() && self.is_touch_active() {
            let tlay: TouchHudLayout =
                compute_touch_hud_layout(vp_w, vp_h, toast_top, self.get_safe_bottom());
            let status_approx: Rect = Rect::new(
                10.0,
                toast_top + 10.0,
                (tlay.get_page_btn().get_x() - 18.0).max(120.0),
                28.0,
            );
            let mhud: MobileHudRects =
                compute_mobile_hud_rects(vp_w, vp_h, toast_top, status_approx, tlay);
            let mobile_toast_y: f32 = if boss_active {
                if vp_w < 640.0 {
                    let map_bot: f32 =
                        mhud.get_minimap_rect().get_y() + mhud.get_minimap_rect().get_height();
                    let aim_bot: f32 =
                        mhud.get_aim_rect().get_y() + mhud.get_aim_rect().get_height();
                    map_bot.max(aim_bot) + 52.0
                } else {
                    mhud.get_compass_rect().get_y() + mhud.get_compass_rect().get_height() + 52.0
                }
            } else {
                mhud.get_toast_y()
            };
            self.get_command_bar()
                .draw_at_toast_y(ctx, vp_w, vp_h, mobile_toast_y);
        } else if boss_active {
            self.get_command_bar()
                .draw_at_toast_y(ctx, vp_w, vp_h, toast_top + 114.0);
        } else {
            self.get_command_bar().draw(ctx, vp_w, vp_h, toast_top);
        }
    }
}
