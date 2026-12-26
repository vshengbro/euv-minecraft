use super::*;

#[test]
fn mob_roster_smoke() {
    let mobs: MobSystem = MobSystem::new(42);
    assert_eq!(mobs.count(), 0);
    assert_eq!(MobKind::all().len(), 43);
}

#[test]
fn all_43_species_metadata_and_name_roundtrip() {
    let all: &[MobKind; 43] = MobKind::all();
    let mut overworld_count: usize = 0;
    let mut nether_count: usize = 0;
    let mut heaven_count: usize = 0;
    let mut end_count: usize = 0;
    let mut boss_count: usize = 0;
    let mut flying_count: usize = 0;
    let mut aquatic_count: usize = 0;
    let mut boss_bar_count: usize = 0;
    for &kind in all {
        assert!(kind.max_health() > 0.0);
        assert!(kind.half_width() > 0.0);
        assert!(kind.height() > 0.0);
        assert!(!kind.name_zh().is_empty());
        assert!(kind.xp_reward() > 0.0);
        assert_eq!(MobKind::from_name(kind.name_zh()), Some(kind));
        match kind.native_dimension() {
            DimensionId::Overworld => overworld_count += 1,
            DimensionId::Nether => nether_count += 1,
            DimensionId::Heaven => heaven_count += 1,
            DimensionId::End => end_count += 1,
        }
        if kind.is_boss() {
            boss_count += 1;
        }
        if kind.is_flying() {
            flying_count += 1;
        }
        if kind.is_aquatic() {
            aquatic_count += 1;
        }
        if kind.boss_bar_style().is_some() {
            boss_bar_count += 1;
        }
    }
    assert_eq!(overworld_count, 25);
    assert_eq!(nether_count, 9);
    assert_eq!(heaven_count, 5);
    assert_eq!(end_count, 4);
    assert_eq!(boss_count, 3);
    assert_eq!(flying_count, 10);
    assert_eq!(aquatic_count, 4);
    assert_eq!(boss_bar_count, 4);
    assert_eq!(MobKind::Chicken.max_health(), 6.0);
    assert_eq!(MobKind::Horse.max_health(), 26.0);
    assert_eq!(MobKind::IronGolem.max_health(), 100.0);
    assert_eq!(MobKind::Warden.max_health(), 250.0);
    assert_eq!(MobKind::SunSpirit.max_health(), 260.0);
    assert_eq!(MobKind::Wither.max_health(), 300.0);
    assert_eq!(MobKind::EnderDragon.max_health(), 400.0);
    assert_eq!(MobKind::Ghast.loot_drop(), HotbarItem::GhastTear);
    assert_eq!(MobKind::Blaze.loot_drop(), HotbarItem::BlazeRod);
    assert_eq!(MobKind::WitherSkeleton.loot_drop(), HotbarItem::WitherSkull);
    assert_eq!(MobKind::Wither.loot_drop(), HotbarItem::NetherStar);
    assert_eq!(MobKind::Enderman.loot_drop(), HotbarItem::EnderPearl);
    assert_eq!(MobKind::Shulker.loot_drop(), HotbarItem::ShulkerShell);
    assert_eq!(MobKind::Slime.loot_drop(), HotbarItem::Slimeball);
    assert_eq!(MobKind::MagmaCube.loot_drop(), HotbarItem::MagmaCream);
    assert_eq!(MobKind::Phantom.loot_drop(), HotbarItem::PhantomMembrane);
    assert_eq!(MobKind::Bee.loot_drop(), HotbarItem::Honeycomb);
    assert_eq!(
        MobKind::Warden.loot_drop(),
        HotbarItem::Block(BlockId::Sculk)
    );
    assert_eq!(MobKind::Aerwhale.loot_drop(), HotbarItem::AmbrosiumShard);
    assert_eq!(
        MobKind::Zephyr.loot_drop(),
        HotbarItem::Block(BlockId::BlueAercloud)
    );
    assert_eq!(MobKind::Valkyrie.loot_drop(), HotbarItem::ZaniteGem);
    assert_eq!(MobKind::SunSpirit.loot_drop(), HotbarItem::SunRelic);
    assert_eq!(MobKind::EnderDragon.loot_drop(), HotbarItem::DragonBreath);
    assert_eq!(
        MobKind::SunSpirit.bonus_loot_drop(),
        Some((HotbarItem::GravititeIngot, 4))
    );
    assert_eq!(
        MobKind::EnderDragon.bonus_loot_drop(),
        Some((HotbarItem::Block(BlockId::DragonEgg), 1))
    );
    assert_eq!(
        MobKind::Wither.bonus_loot_drop(),
        Some((HotbarItem::NetherStar, 1))
    );
    assert_eq!(
        MobKind::IronGolem.bonus_loot_drop(),
        Some((HotbarItem::IronIngot, 4))
    );
    assert!(MobKind::Wither.is_fire_immune());
    assert!(MobKind::SunSpirit.is_fire_immune());
    assert!(MobKind::EnderDragon.is_fire_immune());
    assert!(MobKind::Blaze.is_fire_immune());
    assert!(!MobKind::Zombie.is_fire_immune());
    let name_pairs: [(&str, MobKind); 43] = [
        ("sheep", MobKind::Sheep),
        ("COW", MobKind::Cow),
        ("Pig", MobKind::Pig),
        ("chicken", MobKind::Chicken),
        ("wolf", MobKind::Wolf),
        ("zombie", MobKind::Zombie),
        ("skeleton", MobKind::Skeleton),
        ("creeper", MobKind::Creeper),
        ("spider", MobKind::Spider),
        ("horse", MobKind::Horse),
        ("cat", MobKind::Cat),
        ("villager", MobKind::Villager),
        ("iron_golem", MobKind::IronGolem),
        ("bee", MobKind::Bee),
        ("fox", MobKind::Fox),
        ("squid", MobKind::Squid),
        ("dolphin", MobKind::Dolphin),
        ("turtle", MobKind::Turtle),
        ("cave_spider", MobKind::CaveSpider),
        ("witch", MobKind::Witch),
        ("slime", MobKind::Slime),
        ("phantom", MobKind::Phantom),
        ("drowned", MobKind::Drowned),
        ("pillager", MobKind::Pillager),
        ("warden", MobKind::Warden),
        ("piglin", MobKind::Piglin),
        ("zombified_piglin", MobKind::ZombifiedPiglin),
        ("ghast", MobKind::Ghast),
        ("blaze", MobKind::Blaze),
        ("magma_cube", MobKind::MagmaCube),
        ("wither_skeleton", MobKind::WitherSkeleton),
        ("strider", MobKind::Strider),
        ("hoglin", MobKind::Hoglin),
        ("wither", MobKind::Wither),
        ("moa", MobKind::Moa),
        ("aerwhale", MobKind::Aerwhale),
        ("zephyr", MobKind::Zephyr),
        ("valkyrie", MobKind::Valkyrie),
        ("sun_spirit", MobKind::SunSpirit),
        ("enderman", MobKind::Enderman),
        ("shulker", MobKind::Shulker),
        ("endermite", MobKind::Endermite),
        ("ender_dragon", MobKind::EnderDragon),
    ];
    for (token, expected) in name_pairs {
        assert_eq!(MobKind::from_name(token), Some(expected));
    }
    assert_eq!(
        MobKind::from_name("EnderDragon"),
        Some(MobKind::EnderDragon)
    );
    assert_eq!(MobKind::from_name("Sun Spirit"), Some(MobKind::SunSpirit));
    assert_eq!(MobKind::from_name("not_a_mob"), None);
}

