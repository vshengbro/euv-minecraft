use super::*;

#[test]
fn world_gen_type_methods_and_all_12_biome_metadata_verified() {
    assert_eq!(WorldGenType::Normal.next(), WorldGenType::Flat);
    assert_eq!(WorldGenType::Flat.next(), WorldGenType::Amplified);
    assert_eq!(WorldGenType::Amplified.next(), WorldGenType::Normal);
    for preset in [
        WorldGenType::Normal,
        WorldGenType::Flat,
        WorldGenType::Amplified,
    ] {
        let code: u8 = preset.encode_u8();
        assert_eq!(WorldGenType::decode_u8(code), preset);
        assert!(!preset.name_zh().is_empty());
    }
    assert_eq!(WorldGenType::decode_u8(99), WorldGenType::Normal);
    let all_biomes: [BiomeId; 12] = [
        BiomeId::Plains,
        BiomeId::CherryGrove,
        BiomeId::OakForest,
        BiomeId::Desert,
        BiomeId::SnowyPeaks,
        BiomeId::Ocean,
        BiomeId::LushHills,
        BiomeId::BirchForest,
        BiomeId::Taiga,
        BiomeId::Mountains,
        BiomeId::River,
        BiomeId::Swamp,
    ];
    for biome in all_biomes {
        assert!(!biome.name_zh().is_empty());
        let expected_cold: bool = matches!(biome, BiomeId::SnowyPeaks | BiomeId::Taiga);
        assert_eq!(biome.is_cold(), expected_cold);
        let gt: [f32; 3] = biome.grass_tint();
        let ft: [f32; 3] = biome.foliage_tint();
        for c in 0..3_usize {
            assert!(
                (0.82..=1.08).contains(&gt[c]),
                "grass tint out of range for {biome:?}: {gt:?}"
            );
            assert!(
                (0.82..=1.08).contains(&ft[c]),
                "foliage tint out of range for {biome:?}: {ft:?}"
            );
        }
    }
}

#[test]
fn deterministic_terrain_and_all_12_biomes_reachable() {
    let a: (BiomeId, i32) =
        sample_biome_and_height_with_gen(320, -480, 98765, WorldGenType::Normal);
    let b: (BiomeId, i32) =
        sample_biome_and_height_with_gen(320, -480, 98765, WorldGenType::Normal);
    assert_eq!(a, b);
    let mut diffs: usize = 0;
    for i in 0..24_i32 {
        let wx: i32 = 120 + i * 37;
        let wz: i32 = -150 + i * 29;
        if sample_biome_and_height_with_gen(wx, wz, 11111, WorldGenType::Normal)
            != sample_biome_and_height_with_gen(wx, wz, 22222, WorldGenType::Normal)
        {
            diffs += 1;
        }
    }
    assert!(diffs >= 16, "different seeds must vary terrain: {diffs}");
    let mut seen: HashSet<BiomeId> = HashSet::new();
    let mut z: i32 = -1200;
    while z <= 1200 {
        let mut x: i32 = -1200;
        while x <= 1200 {
            let (biome, _): (BiomeId, i32) =
                sample_biome_and_height_with_gen(x, z, 2026_0517, WorldGenType::Normal);
            let _: bool = seen.insert(biome);
            x += 16;
        }
        z += 16;
    }
    assert_eq!(seen.len(), 12, "expected all 12 biomes, found {seen:?}");
}

