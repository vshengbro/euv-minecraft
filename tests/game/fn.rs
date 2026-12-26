use super::*;

#[test]
fn infinite_world_streams_and_edits_cleanly() {
    let mut world: InfiniteWorld = InfiniteWorld::new(2026_0517, 2);
    let spawn: [f32; 3] = world.spawn_position();
    let sx: i32 = spawn[0].floor() as i32;
    let sy: i32 = spawn[1].floor() as i32;
    let sz: i32 = spawn[2].floor() as i32;
    assert!(world.get_block(sx, sy - 1, sz).is_solid());
    assert!(world.get_block(sx, sy, sz).is_air());
    assert_eq!(world.get_block(sx, 0, sz), BlockId::Bedrock);
    assert!(sy > SEA_LEVEL);
    assert!(world.set_block(sx, sy + 1, sz - 3, BlockId::Tnt));
    let hit: RaycastHit = world
        .raycast_target([spawn[0], spawn[1] + 1.5, spawn[2]], [0.0, 0.0, -1.0], 8.0)
        .expect("should hit placed TNT");
    assert_eq!(hit.get_block_id(), BlockId::Tnt);
    assert!(world.ignite_tnt(sx, sy + 1, sz - 3));
    let booms: Vec<[i32; 3]> = world.take_detonated_tnt(2.5);
    assert_eq!(booms.len(), 1);
    let mut wp: WorldPhysics = WorldPhysics::new();
    let blast: TntBlastResult = wp.detonate_tnt(&mut world, booms[0], spawn);
    let _imp: [f32; 3] = blast.get_player_impulse();
    assert!(world.get_block(sx, sy + 1, sz - 3).is_air());
}

#[test]
fn block_drops_and_magnetic_pickup_verified() {
    assert_eq!(
        BlockId::Grass.drop_item(),
        Some(HotbarItem::Block(BlockId::Dirt))
    );
    assert_eq!(
        BlockId::Stone.drop_item(),
        Some(HotbarItem::Block(BlockId::Cobblestone))
    );
    assert_eq!(BlockId::Glass.drop_item(), None);
    let world: InfiniteWorld = InfiniteWorld::new(2026_0517, 1);
    let spawn: [f32; 3] = world.spawn_position();
    let mut ballistics: BallisticsSystem = BallisticsSystem::new();
    ballistics.spawn_block_drop(
        HotbarItem::Block(BlockId::Cobblestone),
        [spawn[0] + 1.8, spawn[1] + 0.8, spawn[2]],
        42,
    );
    assert_eq!(ballistics.get_dropped_items().len(), 1);
    let mut collected: Vec<HotbarItem> = Vec::new();
    for _ in 0..80 {
        let step: BallisticsStepResult = ballistics.update(0.03, &world, spawn);
        collected.extend_from_slice(step.get_picked_up());
    }
    assert_eq!(collected, vec![HotbarItem::Block(BlockId::Cobblestone)]);
    assert!(ballistics.get_dropped_items().is_empty());
}

#[test]
fn real_fluid_simulation_spreads_falls_and_reacts() {
    let mut world: InfiniteWorld = InfiniteWorld::new(2026_0517, 1);
    let spawn: [f32; 3] = world.spawn_position();
    let sx: i32 = spawn[0].floor() as i32;
    let sy: i32 = spawn[1].floor() as i32 + 2;
    let sz: i32 = spawn[2].floor() as i32;
    for dx in -2..=2 {
        for dz in -2..=2 {
            world.set_block(sx + dx, sy - 1, sz + dz, BlockId::Stone);
            world.set_block(sx + dx, sy, sz + dz, BlockId::Air);
        }
    }
    let mut sim: FluidSimulator = FluidSimulator::new();
    world.set_block(sx, sy, sz, BlockId::Water);
    sim.notify_around(&world, sx, sy, sz);
    for _ in 0..8 {
        sim.update(0.15, &mut world);
    }
    assert_eq!(world.get_block(sx + 1, sy, sz), BlockId::Water);
    assert!(world.get_fluid_level(sx + 1, sy, sz) > 0);
    let flow: [f32; 3] = fluid_flow_vector(&world, sx + 1, sy, sz);
    assert!(
        flow[0] > 0.1,
        "expected positive +X water current, got {flow:?}"
    );
    world.set_block(sx + 2, sy, sz, BlockId::Lava);
    sim.notify_around(&world, sx + 2, sy, sz);
    sim.update(0.35, &mut world);
    let reacted: BlockId = world.get_block(sx + 2, sy, sz);
    assert!(
        reacted == BlockId::Obsidian || reacted == BlockId::Cobblestone,
        "expected Obsidian or Cobblestone reaction, got {reacted:?}"
    );
}

