use super::*;

#[test]
fn inventory_add_stack_overflow_and_consume() {
    let mut inv: PlayerInventory = PlayerInventory::default();
    assert_eq!(inv.selected_stack(), None);
    assert_eq!(inv.selected_item(), None);
    let overflow_none: u16 = inv.add_item(HotbarItem::Block(BlockId::Cobblestone), 100);
    assert_eq!(overflow_none, 0);
    assert_eq!(
        inv.get_slots()[0],
        Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::Cobblestone),
            64
        ))
    );
    assert_eq!(
        inv.get_slots()[1],
        Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::Cobblestone),
            36
        ))
    );
    assert_eq!(inv.count_item(HotbarItem::Block(BlockId::Cobblestone)), 100);
    assert!(!inv.consume_item(HotbarItem::Block(BlockId::Cobblestone), 101));
    assert_eq!(inv.count_item(HotbarItem::Block(BlockId::Cobblestone)), 100);
    assert!(inv.consume_item(HotbarItem::Block(BlockId::Cobblestone), 70));
    assert_eq!(inv.count_item(HotbarItem::Block(BlockId::Cobblestone)), 30);
    let damaged_pick: ItemStack = ItemStack::new_with_durability(HotbarItem::IronPickaxe, 1, 42);
    assert_eq!(inv.add_stack(damaged_pick), None);
    assert_eq!(inv.get_slots()[0], Some(damaged_pick));
    inv.set_selected_hotbar(0);
    assert_eq!(inv.selected_item(), Some(HotbarItem::IronPickaxe));
    inv.swap_offhand();
    assert_eq!(inv.selected_stack(), None);
    assert_eq!(inv.get_offhand(), Some(damaged_pick));
    let mut full_inv: PlayerInventory = PlayerInventory::default();
    let max_capacity: u16 = (INVENTORY_SLOTS as u16) * 64;
    let overflow: u16 = full_inv.add_item(HotbarItem::Block(BlockId::Dirt), max_capacity + 25);
    assert_eq!(overflow, 25);
    assert_eq!(
        full_inv.count_item(HotbarItem::Block(BlockId::Dirt)),
        max_capacity
    );
    let survival: PlayerInventory = PlayerInventory::starter_survival();
    assert_eq!(survival.selected_item(), Some(HotbarItem::WoodPickaxe));
    assert!(survival.count_item(HotbarItem::Block(BlockId::Torch)) > 0);
    let creative: PlayerInventory = PlayerInventory::starter_creative();
    assert_eq!(creative.selected_item(), Some(HotbarItem::DiamondSword));
    assert!(creative.count_item(HotbarItem::CookedSteak) == 64);
}

#[test]
fn container_left_click_pickup_place_merge_swap_and_validation() {
    let mut inv: PlayerInventory = PlayerInventory::default();
    let _: u16 = inv.add_item(HotbarItem::Block(BlockId::OakPlanks), 40);
    inv.get_mut_slots()[1] = Some(ItemStack::new_full(
        HotbarItem::Block(BlockId::OakPlanks),
        30,
    ));
    inv.get_mut_slots()[2] = Some(ItemStack::new_full(HotbarItem::IronHelmet, 1));
    inv.click_slot_left(ContainerSlotRef::Inventory(0), None, None);
    assert_eq!(inv.get_slots()[0], None);
    assert_eq!(
        inv.get_cursor(),
        Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::OakPlanks),
            40
        ))
    );
    inv.click_slot_left(ContainerSlotRef::Inventory(1), None, None);
    assert_eq!(
        inv.get_slots()[1],
        Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::OakPlanks),
            64
        ))
    );
    assert_eq!(
        inv.get_cursor(),
        Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::OakPlanks),
            6
        ))
    );
    inv.click_slot_left(ContainerSlotRef::Armor(0), None, None);
    assert_eq!(inv.get_armor()[0], None);
    assert_eq!(
        inv.get_cursor(),
        Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::OakPlanks),
            6
        ))
    );
    inv.click_slot_left(ContainerSlotRef::Inventory(2), None, None);
    assert_eq!(
        inv.get_slots()[2],
        Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::OakPlanks),
            6
        ))
    );
    assert_eq!(
        inv.get_cursor(),
        Some(ItemStack::new_full(HotbarItem::IronHelmet, 1))
    );
    inv.click_slot_left(ContainerSlotRef::Armor(1), None, None);
    assert_eq!(inv.get_armor()[1], None);
    inv.click_slot_left(ContainerSlotRef::Armor(0), None, None);
    assert_eq!(
        inv.get_armor()[0],
        Some(ItemStack::new_full(HotbarItem::IronHelmet, 1))
    );
    assert_eq!(inv.get_cursor(), None);
    let mut furnace: FurnaceState = FurnaceState::default();
    furnace.set_output(Some(ItemStack::new_full(HotbarItem::IronIngot, 3)));
    inv.set_cursor(Some(ItemStack::new_full(HotbarItem::Coal, 4)));
    inv.click_slot_left(ContainerSlotRef::FurnaceOutput, None, Some(&mut furnace));
    assert_eq!(
        furnace.get_output(),
        Some(ItemStack::new_full(HotbarItem::IronIngot, 3))
    );
    inv.return_cursor_to_inventory();
    assert_eq!(inv.get_cursor(), None);
    assert_eq!(inv.count_item(HotbarItem::Coal), 4);
    inv.click_slot_left(ContainerSlotRef::FurnaceOutput, None, Some(&mut furnace));
    assert_eq!(furnace.get_output(), None);
    assert_eq!(
        inv.get_cursor(),
        Some(ItemStack::new_full(HotbarItem::IronIngot, 3))
    );
}