#[test]
fn world_gen_presets_flat_normal_and_amplified_verified() {
    let flat: InfiniteWorld = InfiniteWorld::new_with_gen(777, WorldGenType::Flat, 1);
    assert_eq!(flat.get_gen_type(), WorldGenType::Flat);
    assert_eq!(flat.get_block(0, 0, 0), BlockId::Bedrock);
    assert_eq!(flat.get_block(0, 1, 0), BlockId::Stone);
    assert_eq!(flat.get_block(0, 38, 0), BlockId::Stone);
    assert_eq!(flat.get_block(0, 39, 0), BlockId::Dirt);
    assert_eq!(flat.get_block(0, 42, 0), BlockId::Dirt);
    assert_eq!(flat.get_block(0, 43, 0), BlockId::Grass);
    assert_eq!(flat.get_block(0, 44, 0), BlockId::Air);
    assert_eq!(flat.get_block(12, 43, 5), BlockId::Grass);
    assert_eq!(flat.get_block(12, 44, 5), BlockId::Air);
    let spawn: [f32; 3] = flat.spawn_position();
    assert!(spawn[1] > SEA_LEVEL as f32);
    let mut max_normal: i32 = 0;
    let mut max_amp: i32 = 0;
    let mut z: i32 = -600;
    while z <= 600 {
        let mut x: i32 = -600;
        while x <= 600 {
            let (_, hn): (BiomeId, i32) =
                sample_biome_and_height_with_gen(x, z, 4242, WorldGenType::Normal);
            let (_, ha): (BiomeId, i32) =
                sample_biome_and_height_with_gen(x, z, 4242, WorldGenType::Amplified);
            if hn > max_normal {
                max_normal = hn;
            }
            if ha > max_amp {
                max_amp = ha;
            }
            x += 24;
        }
        z += 24;
    }
    assert!(
        max_normal > 55,
        "normal should have hills/mountains: {max_normal}"
    );
    assert!(
        max_amp >= 90,
        "amplified should soar to dramatic peaks: {max_amp}"
    );
    assert!(
        max_amp <= 112,
        "amplified height must stay within chunk cap: {max_amp}"
    );
    assert!(
        max_amp > max_normal,
        "amplified max {max_amp} should exceed normal {max_normal}"
    );
}

