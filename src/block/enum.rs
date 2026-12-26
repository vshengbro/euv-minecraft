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
    /// Ancient Netherite tool tier.
    Netherite = 6,
    /// Aether Zanite crystalline tool tier.
    Zanite = 7,
    /// Celestial Aether Gravitite tool tier.
    Gravitite = 8,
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
    /// High-velocity ranged crossbow.
    Crossbow = 6,
    /// Thrown and melee aquatic trident.
    Trident = 7,
    /// Fire ignition tool for portals and TNT.
    FlintAndSteel = 8,
    /// Defensive blocking shield.
    Shield = 9,
    /// Drinkable or throwable brewed potion.
    Potion = 10,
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

/// Identifier for every voxel block type across Overworld, Nether, Heaven, and The End.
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
    /// Swirling purple Nether dimension portal vortex.
    NetherPortal = 51,
    /// Shimmering cyan-gold Heaven Aether dimension portal vortex.
    HeavenPortal = 52,
    /// Starry cosmic End dimension portal gateway.
    EndPortal = 53,
    /// Fiery crimson volcanic Nether bedrock terrain.
    Netherrack = 54,
    /// Heavy dark haunted sand slowing movement.
    SoulSand = 55,
    /// Rich dark volcanic soil from Soul Sand Valleys.
    SoulSoil = 56,
    /// Columnar grey-black cooled volcanic basalt.
    Basalt = 57,
    /// Dark polished volcanic Nether blackstone.
    Blackstone = 58,
    /// Deep maroon fired Nether Fortress brick masonry.
    NetherBricks = 59,
    /// Glowing molten-cracked volcanic magma block.
    MagmaBlock = 60,
    /// Crystalline white quartz embedded in Netherrack.
    NetherQuartzOre = 61,
    /// Shimmering gold nuggets embedded in Netherrack.
    NetherGoldOre = 62,
    /// Ultra-rare blast-resistant Netherite progenitor ore.
    AncientDebris = 63,
    /// Crimson fungal moss-topped Netherrack.
    CrimsonNylium = 64,
    /// Deep scarlet ridged giant Nether fungus stem.
    CrimsonStem = 65,
    /// Dense crimson fungal canopy block.
    NetherWartBlock = 66,
    /// Cyan-teal warped fungal moss-topped Netherrack.
    WarpedNylium = 67,
    /// Bioluminescent teal giant warped fungus stem.
    WarpedStem = 68,
    /// Dense teal warped fungal canopy block.
    WarpedWartBlock = 69,
    /// Celestial turquoise-mint Aether island grass.
    AetherGrass = 70,
    /// Soft sky-tinted Aether soil beneath celestial grass.
    AetherDirt = 71,
    /// Pale pearlescent Aether island bedrock stone.
    Holystone = 72,
    /// Carved radiant Aether sanctuary brick masonry.
    HolystoneBricks = 73,
    /// Luminous golden bark Aether timber log.
    GoldenOakLog = 74,
    /// Shimmering amber-gold Aether canopy foliage.
    GoldenOakLeaves = 75,
    /// Warm gilded Aether sanctuary timber planks.
    GoldenOakPlanks = 76,
    /// Pale ivory Aether skyroot timber log.
    SkyrootLog = 77,
    /// Soft seafoam skyroot canopy leaves.
    SkyrootLeaves = 78,
    /// Bouncy sky-blue Aercloud launching players upward safely.
    BlueAercloud = 79,
    /// Soft golden Aercloud cushioning falls to zero damage.
    GoldAercloud = 80,
    /// Glowing golden Ambrosium crystal embedded in Holystone.
    AmbrosiumOre = 81,
    /// Violet-magenta Zanite crystal embedded in Holystone.
    ZaniteOre = 82,
    /// Rare anti-gravity rose-gold Gravitite ore vein.
    GravititeOre = 83,
    /// Polished white-gold celestial temple marble.
    AetherMarble = 84,
    /// Blazing golden Sun Temple sanctuary keystone.
    Sunstone = 85,
    /// Pale porous End dimension island stone.
    EndStone = 86,
    /// Carved pale End City fortress masonry bricks.
    EndStoneBricks = 87,
    /// Vibrant lavender End City purpur masonry block.
    PurpurBlock = 88,
    /// Tall purple segmented Chorus plant stalk.
    ChorusPlant = 89,
    /// Glowing ivory-violet Chorus blossom bud.
    ChorusFlower = 90,
    /// Radiant slender End City lighting rod.
    EndRod = 91,
    /// Ancient Stronghold End Portal socket frame awaiting an Eye of Ender.
    EndPortalFrame = 92,
    /// Activated End Portal frame socketed with an Eye of Ender.
    EndPortalFrameLit = 93,
    /// Destructible floating healing End Crystal atop Obsidian Pillars.
    EndCrystal = 94,
    /// Legendary obsidian-violet Ender Dragon Egg trophy.
    DragonEgg = 95,
    /// Bioluminescent Deep Dark veined sculk block.
    Sculk = 96,
    /// Lush subterranean emerald cave moss carpet block.
    MossBlock = 97,
    /// Arcane library bookshelf boosting nearby Enchanting Tables.
    Bookshelf = 98,
    /// Interactive arcane Enchanting Table.
    EnchantingTable = 99,
    /// Interactive alchemy Brewing Stand.
    BrewingStand = 100,
    /// Interactive iron Anvil for repairing and combining gear.
    Anvil = 101,
    /// Interactive Smithing Table for Netherite and Gravitite upgrades.
    SmithingTable = 102,
    /// Interactive Stonecutter for precision stone masonry.
    Stonecutter = 103,
    /// High-speed ore smelting Blast Furnace.
    BlastFurnace = 104,
    /// High-speed culinary food Smoker.
    Smoker = 105,
    /// Radiant Nether Star sky-beam Beacon.
    Beacon = 106,
    /// Dimensional Ender Chest storage container.
    EnderChest = 107,
    /// Portable End City Shulker Box storage container.
    ShulkerBox = 108,
    /// Eerie cyan-flamed Soul Torch.
    SoulTorch = 109,
    /// Warm glowing outdoor wood Campfire.
    Campfire = 110,
    /// Compressed glowing crimson Redstone Block.
    RedstoneBlock = 111,
    /// Mechanical redstone Piston block.
    Piston = 112,
    /// Non-solid metallic minecart Rail track.
    Rail = 113,
    /// Brilliant green mountain Emerald Ore vein.
    EmeraldOre = 114,
}