#[test]
fn shift_sprint_mobs_and_moonlit_night_verified() {
    let world: InfiniteWorld = InfiniteWorld::new(2026_0517, 1);
    let spawn: [f32; 3] = world.spawn_position();
    let mut pos_walk: [f32; 3] = spawn;
    let mut vel_walk: [f32; 3] = [0.0; 3];
    let mut pos_sprint: [f32; 3] = spawn;
    let mut vel_sprint: [f32; 3] = [0.0; 3];
    let walk_in: PlayerMotionInput = PlayerMotionInput {
        wish_dir: [1.0, 0.0, 0.0],
        jump: false,
        jump_buffered: false,
        coyote_active: false,
        sneak: false,
        sprint: false,
        flying: false,
        in_water: false,
        fly_up: false,
        fly_down: false,
    };
    let sprint_in: PlayerMotionInput = PlayerMotionInput {
        wish_dir: [1.0, 0.0, 0.0],
        jump: false,
        jump_buffered: false,
        coyote_active: false,
        sneak: false,
        sprint: true,
        flying: false,
        in_water: false,
        fly_up: false,
        fly_down: false,
    };
    for _ in 0..20 {
        let _r1: PlayerMotionResult = step_player_physics(
            &mut pos_walk,
            &mut vel_walk,
            true,
            false,
            1.0 / 60.0,
            &walk_in,
            &world,
        );
        let _r2: PlayerMotionResult = step_player_physics(
            &mut pos_sprint,
            &mut vel_sprint,
            true,
            false,
            1.0 / 60.0,
            &sprint_in,
            &world,
        );
    }
    assert!(
        vel_sprint[0] > vel_walk[0] * 1.35,
        "expected Shift sprint speed significantly faster than walk"
    );
    let night: AtmosphereParams = compute_atmosphere(0.75, false, false);
    assert!(night.get_ambient_strength() >= 0.34);
    assert!(
        night.get_sun_dir()[1] > 0.2,
        "night directional light should come from moon above horizon"
    );
    let mut mobs: MobSystem = MobSystem::new(2026_0517);
    mobs.populate_initial(&world, spawn);
    assert!(
        mobs.count() >= 4,
        "expected initial living wildlife around spawn"
    );
    let _out: MobUpdateOutcome = mobs.update(0.05, &world, spawn, 0.25, true);
}

#[test]
fn terrain_mesher_merges_opaque_voxel_faces() {
    let world: InfiniteWorld = InfiniteWorld::new(2026_0517, 1);
    let snapshot: Option<LightSnapshot> = world.light_snapshot(ChunkCoord::new(0, 0));
    assert!(
        snapshot.is_some(),
        "the generated center chunk must be available"
    );
    let Some(snapshot) = snapshot else {
        return;
    };
    let mesh: ChunkMesh = build_chunk_mesh(ChunkCoord::new(0, 0), &snapshot);
    assert!(
        mesh.get_total_triangles() < 1_600,
        "opaque coplanar faces should be merged; got {} triangles",
        mesh.get_total_triangles()
    );
}

#[test]
fn far_chunk_lods_cut_mesh_cost_and_keep_surface_geometry() {
    let world: InfiniteWorld = InfiniteWorld::new(2026_0517, 1);
    let snapshot: Option<LightSnapshot> = world.light_snapshot(ChunkCoord::new(0, 0));
    assert!(
        snapshot.is_some(),
        "the generated center chunk must be available"
    );
    let Some(snapshot) = snapshot else {
        return;
    };
    let coord: ChunkCoord = ChunkCoord::new(0, 0);
    let full: ChunkMesh = build_chunk_mesh(coord, &snapshot);
    let medium: ChunkMesh = build_chunk_mesh_with_lod(coord, &snapshot, 1);
    let far: ChunkMesh = build_chunk_mesh_with_lod(coord, &snapshot, 2);
    assert_eq!(medium.get_lod_level(), 1);
    assert_eq!(far.get_lod_level(), 2);
    assert!(medium.get_total_triangles() > 0);
    assert!(far.get_total_triangles() > 0);
    assert!(medium.get_total_triangles() * 2 < full.get_total_triangles());
    assert!(far.get_total_triangles() * 2 < medium.get_total_triangles());
}

