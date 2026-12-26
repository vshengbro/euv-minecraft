use super::*;

/// Single enchantment entry pairing an arcane enchantment kind with its tier level (`1..=5`).
#[derive(Clone, Copy, CustomDebug, Data, Eq, New, PartialEq)]
pub struct EnchantEntry {
    /// Enchantment kind applied to the item.
    #[get(type(copy))]
    pub(crate) kind: EnchantmentKind,
    /// Enchantment tier level (`1..=5`).
    #[get(type(copy))]
    pub(crate) level: u8,
}

/// Compact fixed-capacity enchantment set stored inline on every [`ItemStack`].
#[derive(Clone, Copy, CustomDebug, Data, Default, Eq, PartialEq)]
pub struct ItemEnchantments {
    /// Up to four active enchantments on this item stack.
    #[get(type(copy))]
    pub(crate) entries: [Option<EnchantEntry>; 4],
}

/// Active timed status effect ticking on the player.
#[derive(Clone, Copy, CustomDebug, Data, New, PartialEq)]
pub struct ActivePotionEffect {
    /// Status effect kind currently active.
    #[get(type(copy))]
    pub(crate) kind: PotionEffectKind,
    /// Remaining effect duration in seconds.
    #[get(type(copy))]
    pub(crate) remaining_secs: f32,
    /// Effect potency amplifier (`1` = Tier I, `2` = Tier II).
    #[get(type(copy))]
    pub(crate) amplifier: u8,
}

/// Manager tracking all active timed potion, beacon, and mob status effects on the player.
#[derive(Clone, CustomDebug, Data, Default, PartialEq)]
pub struct StatusEffectManager {
    /// Currently active status effects.
    pub(crate) effects: Vec<ActivePotionEffect>,
}

/// Single inventory stack combining item kind, stack quantity, remaining durability, and enchantments.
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
    /// Arcane enchantments infused onto this item stack.
    #[get(type(copy))]
    pub(crate) enchants: ItemEnchantments,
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

/// Active smelting state for a placed furnace, Blast Furnace, or Smoker block entity.
#[derive(Clone, Copy, CustomDebug, Data, Default)]
pub struct FurnaceState {
    /// Functional furnace specialization controlling valid recipes and speed multiplier.
    #[get(type(copy))]
    pub(crate) kind: FurnaceKind,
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
    /// Current item smelting progress in `0.0..=smelt_duration()`.
    #[get(type(copy))]
    pub(crate) smelt_progress: f32,
}

/// 27-slot storage state for a placed oak chest or Ender Chest container.
#[derive(Clone, CustomDebug, Data)]
pub struct ChestState {
    /// Stored item stacks indexed `0..27`.
    pub(crate) slots: [Option<ItemStack>; CHEST_SLOTS],
}

/// Active alchemy state for a placed Brewing Stand block entity.
#[derive(Clone, Copy, CustomDebug, Data, Default, PartialEq)]
pub struct BrewingStandState {
    /// Top reagent ingredient stack (Nether Wart, Glistering Melon, Blaze Powder, etc.).
    #[get(type(copy))]
    pub(crate) reagent: Option<ItemStack>,
    /// Blaze Powder fuel stack refilling brewing charges.
    #[get(type(copy))]
    pub(crate) fuel: Option<ItemStack>,
    /// Three bottom potion bottle slots (`0..3`).
    #[get(type(copy))]
    pub(crate) bottles: [Option<ItemStack>; BREW_BOTTLE_SLOTS],
    /// Remaining brew operations powered by consumed Blaze Powder (`0..=20`).
    #[get(type(copy))]
    pub(crate) fuel_charges: u8,
    /// Current brewing progress in `0.0..=BREW_DURATION_SECS`.
    #[get(type(copy))]
    pub(crate) brew_progress: f32,
}

/// Single deterministic enchantment choice displayed at an Enchanting Table.
#[derive(Clone, Copy, CustomDebug, Eq, Getter, New, PartialEq)]
pub struct EnchantOffer {
    /// Enchantment kind offered for infusion.
    #[get(type(copy))]
    pub(crate) enchant: EnchantmentKind,
    /// Offered enchantment tier level (`1..=enchant.max_level()`).
    #[get(type(copy))]
    pub(crate) level: u8,
    /// Experience level cost deducted upon applying this offer.
    #[get(type(copy))]
    pub(crate) xp_cost: u32,
    /// Lapis Lazuli catalyst count required for this offer.
    #[get(type(copy))]
    pub(crate) lapis_cost: u16,
}

