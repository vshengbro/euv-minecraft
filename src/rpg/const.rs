use super::*;

/// Number of quick-access hotbar slots (`0..9`).
pub const HOTBAR_SLOTS: usize = 9;
/// Number of main backpack slots (`9..36`).
pub const BACKPACK_SLOTS: usize = 27;
/// Total player inventory slot count (hotbar plus backpack).
pub const INVENTORY_SLOTS: usize = 36;
/// Number of wearable armor slots (`0=Helmet, 1=Chestplate, 2=Leggings, 3=Boots`).
pub const ARMOR_SLOTS: usize = 4;
/// Number of storage slots inside a single oak chest.
pub const CHEST_SLOTS: usize = 27;
/// Duration in seconds required for a furnace to smelt one item.
pub const FURNACE_SMELT_SECS: f32 = 8.0;
/// Maximum tracked furnace block entities stored simultaneously.
pub const MAX_FURNACES: usize = 128;
/// Maximum tracked chest block entities stored simultaneously.
pub const MAX_CHESTS: usize = 128;

/// Total crafting grid cell count (`3x3`).
pub(crate) const CRAFT_GRID_SLOTS: usize = 9;
/// Active crafting grid indices for the player's built-in `2x2` crafting grid.
pub(crate) const GRID_2X2_INDICES: [usize; 4] = [0, 1, 3, 4];
/// Active crafting grid indices for a full `3x3` crafting table.
pub(crate) const GRID_3X3_INDICES: [usize; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 8];
/// Maximum cumulative armor defense points.
pub(crate) const MAX_ARMOR_POINTS: f32 = 20.0;
/// Maximum fractional damage reduction provided by full armor (`80%`).
pub(crate) const MAX_ARMOR_REDUCTION: f32 = 0.80;
/// Damage reduction fraction granted per single armor defense point (`4%`).
pub(crate) const ARMOR_POINT_REDUCTION: f32 = 0.04;
/// Minimum damage multiplier remaining at maximum armor protection (`20%`).
pub(crate) const MIN_ARMOR_DAMAGE_MULT: f32 = 0.20;
/// Smelting progress decay rate per second when a furnace stops smelting.
pub(crate) const FURNACE_COOLDOWN_RATE: f32 = 2.0;
/// Floating-point epsilon used when clamping furnace burn and smelt completion.
pub(crate) const FURNACE_EPSILON: f32 = 1e-5;
/// Unused recipe input placeholder slot with zero required count.
pub(crate) const EMPTY_INPUT: (HotbarItem, u16) = (HotbarItem::Stick, 0);
/// Localized category label for basic materials.
pub(crate) const CAT_BASICS_ZH: &str = "基础材料";
/// Localized category label for harvesting tools.
pub(crate) const CAT_TOOLS_ZH: &str = "采集工具";
/// Localized category label for weapons and ammunition.
pub(crate) const CAT_COMBAT_ZH: &str = "战斗武器";
/// Localized category label for wearable armor.
pub(crate) const CAT_ARMOR_ZH: &str = "防具护甲";
/// Localized category label for building and decorative blocks.
pub(crate) const CAT_BLOCKS_ZH: &str = "建筑方块";
/// Localized category label for interactive crafting and storage stations.
pub(crate) const CAT_STATIONS_ZH: &str = "功能设施";
/// Localized recipe name for oak planks.
pub(crate) const RECIPE_OAK_PLANKS_ZH: &str = "橡木木板";
/// Localized recipe name for birch planks.
pub(crate) const RECIPE_BIRCH_PLANKS_ZH: &str = "白桦木板";
/// Localized recipe name for spruce planks.
pub(crate) const RECIPE_SPRUCE_PLANKS_ZH: &str = "云杉木板";
/// Localized recipe name for cherry planks.
pub(crate) const RECIPE_CHERRY_PLANKS_ZH: &str = "樱花木板";
/// Localized recipe name for wooden sticks.
pub(crate) const RECIPE_STICKS_ZH: &str = "木棍";
/// Localized recipe name for crafting table.
pub(crate) const RECIPE_CRAFTING_TABLE_ZH: &str = "工作台";
/// Localized recipe name for furnace.
pub(crate) const RECIPE_FURNACE_ZH: &str = "熔炉";
/// Localized recipe name for oak chest.
pub(crate) const RECIPE_CHEST_ZH: &str = "储物箱";
/// Localized recipe name for bed.
pub(crate) const RECIPE_BED_ZH: &str = "床";
/// Localized recipe name for torches.
pub(crate) const RECIPE_TORCH_ZH: &str = "火把";
/// Localized recipe name for lanterns.
pub(crate) const RECIPE_LANTERN_ZH: &str = "灯笼";
/// Localized recipe name for tuff bricks.
pub(crate) const RECIPE_TUFF_BRICKS_ZH: &str = "凝灰岩砖";
/// Localized recipe name for sandstone.
pub(crate) const RECIPE_SANDSTONE_ZH: &str = "砂岩";
/// Localized recipe name for wooden pickaxe.
pub(crate) const RECIPE_WOOD_PICKAXE_ZH: &str = "木镐";
/// Localized recipe name for wooden axe.
pub(crate) const RECIPE_WOOD_AXE_ZH: &str = "木斧";
/// Localized recipe name for wooden shovel.
pub(crate) const RECIPE_WOOD_SHOVEL_ZH: &str = "木铲";
/// Localized recipe name for wooden sword.
pub(crate) const RECIPE_WOOD_SWORD_ZH: &str = "木剑";
/// Localized recipe name for stone pickaxe.
pub(crate) const RECIPE_STONE_PICKAXE_ZH: &str = "石镐";
/// Localized recipe name for stone axe.
pub(crate) const RECIPE_STONE_AXE_ZH: &str = "石斧";
/// Localized recipe name for stone shovel.
pub(crate) const RECIPE_STONE_SHOVEL_ZH: &str = "石铲";
/// Localized recipe name for stone sword.
pub(crate) const RECIPE_STONE_SWORD_ZH: &str = "石剑";
/// Localized recipe name for iron pickaxe.
pub(crate) const RECIPE_IRON_PICKAXE_ZH: &str = "铁镐";
/// Localized recipe name for iron axe.
pub(crate) const RECIPE_IRON_AXE_ZH: &str = "铁斧";
/// Localized recipe name for iron shovel.
pub(crate) const RECIPE_IRON_SHOVEL_ZH: &str = "铁铲";
/// Localized recipe name for iron sword.
pub(crate) const RECIPE_IRON_SWORD_ZH: &str = "铁剑";
/// Localized recipe name for diamond pickaxe.
pub(crate) const RECIPE_DIAMOND_PICKAXE_ZH: &str = "钻石镐";
/// Localized recipe name for diamond axe.
pub(crate) const RECIPE_DIAMOND_AXE_ZH: &str = "钻石斧";
/// Localized recipe name for diamond shovel.
pub(crate) const RECIPE_DIAMOND_SHOVEL_ZH: &str = "钻石铲";
/// Localized recipe name for diamond sword.
pub(crate) const RECIPE_DIAMOND_SWORD_ZH: &str = "钻石剑";
/// Localized recipe name for wooden bow.
pub(crate) const RECIPE_BOW_ZH: &str = "长弓";
/// Localized recipe name for arrows.
pub(crate) const RECIPE_ARROW_ZH: &str = "箭矢";
/// Localized recipe name for leather helmet.
pub(crate) const RECIPE_LEATHER_HELMET_ZH: &str = "皮革头盔";
/// Localized recipe name for leather chestplate.
pub(crate) const RECIPE_LEATHER_CHEST_ZH: &str = "皮革胸甲";
/// Localized recipe name for leather leggings.
pub(crate) const RECIPE_LEATHER_LEGS_ZH: &str = "皮革护腿";
/// Localized recipe name for leather boots.
pub(crate) const RECIPE_LEATHER_BOOTS_ZH: &str = "皮革靴子";
/// Localized recipe name for iron helmet.
pub(crate) const RECIPE_IRON_HELMET_ZH: &str = "铁头盔";
/// Localized recipe name for iron chestplate.
pub(crate) const RECIPE_IRON_CHEST_ZH: &str = "铁胸甲";
/// Localized recipe name for iron leggings.
pub(crate) const RECIPE_IRON_LEGS_ZH: &str = "铁护腿";
/// Localized recipe name for iron boots.
pub(crate) const RECIPE_IRON_BOOTS_ZH: &str = "铁靴子";
/// Localized recipe name for diamond helmet.
pub(crate) const RECIPE_DIAMOND_HELMET_ZH: &str = "钻石头盔";
/// Localized recipe name for diamond chestplate.
pub(crate) const RECIPE_DIAMOND_CHEST_ZH: &str = "钻石胸甲";
/// Localized recipe name for diamond leggings.
pub(crate) const RECIPE_DIAMOND_LEGS_ZH: &str = "钻石护腿";
/// Localized recipe name for diamond boots.
pub(crate) const RECIPE_DIAMOND_BOOTS_ZH: &str = "钻石靴子";
/// Localized recipe name for empty iron bucket.
pub(crate) const RECIPE_IRON_BUCKET_ZH: &str = "空铁桶";
/// Localized recipe name for TNT explosive block.
pub(crate) const RECIPE_TNT_ZH: &str = "TNT 炸药";
/// Localized recipe name for bread loaf.
pub(crate) const RECIPE_BREAD_ZH: &str = "面包";
/// Localized recipe name for glowstone.
pub(crate) const RECIPE_GLOWSTONE_ZH: &str = "萤石";
/// Localized recipe name for glass block.
pub(crate) const RECIPE_GLASS_ZH: &str = "玻璃";
/// Master recipe book catalog spanning basics, stations, tools, combat, armor, and blocks.
pub(crate) const RECIPES: &[CraftRecipe] = &[
    CraftRecipe {
        id: 0,
        name_zh: RECIPE_OAK_PLANKS_ZH,
        category: RecipeCategory::Basics,
        requires_table: false,
        inputs: [
            (HotbarItem::Block(BlockId::OakLog), 1),
            EMPTY_INPUT,
            EMPTY_INPUT,
        ],
        input_count: 1,
        output_item: HotbarItem::Block(BlockId::OakPlanks),
        output_count: 4,
    },
    CraftRecipe {
        id: 1,
        name_zh: RECIPE_BIRCH_PLANKS_ZH,
        category: RecipeCategory::Basics,
        requires_table: false,
        inputs: [
            (HotbarItem::Block(BlockId::BirchLog), 1),
            EMPTY_INPUT,
            EMPTY_INPUT,
        ],
        input_count: 1,
        output_item: HotbarItem::Block(BlockId::BirchPlanks),
        output_count: 4,
    },
    CraftRecipe {
        id: 2,
        name_zh: RECIPE_SPRUCE_PLANKS_ZH,
        category: RecipeCategory::Basics,
        requires_table: false,
        inputs: [
            (HotbarItem::Block(BlockId::SpruceLog), 1),
            EMPTY_INPUT,
            EMPTY_INPUT,
        ],
        input_count: 1,
        output_item: HotbarItem::Block(BlockId::SprucePlanks),
        output_count: 4,
    },
    CraftRecipe {
        id: 3,
        name_zh: RECIPE_CHERRY_PLANKS_ZH,
        category: RecipeCategory::Basics,
        requires_table: false,
        inputs: [
            (HotbarItem::Block(BlockId::CherryLog), 1),
            EMPTY_INPUT,
            EMPTY_INPUT,
        ],
        input_count: 1,
        output_item: HotbarItem::Block(BlockId::CherryPlanks),
        output_count: 4,
    },
    CraftRecipe {
        id: 4,
        name_zh: RECIPE_STICKS_ZH,
        category: RecipeCategory::Basics,
        requires_table: false,
        inputs: [
            (HotbarItem::Block(BlockId::OakPlanks), 2),
            EMPTY_INPUT,
            EMPTY_INPUT,
        ],
        input_count: 1,
        output_item: HotbarItem::Stick,
        output_count: 4,
    },
    CraftRecipe {
        id: 5,
        name_zh: RECIPE_CRAFTING_TABLE_ZH,
        category: RecipeCategory::Stations,
        requires_table: false,
        inputs: [
            (HotbarItem::Block(BlockId::OakPlanks), 4),
            EMPTY_INPUT,
            EMPTY_INPUT,
        ],
        input_count: 1,
        output_item: HotbarItem::Block(BlockId::CraftingTable),
        output_count: 1,
    },
    CraftRecipe {
        id: 6,
        name_zh: RECIPE_FURNACE_ZH,
        category: RecipeCategory::Stations,
        requires_table: true,
        inputs: [
            (HotbarItem::Block(BlockId::Cobblestone), 8),
            EMPTY_INPUT,
            EMPTY_INPUT,
        ],
        input_count: 1,
        output_item: HotbarItem::Block(BlockId::Furnace),
        output_count: 1,
    },
    CraftRecipe {
        id: 7,
        name_zh: RECIPE_CHEST_ZH,
        category: RecipeCategory::Stations,
        requires_table: true,
        inputs: [
            (HotbarItem::Block(BlockId::OakPlanks), 8),
            EMPTY_INPUT,
            EMPTY_INPUT,
        ],
        input_count: 1,
        output_item: HotbarItem::Block(BlockId::Chest),
        output_count: 1,
    },
    CraftRecipe {
        id: 8,
        name_zh: RECIPE_BED_ZH,
        category: RecipeCategory::Stations,
        requires_table: true,
        inputs: [
            (HotbarItem::Wool, 3),
            (HotbarItem::Block(BlockId::OakPlanks), 3),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::Block(BlockId::Bed),
        output_count: 1,
    },
    CraftRecipe {
        id: 9,
        name_zh: RECIPE_TORCH_ZH,
        category: RecipeCategory::Basics,
        requires_table: false,
        inputs: [(HotbarItem::Coal, 1), (HotbarItem::Stick, 1), EMPTY_INPUT],
        input_count: 2,
        output_item: HotbarItem::Block(BlockId::Torch),
        output_count: 4,
    },
    CraftRecipe {
        id: 10,
        name_zh: RECIPE_LANTERN_ZH,
        category: RecipeCategory::Blocks,
        requires_table: true,
        inputs: [
            (HotbarItem::Block(BlockId::Cobblestone), 4),
            (HotbarItem::Block(BlockId::OakPlanks), 2),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::Block(BlockId::Lantern),
        output_count: 2,
    },
    CraftRecipe {
        id: 11,
        name_zh: RECIPE_TUFF_BRICKS_ZH,
        category: RecipeCategory::Blocks,
        requires_table: false,
        inputs: [
            (HotbarItem::Block(BlockId::Cobblestone), 2),
            EMPTY_INPUT,
            EMPTY_INPUT,
        ],
        input_count: 1,
        output_item: HotbarItem::Block(BlockId::TuffBricks),
        output_count: 2,
    },
    CraftRecipe {
        id: 12,
        name_zh: RECIPE_SANDSTONE_ZH,
        category: RecipeCategory::Blocks,
        requires_table: false,
        inputs: [
            (HotbarItem::Block(BlockId::Sand), 4),
            EMPTY_INPUT,
            EMPTY_INPUT,
        ],
        input_count: 1,
        output_item: HotbarItem::Block(BlockId::Sandstone),
        output_count: 1,
    },
    CraftRecipe {
        id: 13,
        name_zh: RECIPE_WOOD_PICKAXE_ZH,
        category: RecipeCategory::Tools,
        requires_table: true,
        inputs: [
            (HotbarItem::Block(BlockId::OakPlanks), 3),
            (HotbarItem::Stick, 2),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::WoodPickaxe,
        output_count: 1,
    },
    CraftRecipe {
        id: 14,
        name_zh: RECIPE_WOOD_AXE_ZH,
        category: RecipeCategory::Tools,
        requires_table: true,
        inputs: [
            (HotbarItem::Block(BlockId::OakPlanks), 3),
            (HotbarItem::Stick, 2),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::WoodAxe,
        output_count: 1,
    },
    CraftRecipe {
        id: 15,
        name_zh: RECIPE_WOOD_SHOVEL_ZH,
        category: RecipeCategory::Tools,
        requires_table: true,
        inputs: [
            (HotbarItem::Block(BlockId::OakPlanks), 1),
            (HotbarItem::Stick, 2),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::WoodShovel,
        output_count: 1,
    },
    CraftRecipe {
        id: 16,
        name_zh: RECIPE_WOOD_SWORD_ZH,
        category: RecipeCategory::Combat,
        requires_table: true,
        inputs: [
            (HotbarItem::Block(BlockId::OakPlanks), 2),
            (HotbarItem::Stick, 1),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::WoodSword,
        output_count: 1,
    },
    CraftRecipe {
        id: 17,
        name_zh: RECIPE_STONE_PICKAXE_ZH,
        category: RecipeCategory::Tools,
        requires_table: true,
        inputs: [
            (HotbarItem::Block(BlockId::Cobblestone), 3),
            (HotbarItem::Stick, 2),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::StonePickaxe,
        output_count: 1,
    },
    CraftRecipe {
        id: 18,
        name_zh: RECIPE_STONE_AXE_ZH,
        category: RecipeCategory::Tools,
        requires_table: true,
        inputs: [
            (HotbarItem::Block(BlockId::Cobblestone), 3),
            (HotbarItem::Stick, 2),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::StoneAxe,
        output_count: 1,
    },
    CraftRecipe {
        id: 19,
        name_zh: RECIPE_STONE_SHOVEL_ZH,
        category: RecipeCategory::Tools,
        requires_table: true,
        inputs: [
            (HotbarItem::Block(BlockId::Cobblestone), 1),
            (HotbarItem::Stick, 2),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::StoneShovel,
        output_count: 1,
    },
    CraftRecipe {
        id: 20,
        name_zh: RECIPE_STONE_SWORD_ZH,
        category: RecipeCategory::Combat,
        requires_table: true,
        inputs: [
            (HotbarItem::Block(BlockId::Cobblestone), 2),
            (HotbarItem::Stick, 1),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::StoneSword,
        output_count: 1,
    },
    CraftRecipe {
        id: 21,
        name_zh: RECIPE_IRON_PICKAXE_ZH,
        category: RecipeCategory::Tools,
        requires_table: true,
        inputs: [
            (HotbarItem::IronIngot, 3),
            (HotbarItem::Stick, 2),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::IronPickaxe,
        output_count: 1,
    },
    CraftRecipe {
        id: 22,
        name_zh: RECIPE_IRON_AXE_ZH,
        category: RecipeCategory::Tools,
        requires_table: true,
        inputs: [
            (HotbarItem::IronIngot, 3),
            (HotbarItem::Stick, 2),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::IronAxe,
        output_count: 1,
    },
    CraftRecipe {
        id: 23,
        name_zh: RECIPE_IRON_SHOVEL_ZH,
        category: RecipeCategory::Tools,
        requires_table: true,
        inputs: [
            (HotbarItem::IronIngot, 1),
            (HotbarItem::Stick, 2),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::IronShovel,
        output_count: 1,
    },
    CraftRecipe {
        id: 24,
        name_zh: RECIPE_IRON_SWORD_ZH,
        category: RecipeCategory::Combat,
        requires_table: true,
        inputs: [
            (HotbarItem::IronIngot, 2),
            (HotbarItem::Stick, 1),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::IronSword,
        output_count: 1,
    },
    CraftRecipe {
        id: 25,
        name_zh: RECIPE_DIAMOND_PICKAXE_ZH,
        category: RecipeCategory::Tools,
        requires_table: true,
        inputs: [
            (HotbarItem::Diamond, 3),
            (HotbarItem::Stick, 2),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::DiamondPickaxe,
        output_count: 1,
    },
    CraftRecipe {
        id: 26,
        name_zh: RECIPE_DIAMOND_AXE_ZH,
        category: RecipeCategory::Tools,
        requires_table: true,
        inputs: [
            (HotbarItem::Diamond, 3),
            (HotbarItem::Stick, 2),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::DiamondAxe,
        output_count: 1,
    },
    CraftRecipe {
        id: 27,
        name_zh: RECIPE_DIAMOND_SHOVEL_ZH,
        category: RecipeCategory::Tools,
        requires_table: true,
        inputs: [
            (HotbarItem::Diamond, 1),
            (HotbarItem::Stick, 2),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::DiamondShovel,
        output_count: 1,
    },
    CraftRecipe {
        id: 28,
        name_zh: RECIPE_DIAMOND_SWORD_ZH,
        category: RecipeCategory::Combat,
        requires_table: true,
        inputs: [
            (HotbarItem::Diamond, 2),
            (HotbarItem::Stick, 1),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::DiamondSword,
        output_count: 1,
    },
    CraftRecipe {
        id: 29,
        name_zh: RECIPE_BOW_ZH,
        category: RecipeCategory::Combat,
        requires_table: true,
        inputs: [
            (HotbarItem::Stick, 3),
            (HotbarItem::StringItem, 3),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::Bow,
        output_count: 1,
    },
    CraftRecipe {
        id: 30,
        name_zh: RECIPE_ARROW_ZH,
        category: RecipeCategory::Combat,
        requires_table: false,
        inputs: [(HotbarItem::Flint, 1), (HotbarItem::Stick, 1), EMPTY_INPUT],
        input_count: 2,
        output_item: HotbarItem::Arrow,
        output_count: 4,
    },
    CraftRecipe {
        id: 31,
        name_zh: RECIPE_LEATHER_HELMET_ZH,
        category: RecipeCategory::Armor,
        requires_table: true,
        inputs: [(HotbarItem::Leather, 5), EMPTY_INPUT, EMPTY_INPUT],
        input_count: 1,
        output_item: HotbarItem::LeatherHelmet,
        output_count: 1,
    },
    CraftRecipe {
        id: 32,
        name_zh: RECIPE_LEATHER_CHEST_ZH,
        category: RecipeCategory::Armor,
        requires_table: true,
        inputs: [(HotbarItem::Leather, 8), EMPTY_INPUT, EMPTY_INPUT],
        input_count: 1,
        output_item: HotbarItem::LeatherChestplate,
        output_count: 1,
    },
    CraftRecipe {
        id: 33,
        name_zh: RECIPE_LEATHER_LEGS_ZH,
        category: RecipeCategory::Armor,
        requires_table: true,
        inputs: [(HotbarItem::Leather, 7), EMPTY_INPUT, EMPTY_INPUT],
        input_count: 1,
        output_item: HotbarItem::LeatherLeggings,
        output_count: 1,
    },
    CraftRecipe {
        id: 34,
        name_zh: RECIPE_LEATHER_BOOTS_ZH,
        category: RecipeCategory::Armor,
        requires_table: true,
        inputs: [(HotbarItem::Leather, 4), EMPTY_INPUT, EMPTY_INPUT],
        input_count: 1,
        output_item: HotbarItem::LeatherBoots,
        output_count: 1,
    },
    CraftRecipe {
        id: 35,
        name_zh: RECIPE_IRON_HELMET_ZH,
        category: RecipeCategory::Armor,
        requires_table: true,
        inputs: [(HotbarItem::IronIngot, 5), EMPTY_INPUT, EMPTY_INPUT],
        input_count: 1,
        output_item: HotbarItem::IronHelmet,
        output_count: 1,
    },
    CraftRecipe {
        id: 36,
        name_zh: RECIPE_IRON_CHEST_ZH,
        category: RecipeCategory::Armor,
        requires_table: true,
        inputs: [(HotbarItem::IronIngot, 8), EMPTY_INPUT, EMPTY_INPUT],
        input_count: 1,
        output_item: HotbarItem::IronChestplate,
        output_count: 1,
    },
    CraftRecipe {
        id: 37,
        name_zh: RECIPE_IRON_LEGS_ZH,
        category: RecipeCategory::Armor,
        requires_table: true,
        inputs: [(HotbarItem::IronIngot, 7), EMPTY_INPUT, EMPTY_INPUT],
        input_count: 1,
        output_item: HotbarItem::IronLeggings,
        output_count: 1,
    },
    CraftRecipe {
        id: 38,
        name_zh: RECIPE_IRON_BOOTS_ZH,
        category: RecipeCategory::Armor,
        requires_table: true,
        inputs: [(HotbarItem::IronIngot, 4), EMPTY_INPUT, EMPTY_INPUT],
        input_count: 1,
        output_item: HotbarItem::IronBoots,
        output_count: 1,
    },
    CraftRecipe {
        id: 39,
        name_zh: RECIPE_DIAMOND_HELMET_ZH,
        category: RecipeCategory::Armor,
        requires_table: true,
        inputs: [(HotbarItem::Diamond, 5), EMPTY_INPUT, EMPTY_INPUT],
        input_count: 1,
        output_item: HotbarItem::DiamondHelmet,
        output_count: 1,
    },
    CraftRecipe {
        id: 40,
        name_zh: RECIPE_DIAMOND_CHEST_ZH,
        category: RecipeCategory::Armor,
        requires_table: true,
        inputs: [(HotbarItem::Diamond, 8), EMPTY_INPUT, EMPTY_INPUT],
        input_count: 1,
        output_item: HotbarItem::DiamondChestplate,
        output_count: 1,
    },
    CraftRecipe {
        id: 41,
        name_zh: RECIPE_DIAMOND_LEGS_ZH,
        category: RecipeCategory::Armor,
        requires_table: true,
        inputs: [(HotbarItem::Diamond, 7), EMPTY_INPUT, EMPTY_INPUT],
        input_count: 1,
        output_item: HotbarItem::DiamondLeggings,
        output_count: 1,
    },
    CraftRecipe {
        id: 42,
        name_zh: RECIPE_DIAMOND_BOOTS_ZH,
        category: RecipeCategory::Armor,
        requires_table: true,
        inputs: [(HotbarItem::Diamond, 4), EMPTY_INPUT, EMPTY_INPUT],
        input_count: 1,
        output_item: HotbarItem::DiamondBoots,
        output_count: 1,
    },
    CraftRecipe {
        id: 43,
        name_zh: RECIPE_IRON_BUCKET_ZH,
        category: RecipeCategory::Tools,
        requires_table: true,
        inputs: [(HotbarItem::IronIngot, 3), EMPTY_INPUT, EMPTY_INPUT],
        input_count: 1,
        output_item: HotbarItem::EmptyBucket,
        output_count: 1,
    },
    CraftRecipe {
        id: 44,
        name_zh: RECIPE_TNT_ZH,
        category: RecipeCategory::Blocks,
        requires_table: true,
        inputs: [
            (HotbarItem::Gunpowder, 4),
            (HotbarItem::Block(BlockId::Sand), 5),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::Block(BlockId::Tnt),
        output_count: 1,
    },
    CraftRecipe {
        id: 45,
        name_zh: RECIPE_BREAD_ZH,
        category: RecipeCategory::Basics,
        requires_table: false,
        inputs: [(HotbarItem::Apple, 2), EMPTY_INPUT, EMPTY_INPUT],
        input_count: 1,
        output_item: HotbarItem::Bread,
        output_count: 1,
    },
    CraftRecipe {
        id: 46,
        name_zh: RECIPE_GLOWSTONE_ZH,
        category: RecipeCategory::Blocks,
        requires_table: true,
        inputs: [
            (HotbarItem::GoldIngot, 1),
            (HotbarItem::Block(BlockId::Torch), 2),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::Block(BlockId::Glowstone),
        output_count: 2,
    },
    CraftRecipe {
        id: 47,
        name_zh: RECIPE_GLASS_ZH,
        category: RecipeCategory::Blocks,
        requires_table: true,
        inputs: [
            (HotbarItem::Block(BlockId::Sand), 2),
            (HotbarItem::Coal, 1),
            EMPTY_INPUT,
        ],
        input_count: 2,
        output_item: HotbarItem::Block(BlockId::Glass),
        output_count: 2,
    },
];