#[test]
fn container_right_click_half_split_and_single_place() {
    let mut inv: PlayerInventory = PlayerInventory::default();
    inv.get_mut_slots()[0] = Some(ItemStack::new_full(HotbarItem::Coal, 9));
    inv.click_slot_right(ContainerSlotRef::Inventory(0), None, None);
    assert_eq!(
        inv.get_cursor(),
        Some(ItemStack::new_full(HotbarItem::Coal, 5))
    );
    assert_eq!(
        inv.get_slots()[0],
        Some(ItemStack::new_full(HotbarItem::Coal, 4))
    );
    inv.click_slot_right(ContainerSlotRef::Inventory(1), None, None);
    assert_eq!(
        inv.get_slots()[1],
        Some(ItemStack::new_full(HotbarItem::Coal, 1))
    );
    assert_eq!(
        inv.get_cursor(),
        Some(ItemStack::new_full(HotbarItem::Coal, 4))
    );
    inv.click_slot_right(ContainerSlotRef::Inventory(1), None, None);
    assert_eq!(
        inv.get_slots()[1],
        Some(ItemStack::new_full(HotbarItem::Coal, 2))
    );
    assert_eq!(
        inv.get_cursor(),
        Some(ItemStack::new_full(HotbarItem::Coal, 3))
    );
    let mut furnace: FurnaceState = FurnaceState::default();
    inv.return_cursor_to_inventory();
    furnace.set_output(Some(ItemStack::new_full(HotbarItem::GoldIngot, 5)));
    inv.click_slot_right(ContainerSlotRef::FurnaceOutput, None, Some(&mut furnace));
    assert_eq!(
        inv.get_cursor(),
        Some(ItemStack::new_full(HotbarItem::GoldIngot, 3))
    );
    assert_eq!(
        furnace.get_output(),
        Some(ItemStack::new_full(HotbarItem::GoldIngot, 2))
    );
}

#[test]
fn container_shift_click_quick_moves_across_containers() {
    let mut inv: PlayerInventory = PlayerInventory::default();
    inv.get_mut_slots()[0] = Some(ItemStack::new_full(HotbarItem::Block(BlockId::Sand), 12));
    inv.shift_click_slot(ContainerSlotRef::Inventory(0), None, None);
    assert_eq!(inv.get_slots()[0], None);
    assert_eq!(
        inv.get_slots()[HOTBAR_SLOTS],
        Some(ItemStack::new_full(HotbarItem::Block(BlockId::Sand), 12))
    );
    inv.shift_click_slot(ContainerSlotRef::Inventory(HOTBAR_SLOTS), None, None);
    assert_eq!(inv.get_slots()[HOTBAR_SLOTS], None);
    assert_eq!(
        inv.get_slots()[0],
        Some(ItemStack::new_full(HotbarItem::Block(BlockId::Sand), 12))
    );
    inv.get_mut_slots()[1] = Some(ItemStack::new_full(HotbarItem::DiamondChestplate, 1));
    inv.shift_click_slot(ContainerSlotRef::Inventory(1), None, None);
    assert_eq!(inv.get_slots()[1], None);
    assert_eq!(
        inv.get_armor()[1],
        Some(ItemStack::new_full(HotbarItem::DiamondChestplate, 1))
    );
    inv.shift_click_slot(ContainerSlotRef::Armor(1), None, None);
    assert_eq!(inv.get_armor()[1], None);
    assert_eq!(inv.count_item(HotbarItem::DiamondChestplate), 1);
    let mut chest: ChestState = ChestState::default();
    inv.shift_click_slot(ContainerSlotRef::Inventory(0), Some(&mut chest), None);
    assert_eq!(inv.get_slots()[0], None);
    assert_eq!(
        chest.get_slots()[0],
        Some(ItemStack::new_full(HotbarItem::Block(BlockId::Sand), 12))
    );
    inv.shift_click_slot(ContainerSlotRef::ChestSlot(0), Some(&mut chest), None);
    assert_eq!(chest.get_slots()[0], None);
    assert_eq!(inv.count_item(HotbarItem::Block(BlockId::Sand)), 12);
    let mut furnace: FurnaceState = FurnaceState::default();
    inv.get_mut_slots()[2] = Some(ItemStack::new_full(HotbarItem::RawIron, 4));
    inv.get_mut_slots()[3] = Some(ItemStack::new_full(HotbarItem::Coal, 2));
    inv.shift_click_slot(ContainerSlotRef::Inventory(2), None, Some(&mut furnace));
    inv.shift_click_slot(ContainerSlotRef::Inventory(3), None, Some(&mut furnace));
    assert_eq!(
        furnace.get_input(),
        Some(ItemStack::new_full(HotbarItem::RawIron, 4))
    );
    assert_eq!(
        furnace.get_fuel(),
        Some(ItemStack::new_full(HotbarItem::Coal, 2))
    );
    furnace.set_output(Some(ItemStack::new_full(HotbarItem::IronIngot, 4)));
    inv.shift_click_slot(ContainerSlotRef::FurnaceOutput, None, Some(&mut furnace));
    assert_eq!(furnace.get_output(), None);
    assert_eq!(inv.count_item(HotbarItem::IronIngot), 4);
}