#[test]
fn slime_and_magma_cube_split_on_death() {
    let mut mobs: MobSystem = MobSystem::new(101);
    mobs.spawn_kind_at(MobKind::Slime, [0.0, 50.0, 2.0]);
    let hit: Option<MobHitResult> =
        mobs.try_melee_hit([0.0, 50.5, 0.0], [0.0, 0.0, 1.0], 5.0, 100.0);
    assert!(hit.is_some());
    if let Some(res) = hit {
        assert!(res.get_killed());
        assert_eq!(res.get_kind(), MobKind::Slime);
    }
    assert_eq!(mobs.count(), 2);
    for m in mobs.get_mobs() {
        assert_eq!(m.get_kind(), MobKind::Slime);
        assert!(m.get_variant_scale() <= 0.55);
    }
    let child_pos: [f32; 3] = mobs.get_mobs()[0].get_pos();
    let child_hit: Option<MobHitResult> =
        mobs.try_arrow_hit([child_pos[0], child_pos[1] + 0.25, child_pos[2]], 100.0);
    assert!(child_hit.is_some());
    assert_eq!(mobs.count(), 1);
    mobs.clear_all();
    mobs.spawn_kind_at(MobKind::MagmaCube, [0.0, 50.0, 2.0]);
    let mhit: Option<MobHitResult> = mobs.try_arrow_hit([0.0, 50.4, 2.0], 100.0);
    assert!(mhit.is_some());
    assert_eq!(mobs.count(), 2);
    for m in mobs.get_mobs() {
        assert_eq!(m.get_kind(), MobKind::MagmaCube);
        assert!(m.get_variant_scale() <= 0.55);
    }
}