/// Interactive arcane state for a placed Enchanting Table block entity.
#[derive(Clone, Copy, CustomDebug, Data, PartialEq)]
pub struct EnchantingState {
    /// Target tool, weapon, armor piece, or plain Book awaiting enchantment.
    #[get(type(copy))]
    pub(crate) target: Option<ItemStack>,
    /// Lapis Lazuli catalyst stack consumed during enchantment.
    #[get(type(copy))]
    pub(crate) lapis: Option<ItemStack>,
    /// Deterministic table seed advanced after each completed enchantment.
    #[get(type(copy))]
    pub(crate) seed: u32,
    /// Number of nearby Bookshelf blocks boosting offer potency (`0..=15`).
    #[get(type(copy))]
    pub(crate) bookshelf_count: u8,
}

/// Interactive repair and enchantment-combining state for a placed Anvil block entity.
#[derive(Clone, Copy, CustomDebug, Data, Default, PartialEq)]
pub struct AnvilState {
    /// Primary left tool, weapon, armor piece, or Enchanted Book stack.
    #[get(type(copy))]
    pub(crate) left: Option<ItemStack>,
    /// Secondary right repair material, duplicate gear, or Enchanted Book stack.
    #[get(type(copy))]
    pub(crate) right: Option<ItemStack>,
}

/// Interactive gear-upgrading state for a placed Smithing Table block entity.
#[derive(Clone, Copy, CustomDebug, Data, Default, PartialEq)]
pub struct SmithingState {
    /// Base Diamond or Zanite equipment item stack.
    #[get(type(copy))]
    pub(crate) base: Option<ItemStack>,
    /// Upgrade ingot stack (`NetheriteIngot` or `GravititeIngot`).
    #[get(type(copy))]
    pub(crate) upgrade: Option<ItemStack>,
}

/// Precision stone masonry carving offer produced by a Stonecutter workstation.
#[derive(Clone, Copy, CustomDebug, Eq, Getter, New, PartialEq)]
pub struct StonecutterOffer {
    /// Produced carved masonry item or block.
    #[get(type(copy))]
    pub(crate) output_item: HotbarItem,
    /// Number of carved items yielded per single input block.
    #[get(type(copy))]
    pub(crate) output_count: u16,
}

/// Immutable Emerald trade offer available when interacting with a Villager.
#[derive(Clone, Copy, CustomDebug, Eq, Getter, PartialEq)]
pub struct VillagerTrade {
    /// Currency or trade item required from the player.
    #[get(type(copy))]
    pub(crate) cost_item: HotbarItem,
    /// Quantity of `cost_item` consumed per trade.
    #[get(type(copy))]
    pub(crate) cost_count: u16,
    /// Item rewarded to the player upon completing the trade.
    #[get(type(copy))]
    pub(crate) reward_item: HotbarItem,
    /// Quantity of `reward_item` granted per trade.
    #[get(type(copy))]
    pub(crate) reward_count: u16,
    /// Optional arcane enchantment pre-applied to the rewarded item or Enchanted Book.
    #[get(type(copy))]
    pub(crate) reward_enchant: Option<EnchantEntry>,
    /// Localized Simplified Chinese trade description.
    #[get(type(copy))]
    pub(crate) label_zh: &'static str,
}

/// World-indexed container store holding all active placed chests, furnaces, brewing stands, and workstations.
#[derive(Clone, CustomDebug, Data, Default)]
pub struct BlockEntityStore {
    /// Placed storage chests keyed by integer world coordinates `[x, y, z]`.
    pub(crate) chests: HashMap<[i32; 3], ChestState>,
    /// Placed smelting furnaces, Blast Furnaces, and Smokers keyed by integer world coordinates `[x, y, z]`.
    pub(crate) furnaces: HashMap<[i32; 3], FurnaceState>,
    /// Placed alchemy Brewing Stands keyed by integer world coordinates `[x, y, z]`.
    pub(crate) brewing_stands: HashMap<[i32; 3], BrewingStandState>,
    /// Player-wide dimensional Ender Chest 27-slot storage.
    pub(crate) ender_chest: ChestState,
    /// Placed Enchanting Tables keyed by integer world coordinates `[x, y, z]`.
    pub(crate) enchanting_tables: HashMap<[i32; 3], EnchantingState>,
    /// Placed Anvils keyed by integer world coordinates `[x, y, z]`.
    pub(crate) anvils: HashMap<[i32; 3], AnvilState>,
    /// Placed Smithing Tables keyed by integer world coordinates `[x, y, z]`.
    pub(crate) smithing_tables: HashMap<[i32; 3], SmithingState>,
    /// Placed Stonecutter input slots keyed by integer world coordinates `[x, y, z]`.
    pub(crate) stonecutter_inputs: HashMap<[i32; 3], Option<ItemStack>>,
}
