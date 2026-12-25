use super::*;

#[test]
fn settings_round_trip_and_corruption_fallback() {
    let store: PersistentWorldStore = PersistentWorldStore::in_memory();
    assert_eq!(store.load_settings(), GameSettings::default());
    let mut custom: GameSettings = GameSettings::default();
    custom.set_render_radius(9);
    custom.set_fov_deg(85.5);
    custom.set_mouse_sens_scale(1.45);
    custom.set_audio_muted(true);
    custom.set_shader_preset(ShaderPreset::FilmicAces);
    custom.set_minimap_enabled(false);
    custom.set_touch_mode_raw(1);
    let encoded: String = custom.encode();
    let decoded: GameSettings = GameSettings::decode(&encoded).expect("valid settings decode");
    assert_eq!(decoded, custom);
    assert_eq!(store.save_settings(&custom), Ok(()));
    assert_eq!(store.load_settings(), custom);
    let _: bool = store.get_store().set(KEY_SETTINGS, "v1|deadbeef|corrupt");
    assert_eq!(store.load_settings(), custom);
    let bak_key: String = format!("{KEY_SETTINGS}{KEY_BACKUP_SUFFIX}");
    let _: bool = store.get_store().set(&bak_key, "v1|deadbeef|corrupt_bak");
    assert_eq!(store.load_settings(), GameSettings::default());
}

#[test]
fn world_catalog_create_list_rename_delete() {
    let store: PersistentWorldStore = PersistentWorldStore::in_memory();
    assert!(store.list_worlds().is_empty());
    let w1: WorldMeta = store
        .create_world(
            "樱花湖泊",
            2026_0517,
            GameMode::Survival,
            WorldGenType::Normal,
        )
        .expect("create world 1");
    let w2: WorldMeta = store
        .create_world(
            "   ",
            2026_0517,
            GameMode::Hardcore,
            WorldGenType::Amplified,
        )
        .expect("create world 2");
    assert_ne!(w1.get_id(), w2.get_id());
    assert_eq!(w1.get_name(), "樱花湖泊");
    assert_eq!(w2.get_name(), "New World");
    assert_eq!(store.list_worlds().len(), 2);
    assert_eq!(store.rename_world(w1.get_id(), "翡翠山谷 | v2"), Ok(()));
    let listed: Vec<WorldMeta> = store.list_worlds();
    assert_eq!(listed[0].get_name(), "翡翠山谷 | v2");
    assert_eq!(
        store.rename_world("missing_id", "Nope"),
        Err(StorageError::NotFound)
    );
    assert_eq!(store.delete_world(w2.get_id()), Ok(()));
    assert_eq!(store.list_worlds().len(), 1);
    assert_eq!(store.delete_world(w2.get_id()), Err(StorageError::NotFound));
}

