use super::*;

#[test]
fn stress_chunk_generation_and_lighting_budget() {
    let start: Instant = Instant::now();
    let world: InfiniteWorld = InfiniteWorld::new_with_gen(2026_0517, WorldGenType::Normal, 3);
    let elapsed_ms: u128 = start.elapsed().as_millis();
    assert!(
        world.loaded_chunk_count() >= 49,
        "expected >=49 preloaded chunks, got {}",
        world.loaded_chunk_count()
    );
    let limit_ms: u128 = if cfg!(debug_assertions) {
        18_000
    } else {
        4_000
    };
    assert!(
        elapsed_ms < limit_ms,
        "chunk generation + BFS lighting exceeded budget: {elapsed_ms}ms >= {limit_ms}ms"
    );
}

#[test]
fn stress_greedy_meshing_49_chunks_budget() {
    let world: InfiniteWorld = InfiniteWorld::new_with_gen(2026_0517, WorldGenType::Normal, 3);
    let start: Instant = Instant::now();
    let mut total_tris: usize = 0;
    let mut meshed: usize = 0;
    for cx in -3..=3 {
        for cz in -3..=3 {
            let coord: ChunkCoord = ChunkCoord::new(cx, cz);
            if let Some(snap) = world.light_snapshot(coord) {
                let mesh: ChunkMesh = build_chunk_mesh(coord, &snap);
                total_tris = total_tris.saturating_add(mesh.get_total_triangles());
                meshed += 1;
            }
        }
    }
    let elapsed_ms: u128 = start.elapsed().as_millis();
    assert_eq!(meshed, 49);
    assert!(total_tris > 1_000);
    let limit_ms: u128 = if cfg!(debug_assertions) {
        15_000
    } else {
        3_000
    };
    assert!(
        elapsed_ms < limit_ms,
        "greedy meshing 49 chunks exceeded budget: {elapsed_ms}ms >= {limit_ms}ms (tris={total_tris})"
    );
}