#[test]
fn camera_forward_chunk_meshing_priority_beats_rear_chunks() {
    let camera: ChunkCoord = ChunkCoord::new(0, 0);
    let forward: [f32; 2] = [0.0, -1.0];
    let ahead: f32 = chunk_stream_priority_score(ChunkCoord::new(0, -3), camera, forward);
    let behind: f32 = chunk_stream_priority_score(ChunkCoord::new(0, 3), camera, forward);
    let nearest: f32 = chunk_stream_priority_score(ChunkCoord::new(0, -1), camera, forward);
    assert!(ahead < behind, "ahead={ahead} behind={behind}");
    assert!(nearest < ahead, "nearest={nearest} ahead={ahead}");
    assert_eq!(chunk_mesh_lod_for_distance(camera, [8.0, 64.0, 8.0]), 0);
    assert_eq!(
        chunk_mesh_lod_for_distance(ChunkCoord::new(8, 0), [8.0, 64.0, 8.0]),
        1
    );
    assert_eq!(
        chunk_mesh_lod_for_distance(ChunkCoord::new(15, 0), [8.0, 64.0, 8.0]),
        2
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn flight_streaming_queue_is_bounded_for_camera_turnaround() {
    let mut world: InfiniteWorld = InfiniteWorld::new(2026_0517, 1);
    world.set_render_radius(16);
    let spawn: [f32; 3] = world.spawn_position();
    let _dirty: Vec<ChunkCoord> = world.update_streaming_with_look(spawn, [0.0, -1.0]);
    assert!(
        world.get_in_flight().len() <= 64,
        "stale background work must not hide forward chunks: {} in flight",
        world.get_in_flight().len()
    );
}

#[test]
fn dedicated_29_pbr_512_materials_and_greedy_mesher_work() {
    let (materials, uploads): (Vec<GpuMaterialData3D>, Vec<GpuTextureMipUpload>) =
        build_all_pbr_assets(false);
    assert_eq!(materials.len(), MATERIAL_COUNT);
    assert!(!uploads.is_empty());
    let base: &GpuTextureMipUpload = uploads
        .iter()
        .find(|u: &&GpuTextureMipUpload| u.get_texture_slot() == 0 && u.get_mip_level() == 0)
        .expect("GrassTop base mip present");
    assert_eq!(base.get_width(), PBR_TEX_SIZE as u32);
    assert_eq!(base.get_height(), PBR_TEX_SIZE as u32);
    assert_eq!(base.get_rgba8().len(), PBR_TEX_SIZE * PBR_TEX_SIZE * 4);
    let mut world: InfiniteWorld = InfiniteWorld::new(2026_0517, 1);
    let snap: LightSnapshot = world
        .light_snapshot(ChunkCoord::new(0, 0))
        .expect("chunk (0,0) snapshot");
    let mesh_before: ChunkMesh = build_chunk_mesh(ChunkCoord::new(0, 0), &snap);
    assert!(mesh_before.get_total_triangles() > 0);
    assert!(!mesh_before.get_slices().is_empty());
    let spawn: [f32; 3] = world.spawn_position();
    let px: i32 = spawn[0].floor() as i32;
    let py: i32 = spawn[1].floor() as i32 + 2;
    let pz: i32 = spawn[2].floor() as i32;
    assert!(world.set_block(px, py, pz, BlockId::Lantern));
    let snap_after: LightSnapshot = world
        .light_snapshot(ChunkCoord::new(0, 0))
        .expect("chunk (0,0) snapshot after place");
    let mesh_after: ChunkMesh = build_chunk_mesh(ChunkCoord::new(0, 0), &snap_after);
    assert!(
        mesh_after.get_total_triangles() >= mesh_before.get_total_triangles() + 12,
        "placed block must emit 12 triangles into chunk mesh"
    );
}

#[test]
fn realistic_physics_and_mc_commands_verified() {
    assert!(surface_slipperiness(BlockId::Ice) > 0.95);
    assert!(surface_slipperiness(BlockId::Stone) < 0.65);
    assert_eq!(
        SlashCommand::parse("/gamemode creative"),
        SlashCommand::GamemodeCreative
    );
    assert_eq!(
        SlashCommand::parse("/gamemode s"),
        SlashCommand::GamemodeSurvival
    );
    assert_eq!(
        SlashCommand::parse("/weather rain"),
        SlashCommand::WeatherRain
    );
    assert_eq!(
        SlashCommand::parse("/tp 100 64 -200"),
        SlashCommand::Teleport(100.0, 64.0, -200.0)
    );
    assert_eq!(SlashCommand::parse("/radius 9"), SlashCommand::SetRadius(9));
}

#[test]
fn headless_app_renders_visible_3d_frame() {
    let mut config: AppConfig = AppConfig::default();
    config.set_mode(AppMode::Headless);
    config.get_mut_window().set_render(RenderConfig::software());
    config.get_mut_window().set_size(640, 360);
    let app_res: Result<App, PlatformError> = App::new(config);
    assert!(app_res.is_ok(), "headless app: {:?}", app_res.err());
    let Ok(mut app) = app_res else {
        return;
    };
    let host: GameEngineHost = GameEngineHost::new(MinecraftScene::create(true), 1.0 / 60.0);
    app.attach_game_host(host.clone());
    let viewport_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Paint::Background(Color::rgb(12, 16, 22))
    };
    app.mount(move || host.mount_viewport(viewport_style));
    let stats: FrameStats = app.run_frames(Some(2)).expect("render frames");
    assert!(stats.get_draw_commands() > 0, "expected draw commands > 0");
    let fb: &Framebuffer = app
        .get_renderer()
        .framebuffer()
        .expect("software framebuffer");
    let bright_pixels: usize = fb
        .get_pixels()
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|px: &&[u8; 4]| px[0] > 40 || px[1] > 40 || px[2] > 40)
        .count();
    assert!(
        bright_pixels > (fb.get_width() * fb.get_height()) as usize / 2,
        "expected >50% bright 3D scene pixels, got {bright_pixels}"
    );
}

#[test]
fn desktop_config_activates_metal_direct_gpu_pbr_scene() {
    let cfg: AppConfig = EuvCraftApp::build_config(false);
    let render_cfg: RenderConfig = cfg.get_window().get_render();
    assert!(render_cfg.get_direct_gpu_present());
    assert_eq!(render_cfg.get_present_mode(), PresentMode::Immediate);
    let mut renderer: Renderer = Renderer::new(
        PlatformKind::MacOs,
        PlatformCapabilities::for_platform(PlatformKind::MacOs),
        1280,
        720,
        render_cfg,
    );
    let mut mount_cfg: AppConfig = AppConfig::default();
    mount_cfg.set_mode(AppMode::Headless);
    mount_cfg
        .get_mut_window()
        .set_render(RenderConfig::software());
    let mount_res: Result<App, PlatformError> = App::new(mount_cfg);
    assert!(
        mount_res.is_ok(),
        "headless mount host: {:?}",
        mount_res.err()
    );
    let Ok(mut mount_app) = mount_res else {
        return;
    };
    let host: GameEngineHost = GameEngineHost::new(MinecraftScene::create(true), 1.0 / 60.0);
    mount_app.attach_game_host(host.clone());
    let viewport_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Paint::Background(Color::rgb(12, 16, 22))
    };
    mount_app.mount(move || host.mount_viewport(viewport_style));
    let scene: &SceneHandle = mount_app.get_scene();
    let mut layout: LayoutEngine = LayoutEngine::default();
    let viewport: Size = Size::new(1280.0, 720.0);
    let layout_stats: LayoutStats = scene.with_write(
        |tree: &mut SceneTree| layout.compute(tree, viewport),
        LayoutStats::default(),
    );
    let frame_stats: FrameStats = scene
        .with_read(
            |tree: &SceneTree| {
                renderer.render_frame(
                    tree,
                    viewport,
                    2.0,
                    Color::rgb(12, 16, 22),
                    layout_stats,
                    DamageRegion::full(),
                )
            },
            Ok(FrameStats::default()),
        )
        .expect("render macOS direct GPU frame");
    assert!(frame_stats.get_gpu_direct_draw());
    assert_eq!(frame_stats.get_active_backend(), GraphicsBackend::Metal);
    let scene_pass: DirectGpuScenePass = renderer
        .get_display_list()
        .gpu_scene_pass_clone()
        .expect("expected DirectGpuScenePass::PbrScene");
    match &scene_pass {
        DirectGpuScenePass::PbrScene(pbr) => {
            let batches: &Vec<GpuPbrDrawBatch> = pbr.get_draw_batches();
            assert!(!batches.is_empty());
            let mut seen_translucent: bool = false;
            for b in batches {
                if b.get_pso_variant() == PBR_PSO_VARIANT_ALPHA_BLEND {
                    seen_translucent = true;
                } else {
                    assert!(
                        !seen_translucent,
                        "opaque batch appeared after translucent batch!"
                    );
                }
            }
            assert!(pbr.get_materials().len() > MATERIAL_COUNT);
            let rev1: u64 = pbr.get_mesh_buffer().get_revision();
            assert!(rev1 >= 1);
            let _frame2: FrameStats = scene
                .with_read(
                    |tree: &SceneTree| {
                        renderer.render_frame(
                            tree,
                            viewport,
                            2.0,
                            Color::rgb(12, 16, 22),
                            layout_stats,
                            DamageRegion::full(),
                        )
                    },
                    Ok(FrameStats::default()),
                )
                .expect("render second direct GPU frame");
            let scene_pass2: DirectGpuScenePass = renderer
                .get_display_list()
                .gpu_scene_pass_clone()
                .expect("expected second DirectGpuScenePass::PbrScene");
            if let DirectGpuScenePass::PbrScene(pbr2) = &scene_pass2 {
                assert_eq!(pbr2.get_mesh_buffer().get_revision(), rev1);
            }
        }
        other => panic!("expected DirectGpuScenePass::PbrScene, got {other:?}"),
    }
}