#[test]
fn wolf_taming_villager_proximity_and_horse_mounting() {
    let mut mobs: MobSystem = MobSystem::new(77);
    let player: [f32; 3] = [10.0, 50.0, 10.0];
    assert!(!mobs.try_tame_nearest_wolf(player, 6.0));
    assert!(!mobs.find_nearest_villager(player, 6.0));
    assert!(!mobs.try_mount_nearest_horse(player, 6.0));
    mobs.spawn_kind_at(MobKind::Wolf, [12.0, 50.0, 10.0]);
    mobs.spawn_kind_at(MobKind::Villager, [13.0, 50.0, 10.0]);
    mobs.spawn_kind_at(MobKind::Horse, [11.5, 50.0, 10.0]);
    assert!(mobs.try_tame_nearest_wolf(player, 5.0));
    assert!(!mobs.try_tame_nearest_wolf(player, 5.0));
    assert!(mobs.get_mobs()[0].get_tamed());
    assert!(mobs.find_nearest_villager(player, 5.0));
    assert!(!mobs.find_nearest_villager(player, 1.5));
    assert!(mobs.try_mount_nearest_horse(player, 5.0));
    assert!(!mobs.try_mount_nearest_horse(player, 0.5));
}

#[test]
fn ender_dragon_crystal_healing_beams_and_shock_damage() {
    let world: InfiniteWorld = InfiniteWorld::new(2026_0517, 1);
    let mut mobs: MobSystem = MobSystem::new(999);
    mobs.spawn_kind_at(MobKind::EnderDragon, [18.0, 80.0, 0.0]);
    let dmg_hit: Option<MobHitResult> = mobs.try_arrow_hit([18.0, 81.0, 0.0], 60.0);
    assert!(dmg_hit.is_some());
    let hp_after_hit: f32 = mobs.get_mobs()[0].get_health();
    assert!(hp_after_hit < MobKind::EnderDragon.max_health());
    let crystals: [[f32; 3]; 1] = [[12.0, 82.0, 0.0]];
    let ctx: MobUpdateContext<'_> =
        MobUpdateContext::new(0.5, [0.0, 66.0, 0.0], 0.5, true, &crystals, false);
    let outcome: MobUpdateOutcome = mobs.update_with_context(&world, ctx);
    assert!(!outcome.get_crystal_beams().is_empty());
    let hp_after_heal: f32 = mobs.get_mobs()[0].get_health();
    assert!(hp_after_heal > hp_after_hit);
    mobs.damage_ender_dragon_crystal_shock(crystals[0]);
    let hp_after_shock: f32 = mobs.get_mobs()[0].get_health();
    assert!(hp_after_shock < hp_after_heal);
}

#[test]
fn boss_bars_for_all_four_boss_bar_species() {
    let cases: [(MobKind, BossBarStyle); 4] = [
        (MobKind::EnderDragon, BossBarStyle::EnderDragon),
        (MobKind::Wither, BossBarStyle::Wither),
        (MobKind::SunSpirit, BossBarStyle::SunSpirit),
        (MobKind::Warden, BossBarStyle::Warden),
    ];
    let mut mobs: MobSystem = MobSystem::new(55);
    for (kind, style) in cases {
        mobs.clear_all();
        mobs.spawn_kind_at(kind, [0.0, 70.0, 12.0]);
        let bar: Option<BossBarSnapshot> = mobs.active_boss_bar([0.0, 70.0, 0.0]);
        assert!(bar.is_some());
        if let Some(snap) = bar {
            assert_eq!(snap.get_kind(), kind);
            assert_eq!(snap.get_style(), style);
            assert_eq!(snap.get_name_zh(), kind.name_zh());
            assert!((snap.health_ratio() - 1.0).abs() < 1e-4);
        }
        let _: Option<MobHitResult> = mobs.try_arrow_hit([0.0, 71.0, 12.0], 50.0);
        let damaged: Option<BossBarSnapshot> = mobs.active_boss_bar([0.0, 70.0, 0.0]);
        assert!(damaged.is_some());
        if let Some(snap) = damaged {
            assert!(snap.health_ratio() < 1.0);
            assert!(snap.health_ratio() > 0.0);
        }
    }
    mobs.clear_all();
    assert!(mobs.active_boss_bar([0.0, 70.0, 0.0]).is_none());
}

