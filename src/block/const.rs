use super::*;

/// Total number of distinct block variants including `Air`.
pub const BLOCK_COUNT: usize = 29;

/// Three switchable hotbar pages covering tools, combat, food, buckets, and 1.21+ blocks.
pub(crate) const HOTBAR_PAGES: [[HotbarItem; 9]; 3] = [
    [
        HotbarItem::DiamondSword,
        HotbarItem::DiamondPickaxe,
        HotbarItem::DiamondAxe,
        HotbarItem::Bow,
        HotbarItem::CookedSteak,
        HotbarItem::WaterBucket,
        HotbarItem::Block(BlockId::OakPlanks),
        HotbarItem::Block(BlockId::Glass),
        HotbarItem::Block(BlockId::Lantern),
    ],
    [
        HotbarItem::DiamondShovel,
        HotbarItem::WindCharge,
        HotbarItem::Apple,
        HotbarItem::EmptyBucket,
        HotbarItem::Block(BlockId::Grass),
        HotbarItem::Block(BlockId::Stone),
        HotbarItem::Block(BlockId::Cobblestone),
        HotbarItem::Block(BlockId::CherryPlanks),
        HotbarItem::Block(BlockId::TuffBricks),
    ],
    [
        HotbarItem::DiamondPickaxe,
        HotbarItem::LavaBucket,
        HotbarItem::Block(BlockId::OakLog),
        HotbarItem::Block(BlockId::CherryLog),
        HotbarItem::Block(BlockId::CopperBlock),
        HotbarItem::Block(BlockId::Amethyst),
        HotbarItem::Block(BlockId::Glowstone),
        HotbarItem::Block(BlockId::Obsidian),
        HotbarItem::Block(BlockId::Tnt),
    ],
];

/// Localized names of the three hotbar pages.
pub(crate) const HOTBAR_PAGE_NAMES: [&str; 3] = ["工具/生存", "采集/建筑", "原木/光追"];

pub(crate) const NAME_SWORD: &str = "钻石剑";
pub(crate) const NAME_PICKAXE: &str = "钻石镐";
pub(crate) const NAME_AXE: &str = "钻石斧";
pub(crate) const NAME_SHOVEL: &str = "钻石铲";
pub(crate) const NAME_BOW: &str = "长弓";
pub(crate) const NAME_APPLE: &str = "红苹果";
pub(crate) const NAME_STEAK: &str = "烤牛排";
pub(crate) const NAME_EMPTY_BUCKET: &str = "空铁桶";
pub(crate) const NAME_WATER_BUCKET: &str = "水桶";
pub(crate) const NAME_LAVA_BUCKET: &str = "岩浆桶";
pub(crate) const NAME_WIND_CHARGE: &str = "风弹 (1.21)";
pub(crate) const NAME_AIR: &str = "空气";
pub(crate) const NAME_GRASS: &str = "草方块";
pub(crate) const NAME_DIRT: &str = "泥土";
pub(crate) const NAME_STONE: &str = "石头";
pub(crate) const NAME_COBBLESTONE: &str = "圆石";
pub(crate) const NAME_OAK_LOG: &str = "橡木原木";
pub(crate) const NAME_OAK_LEAVES: &str = "橡树树叶";
pub(crate) const NAME_OAK_PLANKS: &str = "橡木木板";
pub(crate) const NAME_SAND: &str = "沙子";
pub(crate) const NAME_WATER: &str = "水";
pub(crate) const NAME_BEDROCK: &str = "基岩";
pub(crate) const NAME_BRICK: &str = "红砖块";
pub(crate) const NAME_GLASS: &str = "玻璃";
pub(crate) const NAME_GOLD_ORE: &str = "金矿石";
pub(crate) const NAME_DIAMOND_ORE: &str = "钻石矿石";
pub(crate) const NAME_GLOWSTONE: &str = "萤石";
pub(crate) const NAME_SNOW: &str = "雪块";
pub(crate) const NAME_CHERRY_LOG: &str = "樱花原木";
pub(crate) const NAME_CHERRY_LEAVES: &str = "樱花树叶";
pub(crate) const NAME_CHERRY_PLANKS: &str = "樱花木板";
pub(crate) const NAME_DEEPSLATE: &str = "深板岩";
pub(crate) const NAME_TUFF_BRICKS: &str = "凝灰岩砖";
pub(crate) const NAME_COPPER_BLOCK: &str = "铜块";
pub(crate) const NAME_AMETHYST: &str = "紫水晶块";
pub(crate) const NAME_LANTERN: &str = "灯笼";
pub(crate) const NAME_LAVA: &str = "岩浆";
pub(crate) const NAME_ICE: &str = "冰块";
pub(crate) const NAME_OBSIDIAN: &str = "黑曜石";
pub(crate) const NAME_TNT: &str = "TNT";
