/// Material sound category for procedural audio synthesis.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SoundMaterial {
    /// Soft organic foliage, soil, or snow.
    Grass,
    /// Hard mineral rock, brick, or obsidian.
    Stone,
    /// Timber logs and wooden planks.
    Wood,
    /// Granular sand and beach shore.
    Sand,
    /// Crystalline glass, ice, or glowstone.
    Glass,
    /// Liquid water or lava splash.
    Water,
    /// Resonant amethyst crystal chime.
    Amethyst,
    /// Metallic copper or lantern resonance.
    Metal,
}

/// Axis-aligned faces of a unit voxel cube used for material texture lookup.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BlockFace {
    /// Positive Y top face.
    Top,
    /// Negative Y bottom face.
    Bottom,
    /// Negative Z side face.
    North,
}

/// Identifier for every voxel block type in the world.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum BlockId {
    /// Empty air voxel.
    #[default]
    Air = 0,
    /// Lush grass-topped soil.
    Grass = 1,
    /// Earthy dirt soil.
    Dirt = 2,
    /// Natural grey stone.
    Stone = 3,
    /// Wet coastal cobblestone.
    Cobblestone = 4,
    /// Oak tree trunk log.
    OakLog = 5,
    /// Vibrant emerald oak foliage.
    OakLeaves = 6,
    /// Warm oak timber planks.
    OakPlanks = 7,
    /// Fine sunlit shore sand.
    Sand = 8,
    /// Mirror-clear reflective water.
    Water = 9,
    /// Indestructible bedrock floor.
    Bedrock = 10,
    /// Fired clay brick masonry.
    Brick = 11,
    /// Sky-reflecting architectural glass.
    Glass = 12,
    /// Gold-veined stone ore.
    GoldOre = 13,
    /// Diamond-veined stone ore.
    DiamondOre = 14,
    /// Warm glowing stone block.
    Glowstone = 15,
    /// Crisp white architectural plaster and snow.
    Snow = 16,
    /// Dark cherry blossom bark log.
    CherryLog = 17,
    /// Lush rose-pink cherry blossom canopy.
    CherryLeaves = 18,
    /// Soft blush cherry wood planks.
    CherryPlanks = 19,
    /// Deep dark slate roof stone.
    Deepslate = 20,
    /// Carved East Asian grey stone bricks.
    TuffBricks = 21,
    /// Brushed copper architectural block.
    CopperBlock = 22,
    /// Translucent violet amethyst crystal.
    Amethyst = 23,
    /// Warm glowing lakeside stone lantern.
    Lantern = 24,
    /// Molten glowing lava fluid.
    Lava = 25,
    /// Frosted translucent ice block.
    Ice = 26,
    /// Dark volcanic obsidian glass.
    Obsidian = 27,
    /// Ignitable explosive TNT block.
    Tnt = 28,
}

/// Item held in a hotbar slot such as tools, weapons, food, buckets, Wind Charge, or blocks.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum HotbarItem {
    /// High-damage diamond melee sword.
    DiamondSword,
    /// High-speed diamond mining pickaxe.
    DiamondPickaxe,
    /// Wood-chopping diamond axe.
    DiamondAxe,
    /// Earth-digging diamond shovel.
    DiamondShovel,
    /// Ranged wooden bow firing ballistic arrows.
    Bow,
    /// Edible crisp apple restoring hunger and health.
    Apple,
    /// Hearty cooked steak restoring substantial hunger and health.
    CookedSteak,
    /// Empty iron bucket capable of scooping water or lava.
    EmptyBucket,
    /// Iron bucket filled with flowing water.
    WaterBucket,
    /// Iron bucket filled with molten lava.
    LavaBucket,
    /// Pneumatic 1.21 Wind Charge projectile.
    WindCharge,
    /// Placeable voxel block.
    Block(BlockId),
}