#[test]
fn dimension_population_for_all_four_realms() {
    let world: InfiniteWorld = InfiniteWorld::new(2026_0517, 1);
    let spawn: [f32; 3] = world.spawn_position();
    let mut mobs: MobSystem = MobSystem::new(2026_0517);
    mobs.populate_for_dimension(&world, spawn, DimensionId::Overworld);
    assert!(mobs.count() >= 6);
    assert!(
        mobs.get_mobs()
            .iter()
            .all(|m: &Mob| m.get_kind().native_dimension() == DimensionId::Overworld)
    );
    mobs.clear_all();
    mobs.populate_for_dimension(&world, spawn, DimensionId::Nether);
    assert!(mobs.count() >= 5);
    assert!(
        mobs.get_mobs()
            .iter()
            .all(|m: &Mob| m.get_kind().native_dimension() == DimensionId::Nether)
    );
    mobs.clear_all();
    mobs.populate_for_dimension(&world, spawn, DimensionId::Heaven);
    assert!(mobs.count() >= 4);
    assert!(
        mobs.get_mobs()
            .iter()
            .any(|m: &Mob| m.get_kind() == MobKind::SunSpirit)
    );
    mobs.clear_all();
    mobs.set_sun_spirit_defeated(true);
    mobs.populate_for_dimension(&world, spawn, DimensionId::Heaven);
    assert!(
        mobs.get_mobs()
            .iter()
            .all(|m: &Mob| m.get_kind() != MobKind::SunSpirit)
    );
    mobs.clear_all();
    mobs.populate_for_dimension(&world, spawn, DimensionId::End);
    assert!(mobs.count() >= 3);
    assert!(
        mobs.get_mobs()
            .iter()
            .any(|m: &Mob| m.get_kind() == MobKind::EnderDragon)
    );
    mobs.clear_all();
    mobs.set_dragon_defeated(true);
    mobs.populate_for_dimension(&world, spawn, DimensionId::End);
    assert!(
        mobs.get_mobs()
            .iter()
            .all(|m: &Mob| m.get_kind() != MobKind::EnderDragon)
    );
}