#[test]
fn recipe_book_and_grid_crafting_2x2_and_3x3() {
    let recipes: &'static [CraftRecipe] = CraftRecipe::all();
    assert!(recipes.len() >= 34);
    assert!(!RecipeCategory::Basics.name_zh().is_empty());
    assert!(!RecipeCategory::Tools.name_zh().is_empty());
    assert!(!RecipeCategory::Combat.name_zh().is_empty());
    assert!(!RecipeCategory::Armor.name_zh().is_empty());
    assert!(!RecipeCategory::Blocks.name_zh().is_empty());
    assert!(!RecipeCategory::Stations.name_zh().is_empty());
    let mut inv: PlayerInventory = PlayerInventory::default();
    let _: u16 = inv.add_item(HotbarItem::Block(BlockId::OakLog), 2);
    let _: u16 = inv.add_item(HotbarItem::Block(BlockId::Cobblestone), 8);
    let oak_planks_idx: usize = recipes
        .iter()
        .position(|r: &CraftRecipe| r.get_output_item() == HotbarItem::Block(BlockId::OakPlanks))
        .expect("oak planks recipe must exist");
    let furnace_idx: usize = recipes
        .iter()
        .position(|r: &CraftRecipe| r.get_output_item() == HotbarItem::Block(BlockId::Furnace))
        .expect("furnace recipe must exist");
    assert!(inv.can_craft_recipe(&recipes[oak_planks_idx], false, false));
    assert!(inv.craft_recipe(oak_planks_idx, false, false));
    assert_eq!(inv.count_item(HotbarItem::Block(BlockId::OakLog)), 1);
    assert_eq!(inv.count_item(HotbarItem::Block(BlockId::OakPlanks)), 4);
    assert!(!inv.can_craft_recipe(&recipes[furnace_idx], false, false));
    assert!(!inv.craft_recipe(furnace_idx, false, false));
    assert!(inv.can_craft_recipe(&recipes[furnace_idx], true, false));
    assert!(inv.craft_recipe(furnace_idx, true, false));
    assert_eq!(inv.count_item(HotbarItem::Block(BlockId::Furnace)), 1);
    assert_eq!(inv.count_item(HotbarItem::Block(BlockId::Cobblestone)), 0);
    inv.get_mut_craft_grid()[0] = Some(ItemStack::new_full(HotbarItem::Block(BlockId::OakLog), 3));
    assert_eq!(
        inv.evaluate_grid_recipe(CraftingKind::Player2x2),
        Some((HotbarItem::Block(BlockId::OakPlanks), 4))
    );
    let taken_planks: Option<ItemStack> = inv.take_grid_craft_output(CraftingKind::Player2x2);
    assert_eq!(
        taken_planks,
        Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::OakPlanks),
            4
        ))
    );
    assert_eq!(
        inv.get_craft_grid()[0],
        Some(ItemStack::new_full(HotbarItem::Block(BlockId::OakLog), 2))
    );
    inv.set_craft_grid([None; 9]);
    for idx in [0_usize, 1, 2] {
        inv.get_mut_craft_grid()[idx] = Some(ItemStack::new_full(HotbarItem::Diamond, 1));
    }
    inv.get_mut_craft_grid()[4] = Some(ItemStack::new_full(HotbarItem::Stick, 1));
    inv.get_mut_craft_grid()[7] = Some(ItemStack::new_full(HotbarItem::Stick, 1));
    assert_eq!(inv.evaluate_grid_recipe(CraftingKind::Player2x2), None);
    assert_eq!(
        inv.evaluate_grid_recipe(CraftingKind::Table3x3),
        Some((HotbarItem::DiamondPickaxe, 1))
    );
    let pick: Option<ItemStack> = inv.take_grid_craft_output(CraftingKind::Table3x3);
    assert_eq!(
        pick,
        Some(ItemStack::new_full(HotbarItem::DiamondPickaxe, 1))
    );
    assert!(inv.get_craft_grid().iter().all(Option::is_none));
    for idx in [0_usize, 1, 3] {
        inv.get_mut_craft_grid()[idx] = Some(ItemStack::new_full(HotbarItem::Diamond, 1));
    }
    inv.get_mut_craft_grid()[4] = Some(ItemStack::new_full(HotbarItem::Stick, 1));
    inv.get_mut_craft_grid()[7] = Some(ItemStack::new_full(HotbarItem::Stick, 1));
    assert_eq!(
        inv.evaluate_grid_recipe(CraftingKind::Table3x3),
        Some((HotbarItem::DiamondAxe, 1))
    );
    inv.click_slot_left(ContainerSlotRef::CraftOutput, None, None);
    assert_eq!(
        inv.get_cursor(),
        Some(ItemStack::new_full(HotbarItem::DiamondAxe, 1))
    );
}

#[test]
fn tool_durability_wear_and_breaking() {
    let mut dirt: ItemStack = ItemStack::new_full(HotbarItem::Block(BlockId::Dirt), 10);
    assert_eq!(dirt.get_durability(), 0);
    assert!((dirt.durability_ratio() - 1.0).abs() < 1e-5);
    assert!(!dirt.damage_one());
    let mut pick: ItemStack = ItemStack::new_full(HotbarItem::WoodPickaxe, 1);
    assert_eq!(pick.get_durability(), 59);
    assert!((pick.durability_ratio() - 1.0).abs() < 1e-5);
    assert!(!pick.damage_one());
    assert_eq!(pick.get_durability(), 58);
    assert!(pick.durability_ratio() < 1.0);
    let mut inv: PlayerInventory = PlayerInventory::default();
    inv.get_mut_slots()[0] = Some(ItemStack::new_with_durability(HotbarItem::WoodSword, 1, 2));
    inv.set_selected_hotbar(0);
    assert!(!inv.damage_selected_tool());
    assert_eq!(
        inv.selected_stack().map(|s: ItemStack| s.get_durability()),
        Some(1)
    );
    assert!(inv.damage_selected_tool());
    assert_eq!(inv.selected_stack(), None);
}

#[test]
fn armor_defense_reduction_and_durability_wear() {
    let mut inv: PlayerInventory = PlayerInventory::default();
    assert!(inv.total_armor_points().abs() < 1e-5);
    assert!((inv.armor_damage_multiplier() - 1.0).abs() < 1e-5);
    inv.get_mut_armor()[0] = Some(ItemStack::new_full(HotbarItem::DiamondHelmet, 1));
    inv.get_mut_armor()[1] = Some(ItemStack::new_full(HotbarItem::DiamondChestplate, 1));
    inv.get_mut_armor()[2] = Some(ItemStack::new_full(HotbarItem::DiamondLeggings, 1));
    inv.get_mut_armor()[3] = Some(ItemStack::new_full(HotbarItem::DiamondBoots, 1));
    assert!((inv.total_armor_points() - 20.0).abs() < 1e-5);
    assert!((inv.armor_damage_multiplier() - 0.20).abs() < 1e-5);
    inv.get_mut_armor()[0] = Some(ItemStack::new_with_durability(
        HotbarItem::LeatherHelmet,
        1,
        3,
    ));
    inv.damage_armor(3);
    assert_eq!(inv.get_armor()[0], None);
    assert_eq!(
        inv.get_armor()[1].map(|s: ItemStack| s.get_durability()),
        Some(525)
    );
}