#[test]
fn mc_full_gameplay_tools_food_arrows_buckets_and_creeper_verified() {
    assert!(HotbarItem::DiamondSword.melee_damage() > HotbarItem::DiamondPickaxe.melee_damage());
    assert!(
        BlockId::OakLog.mining_time_secs(HotbarItem::DiamondAxe)
            < BlockId::OakLog.mining_time_secs(HotbarItem::DiamondPickaxe)
    );
    assert!(
        BlockId::Dirt.mining_time_secs(HotbarItem::DiamondShovel)
            < BlockId::Dirt.mining_time_secs(HotbarItem::DiamondPickaxe)
    );
    assert!(HotbarItem::CookedSteak.food_stats().is_some());
    assert!(HotbarItem::Apple.food_stats().is_some());
    assert_eq!(
        SlashCommand::parse("/radius 28"),
        SlashCommand::SetRadius(28)
    );
    assert_eq!(SlashCommand::parse("/heal"), SlashCommand::Heal);
    assert_eq!(SlashCommand::parse("/setspawn"), SlashCommand::SetSpawn);
    assert_eq!(
        SlashCommand::parse("/summon creeper"),
        SlashCommand::Summon(MobKind::Creeper)
    );
    let world: InfiniteWorld = InfiniteWorld::new(2026_0517, 1);
    assert_eq!(world.get_render_radius(), 16);
    let spawn: [f32; 3] = world.spawn_position();
    let mut mobs: MobSystem = MobSystem::new(2026_0517);
    mobs.spawn_kind_at(MobKind::Creeper, [spawn[0] + 1.4, spawn[1], spawn[2]]);
    let mut blasted: bool = false;
    for _ in 0..80 {
        let out: MobUpdateOutcome = mobs.update(0.04, &world, spawn, 0.75, true);
        if !out.get_creeper_blasts().is_empty() {
            blasted = true;
            break;
        }
    }
    assert!(blasted, "expected creeper to fuse and detonate near player");
    let mut ballistics: BallisticsSystem = BallisticsSystem::new();
    ballistics.spawn_charged_arrow(
        [spawn[0], spawn[1] + 1.5, spawn[2]],
        [1.0, 0.0, 0.0],
        20.0,
        true,
        4.0,
        false,
    );
    ballistics.spawn_charged_arrow(
        [spawn[0], spawn[1] + 1.5, spawn[2]],
        [1.0, 0.0, 0.0],
        52.0,
        true,
        12.0,
        true,
    );
    assert_eq!(ballistics.get_arrows().len(), 2);
    assert!(ballistics.get_arrows()[1].get_damage() > ballistics.get_arrows()[0].get_damage());
    assert!(ballistics.get_arrows()[1].get_is_crit());
    assert!(!ballistics.get_arrows()[0].get_is_crit());
    let _step: BallisticsStepResult = ballistics.update(0.02, &world, spawn);
    let scene: MinecraftScene = MinecraftScene::create(true);
    assert_eq!(scene.get_ui_screen(), UiScreen::MainMenu);
    assert_eq!(scene.get_bow_charge(), 0.0);
}

