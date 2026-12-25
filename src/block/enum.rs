/// Material sound category for procedural audio synthesis.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SoundMaterial {
    /// Soft organic foliage, soil, or snow.
    Grass,
    /// Hard mineral rock, brick, or obsidian.
    Stone,
    /// Timber logs and wooden planks.
    Wood,
    /// Granular sand, gravel, or clay.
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

/// Tool harvest material tier ordered from weakest to strongest.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(u8)]
pub enum ToolTier {
    /// Bare hand with no tool equipped.
    #[default]
    Hand = 0,
    /// Wooden tool tier.
    Wood = 1,
    /// Cobblestone tool tier.
    Stone = 2,
    /// Iron tool tier.
    Iron = 3,
    /// Gold tool tier.
    Gold = 4,
    /// Diamond tool tier.
    Diamond = 5,
}

/// Functional category of an equipped tool or weapon.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum ToolKind {
    /// Non-tool item or block.
    #[default]
    None = 0,
    /// Melee blade optimized for combat and leaves.
    Sword = 1,
    /// Mining tool optimized for stone, ores, and masonry.
    Pickaxe = 2,
    /// Chopping tool optimized for timber logs and planks.
    Axe = 3,
    /// Digging tool optimized for dirt, sand, gravel, snow, and clay.
    Shovel = 4,
    /// Ranged bow weapon.
    Bow = 5,
}

/// Wearable armor equipment slot on the player character.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum ArmorSlot {
    /// Head armor slot.
    Helmet = 0,
    /// Torso armor slot.
    Chestplate = 1,
    /// Leg armor slot.
    Leggings = 2,
    /// Foot armor slot.
    Boots = 3,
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
    /// Weathered cobblestone.
    Cobblestone = 4,
    /// Oak tree trunk log.
    OakLog = 5,
    /// Sunlit emerald oak foliage.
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
    /// Powdery alpine snow block.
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
    /// Carbon-rich coal ore embedded in stone.
    CoalOre = 29,
    /// Metallic iron ore vein embedded in stone.
    IronOre = 30,
    /// Energetic redstone ore embedded in deep stone.
    RedstoneOre = 31,
    /// Deep azure lapis lazuli ore vein.
    LapisOre = 32,
    /// Pale white-bark birch trunk log.
    BirchLog = 33,
    /// Bright spring birch foliage.
    BirchLeaves = 34,
    /// Pale creamy birch wood planks.
    BirchPlanks = 35,
    /// Dark conifer spruce trunk log.
    SpruceLog = 36,
    /// Deep evergreen taiga spruce foliage.
    SpruceLeaves = 37,
    /// Rich chocolate spruce timber planks.
    SprucePlanks = 38,
    /// Gravity-affected loose pebble gravel.
    Gravel = 39,
    /// Layered warm desert sandstone.
    Sandstone = 40,
    /// Smooth riverbed grey clay block.
    Clay = 41,
    /// Warm flickering wooden wall/floor torch.
    Torch = 42,
    /// Interactive 3x3 wooden crafting table.
    CraftingTable = 43,
    /// Interactive cobblestone smelting furnace (unlit).
    Furnace = 44,
    /// Active glowing smelting furnace emitting warm light.
    LitFurnace = 45,
    /// Interactive 27-slot oak storage chest.
    Chest = 46,
    /// Interactive bed setting respawn point and skipping night.
    Bed = 47,
    /// Non-solid decorative meadow tall grass tuft.
    TallGrass = 48,
    /// Non-solid scarlet wild poppy flower.
    Poppy = 49,
    /// Non-solid golden wild dandelion flower.
    Dandelion = 50,
}

/// Item held in an inventory, hotbar, chest, or furnace slot.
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
    /// Basic wooden melee sword.
    WoodSword,
    /// Basic wooden mining pickaxe.
    WoodPickaxe,
    /// Basic wooden axe.
    WoodAxe,
    /// Basic wooden shovel.
    WoodShovel,
    /// Durable stone melee sword.
    StoneSword,
    /// Stone pickaxe capable of mining iron ore.
    StonePickaxe,
    /// Stone wood-chopping axe.
    StoneAxe,
    /// Stone digging shovel.
    StoneShovel,
    /// Forged iron melee sword.
    IronSword,
    /// Iron pickaxe capable of mining gold, diamond, and redstone.
    IronPickaxe,
    /// Forged iron wood-chopping axe.
    IronAxe,
    /// Forged iron digging shovel.
    IronShovel,
    /// Fletched projectile arrow ammunition.
    Arrow,
    /// Protective leather helmet.
    LeatherHelmet,
    /// Protective leather tunic.
    LeatherChestplate,
    /// Protective leather trousers.
    LeatherLeggings,
    /// Protective leather boots.
    LeatherBoots,
    /// Forged iron helmet.
    IronHelmet,
    /// Forged iron chestplate.
    IronChestplate,
    /// Forged iron leggings.
    IronLeggings,
    /// Forged iron boots.
    IronBoots,
    /// Crystalline diamond helmet.
    DiamondHelmet,
    /// Crystalline diamond chestplate.
    DiamondChestplate,
    /// Crystalline diamond leggings.
    DiamondLeggings,
    /// Crystalline diamond boots.
    DiamondBoots,
    /// Crafted wooden handle stick.
    Stick,
    /// Combustible coal fuel lump.
    Coal,
    /// Unsmelted raw iron ore chunk.
    RawIron,
    /// Smelted iron metal ingot.
    IronIngot,
    /// Smelted gold metal ingot.
    GoldIngot,
    /// Cut sparkling diamond gem.
    Diamond,
    /// Conductive crimson redstone dust.
    Redstone,
    /// Royal blue lapis lazuli gem.
    LapisLazuli,
    /// Chipped sharp flint shard.
    Flint,
    /// Spun spider silk string.
    StringItem,
    /// Explosive creeper gunpowder.
    Gunpowder,
    /// Bleached skeleton bone.
    Bone,
    /// Tanned cowhide leather.
    Leather,
    /// Soft sheared sheep wool block-fiber.
    Wool,
    /// Baked golden wheat bread loaf.
    Bread,
    /// Uncooked raw beef cut ready for smelting.
    RawBeef,
    /// Roasted porkchop restoring substantial hunger.
    CookedPorkchop,
}