/// Item held in an inventory, hotbar, chest, furnace, brewing stand, or trading slot.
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
    /// Fast gold melee sword.
    GoldSword,
    /// Fast gold mining pickaxe.
    GoldPickaxe,
    /// Fast gold wood axe.
    GoldAxe,
    /// Fast gold shovel.
    GoldShovel,
    /// Gleaming gold helmet.
    GoldHelmet,
    /// Gleaming gold chestplate.
    GoldChestplate,
    /// Gleaming gold leggings.
    GoldLeggings,
    /// Gleaming gold boots.
    GoldBoots,
    /// Fireproof ancient Netherite melee sword.
    NetheriteSword,
    /// Ultra-durable Netherite mining pickaxe.
    NetheritePickaxe,
    /// Heavy Netherite battle axe.
    NetheriteAxe,
    /// Ultra-fast Netherite digging shovel.
    NetheriteShovel,
    /// Blast-resistant Netherite helmet.
    NetheriteHelmet,
    /// Blast-resistant Netherite chestplate.
    NetheriteChestplate,
    /// Blast-resistant Netherite leggings.
    NetheriteLeggings,
    /// Blast-resistant Netherite boots.
    NetheriteBoots,
    /// Aether crystalline Zanite sword.
    ZaniteSword,
    /// Aether crystalline Zanite pickaxe.
    ZanitePickaxe,
    /// Aether crystalline Zanite axe.
    ZaniteAxe,
    /// Aether crystalline Zanite shovel.
    ZaniteShovel,
    /// Aether crystalline Zanite helmet.
    ZaniteHelmet,
    /// Aether crystalline Zanite chestplate.
    ZaniteChestplate,
    /// Aether crystalline Zanite leggings.
    ZaniteLeggings,
    /// Aether crystalline Zanite boots.
    ZaniteBoots,
    /// Celestial anti-gravity Gravitite sword.
    GravititeSword,
    /// Celestial anti-gravity Gravitite pickaxe.
    GravititePickaxe,
    /// Celestial anti-gravity Gravitite axe.
    GravititeAxe,
    /// Celestial anti-gravity Gravitite shovel.
    GravititeShovel,
    /// Celestial Gravitite helmet.
    GravititeHelmet,
    /// Celestial Gravitite chestplate.
    GravititeChestplate,
    /// Celestial Gravitite leggings.
    GravititeLeggings,
    /// Celestial Gravitite boots.
    GravititeBoots,
    /// Heavy mechanical ranged crossbow.
    Crossbow,
    /// Legendary oceanic throwing Trident.
    Trident,
    /// Heavy oak and iron blocking Shield.
    Shield,
    /// Gliding End Ship winged Elytra.
    Elytra,
    /// Flint and Steel igniter lighting Nether Portals and TNT.
    FlintAndSteel,
    /// Mystical Eye of Ender locating and activating End Portals.
    EyeOfEnder,
    /// Teleporting Enderman Ender Pearl.
    EnderPearl,
    /// Incendiary Fire Charge projectile and portal igniter.
    FireCharge,
    /// Magnetic navigation Compass.
    Compass,
    /// Solar timekeeping Clock.
    Clock,
    /// Arcane Enchanted Book for Anvil gear infusion.
    EnchantedBook,
    /// Golden Totem of Undying saving the holder from fatal damage.
    TotemOfUndying,
    /// Villager trading Emerald gem.
    Emerald,
    /// Smelted wood Charcoal fuel.
    Charcoal,
    /// Crystalline white Nether Quartz.
    NetherQuartz,
    /// Fired individual Nether Brick.
    NetherBrickItem,
    /// Smelted Ancient Debris Netherite Scrap.
    NetheriteScrap,
    /// Alloyed gold and scrap Netherite Ingot.
    NetheriteIngot,
    /// Fiery Blaze Rod drop from Nether Blazes.
    BlazeRod,
    /// Ground Blaze Powder for brewing fuel and Eyes of Ender.
    BlazePowder,
    /// Translucent Ghast Tear brewing reagent.
    GhastTear,
    /// Fireproof Magma Cream brewing reagent.
    MagmaCream,
    /// Crimson Nether Wart base brewing reagent.
    NetherWart,
    /// Charred Wither Skeleton Skull trophy.
    WitherSkull,
    /// Radiant Nether Star dropped by the Wither Boss.
    NetherStar,
    /// Shimmering Glowstone Dust alchemy enhancer.
    GlowstoneDust,
    /// Sweet crystalline Sugar alchemy reagent.
    Sugar,
    /// Toxic Spider Eye alchemy reagent.
    SpiderEye,
    /// Corrupted Fermented Spider Eye alchemy inverter.
    FermentedSpiderEye,
    /// Bouncy translucent Slimeball drop.
    Slimeball,
    /// Nocturnal Phantom Membrane for Elytra repair and Slow Falling.
    PhantomMembrane,
    /// Oceanic Prismarine Shard drop.
    PrismarineShard,
    /// Golden Bee Honeycomb drop.
    Honeycomb,
    /// Light Chicken Feather for arrow fletching.
    Feather,
    /// Pressed craft Paper sheet.
    Paper,
    /// Leather-bound Book for Bookshelves and Enchanting.
    Book,
    /// Harvested golden Wheat grain.
    Wheat,
    /// Crisp orange Carrot vegetable.
    Carrot,
    /// Juicy ruby Melon Slice.
    MelonSlice,
    /// Hardened Shulker Shell drop from End City Shulkers.
    ShulkerShell,
    /// Teleporting End Chorus Fruit.
    ChorusFruit,
    /// Smelted Popped Chorus Fruit for Purpur masonry.
    PoppedChorusFruit,
    /// Bottled Ender Dragon Breath essence.
    DragonBreath,
    /// Luminous Aether Ambrosium Shard fuel and healing mineral.
    AmbrosiumShard,
    /// Violet Aether Zanite Gem.
    ZaniteGem,
    /// Refined celestial Gravitite Ingot.
    GravititeIngot,
    /// Blazing Sun Relic dropped by the Heaven Sun Spirit Boss.
    SunRelic,
    /// Uncooked raw porkchop cut.
    RawPorkchop,
    /// Uncooked raw chicken cut.
    RawChicken,
    /// Roasted golden cooked chicken.
    CookedChicken,
    /// Uncooked raw mutton cut.
    RawMutton,
    /// Roasted savory cooked mutton.
    CookedMutton,
    /// Fresh caught raw fish.
    RawFish,
    /// Grilled cooked fish fillet.
    CookedFish,
    /// Gilded Golden Apple granting absorption and regeneration.
    GoldenApple,
    /// Legendary Enchanted Golden Apple granting supreme buffs.
    EnchantedGoldenApple,
    /// Nourishing Golden Carrot for brewing Night Vision.
    GoldenCarrot,
    /// Sparkling Glistering Melon for brewing Instant Healing.
    GlisteringMelon,
    /// Frosted sweet celebratory Cake.
    Cake,
    /// Hearty woodland Mushroom Stew.
    MushroomStew,
    /// Empty alchemy Glass Bottle.
    GlassBottle,
    /// Fresh Water Bottle base for potion brewing.
    WaterBottle,
    /// Base Awkward Potion brewed with Nether Wart.
    AwkwardPotion,
    /// Instant Health restoration potion.
    PotionHealing,
    /// Movement speed boost Swiftness potion.
    PotionSwiftness,
    /// Melee attack boost Strength potion.
    PotionStrength,
    /// Lava and flame immunity Fire Resistance potion.
    PotionFireResistance,
    /// Dark cavern illumination Night Vision potion.
    PotionNightVision,
    /// Continuous health recovery Regeneration potion.
    PotionRegeneration,
    /// Feather-light descent Slow Falling potion.
    PotionSlowFalling,
    /// Underwater oxygen preservation Water Breathing potion.
    PotionWaterBreathing,
    /// Mob stealth cloak Invisibility potion.
    PotionInvisibility,
    /// Throwable offensive Splash Potion of Harming.
    SplashPotionHarming,
}