#[test]
fn furnace_burn_smelting_lit_toggle_and_lava_bucket() {
    let mut furnace: FurnaceState = FurnaceState::default();
    furnace.set_input(Some(ItemStack::new_full(HotbarItem::RawIron, 2)));
    furnace.set_fuel(Some(ItemStack::new_full(HotbarItem::Stick, 1)));
    assert!(!furnace.is_lit());
    assert!(furnace.tick(1.0));
    assert!(furnace.is_lit());
    assert!(furnace.burn_ratio() > 0.7);
    assert!(furnace.smelt_ratio() > 0.1);
    assert!(furnace.tick(4.5));
    assert!(!furnace.is_lit());
    assert_eq!(furnace.get_output(), None);
    furnace.set_fuel(Some(ItemStack::new_full(HotbarItem::Coal, 1)));
    assert!(furnace.tick(16.0));
    assert!(furnace.is_lit());
    assert_eq!(furnace.get_input(), None);
    assert_eq!(
        furnace.get_output(),
        Some(ItemStack::new_full(HotbarItem::IronIngot, 2))
    );
    let mut lava_furnace: FurnaceState = FurnaceState::default();
    lava_furnace.set_input(Some(ItemStack::new_full(HotbarItem::RawBeef, 1)));
    lava_furnace.set_fuel(Some(ItemStack::new_full(HotbarItem::LavaBucket, 1)));
    assert!(lava_furnace.tick(8.0));
    assert_eq!(
        lava_furnace.get_fuel(),
        Some(ItemStack::new_full(HotbarItem::EmptyBucket, 1))
    );
    assert_eq!(
        lava_furnace.get_output(),
        Some(ItemStack::new_full(HotbarItem::CookedSteak, 1))
    );
}

#[test]
fn chest_storage_and_block_entity_break_drops() {
    let mut store: BlockEntityStore = BlockEntityStore::default();
    let chest_pos: [i32; 3] = [12, 64, -8];
    let furnace_pos: [i32; 3] = [14, 64, -8];
    {
        let chest: &mut ChestState = store.get_or_create_chest(chest_pos);
        chest.get_mut_slots()[0] = Some(ItemStack::new_full(HotbarItem::Diamond, 9));
        chest.get_mut_slots()[26] = Some(ItemStack::new_full(HotbarItem::Apple, 5));
    }
    {
        let furnace: &mut FurnaceState = store.get_or_create_furnace(furnace_pos);
        furnace.set_input(Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::Sand),
            2,
        )));
        furnace.set_fuel(Some(ItemStack::new_full(HotbarItem::Coal, 1)));
    }
    let toggled: Vec<([i32; 3], bool)> = store.tick_all_furnaces(8.0);
    assert_eq!(toggled, vec![(furnace_pos, true)]);
    let chest_drops: Vec<ItemStack> = store.remove_at(chest_pos);
    assert_eq!(chest_drops.len(), 2);
    assert!(chest_drops.contains(&ItemStack::new_full(HotbarItem::Diamond, 9)));
    assert!(chest_drops.contains(&ItemStack::new_full(HotbarItem::Apple, 5)));
    let furnace_drops: Vec<ItemStack> = store.remove_at(furnace_pos);
    assert!(furnace_drops.contains(&ItemStack::new_full(HotbarItem::Block(BlockId::Sand), 1)));
    assert!(furnace_drops.contains(&ItemStack::new_full(HotbarItem::Block(BlockId::Glass), 1)));
    assert!(store.remove_at(chest_pos).is_empty());
}