#[test]
fn stress_simulation_1000_ticks_budget() {
    let mut world: InfiniteWorld = InfiniteWorld::new_with_gen(2026_0517, WorldGenType::Normal, 2);
    let spawn: [f32; 3] = world.spawn_position();
    let mut mobs: MobSystem = MobSystem::new(2026_0517);
    mobs.populate_initial(&world, spawn);
    let mut ballistics: BallisticsSystem = BallisticsSystem::new();
    let mut fluid_sim: FluidSimulator = FluidSimulator::new();
    let mut entities: BlockEntityStore = BlockEntityStore::default();
    let furn: &mut FurnaceState = entities.get_or_create_furnace([0, 64, 0]);
    furn.set_input(Some(ItemStack::new_full(
        HotbarItem::Block(BlockId::IronOre),
        64,
    )));
    furn.set_fuel(Some(ItemStack::new_full(HotbarItem::Coal, 16)));
    let mut pos: [f32; 3] = spawn;
    let mut vel: [f32; 3] = [0.0; 3];
    let motion_in: PlayerMotionInput = PlayerMotionInput {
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
    let start: Instant = Instant::now();
    for tick in 0..1_000_u32 {
        let dt: f32 = 1.0 / 60.0;
        let _m: PlayerMotionResult =
            step_player_physics(&mut pos, &mut vel, true, false, dt, &motion_in, &world);
        let _mo: MobUpdateOutcome = mobs.update(dt, &world, pos, 0.25, true);
        let _bs: BallisticsStepResult = ballistics.update(dt, &world, pos);
        fluid_sim.update(dt, &mut world);
        let _toggled: Vec<([i32; 3], bool)> = entities.tick_all_furnaces(dt);
        if tick % 250 == 0 {
            pos = spawn;
            vel = [0.0; 3];
        }
    }
    let elapsed_ms: u128 = start.elapsed().as_millis();
    let limit_ms: u128 = if cfg!(debug_assertions) {
        12_000
    } else {
        2_500
    };
    assert!(
        elapsed_ms < limit_ms,
        "1000 simulation ticks exceeded budget: {elapsed_ms}ms >= {limit_ms}ms"
    );
    let iron_out: u16 = entities
        .get_furnaces()
        .get(&[0, 64, 0])
        .and_then(|f: &FurnaceState| f.get_output())
        .map_or(0, |s: ItemStack| s.get_count());
    assert!(
        iron_out >= 1,
        "expected furnace to smelt at least 1 iron ingot over 1000 ticks"
    );
}

#[test]
fn stress_persistence_5000_deltas_roundtrip_budget() {
    let store: PersistentWorldStore = PersistentWorldStore::in_memory();
    let meta: WorldMeta = store
        .create_world(
            "StressWorld",
            77_889,
            GameMode::Survival,
            WorldGenType::Normal,
        )
        .expect("create stress world");
    let mut deltas: Vec<BlockDelta> = Vec::with_capacity(5_000);
    for i in 0..5_000_i32 {
        let blk: BlockId = if i % 7 == 0 {
            BlockId::Torch
        } else if i % 3 == 0 {
            BlockId::Cobblestone
        } else {
            BlockId::Stone
        };
        deltas.push(BlockDelta::new(
            i % 200,
            60 + (i / 200) % 25,
            i / 500,
            blk,
            0,
        ));
    }
    let snap: WorldSaveSnapshot = WorldSaveSnapshot {
        meta: meta.clone(),
        player_pos: [12.5, 70.0, 8.5],
        yaw: 1.5,
        pitch: -0.1,
        health: 18.0,
        hunger: 16.0,
        saturation: 4.0,
        oxygen: 10.0,
        xp_level: 7,
        xp_progress: 0.45,
        fly_mode: false,
        time_of_day: 0.33,
        weather: WeatherKind::Rain,
        custom_spawn: Some([12.5, 70.0, 8.5]),
        inventory: PlayerInventory::starter_survival(),
        entities: BlockEntityStore::default(),
        deltas,
        blocks_broken: 420,
        blocks_placed: 310,
        items_crafted: 55,
        mobs_slain: 18,
        treasures_found: 4,
        quests_completed: 5,
        current_dimension: DimensionId::Overworld,
        status_effects: StatusEffectManager::default(),
        dragon_defeated: false,
        wither_defeated: false,
        sun_spirit_defeated: false,
    };
    let start: Instant = Instant::now();
    store.save_world(&snap).expect("save 5000-delta snapshot");
    let loaded: WorldSaveSnapshot = store
        .load_world(meta.get_id())
        .expect("load 5000-delta snapshot");
    let elapsed_ms: u128 = start.elapsed().as_millis();
    assert_eq!(loaded.get_deltas().len(), snap.get_deltas().len());
    assert_eq!(loaded.get_xp_level(), 7);
    let limit_ms: u128 = if cfg!(debug_assertions) { 4_000 } else { 1_000 };
    assert!(
        elapsed_ms < limit_ms,
        "5000-delta save+load roundtrip exceeded budget: {elapsed_ms}ms >= {limit_ms}ms"
    );
}

#[test]
fn stress_all_four_dimensions_switch_and_mesh_budget() {
    let start: Instant = Instant::now();
    let mut world: InfiniteWorld = InfiniteWorld::new_with_gen(2026_0517, WorldGenType::Normal, 2);
    let mut total_tris: usize = 0;
    for dim in [
        DimensionId::Nether,
        DimensionId::Heaven,
        DimensionId::End,
        DimensionId::Overworld,
    ] {
        let _: [f32; 3] = world.switch_dimension(dim, 2);
        for cx in -1..=1 {
            for cz in -1..=1 {
                let coord: ChunkCoord = ChunkCoord::new(cx, cz);
                if let Some(snap) = world.light_snapshot(coord) {
                    let mesh: ChunkMesh = build_chunk_mesh(coord, &snap);
                    total_tris = total_tris.saturating_add(mesh.get_total_triangles());
                }
            }
        }
    }
    let elapsed_ms: u128 = start.elapsed().as_millis();
    assert!(total_tris > 1_000);
    let limit_ms: u128 = if cfg!(debug_assertions) {
        22_000
    } else {
        5_000
    };
    assert!(
        elapsed_ms < limit_ms,
        "4-dimension switch + mesh exceeded budget: {elapsed_ms}ms >= {limit_ms}ms (tris={total_tris})"
    );
}