#[test]
fn mobile_responsive_layouts_and_touch_controls_verified() {
    assert!(is_mobile_viewport(390.0, 844.0));
    assert!(is_mobile_viewport(844.0, 390.0));
    assert!(!is_mobile_viewport(1280.0, 720.0));
    assert!(resolve_touch_active(TouchControlMode::Auto, 844.0, 390.0));
    assert!(resolve_touch_active(
        TouchControlMode::Enabled,
        1280.0,
        720.0
    ));
    assert!(!resolve_touch_active(
        TouchControlMode::Disabled,
        390.0,
        844.0
    ));
    for &(w, h) in &[(390.0_f32, 844.0_f32), (844.0_f32, 390.0_f32)] {
        let btns: [(Rect, &str, MenuAction, bool); 5] = main_menu_buttons(w, h);
        for (rect, _, _, _) in btns {
            assert!(rect.get_x() >= 0.0 && rect.get_x() + rect.get_width() <= w + 0.5);
            assert!(rect.get_y() >= 0.0 && rect.get_y() + rect.get_height() <= h + 0.5);
        }
        let (panel, pbtns): (Rect, [(Rect, &str, MenuAction, bool); 5]) = pause_menu_layout(w, h);
        assert!(panel.get_x() >= 0.0 && panel.get_x() + panel.get_width() <= w + 0.5);
        for (rect, _, _, _) in pbtns {
            assert!(rect.get_y() >= 0.0 && rect.get_y() + rect.get_height() <= h + 0.5);
        }
        let (bx, by, bw, bh, slot_sz, _gap): (f32, f32, f32, f32, f32, f32) =
            compute_hotbar_layout(w, h, 0.0);
        assert!(bx >= 0.0 && bx + bw <= w + 0.5);
        assert!(by >= 0.0 && by + bh <= h + 0.5);
        assert!(slot_sz >= 28.0);
        let safe_top: f32 = resolve_safe_top_inset(0.0, w, h, true);
        let tlay: TouchHudLayout = compute_touch_hud_layout(w, h, safe_top, 0.0);
        assert!(tlay.get_stick_radius() >= 40.0);
        assert!(tlay.get_attack_btn().get_x() + tlay.get_attack_btn().get_width() <= w + 0.5);
        assert!(tlay.get_pause_btn().get_x() + tlay.get_pause_btn().get_width() <= w + 0.5);
        assert!(tlay.get_pause_btn().get_y() >= safe_top + 9.5);
    }
    let safe_top_land: f32 = resolve_safe_top_inset(0.0, 844.0, 390.0, true);
    let lay: TouchHudLayout = compute_touch_hud_layout(844.0, 390.0, safe_top_land, 0.0);
    let mut ctrl: TouchController = TouchController::new();
    let mut inp: InputState = InputState::default();
    let c: Point = lay.get_stick_center();
    inp.set_pointer_position(c);
    let _: bool = inp.get_mut_buttons_down().insert(PointerButton::Primary);
    let _: bool = inp
        .get_mut_buttons_just_pressed()
        .insert(PointerButton::Primary);
    let _a0: TouchFrameActions = ctrl.poll(1.0 / 60.0, &inp, 844.0, 390.0, safe_top_land, false);
    inp.begin_frame();
    inp.set_pointer_position(Point::new(c.get_x(), c.get_y() - lay.get_stick_radius()));
    let a1: TouchFrameActions = ctrl.poll(1.0 / 60.0, &inp, 844.0, 390.0, safe_top_land, false);
    assert!(a1.get_stick_y() < -0.8);
    let cfg_mobile: AppConfig = EuvCraftApp::build_config_for(false, true);
    assert_eq!(cfg_mobile.get_window().get_width(), 844);
    assert_eq!(cfg_mobile.get_window().get_height(), 390);
    let mobile_scene: MinecraftScene = MinecraftScene::create_with_mobile(true, true);
    assert_eq!(mobile_scene.get_touch_mode(), TouchControlMode::Enabled);
}

#[test]
fn hotbar_wheel_scroll_direction_matches_platform_delta() {
    let mut tracker: McInputTracker = McInputTracker::create();
    let mut inp_down: InputState = InputState::default();
    inp_down.set_scroll_delta(Point::new(0.0, 12.0));
    assert_eq!(
        tracker
            .poll(1.0 / 60.0, &inp_down, false)
            .get_scroll_delta(),
        1
    );
    let mut inp_up: InputState = InputState::default();
    inp_up.set_scroll_delta(Point::new(0.0, -12.0));
    assert_eq!(
        tracker.poll(1.0 / 60.0, &inp_up, false).get_scroll_delta(),
        -1
    );
}

#[test]
fn main_menu_and_modal_layouts_never_panic_on_boundary_viewports() {
    let widths: [f32; 7] = [320.0, 360.0, 390.0, 412.0, 680.0, 844.0, 1440.0];
    let heights: [f32; 11] = [
        340.0, 390.0, 499.0, 500.0, 501.0, 503.0, 505.0, 506.0, 640.0, 844.0, 900.0,
    ];
    for w in widths {
        for h in heights {
            let btns: [(Rect, &str, MenuAction, bool); 5] = main_menu_buttons(w, h);
            for (rect, _, _, _) in btns {
                assert!(rect.get_width() > 0.0 && rect.get_height() > 0.0);
                assert!(rect.get_x() >= 0.0 && rect.get_x() + rect.get_width() <= w + 0.5);
                assert!(rect.get_y() >= 0.0 && rect.get_y() + rect.get_height() <= h + 0.5);
            }
            let (card, pbtns): (Rect, [(Rect, &str, MenuAction, bool); 5]) =
                pause_menu_layout(w, h);
            assert!(card.get_width() > 0.0 && card.get_height() > 0.0);
            for (rect, _, _, _) in pbtns {
                assert!(rect.get_width() > 0.0 && rect.get_height() > 0.0);
            }
            let (scard, sctrls, sback, _, _): (Rect, [Rect; 12], Rect, f32, f32) =
                settings_menu_layout(w, h);
            assert!(scard.get_width() > 0.0 && sback.get_width() > 0.0);
            assert_eq!(sctrls.len(), 12);
            let (wcard, wlist, wbtns): (Rect, Rect, [Rect; 5]) = world_select_layout(w, h);
            assert!(wcard.get_width() > 0.0 && wlist.get_height() > 0.0 && wbtns.len() == 5);
            let (ccard, cbtns): (Rect, [Rect; 5]) = create_world_layout(w, h);
            assert!(ccard.get_width() > 0.0 && cbtns.len() == 5);
            let (kcard, kback): (Rect, Rect) = controls_menu_layout(w, h);
            assert!(kcard.get_width() > 0.0 && kback.get_width() > 0.0);
        }
    }
}