#[test]
fn enchantments_item_stack_combat_mining_armor_fortune_unbreaking() {
    let all_kinds: [EnchantmentKind; 10] = [
        EnchantmentKind::Sharpness,
        EnchantmentKind::Efficiency,
        EnchantmentKind::Unbreaking,
        EnchantmentKind::Fortune,
        EnchantmentKind::Protection,
        EnchantmentKind::FeatherFalling,
        EnchantmentKind::FireAspect,
        EnchantmentKind::Power,
        EnchantmentKind::Looting,
        EnchantmentKind::Mending,
    ];
    for kind in all_kinds {
        assert!(!kind.name_zh().is_empty());
        assert!(kind.max_level() >= 1);
        let code: u8 = kind.encode_u8();
        assert_eq!(EnchantmentKind::decode_u8(code), Some(kind));
    }
    assert_eq!(EnchantmentKind::decode_u8(0), None);
    assert_eq!(EnchantmentKind::decode_u8(99), None);
    let mut ench: ItemEnchantments = ItemEnchantments::default();
    assert!(ench.is_empty());
    assert_eq!(ench.count(), 0);
    assert!(ench.add_or_upgrade(EnchantmentKind::Sharpness, 2));
    assert!(!ench.is_empty());
    assert_eq!(ench.count(), 1);
    assert_eq!(ench.level_of(EnchantmentKind::Sharpness), 2);
    assert!(ench.add_or_upgrade(EnchantmentKind::Sharpness, 2));
    assert_eq!(ench.level_of(EnchantmentKind::Sharpness), 3);
    assert!(ench.add_or_upgrade(EnchantmentKind::Sharpness, 10));
    assert_eq!(ench.level_of(EnchantmentKind::Sharpness), 5);
    assert!(!ench.add_or_upgrade(EnchantmentKind::Sharpness, 5));
    let mut other: ItemEnchantments = ItemEnchantments::default();
    assert!(other.add_or_upgrade(EnchantmentKind::FireAspect, 2));
    assert!(other.add_or_upgrade(EnchantmentKind::Unbreaking, 3));
    assert!(ench.merge_from(&other));
    assert_eq!(ench.count(), 3);
    assert_eq!(ench.level_of(EnchantmentKind::FireAspect), 2);
    let mut sword: ItemStack = ItemStack::new_enchanted(HotbarItem::DiamondSword, 1, 1500, ench);
    assert!(sword.is_enchanted());
    assert_eq!(sword.enchant_level(EnchantmentKind::Sharpness), 5);
    assert!(sword.effective_melee_damage() > HotbarItem::DiamondSword.melee_damage() + 6.0);
    let mut pick: ItemStack = ItemStack::new_full(HotbarItem::DiamondPickaxe, 1);
    assert!((pick.effective_mining_speed_mult() - 1.0).abs() < 1e-5);
    assert!(pick.add_enchantment(EnchantmentKind::Efficiency, 4));
    assert!(pick.effective_mining_speed_mult() > 2.0);
    assert!(pick.add_enchantment(EnchantmentKind::Fortune, 3));
    let mut max_bonus: u16 = 0;
    for seed in 0..64_u32 {
        let extra: u16 = pick.fortune_extra_rolls(seed);
        assert!(extra <= 3);
        if extra > max_bonus {
            max_bonus = extra;
        }
    }
    assert!(max_bonus >= 2);
    let mut boots: ItemStack = ItemStack::new_full(HotbarItem::DiamondBoots, 1);
    assert!(boots.add_enchantment(EnchantmentKind::Protection, 4));
    assert!(boots.add_enchantment(EnchantmentKind::FeatherFalling, 4));
    assert!(boots.effective_armor_protection() > HotbarItem::DiamondBoots.armor_points());
    assert!(boots.feather_falling_reduction() >= 0.45);
    let start_dur: u16 = sword.get_durability();
    let mut preserved_count: u32 = 0;
    for seed in 0..80_u32 {
        let before: u16 = sword.get_durability();
        let _: bool = sword.damage_one_with_seed(seed);
        if sword.get_durability() == before {
            preserved_count += 1;
        }
    }
    assert!(preserved_count > 30);
    assert!(sword.get_durability() > start_dur - 50);
    let plain_book: ItemStack = ItemStack::new_full(HotbarItem::Book, 1);
    let mut ench_book: ItemStack = ItemStack::new_full(HotbarItem::Book, 1);
    assert!(ench_book.add_enchantment(EnchantmentKind::Mending, 1));
    assert!(!plain_book.can_stack_with(&ench_book));
    let same_ench_book: ItemStack = ench_book;
    assert!(ench_book.can_stack_with(&same_ench_book));
}

#[test]
fn status_effects_potions_and_tick_regen_poison_wither() {
    let all_effects: [PotionEffectKind; 12] = [
        PotionEffectKind::Swiftness,
        PotionEffectKind::Strength,
        PotionEffectKind::FireResistance,
        PotionEffectKind::NightVision,
        PotionEffectKind::Regeneration,
        PotionEffectKind::SlowFalling,
        PotionEffectKind::WaterBreathing,
        PotionEffectKind::Invisibility,
        PotionEffectKind::Poison,
        PotionEffectKind::Wither,
        PotionEffectKind::Levitation,
        PotionEffectKind::Resistance,
    ];
    for kind in all_effects {
        assert!(!kind.name_zh().is_empty());
        assert_eq!(PotionEffectKind::decode_u8(kind.encode_u8()), Some(kind));
        let rgb: [u8; 3] = kind.badge_rgb();
        assert!(rgb[0] > 0 || rgb[1] > 0 || rgb[2] > 0);
    }
    assert!(PotionEffectKind::Poison.is_harmful());
    assert!(PotionEffectKind::Wither.is_harmful());
    assert!(PotionEffectKind::Levitation.is_harmful());
    assert!(!PotionEffectKind::Swiftness.is_harmful());
    let mut mgr: StatusEffectManager = StatusEffectManager::default();
    assert!((mgr.speed_multiplier() - 1.0).abs() < 1e-5);
    assert!(mgr.melee_damage_bonus().abs() < 1e-5);
    assert!((mgr.damage_reduction_mult() - 1.0).abs() < 1e-5);
    let heal: f32 = mgr.apply_potion_item(HotbarItem::PotionHealing);
    assert!(heal >= 6.0);
    let _: f32 = mgr.apply_potion_item(HotbarItem::PotionSwiftness);
    let _: f32 = mgr.apply_potion_item(HotbarItem::PotionStrength);
    let _: f32 = mgr.apply_potion_item(HotbarItem::PotionFireResistance);
    let _: f32 = mgr.apply_potion_item(HotbarItem::PotionSlowFalling);
    let _: f32 = mgr.apply_potion_item(HotbarItem::PotionWaterBreathing);
    let _: f32 = mgr.apply_potion_item(HotbarItem::PotionNightVision);
    let _: f32 = mgr.apply_potion_item(HotbarItem::PotionInvisibility);
    assert!(mgr.has(PotionEffectKind::Swiftness));
    assert!(mgr.speed_multiplier() > 1.15);
    assert!(mgr.melee_damage_bonus() >= 3.0);
    assert!(mgr.has_fire_resistance());
    assert!(mgr.has_slow_falling());
    assert!(mgr.has_water_breathing());
    assert!(mgr.has_night_vision());
    assert!(mgr.has_invisibility());
    mgr.apply(PotionEffectKind::Resistance, 30.0, 2);
    assert!(mgr.damage_reduction_mult() < 0.7);
    mgr.apply(PotionEffectKind::Levitation, 5.0, 1);
    assert!(mgr.levitation_vy() > 0.5);
    mgr.apply(PotionEffectKind::Regeneration, 2.0, 1);
    mgr.apply(PotionEffectKind::Poison, 2.0, 1);
    mgr.apply(PotionEffectKind::Wither, 2.0, 1);
    let (regen_hp, dmg_hp): (f32, f32) = mgr.tick(1.0);
    assert!(regen_hp > 0.5);
    assert!(dmg_hp > 1.0);
    let _: (f32, f32) = mgr.tick(2.0);
    assert!(!mgr.has(PotionEffectKind::Regeneration));
    assert!(!mgr.has(PotionEffectKind::Poison));
    assert!(!mgr.has(PotionEffectKind::Wither));
    mgr.clear();
    assert!(!mgr.has(PotionEffectKind::Swiftness));
    assert!(mgr.levitation_vy().abs() < 1e-5);
}

