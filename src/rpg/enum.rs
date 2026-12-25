/// Active crafting grid dimensions available to the player.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum CraftingKind {
    /// Player inventory built-in 2x2 crafting grid (indices `0, 1, 3, 4`).
    Player2x2,
    /// Full 3x3 crafting table grid (indices `0..9`).
    Table3x3,
}

/// Logical address of any interactive slot across inventory, armor, crafting, furnace, and chest UIs.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ContainerSlotRef {
    /// Main inventory slot (`0..9` hotbar, `9..36` backpack).
    Inventory(usize),
    /// Wearable armor slot (`0=Helmet, 1=Chestplate, 2=Leggings, 3=Boots`).
    Armor(usize),
    /// Secondary offhand equipment slot.
    Offhand,
    /// Crafting grid input cell (`0..9`).
    CraftGrid(usize),
    /// Computed crafting output preview and take slot.
    CraftOutput,
    /// Smelting furnace ingredient input slot.
    FurnaceInput,
    /// Smelting furnace combustible fuel slot.
    FurnaceFuel,
    /// Smelting furnace finished product output slot.
    FurnaceOutput,
    /// Storage chest slot (`0..27`).
    ChestSlot(usize),
}

/// Functional grouping of crafting recipes in the recipe book UI.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RecipeCategory {
    /// Core survival materials, planks, sticks, torches, and food.
    Basics,
    /// Mining, chopping, digging, and utility tools.
    Tools,
    /// Melee swords, ranged bows, and arrow ammunition.
    Combat,
    /// Leather, iron, and diamond protective armor sets.
    Armor,
    /// Architectural, decorative, lighting, and explosive blocks.
    Blocks,
    /// Interactive crafting tables, furnaces, chests, and beds.
    Stations,
}