#[test]
fn mobile_viewport_render_target_preserves_high_dpr_parity() {
    let (pw, ph): (u32, u32) = resolve_render_target_dims(390.0, 844.0, 3.0);
    assert!(
        pw >= 780 && ph >= 1688,
        "expected crisp high-DPR portrait FBO, got {pw}x{ph}"
    );
    let (lw, lh): (u32, u32) = resolve_render_target_dims(844.0, 390.0, 3.0);
    assert!(
        lw >= 1688 && lh >= 780,
        "expected crisp high-DPR landscape FBO, got {lw}x{lh}"
    );
    let (dw, dh): (u32, u32) = resolve_render_target_dims(1440.0, 900.0, 2.0);
    assert!(
        dw >= 2160 && dh >= 1350,
        "expected crisp desktop FBO, got {dw}x{dh}"
    );
}

#[test]
fn portrait_hor_plus_fov_and_pickaxe_frustum_visibility_verified() {
    let cases: [(f32, f32); 3] = [(1440.0, 900.0), (390.0, 844.0), (844.0, 390.0)];
    let eye: [f32; 3] = [0.0, 64.0, 0.0];
    let forward: [f32; 3] = [0.0, 0.0, -1.0];
    for (vp_w, vp_h) in cases {
        let aspect: f32 = vp_w / vp_h;
        let fov_y: f32 = compute_effective_fov_y_rad(70.0, aspect);
        let fov_x_deg: f32 = (2.0 * ((fov_y * 0.5).tan() * aspect).atan()).to_degrees();
        assert!(
            fov_x_deg >= 82.0,
            "viewport {vp_w}x{vp_h} horizontal FOV collapsed to {fov_x_deg:.1} deg"
        );
        let vp_mat: [f32; 16] = build_view_proj(
            eye,
            forward,
            aspect,
            fov_y,
            RENDER_NEAR_PLANE,
            RENDER_FAR_PLANE,
        );
        let anchor: [f32; 3] = compute_first_person_anchor_base(aspect, fov_y);
        let sample_points: [[f32; 3]; 3] = [
            [eye[0] + anchor[0], eye[1] + anchor[1], eye[2] - anchor[2]],
            [
                eye[0] + anchor[0] - 0.015,
                eye[1] + anchor[1] - 0.048,
                eye[2] - (anchor[2] + 0.016),
            ],
            [
                eye[0] + anchor[0],
                eye[1] + anchor[1] + 0.14,
                eye[2] - anchor[2],
            ],
        ];
        for pt in sample_points {
            let projected: Option<Point> = project_to_viewport(pt, &vp_mat, vp_w, vp_h);
            assert!(
                projected.is_some(),
                "held item point clipped out of frustum on {vp_w}x{vp_h}"
            );
            let Some(screen_pt) = projected else {
                continue;
            };
            assert!(
                screen_pt.get_x() > vp_w * 0.50 && screen_pt.get_x() < vp_w * 0.96,
                "held item x={} out of visible right band on {vp_w}x{vp_h}",
                screen_pt.get_x()
            );
            assert!(
                screen_pt.get_y() > vp_h * 0.35 && screen_pt.get_y() < vp_h * 0.95,
                "held item y={} out of visible lower band on {vp_w}x{vp_h}",
                screen_pt.get_y()
            );
        }
    }
    let desktop_fov: f32 = compute_effective_fov_y_rad(70.0, 1440.0 / 900.0).to_degrees();
    assert!((desktop_fov - 70.0).abs() < 0.01);
}

#[test]
fn web_safe_area_hotbar_and_mobile_hud_non_overlap_verified() {
    assert_eq!(
        resolve_safe_top_inset_for(0.0, 390.0, 844.0, true, true),
        0.0
    );
    assert_eq!(
        resolve_safe_top_inset_for(47.0, 390.0, 844.0, true, true),
        47.0
    );
    let (_, by0, _, _, _, _): (f32, f32, f32, f32, f32, f32) =
        compute_hotbar_layout(390.0, 844.0, 0.0);
    let (_, by34, _, _, _, _): (f32, f32, f32, f32, f32, f32) =
        compute_hotbar_layout(390.0, 844.0, 34.0);
    assert!((by0 - by34 - 34.0).abs() < 0.01);
    for &(vp_w, vp_h) in &[(390.0_f32, 844.0_f32), (844.0_f32, 390.0_f32)] {
        let safe_top: f32 = resolve_safe_top_inset_for(0.0, vp_w, vp_h, true, true);
        let tlay: TouchHudLayout = compute_touch_hud_layout(vp_w, vp_h, safe_top, 0.0);
        let status_w: f32 = (tlay.get_page_btn().get_x() - 18.0).clamp(120.0, 210.0);
        let status_rect: Rect = Rect::new(10.0, safe_top + 10.0, status_w, 28.0);
        let mhud: MobileHudRects =
            compute_mobile_hud_rects(vp_w, vp_h, safe_top, status_rect, tlay);
        let (bx, by, bw, bh, _, _): (f32, f32, f32, f32, f32, f32) =
            compute_hotbar_layout(vp_w, vp_h, 0.0);
        let hotbar_rect: Rect = Rect::new(bx, by, bw, bh);
        let sc: Point = tlay.get_stick_center();
        let sr: f32 = tlay.get_stick_radius();
        let stick_rect: Rect = Rect::new(sc.get_x() - sr, sc.get_y() - sr, sr * 2.0, sr * 2.0);
        let boxes: [Rect; 14] = [
            status_rect,
            tlay.get_page_btn(),
            tlay.get_camera_btn(),
            tlay.get_inv_btn(),
            tlay.get_pause_btn(),
            mhud.get_compass_rect(),
            mhud.get_minimap_rect(),
            mhud.get_quest_rect(),
            mhud.get_aim_rect(),
            stick_rect,
            tlay.get_attack_btn(),
            tlay.get_use_btn(),
            tlay.get_sneak_btn(),
            tlay.get_jump_btn(),
        ];
        for (i, a) in boxes.iter().enumerate() {
            assert!(
                a.get_x() >= -0.5 && a.get_x() + a.get_width() <= vp_w + 0.5,
                "box {i} horizontally out of bounds on {vp_w}x{vp_h}: {a:?}"
            );
            assert!(
                a.get_y() >= -0.5 && a.get_y() + a.get_height() <= vp_h + 0.5,
                "box {i} vertically out of bounds on {vp_w}x{vp_h}: {a:?}"
            );
            for (j, b) in boxes.iter().enumerate().skip(i + 1) {
                let overlap_x: bool = a.get_x() < b.get_x() + b.get_width() - 0.5
                    && a.get_x() + a.get_width() > b.get_x() + 0.5;
                let overlap_y: bool = a.get_y() < b.get_y() + b.get_height() - 0.5
                    && a.get_y() + a.get_height() > b.get_y() + 0.5;
                assert!(
                    !(overlap_x && overlap_y),
                    "HUD boxes {i} ({a:?}) and {j} ({b:?}) overlap on {vp_w}x{vp_h}"
                );
            }
        }
        assert!(
            hotbar_rect.get_y() >= 0.0
                && hotbar_rect.get_y() + hotbar_rect.get_height() <= vp_h + 0.5
        );
    }
}

