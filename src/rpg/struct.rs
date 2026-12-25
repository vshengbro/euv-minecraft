use super::*;

/// Single inventory stack combining item kind, stack quantity, and remaining durability.
#[derive(Clone, Copy, CustomDebug, Data, Eq, PartialEq)]
pub struct ItemStack {
    /// Item or block variant represented by this stack.
    #[get(type(copy))]
    pub(crate) item: HotbarItem,
    /// Current item quantity in this slot (`1..=item.max_stack()`).
    #[get(type(copy))]
    pub(crate) count: u16,
    /// Remaining durability uses (`0` for non-durable or broken items).
    #[get(type(copy))]
    pub(crate) durability: u16,
}

/// Immutable recipe definition in the crafting recipe book.
#[derive(Clone, Copy, CustomDebug, Getter)]
pub struct CraftRecipe {
    /// Stable numeric recipe identifier.
    #[get(type(copy))]
    pub(crate) id: u16,
    /// Localized Simplified Chinese recipe label.
    #[get(type(copy))]
    pub(crate) name_zh: &'static str,
    /// Recipe book tab category.
    #[get(type(copy))]
    pub(crate) category: RecipeCategory,
    /// Whether this recipe requires an open 3x3 crafting table.
    #[get(type(copy))]
    pub(crate) requires_table: bool,
    /// Required ingredient `(item, count)` pairs; unused trailing entries have count `0`.
    #[get(type(copy))]
    pub(crate) inputs: [(HotbarItem, u16); 3],
    /// Number of active ingredient entries in `inputs`.
    #[get(type(copy))]
    pub(crate) input_count: usize,
    /// Produced output item or block variant.
    #[get(type(copy))]
    pub(crate) output_item: HotbarItem,
    /// Quantity produced per craft operation.
    #[get(type(copy))]
    pub(crate) output_count: u16,
}

/// Complete 36-slot player inventory with armor, offhand, cursor stack, hotbar selection, and 3x3 crafting grid.
#[derive(Clone, CustomDebug, Data)]
pub struct PlayerInventory {
    /// Player inventory slots (`0..9` hotbar, `9..36` backpack).
    pub(crate) slots: [Option<ItemStack>; INVENTORY_SLOTS],
    /// Equipped armor pieces (`0=Helmet, 1=Chestplate, 2=Leggings, 3=Boots`).
    pub(crate) armor: [Option<ItemStack>; ARMOR_SLOTS],
    /// Equipped offhand item stack.
    #[get(type(copy))]
    pub(crate) offhand: Option<ItemStack>,
    /// Stack currently carried on the UI cursor during drag or split operations.
    #[get(type(copy))]
    pub(crate) cursor: Option<ItemStack>,
    /// Currently selected hotbar slot index (`0..9`).
    #[get(type(copy))]
    pub(crate) selected_hotbar: usize,
    /// Interactive crafting grid cells (`0,1,3,4` for 2x2 or `0..9` for 3x3).
    pub(crate) craft_grid: [Option<ItemStack>; CRAFT_GRID_SLOTS],
}

/// Active smelting state for a placed furnace block entity.
#[derive(Clone, Copy, CustomDebug, Data, Default)]
pub struct FurnaceState {
    /// Ingredient stack queued for smelting.
    #[get(type(copy))]
    pub(crate) input: Option<ItemStack>,
    /// Combustible fuel stack powering the furnace.
    #[get(type(copy))]
    pub(crate) fuel: Option<ItemStack>,
    /// Finished smelted product stack awaiting collection.
    #[get(type(copy))]
    pub(crate) output: Option<ItemStack>,
    /// Remaining burn duration in seconds for the current fuel unit.
    #[get(type(copy))]
    pub(crate) burn_remaining: f32,
    /// Maximum burn duration in seconds of the current fuel unit.
    #[get(type(copy))]
    pub(crate) burn_max: f32,
    /// Current item smelting progress in `0.0..=FURNACE_SMELT_SECS`.
    #[get(type(copy))]
    pub(crate) smelt_progress: f32,
}

/// 27-slot storage state for a placed oak chest block entity.
#[derive(Clone, CustomDebug, Data)]
pub struct ChestState {
    /// Stored item stacks indexed `0..27`.
    pub(crate) slots: [Option<ItemStack>; CHEST_SLOTS],
}

/// World-indexed container store holding all active placed chests and furnaces.
#[derive(Clone, CustomDebug, Data, Default)]
pub struct BlockEntityStore {
    /// Placed storage chests keyed by integer world coordinates `[x, y, z]`.
    pub(crate) chests: HashMap<[i32; 3], ChestState>,
    /// Placed smelting furnaces keyed by integer world coordinates `[x, y, z]`.
    pub(crate) furnaces: HashMap<[i32; 3], FurnaceState>,
}