#[test]
fn projectiles_status_effects_invisibility_and_pbr_models() {
    let world: InfiniteWorld = InfiniteWorld::new(2026_0517, 1);
    let spawn: [f32; 3] = world.spawn_position();
    let mut mobs: MobSystem = MobSystem::new(303);
    mobs.spawn_kind_at(MobKind::Ghast, [spawn[0] + 12.0, spawn[1] + 8.0, spawn[2]]);
    mobs.spawn_kind_at(MobKind::Blaze, [spawn[0] - 10.0, spawn[1] + 4.0, spawn[2]]);
    mobs.spawn_kind_at(MobKind::CaveSpider, [spawn[0] + 0.9, spawn[1], spawn[2]]);
    mobs.spawn_kind_at(
        MobKind::WitherSkeleton,
        [spawn[0] - 0.9, spawn[1], spawn[2]],
    );
    let outcome: MobUpdateOutcome = mobs.update_with_context(
        &world,
        MobUpdateContext::new(0.05, spawn, 0.75, true, &[], false),
    );
    assert!(!outcome.get_projectiles().is_empty());
    assert!(
        outcome
            .get_inflicted_effects()
            .iter()
            .any(|e: &(PotionEffectKind, f32, u8)| e.0 == PotionEffectKind::Poison)
    );
    assert!(
        outcome
            .get_inflicted_effects()
            .iter()
            .any(|e: &(PotionEffectKind, f32, u8)| e.0 == PotionEffectKind::Wither)
    );
    mobs.clear_all();
    mobs.spawn_kind_at(MobKind::Zombie, [spawn[0] + 12.0, spawn[1], spawn[2]]);
    let _: MobUpdateOutcome = mobs.update_with_context(
        &world,
        MobUpdateContext::new(0.05, spawn, 0.75, true, &[], true),
    );
    let invis_moving: bool = mobs.get_mobs()[0].get_moving();
    assert!(!invis_moving);
    let _: MobUpdateOutcome = mobs.update_with_context(
        &world,
        MobUpdateContext::new(0.05, spawn, 0.75, true, &[], false),
    );
    assert!(mobs.get_mobs()[0].get_moving());
    mobs.clear_all();
    mobs.spawn_kind_at(MobKind::Wither, [spawn[0] + 10.0, spawn[1] + 5.0, spawn[2]]);
    mobs.spawn_kind_at(
        MobKind::SunSpirit,
        [spawn[0] - 10.0, spawn[1] + 5.0, spawn[2]],
    );
    mobs.spawn_kind_at(MobKind::Zephyr, [spawn[0], spawn[1] + 7.0, spawn[2] + 10.0]);
    mobs.spawn_kind_at(MobKind::Witch, [spawn[0] + 6.0, spawn[1], spawn[2]]);
    mobs.spawn_kind_at(MobKind::Shulker, [spawn[0] - 6.0, spawn[1], spawn[2]]);
    mobs.spawn_kind_at(MobKind::Warden, [spawn[0], spawn[1], spawn[2] - 8.0]);
    mobs.spawn_kind_at(
        MobKind::Pillager,
        [spawn[0] + 9.0, spawn[1], spawn[2] + 4.0],
    );
    let ranged_out: MobUpdateOutcome = mobs.update_with_context(
        &world,
        MobUpdateContext::new(0.05, spawn, 0.75, true, &[], false),
    );
    let expected_projs: [MobProjectileKind; 7] = [
        MobProjectileKind::WitherSkull,
        MobProjectileKind::SolarFlare,
        MobProjectileKind::ZephyrGust,
        MobProjectileKind::WitchPotion,
        MobProjectileKind::ShulkerBullet,
        MobProjectileKind::SonicBoom,
        MobProjectileKind::Arrow,
    ];
    for expected in expected_projs {
        assert!(
            ranged_out
                .get_projectiles()
                .iter()
                .any(|p: &MobProjectileEvent| p.get_kind() == expected)
        );
    }
    assert!(
        ranged_out
            .get_inflicted_effects()
            .iter()
            .any(|e: &(PotionEffectKind, f32, u8)| e.0 == PotionEffectKind::Levitation)
    );
    mobs.clear_all();
    mobs.spawn_kind_at(MobKind::Enderman, [spawn[0] + 3.0, spawn[1], spawn[2]]);
    let before_tp: [f32; 3] = mobs.get_mobs()[0].get_pos();
    let _: Option<MobHitResult> =
        mobs.try_arrow_hit([before_tp[0], before_tp[1] + 1.2, before_tp[2]], 5.0);
    let after_tp: [f32; 3] = mobs.get_mobs()[0].get_pos();
    assert!((after_tp[0] - before_tp[0]).hypot(after_tp[2] - before_tp[2]) >= 4.0);
    mobs.clear_all();
    mobs.spawn_kind_at(MobKind::IronGolem, [spawn[0], spawn[1], spawn[2]]);
    mobs.spawn_kind_at(MobKind::Zombie, [spawn[0] + 1.4, spawn[1], spawn[2]]);
    let zombie_hp_before: f32 = mobs.get_mobs()[1].get_health();
    let _: MobUpdateOutcome = mobs.update_with_context(
        &world,
        MobUpdateContext::new(
            0.05,
            [spawn[0] + 30.0, spawn[1], spawn[2]],
            0.75,
            true,
            &[],
            false,
        ),
    );
    assert!(mobs.get_mobs()[1].get_health() < zombie_hp_before);
    mobs.clear_all();
    for (idx, &kind) in MobKind::all().iter().enumerate() {
        let fx: f32 = (idx % 8) as f32 * 4.0;
        let fz: f32 = (idx / 8) as f32 * 4.0;
        mobs.spawn_kind_at(kind, [fx, 60.0, fz]);
    }
    let mut instances: Vec<GpuPbrInstance3D> = Vec::new();
    let mut batches: Vec<GpuPbrDrawBatch> = Vec::new();
    let mut materials: Vec<GpuMaterialData3D> = Vec::new();
    let mut frame: DynamicPbrFrame<'_> =
        DynamicPbrFrame::new(&mut instances, &mut batches, &mut materials);
    mobs.append_pbr_meshes([14.0, 62.0, 12.0], &mut frame);
    assert!(instances.len() >= 220);
    assert!(!batches.is_empty());
}