#[test]
fn narrow_inventory_recipe_book_toggle_and_multitouch_verified() {
    let mut inv_ui: InventoryUi = InventoryUi::new(build_item_icon);
    inv_ui.open_container(ContainerScreen::Inventory2x2);
    let toggle_opt: Option<Rect> = inv_ui.mobile_side_toggle_rect(390.0, 844.0);
    assert!(toggle_opt.is_some());
    assert!(inv_ui.mobile_side_toggle_rect(1280.0, 720.0).is_none());
    let Some(toggle_rect) = toggle_opt else {
        return;
    };
    let mut click_inp: InputState = InputState::default();
    click_inp.set_pointer_position(Point::new(
        toggle_rect.get_x() + toggle_rect.get_width() * 0.5,
        toggle_rect.get_y() + toggle_rect.get_height() * 0.5,
    ));
    let _: bool = click_inp
        .get_mut_buttons_just_pressed()
        .insert(PointerButton::Primary);
    assert_eq!(
        inv_ui.handle_click(&click_inp, 390.0, 844.0, GameMode::Survival),
        Some(InventoryAction::ToggleSidePanel)
    );
    inv_ui.set_mobile_side_open(true);
    let mut ctrl: TouchController = TouchController::new();
    let tlay: TouchHudLayout = compute_touch_hud_layout(390.0, 844.0, 0.0, 0.0);
    let sc: Point = tlay.get_stick_center();
    let atk: Rect = tlay.get_attack_btn();
    let atk_pt: Point = Point::new(
        atk.get_x() + atk.get_width() * 0.5,
        atk.get_y() + atk.get_height() * 0.5,
    );
    let idle_inp: InputState = InputState::default();
    let evs_down: [TouchPointerEvent; 3] = [
        TouchPointerEvent::new(10, TouchPointerPhase::Down, sc),
        TouchPointerEvent::new(11, TouchPointerPhase::Down, Point::new(200.0, 320.0)),
        TouchPointerEvent::new(12, TouchPointerPhase::Down, atk_pt),
    ];
    let a0: TouchFrameActions = ctrl.poll_with_pointers(
        1.0 / 60.0,
        &idle_inp,
        &evs_down,
        [390.0, 844.0],
        [0.0, 0.0],
        false,
    );
    assert!(a0.get_attack_just());
    assert!(ctrl.is_zone_active(TouchZone::Stick));
    assert!(ctrl.is_zone_active(TouchZone::Attack));
    let evs_move: [TouchPointerEvent; 2] = [
        TouchPointerEvent::new(
            10,
            TouchPointerPhase::Move,
            Point::new(sc.get_x(), sc.get_y() - tlay.get_stick_radius()),
        ),
        TouchPointerEvent::new(11, TouchPointerPhase::Move, Point::new(224.0, 310.0)),
    ];
    let a1: TouchFrameActions = ctrl.poll_with_pointers(
        1.0 / 60.0,
        &idle_inp,
        &evs_move,
        [390.0, 844.0],
        [0.0, 0.0],
        false,
    );
    assert!(a1.get_stick_y() < -0.8);
    assert!((a1.get_look_dx() - 24.0).abs() < 0.01);
    assert!(a1.get_attack_down());
    let evs_lift_look: [TouchPointerEvent; 1] = [TouchPointerEvent::new(
        11,
        TouchPointerPhase::Up,
        Point::new(224.0, 310.0),
    )];
    let a2: TouchFrameActions = ctrl.poll_with_pointers(
        1.0 / 60.0,
        &idle_inp,
        &evs_lift_look,
        [390.0, 844.0],
        [0.0, 0.0],
        false,
    );
    assert!(a2.get_stick_y() < -0.8);
    assert!(a2.get_attack_down());
    let evs_blur: [TouchPointerEvent; 1] = [TouchPointerEvent::new(
        0,
        TouchPointerPhase::CancelAll,
        Point::new(0.0, 0.0),
    )];
    let a3: TouchFrameActions = ctrl.poll_with_pointers(
        1.0 / 60.0,
        &idle_inp,
        &evs_blur,
        [390.0, 844.0],
        [0.0, 0.0],
        false,
    );
    assert_eq!(a3.get_stick_y(), 0.0);
    assert!(!a3.get_attack_down());
}

