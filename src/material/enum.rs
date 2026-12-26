/// Dedicated PBR material identifier for every distinct block surface across all four dimensions.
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
    /// Glowing swirling violet Nether portal energy sheet.
    NetherPortal = 55,
    /// Shimmering celestial cyan-gold Heaven portal sheet.
    HeavenPortal = 56,
    /// Cosmic starfield dark-indigo End portal surface.
    EndPortal = 57,
    /// Cracked crimson volcanic Netherrack stone.
    Netherrack = 58,
    /// Haunted dark brown pitted Soul Sand.
    SoulSand = 59,
    /// Compact volcanic dark Soul Soil.
    SoulSoil = 60,
    /// Ribbed volcanic charcoal Basalt columns.
    Basalt = 61,
    /// Deep matte obsidian-grey Nether Blackstone.
    Blackstone = 62,
    /// Dark maroon fired Nether Brick masonry.
    NetherBricks = 63,
    /// Incandescent fissured volcanic Magma Block.
    MagmaBlock = 64,
    /// White crystalline quartz embedded in Netherrack.
    NetherQuartzOre = 65,
    /// Shimmering gold flecks embedded in Netherrack.
    NetherGoldOre = 66,
    /// Spiral-banded bronze-obsidian Ancient Debris.
    AncientDebris = 67,
    /// Vivid crimson fungal Nylium turf.
    CrimsonNylium = 68,
    /// Striated scarlet giant Nether fungus stem.
    CrimsonStem = 69,
    /// Dense crimson bulbous Nether Wart canopy.
    NetherWartBlock = 70,
    /// Luminous cyan-teal Warped Nylium turf.
    WarpedNylium = 71,
    /// Striated glowing cyan Warped fungus stem.
    WarpedStem = 72,
    /// Dense teal Warped Wart canopy.
    WarpedWartBlock = 73,
    /// Radiant turquoise-mint Aether grass top face.
    AetherGrassTop = 74,
    /// Turquoise Aether grass over celestial soil side face.
    AetherGrassSide = 75,
    /// Soft sky-grey Aether island dirt.
    AetherDirt = 76,
    /// Pale pearlescent Aether Holystone rock.
    Holystone = 77,
    /// Dressed luminous Aether Holystone masonry bricks.
    HolystoneBricks = 78,
    /// Gilded furrowed Golden Oak bark.
    GoldenOakBark = 79,
    /// Warm amber-gold Golden Oak timber planks.
    GoldenOakPlanks = 80,
    /// Shimmering sunlit Golden Oak foliage.
    GoldenOakLeaves = 81,
    /// Pale ivory Aether Skyroot bark.
    SkyrootBark = 82,
    /// Soft seafoam Aether Skyroot foliage.
    SkyrootLeaves = 83,
    /// Translucent bouncy sky-blue Aercloud mist.
    BlueAercloud = 84,
    /// Translucent luminous golden Aercloud cushion.
    GoldAercloud = 85,
    /// Glowing amber Ambrosium veins in Holystone.
    AmbrosiumOre = 86,
    /// Faceted violet Zanite veins in Holystone.
    ZaniteOre = 87,
    /// Rose-gold anti-gravity Gravitite veins in Holystone.
    GravititeOre = 88,
    /// Polished white-gold veined Aether sanctuary marble.
    AetherMarble = 89,
    /// Blazing golden carved celestial Sunstone.
    Sunstone = 90,
    /// Pale creamy porous End Stone rock.
    EndStone = 91,
    /// Carved pale End Stone Brick masonry.
    EndStoneBricks = 92,
    /// Sculpted lavender End City Purpur masonry.
    PurpurBlock = 93,
    /// Segmented dark-purple Chorus Plant stalk.
    ChorusPlant = 94,
    /// Glowing ivory-violet Chorus Flower blossom.
    ChorusFlower = 95,
    /// Radiant alabaster-violet End Rod light shaft.
    EndRod = 96,
    /// Teal-jade Stronghold End Portal Frame stone.
    EndPortalFrame = 97,
    /// Socketed glowing green-eyed End Portal Frame.
    EndPortalFrameLit = 98,
    /// Luminous magenta-white pulsing End Crystal prism.
    EndCrystal = 99,
    /// Matte obsidian-violet mottled Ender Dragon Egg.
    DragonEgg = 100,
    /// Bioluminescent cyan-speckled Deep Dark Sculk.
    Sculk = 101,
    /// Vibrant emerald Lush Cave Moss carpet block.
    MossBlock = 102,
    /// Oak cabinet stocked with colorful arcane Bookshelf spines.
    Bookshelf = 103,
    /// Obsidian table draped in crimson velvet and open Enchanting tome.
    EnchantingTable = 104,
    /// Alchemical brass Brewing Stand tripod with flasks.
    BrewingStand = 105,
    /// Forged dark-iron blacksmith Anvil.
    Anvil = 106,
    /// Iron-plated dark timber Smithing Table workbench.
    SmithingTable = 107,
    /// Stone masonry bench with spinning sawblade Stonecutter.
    Stonecutter = 108,
    /// Armored industrial Blast Furnace hearth.
    BlastFurnace = 109,
    /// Timber-framed culinary Smoker oven.
    Smoker = 110,
    /// Crystalline glass-encased blazing Nether Star Beacon.
    Beacon = 111,
    /// Obsidian-emerald dimensional Ender Chest.
    EnderChest = 112,
    /// Sculpted purple End City Shulker Box shell.
    ShulkerBox = 113,
    /// Eerie cyan-flamed Soul Torch post.
    SoulTorch = 114,
    /// Glowing charred log outdoor Campfire.
    Campfire = 115,
    /// Brilliant glowing crimson Redstone Block.
    RedstoneBlock = 116,
    /// Timber-iron mechanical Piston housing.
    Piston = 117,
    /// Metallic minecart Rail track ties.
    Rail = 118,
    /// Sparkling green mountain Emerald Ore vein.
    EmeraldOre = 119,
}