#[test]
fn full_world_snapshot_round_trip_with_600_deltas() {
    let store: PersistentWorldStore = PersistentWorldStore::in_memory();
    let mut meta: WorldMeta = store
        .create_world(
            "生存主世界",
            42_1337,
            GameMode::Survival,
            WorldGenType::Flat,
        )
        .expect("create world");
    meta.set_playtime_secs(7_420);
    meta.set_hardcore_dead(false);
    let mut inventory: PlayerInventory = PlayerInventory::starter_survival();
    inventory.set_selected_hotbar(4);
    inventory.get_mut_slots()[0] = Some(ItemStack::new_with_durability(
        HotbarItem::DiamondPickaxe,
        1,
        1234,
    ));
    inventory.get_mut_slots()[35] = Some(ItemStack::new_full(HotbarItem::Diamond, 17));
    inventory.get_mut_armor()[0] = Some(ItemStack::new_with_durability(
        HotbarItem::IronHelmet,
        1,
        99,
    ));
    inventory.get_mut_armor()[1] = Some(ItemStack::new_full(HotbarItem::DiamondChestplate, 1));
    inventory.set_offhand(Some(ItemStack::new_full(
        HotbarItem::Block(BlockId::Torch),
        32,
    )));
    inventory.set_cursor(Some(ItemStack::new_full(HotbarItem::Coal, 5)));
    inventory.get_mut_craft_grid()[4] = Some(ItemStack::new_full(HotbarItem::Stick, 2));
    let mut entities: BlockEntityStore = BlockEntityStore::default();
    {
        let chest: &mut ChestState = entities.get_or_create_chest([-5, 64, 18]);
        chest.get_mut_slots()[0] = Some(ItemStack::new_full(HotbarItem::GoldIngot, 12));
        chest.get_mut_slots()[26] = Some(ItemStack::new_with_durability(HotbarItem::Bow, 1, 210));
    }
    {
        let furnace: &mut FurnaceState = entities.get_or_create_furnace([3, 65, -12]);
        furnace.set_input(Some(ItemStack::new_full(HotbarItem::RawIron, 6)));
        furnace.set_fuel(Some(ItemStack::new_full(HotbarItem::Coal, 3)));
        furnace.set_output(Some(ItemStack::new_full(HotbarItem::IronIngot, 2)));
        let _: bool = furnace.tick(3.5);
    }
    let mut deltas: Vec<BlockDelta> = Vec::with_capacity(640);
    for z in 0..20 {
        for x in -15..15 {
            deltas.push(BlockDelta::new(x, 42, z, BlockId::TuffBricks, 0));
        }
    }
    for i in 0..40 {
        deltas.push(BlockDelta::new(
            i * 3,
            50 + (i % 5),
            -i,
            BlockId::Water,
            (i % 7) as u8,
        ));
    }
    meta.set_modified_blocks(deltas.len() as u32);
    let snapshot: WorldSaveSnapshot = WorldSaveSnapshot {
        meta: meta.clone(),
        player_pos: [128.75, 67.25, -44.125],
        yaw: 1.75,
        pitch: -0.32,
        health: 16.5,
        hunger: 18.0,
        saturation: 6.25,
        oxygen: 8.5,
        xp_level: 14,
        xp_progress: 0.625,
        fly_mode: true,
        time_of_day: 0.72,
        weather: WeatherKind::Thunder,
        custom_spawn: Some([10.5, 65.0, -3.5]),
        inventory,
        entities,
        deltas,
        blocks_broken: 420,
        blocks_placed: 315,
        items_crafted: 64,
        mobs_slain: 29,
        treasures_found: 5,
        quests_completed: 4,
    };
    assert_eq!(store.save_world(&snapshot), Ok(()));
    let loaded: WorldSaveSnapshot = store
        .load_world(meta.get_id())
        .expect("load saved world snapshot");
    assert_eq!(loaded.get_meta(), snapshot.get_meta());
    assert_eq!(loaded.get_player_pos(), snapshot.get_player_pos());
    assert_eq!(loaded.get_yaw(), snapshot.get_yaw());
    assert_eq!(loaded.get_pitch(), snapshot.get_pitch());
    assert_eq!(loaded.get_health(), snapshot.get_health());
    assert_eq!(loaded.get_hunger(), snapshot.get_hunger());
    assert_eq!(loaded.get_saturation(), snapshot.get_saturation());
    assert_eq!(loaded.get_oxygen(), snapshot.get_oxygen());
    assert_eq!(loaded.get_xp_level(), snapshot.get_xp_level());
    assert_eq!(loaded.get_xp_progress(), snapshot.get_xp_progress());
    assert_eq!(loaded.get_fly_mode(), snapshot.get_fly_mode());
    assert_eq!(loaded.get_time_of_day(), snapshot.get_time_of_day());
    assert_eq!(loaded.get_weather(), snapshot.get_weather());
    assert_eq!(loaded.get_custom_spawn(), snapshot.get_custom_spawn());
    assert_eq!(
        loaded.get_inventory().get_selected_hotbar(),
        snapshot.get_inventory().get_selected_hotbar()
    );
    assert_eq!(
        loaded.get_inventory().get_slots(),
        snapshot.get_inventory().get_slots()
    );
    assert_eq!(
        loaded.get_inventory().get_armor(),
        snapshot.get_inventory().get_armor()
    );
    assert_eq!(
        loaded.get_inventory().get_offhand(),
        snapshot.get_inventory().get_offhand()
    );
    assert_eq!(
        loaded.get_inventory().get_cursor(),
        snapshot.get_inventory().get_cursor()
    );
    assert_eq!(
        loaded.get_inventory().get_craft_grid(),
        snapshot.get_inventory().get_craft_grid()
    );
    assert_eq!(loaded.get_entities().get_chests().len(), 1);
    assert_eq!(loaded.get_entities().get_furnaces().len(), 1);
    let loaded_furnace: &FurnaceState = loaded
        .get_entities()
        .get_furnaces()
        .get(&[3, 65, -12])
        .expect("furnace restored");
    assert!(loaded_furnace.is_lit());
    assert_eq!(loaded.get_deltas().len(), 640);
    assert_eq!(loaded.get_blocks_broken(), 420);
    assert_eq!(loaded.get_blocks_placed(), 315);
    assert_eq!(loaded.get_items_crafted(), 64);
    assert_eq!(loaded.get_mobs_slain(), 29);
    assert_eq!(loaded.get_treasures_found(), 5);
    assert_eq!(loaded.get_quests_completed(), 4);
    assert_eq!(store.rename_world(meta.get_id(), "重命名世界"), Ok(()));
    let renamed: WorldSaveSnapshot = store
        .load_world(meta.get_id())
        .expect("renamed snapshot loads");
    assert_eq!(renamed.get_meta().get_name(), "重命名世界");
    assert_eq!(store.delete_world(meta.get_id()), Ok(()));
    assert_eq!(
        store.load_world(meta.get_id()).err(),
        Some(StorageError::NotFound)
    );
}

