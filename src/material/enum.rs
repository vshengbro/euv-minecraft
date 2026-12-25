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
    /// Soft powdery alpine snow.
    Snow = 4,
    /// Fractured indestructible bedrock.
    Bedrock = 5,
    /// Natural weathered limestone rock.
    Stone = 6,
    /// Hand-laid matte cobblestone masonry.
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
    /// Backlit natural sunlit oak foliage.
    OakLeaves = 15,
    /// Dark reddish-brown cherry tree bark.
    CherryBark = 16,
    /// Soft warm cherry wood planks.
    CherryPlanks = 17,
    /// Backlit rose-pink and blush cherry blossom canopy.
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
    /// Crystal-clear reflective lake and ocean water.
    Water = 25,
    /// Sky-reflecting architectural glass.
    Glass = 26,
    /// Translucent frosted glacial ice.
    Ice = 27,
    /// Explosive red TNT casing.
    Tnt = 28,
    /// Dark carbon-veined coal ore.
    CoalOre = 29,
    /// Warm ochre metallic iron ore.
    IronOre = 30,
    /// Glowing crimson redstone crystal ore.
    RedstoneOre = 31,
    /// Deep cobalt lapis lazuli ore.
    LapisOre = 32,
    /// Pale silver-white birch bark with dark horizontal lenticels.
    BirchBark = 33,
    /// Light creamy birch timber planks.
    BirchPlanks = 34,
    /// Bright backlit spring birch foliage.
    BirchLeaves = 35,
    /// Deep chocolate conifer spruce bark.
    SpruceBark = 36,
    /// Warm dark spruce timber planks.
    SprucePlanks = 37,
    /// Deep pine evergreen spruce needles.
    SpruceLeaves = 38,
    /// Loose multi-tone river pebble gravel.
    Gravel = 39,
    /// Stratified warm desert sandstone.
    Sandstone = 40,
    /// Smooth cool river-bed clay.
    Clay = 41,
    /// Warm glowing flame-tipped wooden torch.
    Torch = 42,
    /// Carved 3x3 crafting table top grid surface.
    CraftingTop = 43,
    /// Wooden crafting table side with hanging tools.
    CraftingSide = 44,
    /// Stone furnace front face with dark hearth opening.
    FurnaceFront = 45,
    /// Active stone furnace front glowing with orange embers.
    FurnaceLitFront = 46,
    /// Dressed stone furnace side and top masonry.
    FurnaceSide = 47,
    /// Oak storage chest front with iron latch clasp.
    ChestFront = 48,
    /// Banded oak storage chest side and lid.
    ChestSide = 49,
    /// Crimson wool blanket and white linen pillow bed top.
    BedTop = 50,
    /// Oak bedframe side trim.
    BedSide = 51,
    /// Wild meadow grass tuft cutout.
    TallGrass = 52,
    /// Wild scarlet poppy flower cutout.
    Poppy = 53,
    /// Wild golden dandelion flower cutout.
    Dandelion = 54,
}