#[test]
fn expanded_recipe_catalog_125_plus_all_categories_and_search() {
    let recipes: &'static [CraftRecipe] = CraftRecipe::all();
    assert!(recipes.len() >= 125);
    let categories: [RecipeCategory; 8] = [
        RecipeCategory::Basics,
        RecipeCategory::Tools,
        RecipeCategory::Combat,
        RecipeCategory::Armor,
        RecipeCategory::Blocks,
        RecipeCategory::Stations,
        RecipeCategory::Brewing,
        RecipeCategory::Dimensions,
    ];
    for cat in categories {
        assert!(!cat.name_zh().is_empty());
        let cat_count: usize = recipes
            .iter()
            .filter(|r: &&CraftRecipe| r.get_category() == cat)
            .count();
        assert!(cat_count >= 8);
    }
    for (idx, r) in recipes.iter().enumerate() {
        assert_eq!(r.get_id() as usize, idx);
        assert!(!r.get_name_zh().is_empty());
        assert!(r.get_input_count() >= 1 && r.get_input_count() <= 3);
        assert!(r.get_output_count() >= 1);
    }
    let netherite_opt: Option<&CraftRecipe> = recipes
        .iter()
        .find(|r: &&CraftRecipe| r.get_output_item() == HotbarItem::NetheriteIngot);
    assert!(netherite_opt.is_some());
    if let Some(netherite_ingot) = netherite_opt {
        assert!(netherite_ingot.matches_query("下界合金"));
        assert!(netherite_ingot.matches_query(""));
        assert!(!netherite_ingot.matches_query("不存在物品xyz"));
    }
    let eye_opt: Option<&CraftRecipe> = recipes
        .iter()
        .find(|r: &&CraftRecipe| r.get_output_item() == HotbarItem::EyeOfEnder);
    assert!(eye_opt.is_some());
    if let Some(eye) = eye_opt {
        assert!(eye.matches_query("末影"));
    }
    let mut inv: PlayerInventory = PlayerInventory::default();
    inv.get_mut_craft_grid()[0] = Some(ItemStack::new_full(HotbarItem::EnderPearl, 1));
    inv.get_mut_craft_grid()[1] = Some(ItemStack::new_full(HotbarItem::BlazePowder, 1));
    assert_eq!(
        inv.evaluate_grid_recipe(CraftingKind::Player2x2),
        Some((HotbarItem::EyeOfEnder, 1))
    );
    inv.set_craft_grid([None; 9]);
    for idx in [0_usize, 1, 2] {
        inv.get_mut_craft_grid()[idx] = Some(ItemStack::new_full(HotbarItem::ZaniteGem, 1));
    }
    inv.get_mut_craft_grid()[4] = Some(ItemStack::new_full(HotbarItem::Stick, 1));
    inv.get_mut_craft_grid()[7] = Some(ItemStack::new_full(HotbarItem::Stick, 1));
    assert_eq!(
        inv.evaluate_grid_recipe(CraftingKind::Table3x3),
        Some((HotbarItem::ZanitePickaxe, 1))
    );
}

#[test]
fn blast_furnace_and_smoker_2x_speed_and_recipe_filtering() {
    let mut store: BlockEntityStore = BlockEntityStore::default();
    let blast_pos: [i32; 3] = [1, 64, 1];
    let smoker_pos: [i32; 3] = [2, 64, 1];
    {
        let blast: &mut FurnaceState =
            store.get_or_create_furnace_with_kind(blast_pos, FurnaceKind::BlastFurnace);
        assert_eq!(blast.get_kind(), FurnaceKind::BlastFurnace);
        blast.set_input(Some(ItemStack::new_full(HotbarItem::RawBeef, 1)));
        blast.set_fuel(Some(ItemStack::new_full(HotbarItem::Coal, 1)));
        let _: bool = blast.tick(5.0);
        assert_eq!(blast.get_output(), None);
        blast.set_input(Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::AncientDebris),
            1,
        )));
        let _: bool = blast.tick(4.0);
        assert_eq!(
            blast.get_output(),
            Some(ItemStack::new_full(HotbarItem::NetheriteScrap, 1))
        );
    }
    {
        let smoker: &mut FurnaceState =
            store.get_or_create_furnace_with_kind(smoker_pos, FurnaceKind::Smoker);
        assert_eq!(smoker.get_kind(), FurnaceKind::Smoker);
        smoker.set_input(Some(ItemStack::new_full(HotbarItem::RawIron, 1)));
        smoker.set_fuel(Some(ItemStack::new_full(HotbarItem::Coal, 1)));
        let _: bool = smoker.tick(5.0);
        assert_eq!(smoker.get_output(), None);
        smoker.set_input(Some(ItemStack::new_full(HotbarItem::RawBeef, 1)));
        let _: bool = smoker.tick(4.0);
        assert_eq!(
            smoker.get_output(),
            Some(ItemStack::new_full(HotbarItem::CookedSteak, 1))
        );
    }
}