#[test]
fn delta_rle_codec_compression_dedup_and_5000_scale() {
    let mut deltas: Vec<BlockDelta> = Vec::with_capacity(5_200);
    for z in 0..50 {
        for x in -50..50 {
            deltas.push(BlockDelta::new(x, 30, z, BlockId::Stone, 0));
        }
    }
    deltas.push(BlockDelta::new(0, 30, 0, BlockId::DiamondOre, 0));
    let encoded: String = WorldSaveSnapshot::encode_deltas(&deltas);
    assert!(encoded.len() < 4_000);
    let decoded: Vec<BlockDelta> =
        WorldSaveSnapshot::decode_deltas(&encoded).expect("decode 5000 deltas");
    assert_eq!(decoded.len(), 5_000);
    assert!(decoded.contains(&BlockDelta::new(0, 30, 0, BlockId::DiamondOre, 0)));
    let empty_enc: String = WorldSaveSnapshot::encode_deltas(&[]);
    let empty_dec: Vec<BlockDelta> =
        WorldSaveSnapshot::decode_deltas(&empty_enc).expect("decode empty deltas");
    assert!(empty_dec.is_empty());
}

#[test]
fn crc32_corruption_detection_and_automatic_backup_recovery() {
    let store: PersistentWorldStore = PersistentWorldStore::in_memory();
    let meta: WorldMeta = store
        .create_world(
            "BackupTest",
            99_123,
            GameMode::Creative,
            WorldGenType::Normal,
        )
        .expect("create world");
    let snap: WorldSaveSnapshot = WorldSaveSnapshot {
        meta: meta.clone(),
        player_pos: [1.0, 64.0, 2.0],
        yaw: 0.0,
        pitch: 0.0,
        health: 20.0,
        hunger: 20.0,
        saturation: 5.0,
        oxygen: 10.0,
        xp_level: 3,
        xp_progress: 0.5,
        fly_mode: false,
        time_of_day: 0.25,
        weather: WeatherKind::Clear,
        custom_spawn: None,
        inventory: PlayerInventory::starter_creative(),
        entities: BlockEntityStore::default(),
        deltas: vec![BlockDelta::new(1, 2, 3, BlockId::GoldOre, 0)],
        blocks_broken: 10,
        blocks_placed: 20,
        items_crafted: 5,
        mobs_slain: 1,
        treasures_found: 2,
        quests_completed: 1,
    };
    assert_eq!(store.save_world(&snap), Ok(()));
    let raw_key: String = format!("{KEY_WORLD_PREFIX}{}", meta.get_id());
    let bak_key: String = format!("{raw_key}{KEY_BACKUP_SUFFIX}");
    let original: String = store
        .get_store()
        .get(&raw_key)
        .expect("primary payload stored");
    let mut tampered: String = original.clone();
    tampered.push('x');
    assert_eq!(
        WorldSaveSnapshot::decode(&tampered).err(),
        Some(StorageError::CorruptedChecksum)
    );
    let _: bool = store.get_store().set(&raw_key, &tampered);
    let recovered: WorldSaveSnapshot = store
        .load_world(meta.get_id())
        .expect("must auto-recover from backup");
    assert_eq!(recovered.get_xp_level(), 3);
    assert_eq!(recovered.get_deltas().len(), 1);
    let _: bool = store.get_store().set(&bak_key, &tampered);
    assert_eq!(
        store.load_world(meta.get_id()).err(),
        Some(StorageError::CorruptedChecksum)
    );
}

#[test]
fn malformed_truncated_and_unsupported_version_payloads_never_panic() {
    let invalid_cases: [&str; 12] = [
        "",
        "v",
        "v1",
        "v1|00000000",
        "v2|00000000|body",
        "v1|nothex00|body",
        "v1|1234|body",
        "x1|00000000|body",
        "v1|00000000|truncated",
        "v99|00000000|",
        "v1|00000000|M,zzzz",
        "v1|00000000|0:0:0:99:0*999999999",
    ];
    for case in invalid_cases {
        assert!(GameSettings::decode(case).is_err());
        assert!(WorldSaveSnapshot::decode(case).is_err());
        assert!(WorldSaveSnapshot::decode_deltas(case).is_err());
    }
    assert_eq!(
        GameSettings::decode("v2|00000000|body"),
        Err(StorageError::UnsupportedVersion)
    );
    let valid_settings: String = GameSettings::default().encode();
    for cut in 0..valid_settings.len() {
        let prefix: &str = &valid_settings[..cut];
        assert!(GameSettings::decode(prefix).is_err());
    }
    let valid_deltas: String =
        WorldSaveSnapshot::encode_deltas(&[BlockDelta::new(-10, 5, 20, BlockId::Obsidian, 0)]);
    for cut in 0..valid_deltas.len() {
        let prefix: &str = &valid_deltas[..cut];
        assert!(WorldSaveSnapshot::decode_deltas(prefix).is_err());
    }
    assert_eq!(
        GameSettings::decode("v1|cbf43926|123456789"),
        Err(StorageError::MalformedData)
    );
    assert_eq!(
        GameSettings::decode("v1|cbf43927|123456789"),
        Err(StorageError::CorruptedChecksum)
    );
}
