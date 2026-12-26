/// Active crafting grid dimensions available to the player.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum CraftingKind {
    /// Player inventory built-in 2x2 crafting grid (indices `0, 1, 3, 4`).
    Player2x2,
    /// Full 3x3 crafting table grid (indices `0..9`).
    Table3x3,
}

/// Functional smelting furnace variant determining speed and valid recipes.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum FurnaceKind {
    /// Standard universal cobblestone furnace (`1.0x` speed).
    #[default]
    Standard = 0,
    /// High-temperature ore smelting blast furnace (`2.0x` speed for ores and minerals).
    BlastFurnace = 1,
    /// Culinary food smoker (`2.0x` speed for raw meats and foods).
    Smoker = 2,
}

/// Arcane enchantment type infusable onto weapons, tools, bows, and armor.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(u8)]
pub enum EnchantmentKind {
    /// Increases melee sword and axe damage (`+1.25` per level).
    Sharpness = 1,
    /// Accelerates tool block mining speed (`+28%` per level).
    Efficiency = 2,
    /// Reduces tool and armor durability wear probability.
    Unbreaking = 3,
    /// Increases bonus mineral drops when harvesting ores.
    Fortune = 4,
    /// Reduces all incoming damage across equipped armor.
    Protection = 5,
    /// Drastically reduces high-altitude fall damage on boots.
    FeatherFalling = 6,
    /// Ignites struck mobs with burning damage over time.
    FireAspect = 7,
    /// Boosts ranged bow and crossbow projectile damage.
    Power = 8,
    /// Increases rare mob loot quantities upon defeat.
    Looting = 9,
    /// Repairs equipped gear durability using collected XP orbs.
    Mending = 10,
}

/// Timed status effect applied by potions, golden apples, beacons, or hostile mobs.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(u8)]
pub enum PotionEffectKind {
    /// Boosts horizontal sprinting and walking velocity.
    Swiftness = 1,
    /// Amplifies melee attack damage output.
    Strength = 2,
    /// Grants full immunity to fire, lava, and magma damage.
    FireResistance = 3,
    /// Illuminates dark caverns and night terrain.
    NightVision = 4,
    /// Continuously restores player health over time.
    Regeneration = 5,
    /// Gently slows descent and completely negates fall damage.
    SlowFalling = 6,
    /// Prevents underwater oxygen depletion.
    WaterBreathing = 7,
    /// Reduces mob aggro detection radius drastically.
    Invisibility = 8,
    /// Deals non-lethal toxic damage over time (from Cave Spiders or Witches).
    Poison = 9,
    /// Deals dark draining damage over time (from Wither Skeletons or Wither Boss).
    Wither = 10,
    /// Lifts the player gently upward (from End City Shulker bullets).
    Levitation = 11,
    /// Grants bonus damage resistance from Beacons or Enchanted Golden Apples.
    Resistance = 12,
}

/// Logical address of any interactive slot across inventory, armor, crafting, furnace, chest, and workstation UIs.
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
    /// Storage chest, Ender Chest, or Shulker Box slot (`0..27`).
    ChestSlot(usize),
    /// Brewing Stand reagent input slot (Nether Wart, Blaze Powder, etc.).
    BrewReagent,
    /// Brewing Stand Blaze Powder fuel slot.
    BrewFuel,
    /// Brewing Stand potion bottle slot (`0..3`).
    BrewBottle(usize),
    /// Enchanting Table target tool or armor slot.
    EnchantTarget,
    /// Enchanting Table Lapis Lazuli catalyst slot.
    EnchantLapis,
    /// Anvil primary left equipment slot.
    AnvilLeft,
    /// Anvil secondary right material or Enchanted Book slot.
    AnvilRight,
    /// Anvil computed combined output slot.
    AnvilOutput,
    /// Smithing Table base equipment slot (Diamond or Zanite gear).
    SmithBase,
    /// Smithing Table upgrade ingot slot (Netherite or Gravitite Ingot).
    SmithUpgrade,
    /// Smithing Table forged output slot.
    SmithOutput,
    /// Stonecutter raw masonry input block slot.
    StonecutterInput,
}

/// Functional grouping of crafting recipes in the recipe book UI.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RecipeCategory {
    /// Core survival materials, planks, sticks, torches, and food.
    Basics,
    /// Mining, chopping, digging, and utility tools across all tiers.
    Tools,
    /// Melee swords, ranged bows, crossbows, tridents, shields, and arrows.
    Combat,
    /// Leather, iron, gold, diamond, Netherite, Zanite, and Gravitite armor sets.
    Armor,
    /// Architectural, decorative, lighting, redstone, and explosive blocks.
    Blocks,
    /// Interactive crafting, smelting, enchanting, brewing, anvil, and smithing stations.
    Stations,
    /// Alchemy reagents, bottles, potions, and golden consumables.
    Brewing,
    /// Nether, Heaven Aether, and End portal keys, relics, and dimension masonry.
    Dimensions,
}
