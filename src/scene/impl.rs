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
        let is_mobile_os: bool = cfg!(any(target_os = "ios", target_os = "android"));
        let preload_r: i32 = if headless {
            1
        } else if is_mobile_os || mobile_preview {
            2
        } else if cfg!(target_arch = "wasm32") {
            5
        } else {
            10
        };
        let mut world: InfiniteWorld = InfiniteWorld::new(WORLD_SEED, preload_r);
        if !headless && (mobile_preview || is_mobile_os) {
            world.set_render_radius(5);
        }
        let spawn: [f32; 3] = world.spawn_position();
        let mut mobs: MobSystem = MobSystem::new(WORLD_SEED);
        mobs.populate_initial(&world, spawn);
        let hotbar_pages: [[HotbarItem; 9]; 3] = HOTBAR_PAGES;
        let mut hotbar_counts: [[u16; 9]; 3] = [[0; 9]; 3];
        for (pi, page) in hotbar_pages.iter().enumerate() {
            for (si, &item) in page.iter().enumerate() {
                hotbar_counts[pi][si] = if item.max_stack() == 1 { 1 } else { 32 };
            }
        }
        let hotbar_icons: Vec<Vec<ImageBuffer>> = hotbar_pages
            .iter()
            .map(|page: &[HotbarItem; 9]| {
                page.iter()
                    .map(|&item: &HotbarItem| build_item_icon(item))
                    .collect()
            })
            .collect();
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
            TouchControlMode::Auto
        };
        let (init_w, init_h): (f32, f32) = if mobile_preview {
            (844.0, 390.0)
        } else {
            (1280.0, 720.0)
        };
        Self {
            world,
            headless_pool,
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
            health: 20.0,
            hunger: 20.0,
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
            coyote_timer: 0.0,
            jump_buffer_timer: 0.0,
            current_fov: 70.0,
            sprint_dust_timer: 0.0,
            mining_chip_timer: 0.0,
            hotbar_pages,
            hotbar_counts,
            hotbar_icons,
            hotbar_page: 0,
            selected_slot: 0,
            offhand_item: None,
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
            audio: SpatialAudio::create(headless),
            time_of_day: 0.06,
            anim_time: 0.0,
            ambient_timer: 5.0,
            raining: false,
            show_hud: true,
            show_f3: false,
            ui_screen: UiScreen::MainMenu,
            menu_return_screen: UiScreen::MainMenu,
            mouse_sens_scale: 1.0,
            audio_muted: false,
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
            touch_mode,
            touch_ctrl: TouchController::new(),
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
            .safe_area_signal
            .as_ref()
            .map(|sig: &Signal<SafeAreaInsets>| sig.get_untracked().get_top())
            .filter(|v: &f32| v.is_finite() && *v > 0.0)
            .unwrap_or(0.0);
        resolve_safe_top_inset(live, vp_w, vp_h, self.is_touch_active())
    }

    /// Returns the currently selected hotbar item.
    ///
    /// # Returns
    ///
    /// - `HotbarItem` - Active hotbar item.
    fn selected_item(&self) -> HotbarItem {
        self.get_hotbar_pages()[self.get_hotbar_page() % 3][self.get_selected_slot() % 9]
    }

    /// Returns a cloned icon for the currently selected hotbar item.
    ///
    /// # Returns
    ///
    /// - `ImageBuffer` - Selected item icon buffer.
    fn selected_icon(&self) -> ImageBuffer {
        self.get_hotbar_icons()[self.get_hotbar_page() % 3][self.get_selected_slot() % 9].clone()
    }

    /// Replaces the currently selected hotbar slot with a new item and regenerates its icon.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - New item to equip in the active slot.
    fn set_selected_item(&mut self, item: HotbarItem) {
        let p: usize = self.get_hotbar_page() % 3;
        let s: usize = self.get_selected_slot() % 9;
        let mut pages: [[HotbarItem; 9]; 3] = self.get_hotbar_pages();
        pages[p][s] = item;
        self.set_hotbar_pages(pages);
        self.get_mut_hotbar_icons()[p][s] = build_item_icon(item);
    }

    /// Returns the item stack count stored in the currently selected hotbar slot.
    ///
    /// # Returns
    ///
    /// - `u16` - Stack count for the active slot.
    fn selected_count(&self) -> u16 {
        self.get_hotbar_counts()[self.get_hotbar_page() % 3][self.get_selected_slot() % 9]
    }

    /// Sets the item stack count stored in the currently selected hotbar slot.
    ///
    /// # Arguments
    ///
    /// - `u16` - New stack count.
    fn set_selected_count(&mut self, count: u16) {
        let p: usize = self.get_hotbar_page() % 3;
        let s: usize = self.get_selected_slot() % 9;
        let mut counts: [[u16; 9]; 3] = self.get_hotbar_counts();
        counts[p][s] = count;
        self.set_hotbar_counts(counts);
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

    /// Collects items into matching or empty hotbar slots up to stack limits.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Item kind being collected.
    /// - `u16` - Number of items to add.
    ///
    /// # Returns
    ///
    /// - `u16` - Total quantity actually added to the hotbar.
    fn collect_item(&mut self, item: HotbarItem, amount: u16) -> u16 {
        let max_s: u16 = item.max_stack();
        let mut pages: [[HotbarItem; 9]; 3] = self.get_hotbar_pages();
        let mut counts: [[u16; 9]; 3] = self.get_hotbar_counts();
        let mut remaining: u16 = amount;
        for (pi, page) in pages.iter().enumerate() {
            for (si, &slot_item) in page.iter().enumerate() {
                if slot_item == item && counts[pi][si] < max_s && remaining > 0 {
                    let add: u16 = (max_s - counts[pi][si]).min(remaining);
                    counts[pi][si] += add;
                    remaining -= add;
                }
            }
        }
        if remaining > 0 {
            'outer: for (pi, page) in pages.iter_mut().enumerate() {
                for (si, slot_item) in page.iter_mut().enumerate() {
                    if counts[pi][si] == 0 {
                        let add: u16 = max_s.min(remaining);
                        *slot_item = item;
                        counts[pi][si] = add;
                        self.get_mut_hotbar_icons()[pi][si] = build_item_icon(item);
                        remaining -= add;
                        if remaining == 0 {
                            break 'outer;
                        }
                    }
                }
            }
        }
        self.set_hotbar_pages(pages);
        self.set_hotbar_counts(counts);
        amount.saturating_sub(remaining)
    }

    /// Counts the total quantity of an item across all three hotbar pages.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Item kind to count.
    ///
    /// # Returns
    ///
    /// - `u16` - Total count available.
    fn count_item(&self, item: HotbarItem) -> u16 {
        let pages: [[HotbarItem; 9]; 3] = self.get_hotbar_pages();
        let counts: [[u16; 9]; 3] = self.get_hotbar_counts();
        let mut total: u16 = 0;
        for (pi, page) in pages.iter().enumerate() {
            for (si, &slot_item) in page.iter().enumerate() {
                if slot_item == item {
                    total = total.saturating_add(counts[pi][si]);
                }
            }
        }
        total
    }

    /// Consumes a required quantity of an item across all hotbar slots.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Item kind to consume.
    /// - `u16` - Required quantity.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when enough items existed and were deducted.
    fn consume_item(&mut self, item: HotbarItem, need: u16) -> bool {
        if self.count_item(item) < need {
            return false;
        }
        let pages: [[HotbarItem; 9]; 3] = self.get_hotbar_pages();
        let mut counts: [[u16; 9]; 3] = self.get_hotbar_counts();
        let mut rem: u16 = need;
        for (pi, page) in pages.iter().enumerate() {
            for (si, &slot_item) in page.iter().enumerate() {
                if slot_item == item && counts[pi][si] > 0 && rem > 0 {
                    let take_n: u16 = counts[pi][si].min(rem);
                    counts[pi][si] -= take_n;
                    rem -= take_n;
                }
            }
        }
        self.set_hotbar_counts(counts);
        true
    }

    /// Executes a quick crafting recipe from the inventory crafting strip.
    ///
    /// # Arguments
    ///
    /// - `usize` - Index into [`CRAFTING_RECIPES`].
    fn try_craft_recipe(&mut self, recipe_idx: usize) {
        let Some(recipe) = CRAFTING_RECIPES.get(recipe_idx) else {
            return;
        };
        let (in_a, cnt_a): (HotbarItem, u16) = recipe.get_input_a();
        if self.get_mode() == GameMode::Survival {
            if self.count_item(in_a) < cnt_a {
                self.get_mut_command_bar()
                    .show_toast(TOAST_CRAFT_MISSING_ZH);
                return;
            }
            if let Some((in_b, cnt_b)) = recipe.get_input_b()
                && self.count_item(in_b) < cnt_b
            {
                self.get_mut_command_bar()
                    .show_toast(TOAST_CRAFT_MISSING_ZH);
                return;
            }
            let _: bool = self.consume_item(in_a, cnt_a);
            if let Some((in_b, cnt_b)) = recipe.get_input_b() {
                let _: bool = self.consume_item(in_b, cnt_b);
            }
        }
        let (out_item, out_cnt): (HotbarItem, u16) = recipe.get_output();
        let added: u16 = self.collect_item(out_item, out_cnt);
        if added == 0 {
            self.set_selected_item(out_item);
            self.set_selected_count(out_cnt.min(out_item.max_stack()));
        }
        self.set_items_crafted(self.get_items_crafted().saturating_add(1));
        if self.get_mode() == GameMode::Survival {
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
                    "{QUEST_HEADER_ZH} 2/6: 按E工作台合成 1 次 ({}/1)",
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
                "★ 成就达成[初露锋芒]: 奖励 红苹果 x4 + 1级经验"
            }
            1 => {
                let _: u16 = self.collect_item(HotbarItem::CookedSteak, 4);
                "★ 成就达成[合成工匠]: 奖励 熟牛排 x4 + 1级经验"
            }
            2 => {
                let _: u16 = self.collect_item(HotbarItem::WindCharge, 8);
                "★ 成就达成[遗迹行者]: 奖励 风弹 x8 + 1级经验"
            }
            3 => {
                let _: u16 = self.collect_item(HotbarItem::Block(BlockId::Lantern), 8);
                "★ 成就达成[荒野猎手]: 奖励 灯笼 x8 + 1级经验"
            }
            4 => {
                let _: u16 = self.collect_item(HotbarItem::Block(BlockId::DiamondOre), 4);
                self.add_xp(1.0);
                "★ 成就达成[秘宝猎人]: 奖励 钻石矿 x4 + 2级经验"
            }
            _ => {
                self.set_health(20.0);
                self.set_hunger(20.0);
                self.add_xp(2.0);
                "★ 成就达成[建筑大师]: 全状态回复 + 3级经验"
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
            render_radius: self.get_world().get_render_radius(),
            mouse_sens_scale: self.get_mouse_sens_scale(),
            muted: self.get_audio_muted(),
            raining: self.get_raining(),
            time_label: self.time_label_zh(),
            touch_mode: self.get_touch_mode(),
            touch_active: self.is_touch_active(),
            fps: self.get_fps(),
            loaded_chunks: self.get_world().loaded_chunk_count(),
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
        screen == UiScreen::MainMenu || on_sub_from_main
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

    /// Executes an interactive button action emitted by the title, pause, or settings menu.
    ///
    /// # Arguments
    ///
    /// - `MenuAction` - Clicked menu action.
    fn apply_menu_action(&mut self, action: MenuAction) {
        match action {
            MenuAction::StartSurvival => {
                self.set_mode(GameMode::Survival);
                self.set_fly_mode(false);
                self.set_ui_screen(UiScreen::Playing);
                self.get_mut_touch_ctrl().reset();
                if !self.is_touch_active() {
                    self.get_mut_mouse_lock().lock();
                }
                self.get_mut_command_bar().show_toast(TOAST_SURVIVAL_ZH);
            }
            MenuAction::StartCreative => {
                self.set_mode(GameMode::Creative);
                self.set_ui_screen(UiScreen::Playing);
                self.get_mut_touch_ctrl().reset();
                if !self.is_touch_active() {
                    self.get_mut_mouse_lock().lock();
                }
                self.get_mut_command_bar().show_toast(TOAST_CREATIVE_ZH);
            }
            MenuAction::ResumeGame => {
                self.set_ui_screen(UiScreen::Playing);
                self.get_mut_touch_ctrl().reset();
                if !self.is_touch_active() {
                    self.get_mut_mouse_lock().lock();
                }
            }
            MenuAction::ToggleGameMode => {
                let next_mode: GameMode = match self.get_mode() {
                    GameMode::Creative => {
                        self.set_fly_mode(false);
                        GameMode::Survival
                    }
                    GameMode::Survival => GameMode::Creative,
                };
                self.set_mode(next_mode);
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
            }
            MenuAction::RadiusUp => {
                let r: i32 = (self.get_world().get_render_radius() + 2).min(28);
                self.get_mut_world().set_render_radius(r);
            }
            MenuAction::SensDown => {
                let next: f32 = ((self.get_mouse_sens_scale() - 0.1) * 10.0).round() / 10.0;
                self.set_mouse_sens_scale(next.clamp(0.4, 2.5));
            }
            MenuAction::SensUp => {
                let next: f32 = ((self.get_mouse_sens_scale() + 0.1) * 10.0).round() / 10.0;
                self.set_mouse_sens_scale(next.clamp(0.4, 2.5));
            }
            MenuAction::ToggleMute => {
                let muted: bool = self.get_mut_audio().toggle_mute();
                self.set_audio_muted(muted);
            }
            MenuAction::ToggleWeather => {
                self.set_raining(!self.get_raining());
            }
            MenuAction::CycleTime => {
                self.set_time_of_day((self.get_time_of_day() + 0.25).rem_euclid(1.0));
            }
            MenuAction::CycleTouchMode => {
                let next: TouchControlMode = self.get_touch_mode().next();
                self.set_touch_mode(next);
                self.get_mut_touch_ctrl().reset();
                if self.is_touch_active() && self.get_mouse_lock().is_locked() {
                    self.get_mut_mouse_lock().unlock();
                }
            }
            MenuAction::QuitGame => {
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
                self.get_mut_command_bar().show_toast(TOAST_CREATIVE_ZH);
            }
            SlashCommand::GamemodeSurvival => {
                self.set_mode(GameMode::Survival);
                self.set_fly_mode(false);
                self.get_mut_command_bar().show_toast(TOAST_SURVIVAL_ZH);
            }
            SlashCommand::TimeSet(t) => {
                self.set_time_of_day(t);
                let label: &'static str = self.time_label_zh();
                self.get_mut_command_bar()
                    .show_toast(format!("时间已设为 {label}"));
            }
            SlashCommand::WeatherClear => {
                self.set_raining(false);
                self.get_mut_command_bar()
                    .show_toast(TOAST_WEATHER_CLEAR_ZH);
            }
            SlashCommand::WeatherRain => {
                self.set_raining(true);
                self.get_mut_command_bar().show_toast(TOAST_WEATHER_RAIN_ZH);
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
                    self.set_selected_item(item);
                    self.set_selected_count(qty);
                }
                self.get_mut_command_bar()
                    .show_toast(format!("已获得 {} x{qty}", item.name_zh()));
            }
            SlashCommand::Heal => {
                self.set_health(20.0);
                self.set_hunger(20.0);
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
            SlashCommand::ClearInventory => {
                let pages: [[HotbarItem; 9]; 3] = self.get_hotbar_pages();
                let mut counts: [[u16; 9]; 3] = self.get_hotbar_counts();
                for (pi, page) in pages.iter().enumerate() {
                    for (si, &item) in page.iter().enumerate() {
                        if item.max_stack() > 1 {
                            counts[pi][si] = 0;
                        }
                    }
                }
                self.set_hotbar_counts(counts);
                self.get_mut_command_bar().show_toast(TOAST_CLEARED_ZH);
            }
            SlashCommand::KillSelf => {
                self.respawn_player(TOAST_RESPAWN_ZH);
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
            self.add_xp(0.18);
            let feed: f32 = hit.get_kind().hunger_reward();
            if self.get_mode() == GameMode::Survival && feed > 0.0 {
                self.set_hunger((self.get_hunger() + feed).min(20.0));
            }
            self.get_mut_command_bar().show_toast(format!(
                "击败了 {} · 掉落 {}",
                hit.get_kind().name_zh(),
                loot.name_zh()
            ));
            self.check_quests();
        }
    }

    /// Processes primary melee/mining and secondary placement/tool interactions.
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
        if primary_just {
            let dmg: f32 = self.selected_item().melee_damage();
            let is_crit: bool = !self.get_on_ground() && self.get_vel()[1] < -0.5;
            let final_dmg: f32 = if is_crit { dmg * 1.5 } else { dmg };
            if let Some(hit) = self.get_mut_mobs().try_melee_hit(eye, dir, 4.4, final_dmg) {
                self.set_swing_t(1.0);
                self.set_camera_punch(0.075);
                self.handle_mob_hit_reward(hit, is_crit);
                self.set_place_cooldown(0.20);
                return;
            }
        }
        if primary_down {
            if let Some(hit) = self.get_target_hit() {
                if hit.get_block_id().is_breakable() {
                    if self.get_mode() == GameMode::Creative {
                        if primary_just || self.get_place_cooldown() <= 0.0 {
                            self.break_block(hit.get_block(), hit.get_block_id());
                            self.set_place_cooldown(0.16);
                        }
                    } else {
                        if self.get_mining_block() != Some(hit.get_block()) {
                            self.set_mining_block(Some(hit.get_block()));
                            self.set_mining_progress(0.0);
                        }
                        let duration: f32 = hit
                            .get_block_id()
                            .mining_time_secs(self.selected_item())
                            .max(0.08);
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
        if self.selected_item() == HotbarItem::Bow {
            if secondary_down {
                self.set_bow_drawing(true);
                let next_charge: f32 = (self.get_bow_charge() + dt * BOW_CHARGE_RATE).min(1.0);
                self.set_bow_charge(next_charge);
            } else if self.get_bow_drawing() {
                let charge: f32 = self.get_bow_charge();
                self.set_bow_drawing(false);
                self.set_bow_charge(0.0);
                if charge >= 0.08 {
                    let speed: f32 = 16.0 + 36.0 * charge;
                    let dmg: f32 = 3.0 + 9.0 * charge;
                    let is_crit: bool = charge >= 0.85;
                    self.get_mut_ballistics()
                        .spawn_charged_arrow(eye, dir, speed, true, dmg, is_crit);
                    self.set_swing_t(1.0);
                    self.set_camera_punch(0.025 + charge * 0.045);
                    self.get_mut_audio().play(SoundEvent::WindCharge);
                    self.set_place_cooldown(0.18);
                }
            }
        } else if self.get_bow_drawing() || self.get_bow_charge() > 0.0 {
            self.set_bow_drawing(false);
            self.set_bow_charge(0.0);
        }
        if secondary_just && self.get_place_cooldown() <= 0.0 {
            if self.selected_item() != HotbarItem::Bow {
                self.set_swing_t(1.0);
            }
            match self.selected_item() {
                HotbarItem::WindCharge => {
                    if self.get_mode() == GameMode::Survival && self.selected_count() == 0 {
                        self.get_mut_command_bar().show_toast(TOAST_NO_BLOCKS_ZH);
                        return;
                    }
                    self.get_mut_ballistics().spawn_wind_charge(eye, dir);
                    if self.get_mode() == GameMode::Survival {
                        self.set_selected_count(self.selected_count().saturating_sub(1));
                    }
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
                            if self.get_mode() == GameMode::Survival && self.selected_count() == 0 {
                                self.get_mut_command_bar().show_toast(TOAST_NO_BLOCKS_ZH);
                                return;
                            }
                            let nrm: [i32; 3] = hit.get_normal();
                            let px: i32 = blk[0] + nrm[0];
                            let py: i32 = blk[1] + nrm[1];
                            let pz: i32 = blk[2] + nrm[2];
                            let allow_overlap: bool = block_to_place.is_liquid()
                                || !block_intersects_player(px, py, pz, self.get_pos());
                            if allow_overlap
                                && self.get_mut_world().set_block(px, py, pz, block_to_place)
                            {
                                if self.get_mode() == GameMode::Survival {
                                    self.set_selected_count(
                                        self.selected_count().saturating_sub(1),
                                    );
                                }
                                self.set_blocks_placed(self.get_blocks_placed().saturating_add(1));
                                self.check_quests();
                                self.set_camera_punch(0.03);
                                self.get_mut_audio()
                                    .play(SoundEvent::Place(block_to_place.sound_material()));
                                let mut sim: FluidSimulator = take(self.get_mut_fluid_sim());
                                sim.notify_around(self.get_world(), px, py, pz);
                                self.set_fluid_sim(sim);
                                if block_to_place == BlockId::Sand {
                                    let mut wp: WorldPhysics = take(self.get_mut_world_physics());
                                    wp.check_gravity_column(self.get_mut_world(), px, py, pz);
                                    self.set_world_physics(wp);
                                }
                                self.set_place_cooldown(0.16);
                            }
                        }
                    }
                }
                HotbarItem::Bow => {}
                HotbarItem::Apple | HotbarItem::CookedSteak => {
                    let held: HotbarItem = self.selected_item();
                    if self.get_mode() == GameMode::Survival && self.selected_count() == 0 {
                        self.get_mut_command_bar().show_toast(TOAST_NO_BLOCKS_ZH);
                        return;
                    }
                    if let Some((feed, heal)) = held.food_stats() {
                        if self.get_mode() == GameMode::Survival {
                            self.set_selected_count(self.selected_count().saturating_sub(1));
                        }
                        self.set_hunger((self.get_hunger() + feed).min(20.0));
                        self.set_health((self.get_health() + heal).min(20.0));
                        self.get_mut_command_bar().show_toast(format!(
                            "食用了 {} (饥饿+{:.0} 生命+{:.0})",
                            held.name_zh(),
                            feed,
                            heal
                        ));
                        self.get_mut_audio().play(SoundEvent::HotbarClick);
                        self.set_place_cooldown(0.30);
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
                        self.set_selected_item(filled);
                        self.get_mut_audio().play(SoundEvent::Splash);
                        self.set_place_cooldown(0.25);
                    }
                }
                HotbarItem::WaterBucket | HotbarItem::LavaBucket => {
                    let fluid: BlockId = if self.selected_item() == HotbarItem::WaterBucket {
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
                        if self.get_mut_world().set_block(px, py, pz, fluid) {
                            let mut sim: FluidSimulator = take(self.get_mut_fluid_sim());
                            sim.notify_around(self.get_world(), px, py, pz);
                            self.set_fluid_sim(sim);
                            if self.get_mode() == GameMode::Survival {
                                self.set_selected_item(HotbarItem::EmptyBucket);
                            }
                            self.get_mut_audio().play(SoundEvent::Splash);
                            self.set_place_cooldown(0.25);
                        }
                    }
                }
                HotbarItem::DiamondSword
                | HotbarItem::DiamondPickaxe
                | HotbarItem::DiamondAxe
                | HotbarItem::DiamondShovel => {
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

    /// Breaks a block at world coordinates and spawns 3D dropped items, debris, and physics updates.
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
            if let Some(drop_item) = block.drop_item_with_seed(seed) {
                self.get_mut_ballistics()
                    .spawn_block_drop(drop_item, drop_center, seed);
            }
            let is_treasure: bool = matches!(
                block,
                BlockId::DiamondOre | BlockId::GoldOre | BlockId::Amethyst
            );
            if is_treasure {
                self.set_treasures_found(self.get_treasures_found().saturating_add(1));
                let bonus: HotbarItem = match block {
                    BlockId::DiamondOre => HotbarItem::CookedSteak,
                    BlockId::GoldOre => HotbarItem::Apple,
                    _ => HotbarItem::WindCharge,
                };
                self.get_mut_ballistics().spawn_block_drop(
                    bonus,
                    drop_center,
                    seed.wrapping_add(17),
                );
                self.add_xp(0.35);
                self.get_mut_command_bar().show_toast(format!(
                    "发现宝藏矿脉 {} · 额外掉落 {} + 大量经验",
                    block.name_zh(),
                    bonus.name_zh()
                ));
            }
            self.get_mut_audio()
                .play(SoundEvent::Break(block.sound_material()));
            let mut sim: FluidSimulator = take(self.get_mut_fluid_sim());
            sim.notify_around(self.get_world(), pos[0], pos[1], pos[2]);
            self.set_fluid_sim(sim);
            let mut wp: WorldPhysics = take(self.get_mut_world_physics());
            wp.check_gravity_column(self.get_mut_world(), pos[0], pos[1] + 1, pos[2]);
            self.set_world_physics(wp);
            if self.get_mode() == GameMode::Survival {
                self.add_xp(0.06);
            }
            self.check_quests();
        }
    }

    /// Draws the crosshair, status panel, hotbar, survival vitals, F3 overlay, and help modal.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active frame render context.
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    fn draw_hud(&self, ctx: &mut GameRenderContext<'_>, vp_w: f32, vp_h: f32) {
        let touch_active: bool = resolve_touch_active(self.get_touch_mode(), vp_w, vp_h);
        let locked: bool = self.get_mouse_lock().is_locked() || touch_active;
        let hud_body: Color = Color::rgba(38, 42, 48, 206);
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
        let weather_tag: &str = if self.get_raining() {
            TAG_RAIN_ZH
        } else {
            TAG_CLEAR_ZH
        };
        let pos: [f32; 3] = self.get_pos();
        let biome: BiomeId = self
            .get_world()
            .biome_at(pos[0].floor() as i32, pos[2].floor() as i32);
        let safe_top: f32 = self.get_safe_top();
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
            let fs: f32 = 11.5;
            let pad_x: f32 = 10.0;
            let ph: f32 = 28.0;
            let max_w: f32 = if touch_active {
                (vp_w - 180.0).max(120.0)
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
                "EuvCraft 1.21+ | {:.0} FPS | 29×512 PBR 无限世界 | {}{} | {} | {}",
                self.get_fps(),
                self.get_mode().name_zh(),
                fly_tag,
                self.time_label_zh(),
                weather_tag
            );
            let line2: String = format!(
                "X:{:.1} Y:{:.1} Z:{:.1} | {} | {} | 生物:{} | 区块:{}/{} | Shift疾跑 H帮助",
                pos[0],
                pos[1],
                pos[2],
                self.facing_label_zh(),
                biome.name_zh(),
                self.get_mobs().count(),
                self.get_last_render_stats().get_visible_chunks(),
                self.get_world().loaded_chunk_count()
            );
            let f1: f32 = 13.0;
            let f2: f32 = 12.0;
            let pad_x: f32 = 14.0;
            let pad_y: f32 = 9.0;
            let panel_w: f32 = estimate_scene_text_width(&line1, f1)
                .max(estimate_scene_text_width(&line2, f2))
                + pad_x * 2.0;
            let panel_h: f32 = pad_y * 2.0 + f1 * 1.25 + 6.0 + f2 * 1.25;
            let sy: f32 = safe_top + 14.0;
            let r: Rect = Rect::new(14.0, sy, panel_w.min(vp_w - 28.0), panel_h);
            draw_voxel_panel(ctx, r, hud_body, hud_hl, hud_sh, hud_out);
            ctx.draw_text(
                Point::new(14.0 + pad_x, sy + pad_y),
                line1,
                f1,
                Color::rgba(246, 250, 246, 248),
            );
            ctx.draw_text(
                Point::new(14.0 + pad_x, sy + pad_y + f1 * 1.25 + 6.0),
                line2,
                f2,
                Color::rgba(202, 214, 208, 240),
            );
            r
        };
        if !touch_active {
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
                let tf: f32 = 13.0;
                let pw: f32 = estimate_scene_text_width(&label, tf) + 28.0;
                let ph: f32 = 32.0;
                let px: f32 = vp_w - pw - 14.0;
                let py: f32 = safe_top + 14.0;
                if px > status_rect.get_x() + status_rect.get_width() + 12.0 {
                    let pill: Rect = Rect::new(px, py, pw, ph);
                    draw_voxel_panel(ctx, pill, hud_body, hud_hl, hud_sh, hud_out);
                    ctx.draw_text(
                        Point::new(px + 14.0, py + (ph - tf * 1.25) * 0.5),
                        label,
                        tf,
                        Color::rgba(255, 242, 186, 250),
                    );
                }
            }
            let (quest_label, all_done): (String, bool) = self.current_quest_label();
            let qf: f32 = 12.0;
            let qw: f32 = estimate_scene_text_width(&quest_label, qf) + 26.0;
            let qh: f32 = 28.0;
            let qx: f32 = vp_w - qw - 14.0;
            let qy: f32 = safe_top + 54.0;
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
                    Point::new(qx + 13.0, qy + (qh - qf * 1.25) * 0.5),
                    quest_label,
                    qf,
                    if all_done {
                        Color::rgba(255, 238, 152, 252)
                    } else {
                        Color::rgba(196, 248, 188, 250)
                    },
                );
            }
        }
        if self.get_show_f3() {
            let stats: RenderStats = self.get_last_render_stats();
            let t: F3Telemetry<'_> = F3Telemetry {
                fps: self.get_fps(),
                pos,
                vel: self.get_vel(),
                yaw_deg: self.get_yaw().to_degrees().rem_euclid(360.0),
                pitch_deg: self.get_pitch().to_degrees(),
                facing_zh: self.facing_label_zh(),
                biome,
                loaded_chunks: self.get_world().loaded_chunk_count(),
                visible_chunks: stats.get_visible_chunks(),
                total_triangles: stats.get_total_triangles(),
                draw_batches: stats.get_draw_batches(),
                render_radius: self.get_world().get_render_radius(),
                seed: self.get_world().get_seed(),
                perspective: self.get_perspective(),
                target_name: self
                    .try_get_target_hit()
                    .map(|h: RaycastHit| h.get_block_id().name_zh()),
            };
            draw_f3_overlay(ctx, vp_w, &t);
        }
        let (bar_x, bar_y, bar_w, bar_h, slot_size, slot_gap): (f32, f32, f32, f32, f32, f32) =
            compute_hotbar_layout(vp_w, vp_h);
        let pad_in: f32 = (bar_h - slot_size) * 0.5;
        let mut vitals_top_y: f32 = bar_y - 8.0;
        if self.get_mode() == GameMode::Survival {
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
                bar_x,
                bar_w,
                xp_y - 14.0,
                &lvl_text,
                11.0,
                Color::rgba(142, 244, 90, 250),
            );
            let icon_step: f32 = if bar_w < 380.0 {
                (bar_w * 0.44 / 10.0).clamp(9.0, 14.0)
            } else {
                16.0
            };
            let icon_box: f32 = (icon_step - 3.0).clamp(7.0, 12.0);
            let stat_y: f32 = xp_y - icon_box - 5.0;
            let hearts: usize = (self.get_health() / 2.0).ceil() as usize;
            for i in 0..10 {
                let hx: f32 = bar_x + i as f32 * icon_step;
                let r: Rect = Rect::new(hx, stat_y, icon_box, icon_box);
                ctx.fill_rect(
                    r,
                    if i < hearts {
                        Color::rgba(220, 44, 52, 248)
                    } else {
                        Color::rgba(42, 46, 52, 208)
                    },
                );
                if i < hearts {
                    ctx.fill_rect(
                        Rect::new(hx + 1.5, stat_y + 1.5, (icon_box * 0.35).max(2.0), 2.0),
                        Color::rgba(255, 168, 172, 235),
                    );
                }
                ctx.stroke_rect(r, 1.0, hud_out);
            }
            let hungers: usize = (self.get_hunger() / 2.0).ceil() as usize;
            for i in 0..10 {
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
                for i in 0..10 {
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
            } else {
                vitals_top_y = stat_y - 10.0;
            }
        }
        let sel_item: HotbarItem = self.selected_item();
        let item_title: String =
            if self.get_mode() == GameMode::Survival && sel_item.max_stack() > 1 {
                format!(
                    "{} x{}  [{}]",
                    sel_item.name_zh(),
                    self.selected_count(),
                    HOTBAR_PAGE_NAMES[self.get_hotbar_page() % 3]
                )
            } else {
                format!(
                    "{}  [{}]",
                    sel_item.name_zh(),
                    HOTBAR_PAGE_NAMES[self.get_hotbar_page() % 3]
                )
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
        let bar_rect: Rect = Rect::new(bar_x, bar_y, bar_w, bar_h);
        draw_voxel_panel(
            ctx,
            bar_rect,
            Color::rgba(46, 50, 56, 228),
            Color::rgba(112, 118, 128, 210),
            Color::rgba(26, 28, 34, 238),
            hud_out,
        );
        let page_idx: usize = self.get_hotbar_page() % 3;
        let page_icons: &Vec<ImageBuffer> = &self.get_hotbar_icons()[page_idx];
        let page_counts: [u16; 9] = self.get_hotbar_counts()[page_idx];
        let page_items: [HotbarItem; 9] = self.get_hotbar_pages()[page_idx];
        let icon_pad: f32 = (slot_size * 0.16).max(4.0);
        let icon_sz: f32 = (slot_size - icon_pad * 2.0).max(16.0);
        for (idx, icon) in page_icons.iter().enumerate() {
            let sx: f32 = bar_x + pad_in + idx as f32 * (slot_size + slot_gap);
            let sy: f32 = bar_y + pad_in;
            let is_selected: bool = idx == self.get_selected_slot();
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
            ctx.draw_image(
                Rect::new(sx + icon_pad, sy + icon_pad, icon_sz, icon_sz),
                icon.clone(),
            );
            if slot_size >= 38.0 {
                ctx.draw_text(
                    Point::new(sx + 3.0, sy + 2.0),
                    format!("{}", idx + 1),
                    10.0,
                    Color::rgba(232, 238, 240, 232),
                );
            }
            if self.get_mode() == GameMode::Survival && page_items[idx].max_stack() > 1 {
                let cnt: u16 = page_counts[idx];
                let cnt_str: String = format!("{cnt}");
                let cnt_w: f32 = estimate_scene_text_width(&cnt_str, 10.0);
                ctx.draw_text(
                    Point::new(sx + slot_size - cnt_w - 3.0, sy + slot_size - 13.0),
                    cnt_str,
                    10.0,
                    if cnt == 0 {
                        Color::rgba(255, 110, 110, 235)
                    } else {
                        Color::rgba(255, 246, 210, 248)
                    },
                );
            }
        }
        if let Some((_, off_icon)) = self.try_get_offhand_item() {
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
                ctx.draw_image(
                    Rect::new(ox + icon_pad, oy + icon_pad, icon_sz, icon_sz),
                    off_icon.clone(),
                );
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
            draw_touch_hud(
                ctx,
                vp_w,
                vp_h,
                safe_top,
                self.get_touch_ctrl(),
                self.get_fly_mode(),
                self.selected_item() == HotbarItem::Bow,
            );
        }
    }
}

/// Implements [`GameScene`] for [`MinecraftScene`].
impl GameScene for MinecraftScene {
    /// Advances simulation, fluid physics, infinite chunk streaming, mobs, VFX, and controls.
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
        if self.get_ui_screen() != UiScreen::Playing {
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
            let raining_now: bool = self.get_raining();
            self.get_mut_vfx()
                .update(safe_dt, stream_anchor, raining_now, biome_now);
            if input.is_key_just_pressed(KeyCode::Escape) {
                match self.get_ui_screen() {
                    UiScreen::PauseMenu => self.apply_menu_action(MenuAction::ResumeGame),
                    UiScreen::Settings | UiScreen::Controls => {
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
        self.set_hurt_flash((self.get_hurt_flash() - safe_dt * 2.5).max(0.0));
        self.set_landing_dip((self.get_landing_dip() - safe_dt * 1.6).max(0.0));
        self.set_camera_punch((self.get_camera_punch() - safe_dt * 0.85).max(0.0));
        self.set_swing_t((self.get_swing_t() - safe_dt * 4.5).max(0.0));
        self.set_coyote_timer((self.get_coyote_timer() - safe_dt).max(0.0));
        self.set_jump_buffer_timer((self.get_jump_buffer_timer() - safe_dt).max(0.0));
        let base_fov: f32 = if self.get_eyes_in_water() {
            64.0
        } else if self.get_is_sprinting() {
            78.0
        } else {
            70.0
        };
        let target_fov: f32 = (base_fov - self.get_bow_charge() * 12.0).clamp(52.0, 82.0);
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
        let mut mobs: MobSystem = take(self.get_mut_mobs());
        let mob_outcome: MobUpdateOutcome = mobs.update(
            safe_dt,
            self.get_world(),
            pos_now,
            self.get_time_of_day(),
            self.get_mode() == GameMode::Survival,
        );
        self.set_mobs(mobs);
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
            if self.get_mode() == GameMode::Survival {
                let dx: f32 = pos_now[0] - c3[0];
                let dy: f32 = (pos_now[1] + 0.9) - c3[1];
                let dz: f32 = pos_now[2] - c3[2];
                let dist: f32 = (dx * dx + dy * dy + dz * dz).sqrt();
                if dist < 6.0 {
                    let dmg: f32 = ((1.0 - dist / 6.0) * 14.0).max(2.0);
                    let hp: f32 = (self.get_health() - dmg).max(0.0);
                    self.set_health(hp);
                    self.set_hurt_flash(1.0);
                    if hp <= 0.0 {
                        self.respawn_player(TOAST_CREEPER_DEATH_ZH);
                    }
                }
            }
        }
        if mob_outcome.get_player_damage() > 0.0 {
            let hp: f32 = (self.get_health() - mob_outcome.get_player_damage()).max(0.0);
            self.set_health(hp);
            let mut vel: [f32; 3] = self.get_vel();
            let kb: [f32; 3] = mob_outcome.get_player_knockback();
            vel[0] += kb[0];
            vel[1] += kb[1];
            vel[2] += kb[2];
            self.set_vel(vel);
            self.set_hurt_flash(1.0);
            self.get_mut_audio().play(SoundEvent::Hurt);
            if hp <= 0.0 {
                self.respawn_player(TOAST_KILLED_MOB_DEATH_ZH);
            }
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
        if step.get_arrow_player_damage() > 0.0 && self.get_mode() == GameMode::Survival {
            let hp: f32 = (self.get_health() - step.get_arrow_player_damage()).max(0.0);
            self.set_health(hp);
            self.set_hurt_flash(1.0);
            self.get_mut_audio().play(SoundEvent::Hurt);
            if hp <= 0.0 {
                self.respawn_player(TOAST_KILLED_MOB_DEATH_ZH);
            }
        }
        for &b in step.get_bursts() {
            self.get_mut_vfx().spawn_wind_burst(b);
            self.get_mut_audio()
                .play_at(SoundEvent::WindCharge, b, cur_p, 32.0);
        }
        for &picked in step.get_picked_up() {
            let added: u16 = self.collect_item(picked, 1);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
            if added > 0 || self.get_mode() == GameMode::Creative {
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
        let raining: bool = self.get_raining();
        self.get_mut_vfx().update(safe_dt, cur_p, raining, biome);
        if input.is_key_just_pressed(KeyCode::Escape) {
            if self.get_command_bar().get_open() {
                self.get_mut_command_bar().set_open(false);
                return;
            }
            if self.get_inventory_ui().get_open() {
                self.get_mut_inventory_ui().set_open(false);
                return;
            }
            self.set_bow_drawing(false);
            self.set_bow_charge(0.0);
            if self.get_mouse_lock().is_locked() {
                self.get_mut_mouse_lock().unlock();
            }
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
                self.get_mut_inventory_ui().set_open(false);
                self.get_mut_audio().play(SoundEvent::HotbarClick);
                return;
            }
            let vp_w: f32 = self.get_last_vp_w();
            let vp_h: f32 = self.get_last_vp_h();
            if let Some(action) = self.get_inventory_ui().handle_click(input, vp_w, vp_h) {
                match action {
                    InventoryAction::Equip(chosen) => {
                        self.set_selected_item(chosen);
                        if self.get_mode() == GameMode::Creative {
                            self.set_selected_count(chosen.max_stack());
                        }
                        self.get_mut_inventory_ui().set_open(false);
                        self.get_mut_audio().play(SoundEvent::HotbarClick);
                    }
                    InventoryAction::Craft(idx) => {
                        self.try_craft_recipe(idx);
                    }
                    InventoryAction::Close => {
                        self.get_mut_inventory_ui().set_open(false);
                        self.get_mut_audio().play(SoundEvent::HotbarClick);
                    }
                }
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
        }
        if act.get_toggle_weather() {
            self.set_raining(!self.get_raining());
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if act.get_cycle_time() {
            self.set_time_of_day((self.get_time_of_day() + 0.25).rem_euclid(1.0));
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if act.get_increase_radius() {
            let r: i32 = (self.get_world().get_render_radius() + 1).min(28);
            self.get_mut_world().set_render_radius(r);
            self.get_mut_command_bar()
                .show_toast(format!("视距半径: {r} 区块"));
        }
        if act.get_decrease_radius() {
            let r: i32 = (self.get_world().get_render_radius() - 1).max(4);
            self.get_mut_world().set_render_radius(r);
            self.get_mut_command_bar()
                .show_toast(format!("视距半径: {r} 区块"));
        }
        if act.get_toggle_inventory() {
            self.set_bow_drawing(false);
            self.set_bow_charge(0.0);
            self.get_mut_inventory_ui().set_open(true);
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
            let fly_now: bool = self.get_fly_mode();
            self.get_mut_touch_ctrl()
                .poll(safe_dt, input, vp_w, vp_h, safe_top, fly_now)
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
            self.set_ui_screen(UiScreen::PauseMenu);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
            return;
        }
        if touch_act.get_open_inventory() {
            self.set_bow_drawing(false);
            self.set_bow_charge(0.0);
            self.get_mut_touch_ctrl().reset();
            self.get_mut_inventory_ui().set_open(true);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
            return;
        }
        if touch_act.get_cycle_camera() {
            self.set_perspective(self.get_perspective().next());
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if touch_act.get_cycle_page() {
            self.set_hotbar_page((self.get_hotbar_page() + 1) % 3);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if let Some(slot) = touch_act.get_hotbar_slot() {
            self.set_selected_slot(slot);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if act.get_toggle_gamemode() {
            let next_mode: GameMode = match self.get_mode() {
                GameMode::Creative => {
                    self.set_fly_mode(false);
                    GameMode::Survival
                }
                GameMode::Survival => GameMode::Creative,
            };
            self.set_mode(next_mode);
            self.get_mut_command_bar()
                .show_toast(format!("模式: {}", next_mode.name_zh()));
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if (act.get_double_tap_space() || touch_act.get_double_tap_jump())
            && self.get_mode() == GameMode::Creative
        {
            self.set_fly_mode(!self.get_fly_mode());
            let mut v: [f32; 3] = self.get_vel();
            v[1] = 0.0;
            self.set_vel(v);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if act.get_cycle_hotbar_page() {
            self.set_hotbar_page((self.get_hotbar_page() + 1) % 3);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if let Some(slot) = act.get_hotbar_slot() {
            self.set_selected_slot(slot);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if act.get_scroll_delta() != 0 {
            let next_slot: usize =
                (self.get_selected_slot() as i32 + act.get_scroll_delta()).rem_euclid(9) as usize;
            self.set_selected_slot(next_slot);
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if act.get_swap_offhand() {
            let cur_item: HotbarItem = self.selected_item();
            let cur_icon: ImageBuffer = self.selected_icon();
            let prev_off: Option<(HotbarItem, ImageBuffer)> = self.get_mut_offhand_item().take();
            if let Some((off_item, _)) = prev_off {
                self.set_selected_item(off_item);
            }
            self.set_offhand_item(Some((cur_item, cur_icon)));
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if act.get_drop_item() {
            if self.get_mode() == GameMode::Survival && self.selected_count() == 0 {
                self.get_mut_command_bar().show_toast(TOAST_NO_BLOCKS_ZH);
            } else {
                let item: HotbarItem = self.selected_item();
                if self.get_mode() == GameMode::Survival {
                    self.set_selected_count(self.selected_count().saturating_sub(1));
                }
                let eye_p: [f32; 3] = self.eye_position();
                let look_d: [f32; 3] = self.look_dir();
                self.get_mut_ballistics()
                    .spawn_dropped_item(item, eye_p, look_d);
                self.set_swing_t(1.0);
                self.get_mut_audio().play(SoundEvent::HotbarClick);
            }
        }
        if act.get_pick_block()
            && let Some(hit) = self.get_target_hit()
            && hit.get_block_id().is_breakable()
        {
            self.set_selected_item(HotbarItem::Block(hit.get_block_id()));
            self.get_mut_audio().play(SoundEvent::HotbarClick);
        }
        if act.get_respawn() {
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
            flying: self.get_fly_mode(),
            in_water,
            fly_up: space,
            fly_down: ctrl,
        };
        let motion: PlayerMotionResult = step_player_physics(
            &mut pos_mut,
            &mut vel_mut,
            self.get_on_ground(),
            in_water,
            safe_dt,
            &motion_in,
            self.get_world(),
        );
        self.set_pos(pos_mut);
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
            if self.get_mode() == GameMode::Survival && impact > 12.5 {
                let dmg: f32 = ((impact - 11.5) * 0.75).min(12.0);
                let hp: f32 = (self.get_health() - dmg).max(0.0);
                self.set_health(hp);
                self.set_hurt_flash(1.0);
                self.get_mut_audio().play(SoundEvent::Hurt);
                if hp <= 0.0 {
                    self.respawn_player(TOAST_FALL_DEATH_ZH);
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
        if self.get_mode() == GameMode::Survival {
            let mut hunger_drain: f32 = 0.0;
            if motion.get_is_sprinting() && motion.get_moved_dist() > 1e-4 {
                hunger_drain += safe_dt * 0.14;
            }
            if motion.get_jumped() {
                hunger_drain += 0.08;
            }
            if eyes_in_water {
                let oxy: f32 = (self.get_oxygen() - safe_dt * 1.1).max(0.0);
                self.set_oxygen(oxy);
                if oxy <= 0.0 {
                    let dt_drown: f32 = self.get_drown_timer() + safe_dt;
                    if dt_drown >= 1.0 {
                        self.set_drown_timer(dt_drown - 1.0);
                        let hp: f32 = (self.get_health() - 2.0).max(0.0);
                        self.set_health(hp);
                        self.set_hurt_flash(1.0);
                        self.get_mut_audio().play(SoundEvent::Hurt);
                        if hp <= 0.0 {
                            self.respawn_player(TOAST_DROWN_DEATH_ZH);
                        }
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
            if in_water {
                self.set_burn_timer(0.0);
            } else if in_lava {
                self.set_burn_timer(4.5);
            }
            if self.get_burn_timer() > 0.0 {
                self.set_burn_timer((self.get_burn_timer() - safe_dt).max(0.0));
                let burn_dps: f32 = if in_lava { 4.5 } else { 2.0 };
                let hp: f32 = (self.get_health() - burn_dps * safe_dt).max(0.0);
                self.set_health(hp);
                self.set_hurt_flash(0.65);
                if hp <= 0.0 {
                    self.respawn_player(TOAST_BURN_DEATH_ZH);
                }
            }
            if self.get_health() < 20.0 && self.get_hunger() > 14.0 {
                self.set_health((self.get_health() + safe_dt * 0.45).min(20.0));
                hunger_drain += safe_dt * 0.10;
            }
            if hunger_drain > 0.0 {
                self.set_hunger((self.get_hunger() - hunger_drain).max(0.0));
            }
            if self.get_hunger() <= 0.05 {
                let st: f32 = self.get_starve_timer() + safe_dt;
                if st >= 2.0 {
                    self.set_starve_timer(st - 2.0);
                    let hp: f32 = (self.get_health() - 1.0).max(0.0);
                    self.set_health(hp);
                    self.set_hurt_flash(0.85);
                    self.get_mut_audio().play(SoundEvent::Hurt);
                    if hp <= 0.0 {
                        self.respawn_player(TOAST_STARVE_DEATH_ZH);
                    }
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

    /// Renders the Metal PBR 3D scene (or headless sky preview), particles, avatar, and HUD.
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
        self.set_safe_top(top_inset);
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
            {
                Some((
                    self.selected_item(),
                    HeldItemAnim::new(
                        self.get_walk_phase(),
                        self.get_swing_t(),
                        self.get_is_sprinting(),
                        self.get_anim_time(),
                        self.get_bow_charge(),
                    ),
                ))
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
                raining: self.get_raining(),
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
            if !title_cam && self.get_perspective() != CameraPerspective::FirstPerson {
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
            let rain: bool = self.get_raining();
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
            draw_game_menu(ctx, vp_w, vp_h, self.get_last_pointer(), &snap);
        }
        self.get_inventory_ui().draw(ctx, vp_w, vp_h);
        self.get_command_bar()
            .draw(ctx, vp_w, vp_h, self.get_safe_top());
    }
}
