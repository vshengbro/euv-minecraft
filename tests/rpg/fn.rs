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