#[test]
fn brewing_stand_full_potion_chains_and_fuel_charges() {
    let mut stand: BrewingStandState = BrewingStandState::default();
    stand.set_fuel(Some(ItemStack::new_full(HotbarItem::BlazePowder, 1)));
    stand.set_reagent(Some(ItemStack::new_full(HotbarItem::NetherWart, 1)));
    stand.set_bottles([
        Some(ItemStack::new_full(HotbarItem::WaterBottle, 1)),
        Some(ItemStack::new_full(HotbarItem::WaterBottle, 1)),
        Some(ItemStack::new_full(HotbarItem::WaterBottle, 1)),
    ]);
    assert!(!stand.tick(2.5));
    assert!(stand.brew_ratio() > 0.45);
    assert_eq!(stand.get_fuel(), None);
    assert_eq!(stand.get_fuel_charges(), 20);
    assert!(stand.tick(2.5));
    assert_eq!(stand.get_fuel_charges(), 19);
    assert_eq!(stand.get_reagent(), None);
    for idx in 0..3 {
        assert_eq!(
            stand.get_bottles()[idx],
            Some(ItemStack::new_full(HotbarItem::AwkwardPotion, 1))
        );
    }
    let chains: [(HotbarItem, HotbarItem, HotbarItem); 10] = [
        (
            HotbarItem::AwkwardPotion,
            HotbarItem::GlisteringMelon,
            HotbarItem::PotionHealing,
        ),
        (
            HotbarItem::AwkwardPotion,
            HotbarItem::Sugar,
            HotbarItem::PotionSwiftness,
        ),
        (
            HotbarItem::AwkwardPotion,
            HotbarItem::BlazePowder,
            HotbarItem::PotionStrength,
        ),
        (
            HotbarItem::AwkwardPotion,
            HotbarItem::MagmaCream,
            HotbarItem::PotionFireResistance,
        ),
        (
            HotbarItem::AwkwardPotion,
            HotbarItem::GoldenCarrot,
            HotbarItem::PotionNightVision,
        ),
        (
            HotbarItem::AwkwardPotion,
            HotbarItem::GhastTear,
            HotbarItem::PotionRegeneration,
        ),
        (
            HotbarItem::AwkwardPotion,
            HotbarItem::PhantomMembrane,
            HotbarItem::PotionSlowFalling,
        ),
        (
            HotbarItem::AwkwardPotion,
            HotbarItem::RawFish,
            HotbarItem::PotionWaterBreathing,
        ),
        (
            HotbarItem::AwkwardPotion,
            HotbarItem::FermentedSpiderEye,
            HotbarItem::SplashPotionHarming,
        ),
        (
            HotbarItem::PotionNightVision,
            HotbarItem::FermentedSpiderEye,
            HotbarItem::PotionInvisibility,
        ),
    ];
    for (base_bottle, reagent, expected) in chains {
        stand.set_bottles([Some(ItemStack::new_full(base_bottle, 1)), None, None]);
        stand.set_reagent(Some(ItemStack::new_full(reagent, 1)));
        assert!(stand.tick(BREW_DURATION_SECS));
        assert_eq!(
            stand.get_bottles()[0],
            Some(ItemStack::new_full(expected, 1))
        );
    }
}

#[test]
fn enchanting_table_bookshelf_scaling_and_book_enchanting() {
    let mut table: EnchantingState = EnchantingState::default();
    table.set_target(Some(ItemStack::new_full(HotbarItem::DiamondPickaxe, 1)));
    table.set_lapis(Some(ItemStack::new_full(HotbarItem::LapisLazuli, 6)));
    table.set_bookshelf_count(0);
    let low_offers: [Option<EnchantOffer>; 3] = table.offers();
    assert!(low_offers.iter().all(Option::is_some));
    table.set_bookshelf_count(15);
    let high_offers: [Option<EnchantOffer>; 3] = table.offers();
    assert!(low_offers[2].is_some() && high_offers[2].is_some());
    let Some(low_top) = low_offers[2] else {
        return;
    };
    let Some(high_top) = high_offers[2] else {
        return;
    };
    assert!(high_top.get_level() >= low_top.get_level());
    let mut xp: u32 = 10;
    assert!(table.apply_offer(2, &mut xp, false));
    assert!(xp < 10);
    assert!(table.get_target().is_some());
    if let Some(enchanted_pick) = table.get_target() {
        assert!(enchanted_pick.is_enchanted());
    }
    assert_eq!(
        table.get_lapis().map(|s: ItemStack| s.get_count()),
        Some(6 - high_top.get_lapis_cost())
    );
    table.set_target(Some(ItemStack::new_full(HotbarItem::Book, 1)));
    assert!(table.apply_offer(0, &mut xp, false));
    assert!(table.get_target().is_some());
    if let Some(enchanted_book) = table.get_target() {
        assert_eq!(enchanted_book.get_item(), HotbarItem::EnchantedBook);
        assert!(enchanted_book.is_enchanted());
    }
}

#[test]
fn anvil_material_repair_combine_and_enchanted_book_infusion() {
    let mut anvil: AnvilState = AnvilState::default();
    anvil.set_left(Some(ItemStack::new_with_durability(
        HotbarItem::DiamondPickaxe,
        1,
        200,
    )));
    anvil.set_right(Some(ItemStack::new_full(HotbarItem::Diamond, 3)));
    let preview_opt: Option<(ItemStack, u32)> = anvil.preview_output();
    assert!(preview_opt.is_some());
    let Some((repaired_preview, cost)) = preview_opt else {
        return;
    };
    assert!(repaired_preview.get_durability() > 700);
    assert!(cost >= 1);
    let mut xp: u32 = 20;
    let repaired_opt: Option<ItemStack> = anvil.take_output(&mut xp, false);
    assert!(repaired_opt.is_some());
    let Some(repaired) = repaired_opt else {
        return;
    };
    assert_eq!(repaired.get_durability(), repaired_preview.get_durability());
    assert_eq!(anvil.get_right().map(|s: ItemStack| s.get_count()), Some(2));
    let mut left_sword: ItemStack =
        ItemStack::new_with_durability(HotbarItem::DiamondSword, 1, 400);
    assert!(left_sword.add_enchantment(EnchantmentKind::Sharpness, 2));
    let mut right_sword: ItemStack =
        ItemStack::new_with_durability(HotbarItem::DiamondSword, 1, 500);
    assert!(right_sword.add_enchantment(EnchantmentKind::Sharpness, 2));
    assert!(right_sword.add_enchantment(EnchantmentKind::Looting, 1));
    anvil.set_left(Some(left_sword));
    anvil.set_right(Some(right_sword));
    let combined_opt: Option<ItemStack> = anvil.take_output(&mut xp, false);
    assert!(combined_opt.is_some());
    let Some(combined) = combined_opt else {
        return;
    };
    assert!(combined.get_durability() > 900);
    assert_eq!(combined.enchant_level(EnchantmentKind::Sharpness), 3);
    assert_eq!(combined.enchant_level(EnchantmentKind::Looting), 1);
    let mut book: ItemStack = ItemStack::new_full(HotbarItem::EnchantedBook, 1);
    assert!(book.add_enchantment(EnchantmentKind::Mending, 1));
    anvil.set_left(Some(combined));
    anvil.set_right(Some(book));
    let infused_opt: Option<ItemStack> = anvil.take_output(&mut xp, false);
    assert!(infused_opt.is_some());
    let Some(infused) = infused_opt else {
        return;
    };
    assert_eq!(infused.enchant_level(EnchantmentKind::Mending), 1);
    assert_eq!(infused.enchant_level(EnchantmentKind::Sharpness), 3);
}