#[test]
fn all_four_dimensions_showcase_presets_and_slash_commands_verified() {
    assert_eq!(
        SlashCommand::parse("/tp nether"),
        SlashCommand::TeleportDimension(DimensionId::Nether)
    );
    assert_eq!(
        SlashCommand::parse("/tp heaven"),
        SlashCommand::TeleportDimension(DimensionId::Heaven)
    );
    assert_eq!(
        SlashCommand::parse("/tp end"),
        SlashCommand::TeleportDimension(DimensionId::End)
    );
    assert_eq!(
        SlashCommand::parse("/tp overworld"),
        SlashCommand::TeleportDimension(DimensionId::Overworld)
    );
    assert_eq!(
        SlashCommand::parse("/summon ender_dragon"),
        SlashCommand::Summon(MobKind::EnderDragon)
    );
    assert_eq!(
        SlashCommand::parse("/summon wither"),
        SlashCommand::Summon(MobKind::Wither)
    );
    assert_eq!(
        SlashCommand::parse("/summon sun_spirit"),
        SlashCommand::Summon(MobKind::SunSpirit)
    );
    assert_eq!(
        SlashCommand::parse("/summon aerwhale"),
        SlashCommand::Summon(MobKind::Aerwhale)
    );
    assert_eq!(
        SlashCommand::parse("/give netherite_sword 1"),
        SlashCommand::Give(HotbarItem::NetheriteSword, 1)
    );
    assert_eq!(
        SlashCommand::parse("/give eye_of_ender 12"),
        SlashCommand::Give(HotbarItem::EyeOfEnder, 12)
    );
    let mut scene: MinecraftScene = MinecraftScene::create(true);
    scene.switch_to_dimension(DimensionId::Nether);
    assert_eq!(scene.get_world().active_dimension(), DimensionId::Nether);
    scene.switch_to_dimension(DimensionId::Heaven);
    assert_eq!(scene.get_world().active_dimension(), DimensionId::Heaven);
    scene.switch_to_dimension(DimensionId::End);
    assert_eq!(scene.get_world().active_dimension(), DimensionId::End);
    assert!(
        scene.get_mobs().active_boss_bar(scene.get_pos()).is_some(),
        "expected Ender Dragon boss bar active in The End"
    );
    assert!(
        scene.get_world().active_end_crystal_positions().len() >= 10,
        "expected 10 End Crystals loaded atop End Obsidian Pillars"
    );
    for preset in [
        "overworld",
        "nether",
        "heaven",
        "end",
        "enchant",
        "brewing",
        "crafting",
    ] {
        scene.apply_showcase_preset(preset);
        assert_eq!(scene.get_ui_screen(), UiScreen::Playing);
    }
}

#[test]
fn aercloud_bounce_and_cushion_physics_verified() {
    let mut world: InfiniteWorld = InfiniteWorld::new_with_gen(2026_0517, WorldGenType::Flat, 1);
    let bx: i32 = 4;
    let by: i32 = 50;
    let bz: i32 = 4;
    let _: bool = world.set_block(bx, by, bz, BlockId::BlueAercloud);
    let mut pos: [f32; 3] = [bx as f32 + 0.5, by as f32 + 1.05, bz as f32 + 0.5];
    let mut vel: [f32; 3] = [0.0, -16.0, 0.0];
    let inp: PlayerMotionInput = PlayerMotionInput {
        wish_dir: [0.0; 3],
        jump: false,
        jump_buffered: false,
        coyote_active: false,
        sneak: false,
        sprint: false,
        flying: false,
        in_water: false,
        fly_up: false,
        fly_down: false,
    };
    let bounce_res: PlayerMotionResult =
        step_player_physics(&mut pos, &mut vel, false, false, 1.0 / 60.0, &inp, &world);
    assert!(
        vel[1] > 10.0 && bounce_res.get_fall_impact_speed() == 0.0,
        "BlueAercloud must bounce upward with zero fall impact, got vy={} impact={}",
        vel[1],
        bounce_res.get_fall_impact_speed()
    );
    let _: bool = world.set_block(bx, by, bz, BlockId::GoldAercloud);
    let mut gpos: [f32; 3] = [bx as f32 + 0.5, by as f32 + 1.05, bz as f32 + 0.5];
    let mut gvel: [f32; 3] = [0.0, -18.0, 0.0];
    let cushion_res: PlayerMotionResult =
        step_player_physics(&mut gpos, &mut gvel, false, false, 1.0 / 60.0, &inp, &world);
    assert!(
        cushion_res.get_on_ground() && cushion_res.get_fall_impact_speed() == 0.0,
        "GoldAercloud must absorb fall damage cleanly"
    );
}

#[test]
fn webgl2_packed_chunk_batches_prebake_base_vertex_zero() {
    let scene: MinecraftScene = MinecraftScene::create(true);
    let world: &InfiniteWorld = scene.get_world();
    let eye: [f32; 3] = scene.get_pos();
    let mut gpu: GpuVoxelRenderer = GpuVoxelRenderer::new(true);
    let coords: Vec<ChunkCoord> = world.get_chunks().keys().copied().collect();
    gpu.mark_chunks_dirty(&coords);
    gpu.sync_chunk_meshes(world, eye, [0.0, -1.0]);
    assert!(!gpu.get_packed_entries().is_empty());
    let mesh_buf: &GpuPbrMeshBuffer = gpu.get_cached_mesh_buffer();
    let vert_len: u32 = mesh_buf.get_vertices().len() as u32;
    let indices: &[u32] = mesh_buf.get_indices().as_slice();
    assert!(vert_len > 24);
    let mut checked_slices: usize = 0;
    for entry in gpu.get_packed_entries() {
        for slice in entry.get_slices() {
            assert_eq!(
                slice.get_base_vertex(),
                0,
                "WebGL2 drawElementsInstanced ignores base_vertex; chunk indices must be pre-baked"
            );
            let start: usize = slice.get_index_start() as usize;
            let count: usize = slice.get_index_count() as usize;
            assert!(start + count <= indices.len());
            for &idx in &indices[start..start + count] {
                assert!(
                    idx >= 24 && idx < vert_len,
                    "chunk index {idx} must point into chunk vertices [24..{vert_len})"
                );
            }
            checked_slices += 1;
        }
    }
    assert!(checked_slices > 0);
}