#[test]
fn all_six_ores_caves_ravines_trees_and_flora_present() {
    let mut seen_ores: HashSet<BlockId> = HashSet::new();
    let mut seen_trees: HashSet<BlockId> = HashSet::new();
    let mut seen_flora: HashSet<BlockId> = HashSet::new();
    let mut cave_air_count: usize = 0;
    let mut deep_lava_count: usize = 0;
    let mut ravine_deep_carve: usize = 0;
    for cz in 4..10_i32 {
        for cx in 4..10_i32 {
            let chunk: Chunk =
                build_full_chunk_with_gen(ChunkCoord::new(cx, cz), 2026_0517, WorldGenType::Normal);
            for lz in 0..CHUNK_SIZE {
                for lx in 0..CHUNK_SIZE {
                    let th: usize = chunk.get_terrain_heights()[lz * CHUNK_SIZE + lx] as usize;
                    for y in 1..CHUNK_HEIGHT {
                        let b: BlockId = chunk.get_block(lx, y, lz);
                        match b {
                            BlockId::CoalOre
                            | BlockId::IronOre
                            | BlockId::LapisOre
                            | BlockId::GoldOre
                            | BlockId::RedstoneOre
                            | BlockId::DiamondOre => {
                                let _: bool = seen_ores.insert(b);
                            }
                            BlockId::OakLog
                            | BlockId::BirchLog
                            | BlockId::SpruceLog
                            | BlockId::CherryLog => {
                                let _: bool = seen_trees.insert(b);
                            }
                            BlockId::TallGrass | BlockId::Poppy | BlockId::Dandelion => {
                                let _: bool = seen_flora.insert(b);
                            }
                            BlockId::Lava if y <= 14 => {
                                deep_lava_count += 1;
                            }
                            BlockId::Air if y >= 10 && y + 6 < th => {
                                cave_air_count += 1;
                                if y <= 24 && th > SEA_LEVEL as usize + 2 {
                                    ravine_deep_carve += 1;
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }
    assert_eq!(
        seen_ores.len(),
        6,
        "expected all 6 ore types, got {seen_ores:?}"
    );
    assert!(
        cave_air_count > 50,
        "expected underground caves: {cave_air_count}"
    );
    assert!(deep_lava_count > 0, "expected underground lava pools");
    assert!(ravine_deep_carve > 0, "expected deep underground carvings");
    assert!(!seen_flora.is_empty(), "expected surface flora");
    let mut tree_search: HashSet<BlockId> = seen_trees;
    let mut flora_search: HashSet<BlockId> = seen_flora;
    for step in 0..48_i32 {
        let cx: i32 = -20 + (step % 12) * 4;
        let cz: i32 = -20 + (step / 12) * 9;
        let chunk: Chunk =
            build_full_chunk_with_gen(ChunkCoord::new(cx, cz), 2026_0517, WorldGenType::Normal);
        for b in chunk.get_blocks() {
            if matches!(
                b,
                BlockId::OakLog | BlockId::BirchLog | BlockId::SpruceLog | BlockId::CherryLog
            ) {
                let _: bool = tree_search.insert(*b);
            }
            if b.is_flora() {
                let _: bool = flora_search.insert(*b);
            }
        }
        if tree_search.len() == 4 && flora_search.len() == 3 {
            break;
        }
    }
    assert_eq!(
        tree_search.len(),
        4,
        "expected all 4 tree types, got {tree_search:?}"
    );
    assert_eq!(
        flora_search.len(),
        3,
        "expected all 3 flora types, got {flora_search:?}"
    );
}

#[test]
fn procedural_villages_generate_with_stations_and_well() {
    let mut found_village: bool = false;
    'search: for gz in -6..=6_i32 {
        for gx in -6..=6_i32 {
            let Some((vx, vz, _)): Option<(i32, i32, BiomeId)> =
                village_center_in_cell(gx, gz, 2026_0517, WorldGenType::Normal)
            else {
                continue;
            };
            let base_c: ChunkCoord = ChunkCoord::from_world_block(vx, vz);
            let mut has_craft: bool = false;
            let mut has_furnace: bool = false;
            let mut has_chest: bool = false;
            let mut has_bed: bool = false;
            let mut has_torch: bool = false;
            let mut has_water: bool = false;
            for dz in -1..=1_i32 {
                for dx in -1..=1_i32 {
                    let chunk: Chunk = build_full_chunk_with_gen(
                        ChunkCoord::new(base_c.get_cx() + dx, base_c.get_cz() + dz),
                        2026_0517,
                        WorldGenType::Normal,
                    );
                    for b in chunk.get_blocks() {
                        match *b {
                            BlockId::CraftingTable => has_craft = true,
                            BlockId::Furnace | BlockId::LitFurnace => has_furnace = true,
                            BlockId::Chest => has_chest = true,
                            BlockId::Bed => has_bed = true,
                            BlockId::Torch => has_torch = true,
                            BlockId::Water => has_water = true,
                            _ => {}
                        }
                    }
                }
            }
            assert!(has_craft, "village missing CraftingTable");
            assert!(has_furnace, "village missing Furnace");
            assert!(has_chest, "village missing Chest");
            assert!(has_bed, "village missing Bed");
            assert!(has_torch, "village missing Torch");
            assert!(has_water, "village missing water well");
            found_village = true;
            break 'search;
        }
    }
    assert!(
        found_village,
        "expected at least one procedural village in search radius"
    );
}

#[test]
fn bfs_skylight_attenuates_under_opaque_roof_and_translucent_layers() {
    let mut world: InfiniteWorld = InfiniteWorld::new_with_gen(101, WorldGenType::Flat, 1);
    assert_eq!(world.light_at(8, 45, 8), (15, 0));
    for z in 3..=13_i32 {
        for x in 3..=13_i32 {
            let _: bool = world.set_block(x, 48, z, BlockId::Stone);
        }
    }
    let (under_sky, _): (u8, u8) = world.light_at(8, 45, 8);
    let (edge_sky, _): (u8, u8) = world.light_at(3, 45, 8);
    assert!(
        under_sky < edge_sky,
        "center under opaque overhang ({under_sky}) must be darker than edge ({edge_sky})"
    );
    assert!(
        under_sky < 14,
        "center skylight should attenuate: {under_sky}"
    );
    for y in 44..=47_i32 {
        for z in 5..=11_i32 {
            let _: bool = world.set_block(5, y, z, BlockId::Stone);
            let _: bool = world.set_block(11, y, z, BlockId::Stone);
        }
        for x in 5..=11_i32 {
            let _: bool = world.set_block(x, y, 5, BlockId::Stone);
            let _: bool = world.set_block(x, y, 11, BlockId::Stone);
        }
    }
    assert_eq!(
        world.light_at(8, 45, 8),
        (0, 0),
        "fully sealed stone chamber must have zero skylight"
    );
    let mut leaf_world: InfiniteWorld = InfiniteWorld::new_with_gen(102, WorldGenType::Flat, 1);
    for z in 5..=11_i32 {
        for x in 5..=11_i32 {
            let _: bool = leaf_world.set_block(x, 47, z, BlockId::OakLeaves);
        }
    }
    let (leaf_sky, _): (u8, u8) = leaf_world.light_at(8, 45, 8);
    assert!(
        leaf_sky > 10 && leaf_sky < 15,
        "leaves should gently attenuate skylight, got {leaf_sky}"
    );
}

#[test]
fn bfs_block_light_propagates_and_never_bleeds_through_solid_walls() {
    let mut world: InfiniteWorld = InfiniteWorld::new_with_gen(202, WorldGenType::Flat, 1);
    for z in 2..=12_i32 {
        for x in 2..=12_i32 {
            let _: bool = world.set_block(x, 49, z, BlockId::Stone);
        }
    }
    for y in 44..=48_i32 {
        for z in 2..=12_i32 {
            let _: bool = world.set_block(2, y, z, BlockId::Stone);
            let _: bool = world.set_block(7, y, z, BlockId::Stone);
            let _: bool = world.set_block(12, y, z, BlockId::Stone);
        }
        for x in 2..=12_i32 {
            let _: bool = world.set_block(x, y, 2, BlockId::Stone);
            let _: bool = world.set_block(x, y, 12, BlockId::Stone);
        }
    }
    assert_eq!(world.light_at(5, 45, 7), (0, 0));
    assert_eq!(world.light_at(9, 45, 7), (0, 0));
    assert!(world.set_block(5, 45, 7, BlockId::Torch));
    assert_eq!(world.light_at(5, 45, 7).1, 14);
    assert_eq!(world.light_at(6, 45, 7).1, 13);
    assert_eq!(world.light_at(4, 45, 7).1, 13);
    assert_eq!(world.light_at(3, 45, 7).1, 12);
    assert_eq!(
        world.light_at(8, 45, 7).1,
        0,
        "block light must NEVER bleed through solid stone wall"
    );
    assert_eq!(world.light_at(9, 45, 7).1, 0);
    assert!(world.set_block(5, 45, 7, BlockId::Lantern));
    assert_eq!(world.light_at(6, 45, 7).1, 14);
    assert_eq!(world.light_at(8, 45, 7).1, 0);
    assert!(world.set_block(5, 45, 7, BlockId::Glowstone));
    assert_eq!(world.light_at(6, 45, 7).1, 14);
    assert_eq!(world.light_at(8, 45, 7).1, 0);
    assert!(world.set_block(5, 45, 7, BlockId::Air));
    assert_eq!(world.light_at(6, 45, 7).1, 0);
}

#[test]
fn cross_chunk_border_light_sampling_has_zero_seam_and_zero_wall_bleed() {
    let mut world: InfiniteWorld = InfiniteWorld::new_with_gen(303, WorldGenType::Flat, 1);
    assert!(world.set_block(15, 45, 8, BlockId::Torch));
    assert_eq!(world.light_at(15, 45, 8).1, 14);
    assert_eq!(world.light_at(16, 45, 8).1, 13);
    assert_eq!(world.light_at(17, 45, 8).1, 12);
    assert_eq!(world.light_at(18, 45, 8).1, 11);
    let snap: LightSnapshot = world
        .light_snapshot(ChunkCoord::new(1, 0))
        .expect("chunk (1,0) loaded");
    assert_eq!(snap.sample_sky_block_light(0, 45, 8).1, 13);
    let rgb: [f32; 3] = snap.sample_light_rgb(0, 45, 8);
    assert!(rgb[0] > 0.9 && rgb[1] > 0.7 && rgb[2] > 0.4);
    for y in 44..=48_i32 {
        for z in 5..=11_i32 {
            let _: bool = world.set_block(16, y, z, BlockId::Stone);
        }
    }
    assert_eq!(
        world.light_at(17, 45, 8).1,
        0,
        "cross-chunk stone wall must block neighbor border torch light"
    );
    let snap_blocked: LightSnapshot = world
        .light_snapshot(ChunkCoord::new(1, 0))
        .expect("chunk (1,0) loaded");
    assert_eq!(snap_blocked.sample_sky_block_light(1, 45, 8).1, 0);
}

#[test]
fn delta_export_and_apply_persists_across_world_reload() {
    let mut world: InfiniteWorld = InfiniteWorld::new_with_gen(404, WorldGenType::Flat, 1);
    assert!(world.set_block(4, 44, 6, BlockId::CraftingTable));
    assert!(world.set_block(5, 44, 6, BlockId::Chest));
    assert!(world.set_fluid_block(6, 44, 6, BlockId::Water, 2));
    let mut deltas: Vec<([i32; 3], BlockId, u8)> = world.export_deltas();
    assert_eq!(deltas.len(), 3);
    deltas.push(([84, 44, 84], BlockId::GoldOre, 0));
    let mut restored: InfiniteWorld = InfiniteWorld::new_with_gen(404, WorldGenType::Flat, 1);
    restored.apply_deltas(&deltas);
    assert_eq!(restored.get_block(4, 44, 6), BlockId::CraftingTable);
    assert_eq!(restored.get_block(5, 44, 6), BlockId::Chest);
    assert_eq!(restored.get_block(6, 44, 6), BlockId::Water);
    assert_eq!(restored.get_fluid_level(6, 44, 6), 2);
    let mut streamed: Chunk =
        build_full_chunk_with_gen(ChunkCoord::new(5, 5), 404, WorldGenType::Flat);
    apply_recorded_deltas_to_chunk(
        restored.get_modified_blocks(),
        ChunkCoord::new(5, 5),
        &mut streamed,
    );
    assert_eq!(streamed.get_block(4, 44, 4), BlockId::GoldOre);
}

#[test]
fn smooth_vertex_lighting_biome_tint_flora_and_torch_meshing() {
    let mut world: InfiniteWorld = InfiniteWorld::new_with_gen(505, WorldGenType::Flat, 1);
    assert!(world.set_block(4, 44, 4, BlockId::TallGrass));
    assert!(world.set_block(6, 44, 4, BlockId::Poppy));
    assert!(world.set_block(8, 44, 4, BlockId::Dandelion));
    assert!(world.set_block(10, 44, 4, BlockId::Torch));
    assert!(world.set_block(6, 44, 10, BlockId::Stone));
    assert!(world.set_block(6, 45, 10, BlockId::Stone));
    let snap: LightSnapshot = world
        .light_snapshot(ChunkCoord::new(0, 0))
        .expect("chunk (0,0) loaded");
    let mesh: ChunkMesh = build_chunk_mesh(ChunkCoord::new(0, 0), &snap);
    let grass_flora: Option<&ChunkMaterialSlice> = mesh
        .get_slices()
        .iter()
        .find(|s: &&ChunkMaterialSlice| s.get_material_id() == MaterialId::TallGrass);
    let poppy_slice: Option<&ChunkMaterialSlice> = mesh
        .get_slices()
        .iter()
        .find(|s: &&ChunkMaterialSlice| s.get_material_id() == MaterialId::Poppy);
    let dandelion_slice: Option<&ChunkMaterialSlice> = mesh
        .get_slices()
        .iter()
        .find(|s: &&ChunkMaterialSlice| s.get_material_id() == MaterialId::Dandelion);
    let torch_slice: Option<&ChunkMaterialSlice> = mesh
        .get_slices()
        .iter()
        .find(|s: &&ChunkMaterialSlice| s.get_material_id() == MaterialId::Torch);
    assert_eq!(
        grass_flora.map(|s: &ChunkMaterialSlice| s.get_indices().len() / 3),
        Some(8)
    );
    assert_eq!(
        poppy_slice.map(|s: &ChunkMaterialSlice| s.get_indices().len() / 3),
        Some(8)
    );
    assert_eq!(
        dandelion_slice.map(|s: &ChunkMaterialSlice| s.get_indices().len() / 3),
        Some(8)
    );
    let torch: &ChunkMaterialSlice = torch_slice.expect("torch slice emitted");
    assert!(torch.get_indices().len() >= 30);
    for v in torch.get_vertices() {
        let pos: [u16; 3] = v.get_pos_q16();
        let lx: f32 = (pos[0] as f32 / 65535.0) * CHUNK_SIZE as f32;
        let ly: f32 = (pos[1] as f32 / 65535.0) * CHUNK_HEIGHT as f32;
        let lz: f32 = (pos[2] as f32 / 65535.0) * CHUNK_SIZE as f32;
        assert!((10.40..=10.60).contains(&lx), "torch x not slim post: {lx}");
        assert!(
            (43.99..=44.70).contains(&ly),
            "torch y out of post range: {ly}"
        );
        assert!((4.40..=4.60).contains(&lz), "torch z not slim post: {lz}");
    }
    let grass_top: &ChunkMaterialSlice = mesh
        .get_slices()
        .iter()
        .find(|s: &&ChunkMaterialSlice| s.get_material_id() == MaterialId::GrassTop)
        .expect("grass top slice emitted");
    let unique_colors: HashSet<[u8; 4]> = grass_top
        .get_vertices()
        .iter()
        .map(|v: &QuantizedVertex3D| v.get_color0_rgba8())
        .collect();
    assert!(
        unique_colors.len() >= 2,
        "expected smooth per-vertex AO/light shading across corners near stone pillar"
    );
}