#[test]
fn smithing_netherite_gravitite_stonecutter_villager_and_workstation_clicks() {
    let mut smith: SmithingState = SmithingState::default();
    let mut diamond_sword: ItemStack =
        ItemStack::new_with_durability(HotbarItem::DiamondSword, 1, 780);
    assert!(diamond_sword.add_enchantment(EnchantmentKind::Sharpness, 4));
    smith.set_base(Some(diamond_sword));
    smith.set_upgrade(Some(ItemStack::new_full(HotbarItem::NetheriteIngot, 2)));
    let neth_opt: Option<ItemStack> = smith.take_output();
    assert!(neth_opt.is_some());
    let Some(neth) = neth_opt else {
        return;
    };
    assert_eq!(neth.get_item(), HotbarItem::NetheriteSword);
    assert_eq!(neth.enchant_level(EnchantmentKind::Sharpness), 4);
    assert!((neth.durability_ratio() - 0.5).abs() < 0.02);
    assert_eq!(
        smith.get_upgrade().map(|s: ItemStack| s.get_count()),
        Some(1)
    );
    let mut zanite_helm: ItemStack = ItemStack::new_full(HotbarItem::ZaniteHelmet, 1);
    assert!(zanite_helm.add_enchantment(EnchantmentKind::Protection, 3));
    smith.set_base(Some(zanite_helm));
    smith.set_upgrade(Some(ItemStack::new_full(HotbarItem::GravititeIngot, 1)));
    let grav_opt: Option<ItemStack> = smith.take_output();
    assert!(grav_opt.is_some());
    let Some(grav) = grav_opt else {
        return;
    };
    assert_eq!(grav.get_item(), HotbarItem::GravititeHelmet);
    assert_eq!(grav.enchant_level(EnchantmentKind::Protection), 3);
    assert!(!StonecutterOffer::stonecutter_outputs(HotbarItem::Block(BlockId::Stone)).is_empty());
    assert!(
        !StonecutterOffer::stonecutter_outputs(HotbarItem::Block(BlockId::Holystone)).is_empty()
    );
    assert!(
        !StonecutterOffer::stonecutter_outputs(HotbarItem::Block(BlockId::PurpurBlock)).is_empty()
    );
    assert!(StonecutterOffer::stonecutter_outputs(HotbarItem::Apple).is_empty());
    let trades: &'static [VillagerTrade] = VillagerTrade::all();
    assert_eq!(trades.len(), 16);
    let mut inv: PlayerInventory = PlayerInventory::default();
    let _: u16 = inv.add_item(HotbarItem::Emerald, 20);
    let mending_opt: Option<usize> = trades.iter().position(|t: &VillagerTrade| {
        t.get_reward_item() == HotbarItem::EnchantedBook
            && t.get_reward_enchant()
                .is_some_and(|e: EnchantEntry| e.get_kind() == EnchantmentKind::Mending)
    });
    assert!(mending_opt.is_some());
    let Some(mending_idx) = mending_opt else {
        return;
    };
    assert!(inv.execute_villager_trade(mending_idx));
    assert!(inv.count_item(HotbarItem::Emerald) < 20);
    assert!(inv.get_slots().iter().flatten().any(|s: &ItemStack| {
        s.get_item() == HotbarItem::EnchantedBook && s.enchant_level(EnchantmentKind::Mending) == 1
    }));
    let mut entities: BlockEntityStore = BlockEntityStore::default();
    let smith_pos: [i32; 3] = [4, 64, 4];
    let _: u16 = inv.add_item(HotbarItem::DiamondPickaxe, 1);
    let _: u16 = inv.add_item(HotbarItem::NetheriteIngot, 1);
    let pick_opt: Option<usize> = inv.get_slots().iter().position(|s: &Option<ItemStack>| {
        s.is_some_and(|st: ItemStack| st.get_item() == HotbarItem::DiamondPickaxe)
    });
    let ing_opt: Option<usize> = inv.get_slots().iter().position(|s: &Option<ItemStack>| {
        s.is_some_and(|st: ItemStack| st.get_item() == HotbarItem::NetheriteIngot)
    });
    assert!(pick_opt.is_some() && ing_opt.is_some());
    let (Some(pick_slot), Some(ing_slot)) = (pick_opt, ing_opt) else {
        return;
    };
    let mut xp: u32 = 10;
    inv.click_workstation_shift(
        ContainerSlotRef::Inventory(pick_slot),
        &mut entities,
        ContainerScreen::SmithingTable(smith_pos),
        &mut xp,
        false,
    );
    inv.click_workstation_shift(
        ContainerSlotRef::Inventory(ing_slot),
        &mut entities,
        ContainerScreen::SmithingTable(smith_pos),
        &mut xp,
        false,
    );
    inv.click_workstation_shift(
        ContainerSlotRef::SmithOutput,
        &mut entities,
        ContainerScreen::SmithingTable(smith_pos),
        &mut xp,
        false,
    );
    assert_eq!(inv.count_item(HotbarItem::NetheritePickaxe), 1);
}
