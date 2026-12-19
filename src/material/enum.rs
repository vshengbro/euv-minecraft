/// Dedicated PBR material identifier for every distinct block surface.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum MaterialId {
    /// Lush sunlit grass top face.
    GrassTop = 0,
    /// Layered grass-over-soil side face.
    GrassSide = 1,
    /// Rich earthy dirt soil.
    Dirt = 2,
    /// Warm rippled shore sand.
    Sand = 3,
    /// Sunlit warm white architectural stone and snow.
    Snow = 4,
    /// Fractured indestructible bedrock.
    Bedrock = 5,
    /// Natural weathered limestone rock.
    Stone = 6,
    /// Wet dark coastal shoreline rock and cobble.
    Cobblestone = 7,
    /// Traditional dark charcoal slate roof tile.
    Deepslate = 8,
    /// Gold-veined metallic ore.
    GoldOre = 9,
    /// Crystalline diamond-veined ore.
    DiamondOre = 10,
    /// Glossy dark volcanic obsidian.
    Obsidian = 11,
    /// Faceted violet amethyst crystal.
    Amethyst = 12,
    /// Deeply furrowed oak bark.
    OakBark = 13,
    /// Warm grained oak timber planks.
    OakPlanks = 14,
    /// Vibrant emerald sunlit oak foliage.
    OakLeaves = 15,
    /// Dark reddish-brown cherry tree bark.
    CherryBark = 16,
    /// Soft warm cherry wood planks.
    CherryPlanks = 17,
    /// Lush rose-pink and blush cherry blossom canopy.
    CherryLeaves = 18,
    /// Fired terracotta masonry brick.
    Brick = 19,
    /// Carved East Asian grey stone masonry.
    TuffBricks = 20,
    /// Brushed oxidized architectural copper.
    Copper = 21,
    /// Warm golden glowing lakeside stone lantern.
    Lantern = 22,
    /// Radiant golden-amber glowstone.
    Glowstone = 23,
    /// Incandescent molten magma lava.
    Lava = 24,
    /// Mirror-clear reflective lake and ocean water.
    Water = 25,
    /// Sky-reflecting glossy architectural glass.
    Glass = 26,
    /// Translucent frosted ice.
    Ice = 27,
    /// Explosive red TNT casing.
    Tnt = 28,
}
