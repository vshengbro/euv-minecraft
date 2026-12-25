use super::*;

/// Inherent implementation of [`ToolTier`].
impl ToolTier {
    /// Returns the mining speed multiplier granted by this tool tier on matching blocks.
    ///
    /// # Returns
    ///
    /// - `f32` - Speed multiplier (`1.0` for hand up to `8.0` for diamond).
    pub const fn speed_multiplier(self) -> f32 {
        match self {
            Self::Hand => 1.0,
            Self::Wood => 2.0,
            Self::Stone => 4.0,
            Self::Iron => 6.0,
            Self::Diamond => 8.0,
            Self::Gold => 10.0,
        }
    }
}

/// Inherent implementation of [`HotbarItem`].
impl HotbarItem {
    /// Returns the localized Chinese display name shown above the hotbar and in tooltips.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized display name of the item.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::DiamondSword => NAME_SWORD,
            Self::DiamondPickaxe => NAME_PICKAXE,
            Self::DiamondAxe => NAME_AXE,
            Self::DiamondShovel => NAME_SHOVEL,
            Self::WoodSword => NAME_WOOD_SWORD,
            Self::WoodPickaxe => NAME_WOOD_PICKAXE,
            Self::WoodAxe => NAME_WOOD_AXE,
            Self::WoodShovel => NAME_WOOD_SHOVEL,
            Self::StoneSword => NAME_STONE_SWORD,
            Self::StonePickaxe => NAME_STONE_PICKAXE,
            Self::StoneAxe => NAME_STONE_AXE,
            Self::StoneShovel => NAME_STONE_SHOVEL,
            Self::IronSword => NAME_IRON_SWORD,
            Self::IronPickaxe => NAME_IRON_PICKAXE,
            Self::IronAxe => NAME_IRON_AXE,
            Self::IronShovel => NAME_IRON_SHOVEL,
            Self::Bow => NAME_BOW,
            Self::Arrow => NAME_ARROW,
            Self::LeatherHelmet => NAME_LEATHER_HELMET,
            Self::LeatherChestplate => NAME_LEATHER_CHEST,
            Self::LeatherLeggings => NAME_LEATHER_LEGS,
            Self::LeatherBoots => NAME_LEATHER_BOOTS,
            Self::IronHelmet => NAME_IRON_HELMET,
            Self::IronChestplate => NAME_IRON_CHEST,
            Self::IronLeggings => NAME_IRON_LEGS,
            Self::IronBoots => NAME_IRON_BOOTS,
            Self::DiamondHelmet => NAME_DIAMOND_HELMET,
            Self::DiamondChestplate => NAME_DIAMOND_CHEST,
            Self::DiamondLeggings => NAME_DIAMOND_LEGS,
            Self::DiamondBoots => NAME_DIAMOND_BOOTS,
            Self::Stick => NAME_STICK,
            Self::Coal => NAME_COAL,
            Self::RawIron => NAME_RAW_IRON,
            Self::IronIngot => NAME_IRON_INGOT,
            Self::GoldIngot => NAME_GOLD_INGOT,
            Self::Diamond => NAME_DIAMOND,
            Self::Redstone => NAME_REDSTONE,
            Self::LapisLazuli => NAME_LAPIS,
            Self::Flint => NAME_FLINT,
            Self::StringItem => NAME_STRING,
            Self::Gunpowder => NAME_GUNPOWDER,
            Self::Bone => NAME_BONE,
            Self::Leather => NAME_LEATHER,
            Self::Wool => NAME_WOOL,
            Self::Apple => NAME_APPLE,
            Self::Bread => NAME_BREAD,
            Self::RawBeef => NAME_RAW_BEEF,
            Self::CookedSteak => NAME_STEAK,
            Self::CookedPorkchop => NAME_PORKCHOP,
            Self::EmptyBucket => NAME_EMPTY_BUCKET,
            Self::WaterBucket => NAME_WATER_BUCKET,
            Self::LavaBucket => NAME_LAVA_BUCKET,
            Self::WindCharge => NAME_WIND_CHARGE,
            Self::Block(b) => b.name_zh(),
        }
    }

    /// Returns the stable numeric identifier for compact serialization.
    ///
    /// # Returns
    ///
    /// - `u16` - Stable item encoding where `0..256` maps to `Block(id)` and `>= 256` maps to non-block items.
    pub const fn encode_u16(self) -> u16 {
        match self {
            Self::Block(b) => b as u16,
            Self::DiamondSword => 256,
            Self::DiamondPickaxe => 257,
            Self::DiamondAxe => 258,
            Self::DiamondShovel => 259,
            Self::Bow => 260,
            Self::Apple => 261,
            Self::CookedSteak => 262,
            Self::EmptyBucket => 263,
            Self::WaterBucket => 264,
            Self::LavaBucket => 265,
            Self::WindCharge => 266,
            Self::WoodSword => 267,
            Self::WoodPickaxe => 268,
            Self::WoodAxe => 269,
            Self::WoodShovel => 270,
            Self::StoneSword => 271,
            Self::StonePickaxe => 272,
            Self::StoneAxe => 273,
            Self::StoneShovel => 274,
            Self::IronSword => 275,
            Self::IronPickaxe => 276,
            Self::IronAxe => 277,
            Self::IronShovel => 278,
            Self::Arrow => 279,
            Self::LeatherHelmet => 280,
            Self::LeatherChestplate => 281,
            Self::LeatherLeggings => 282,
            Self::LeatherBoots => 283,
            Self::IronHelmet => 284,
            Self::IronChestplate => 285,
            Self::IronLeggings => 286,
            Self::IronBoots => 287,
            Self::DiamondHelmet => 288,
            Self::DiamondChestplate => 289,
            Self::DiamondLeggings => 290,
            Self::DiamondBoots => 291,
            Self::Stick => 292,
            Self::Coal => 293,
            Self::RawIron => 294,
            Self::IronIngot => 295,
            Self::GoldIngot => 296,
            Self::Diamond => 297,
            Self::Redstone => 298,
            Self::LapisLazuli => 299,
            Self::Flint => 300,
            Self::StringItem => 301,
            Self::Gunpowder => 302,
            Self::Bone => 303,
            Self::Leather => 304,
            Self::Wool => 305,
            Self::Bread => 306,
            Self::RawBeef => 307,
            Self::CookedPorkchop => 308,
        }
    }

    /// Decodes a stable numeric identifier back into a [`HotbarItem`].
    ///
    /// # Arguments
    ///
    /// - `u16` - Encoded item code produced by [`HotbarItem::encode_u16`].
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Decoded item, or `None` for invalid codes.
    pub const fn decode_u16(code: u16) -> Option<Self> {
        if code < BLOCK_COUNT as u16 {
            let block: BlockId = BlockId::from_u8(code as u8);
            if matches!(block, BlockId::Air) {
                return None;
            }
            return Some(Self::Block(block));
        }
        match code {
            256 => Some(Self::DiamondSword),
            257 => Some(Self::DiamondPickaxe),
            258 => Some(Self::DiamondAxe),
            259 => Some(Self::DiamondShovel),
            260 => Some(Self::Bow),
            261 => Some(Self::Apple),
            262 => Some(Self::CookedSteak),
            263 => Some(Self::EmptyBucket),
            264 => Some(Self::WaterBucket),
            265 => Some(Self::LavaBucket),
            266 => Some(Self::WindCharge),
            267 => Some(Self::WoodSword),
            268 => Some(Self::WoodPickaxe),
            269 => Some(Self::WoodAxe),
            270 => Some(Self::WoodShovel),
            271 => Some(Self::StoneSword),
            272 => Some(Self::StonePickaxe),
            273 => Some(Self::StoneAxe),
            274 => Some(Self::StoneShovel),
            275 => Some(Self::IronSword),
            276 => Some(Self::IronPickaxe),
            277 => Some(Self::IronAxe),
            278 => Some(Self::IronShovel),
            279 => Some(Self::Arrow),
            280 => Some(Self::LeatherHelmet),
            281 => Some(Self::LeatherChestplate),
            282 => Some(Self::LeatherLeggings),
            283 => Some(Self::LeatherBoots),
            284 => Some(Self::IronHelmet),
            285 => Some(Self::IronChestplate),
            286 => Some(Self::IronLeggings),
            287 => Some(Self::IronBoots),
            288 => Some(Self::DiamondHelmet),
            289 => Some(Self::DiamondChestplate),
            290 => Some(Self::DiamondLeggings),
            291 => Some(Self::DiamondBoots),
            292 => Some(Self::Stick),
            293 => Some(Self::Coal),
            294 => Some(Self::RawIron),
            295 => Some(Self::IronIngot),
            296 => Some(Self::GoldIngot),
            297 => Some(Self::Diamond),
            298 => Some(Self::Redstone),
            299 => Some(Self::LapisLazuli),
            300 => Some(Self::Flint),
            301 => Some(Self::StringItem),
            302 => Some(Self::Gunpowder),
            303 => Some(Self::Bone),
            304 => Some(Self::Leather),
            305 => Some(Self::Wool),
            306 => Some(Self::Bread),
            307 => Some(Self::RawBeef),
            308 => Some(Self::CookedPorkchop),
            _ => None,
        }
    }

    /// Returns the maximum stack size for this item in Survival mode.
    ///
    /// # Returns
    ///
    /// - `u16` - Maximum stack count (`1` for tools/armor/buckets, `16` for empty buckets, `64` otherwise).
    pub const fn max_stack(self) -> u16 {
        if self.max_durability() > 0 {
            return 1;
        }
        match self {
            Self::WaterBucket | Self::LavaBucket => 1,
            Self::EmptyBucket => 16,
            _ => 64,
        }
    }

    /// Returns maximum durability points for tools, weapons, and armor (`0` for non-durable items).
    ///
    /// # Returns
    ///
    /// - `u16` - Maximum durability uses before breaking.
    pub const fn max_durability(self) -> u16 {
        match self {
            Self::WoodSword | Self::WoodPickaxe | Self::WoodAxe | Self::WoodShovel => 59,
            Self::StoneSword | Self::StonePickaxe | Self::StoneAxe | Self::StoneShovel => 131,
            Self::IronSword | Self::IronPickaxe | Self::IronAxe | Self::IronShovel => 250,
            Self::DiamondSword | Self::DiamondPickaxe | Self::DiamondAxe | Self::DiamondShovel => {
                1561
            }
            Self::Bow => 384,
            Self::LeatherHelmet => 55,
            Self::LeatherChestplate => 80,
            Self::LeatherLeggings => 75,
            Self::LeatherBoots => 65,
            Self::IronHelmet => 165,
            Self::IronChestplate => 240,
            Self::IronLeggings => 225,
            Self::IronBoots => 195,
            Self::DiamondHelmet => 363,
            Self::DiamondChestplate => 528,
            Self::DiamondLeggings => 495,
            Self::DiamondBoots => 429,
            _ => 0,
        }
    }

    /// Returns the tool material tier for this item.
    ///
    /// # Returns
    ///
    /// - `ToolTier` - Tool material tier or `ToolTier::Hand`.
    pub const fn tool_tier(self) -> ToolTier {
        match self {
            Self::WoodSword | Self::WoodPickaxe | Self::WoodAxe | Self::WoodShovel => {
                ToolTier::Wood
            }
            Self::StoneSword | Self::StonePickaxe | Self::StoneAxe | Self::StoneShovel => {
                ToolTier::Stone
            }
            Self::IronSword | Self::IronPickaxe | Self::IronAxe | Self::IronShovel => {
                ToolTier::Iron
            }
            Self::DiamondSword | Self::DiamondPickaxe | Self::DiamondAxe | Self::DiamondShovel => {
                ToolTier::Diamond
            }
            _ => ToolTier::Hand,
        }
    }

    /// Returns the functional tool category for this item.
    ///
    /// # Returns
    ///
    /// - `ToolKind` - Functional tool category.
    pub const fn tool_kind(self) -> ToolKind {
        match self {
            Self::WoodSword | Self::StoneSword | Self::IronSword | Self::DiamondSword => {
                ToolKind::Sword
            }
            Self::WoodPickaxe | Self::StonePickaxe | Self::IronPickaxe | Self::DiamondPickaxe => {
                ToolKind::Pickaxe
            }
            Self::WoodAxe | Self::StoneAxe | Self::IronAxe | Self::DiamondAxe => ToolKind::Axe,
            Self::WoodShovel | Self::StoneShovel | Self::IronShovel | Self::DiamondShovel => {
                ToolKind::Shovel
            }
            Self::Bow => ToolKind::Bow,
            _ => ToolKind::None,
        }
    }

    /// Returns the melee attack damage dealt when striking a mob with this item.
    ///
    /// # Returns
    ///
    /// - `f32` - Base melee damage points before critical multiplier.
    pub const fn melee_damage(self) -> f32 {
        match self {
            Self::DiamondSword => 9.0,
            Self::DiamondAxe => 8.0,
            Self::IronSword => 7.0,
            Self::IronAxe | Self::DiamondPickaxe => 6.0,
            Self::StoneSword | Self::StoneAxe | Self::DiamondShovel => 5.0,
            Self::WoodSword | Self::IronPickaxe => 4.5,
            Self::WoodAxe | Self::StonePickaxe | Self::IronShovel => 4.0,
            _ => 3.0,
        }
    }

    /// Returns `(hunger_restore, health_restore)` if this item is edible food.
    ///
    /// # Returns
    ///
    /// - `Option<(f32, f32)>` - Hunger and immediate health restored when eaten.
    pub const fn food_stats(self) -> Option<(f32, f32)> {
        match self {
            Self::Apple => Some((4.0, 2.0)),
            Self::Bread => Some((5.0, 2.5)),
            Self::RawBeef => Some((3.0, 1.0)),
            Self::CookedSteak => Some((8.0, 4.0)),
            Self::CookedPorkchop => Some((8.0, 4.0)),
            _ => None,
        }
    }

    /// Returns saturation buffer restored when eating this food item.
    ///
    /// # Returns
    ///
    /// - `f32` - Saturation points added when eaten (`0.0` for non-food items).
    pub const fn food_saturation(self) -> f32 {
        match self {
            Self::Apple => 2.4,
            Self::Bread => 6.0,
            Self::RawBeef => 1.8,
            Self::CookedSteak | Self::CookedPorkchop => 12.8,
            _ => 0.0,
        }
    }

    /// Returns the wearable armor slot if this item is armor.
    ///
    /// # Returns
    ///
    /// - `Option<ArmorSlot>` - Target armor slot, or `None`.
    pub const fn armor_slot(self) -> Option<ArmorSlot> {
        match self {
            Self::LeatherHelmet | Self::IronHelmet | Self::DiamondHelmet => Some(ArmorSlot::Helmet),
            Self::LeatherChestplate | Self::IronChestplate | Self::DiamondChestplate => {
                Some(ArmorSlot::Chestplate)
            }
            Self::LeatherLeggings | Self::IronLeggings | Self::DiamondLeggings => {
                Some(ArmorSlot::Leggings)
            }
            Self::LeatherBoots | Self::IronBoots | Self::DiamondBoots => Some(ArmorSlot::Boots),
            _ => None,
        }
    }

    /// Returns armor defense points contributed while equipped (`0.0..=8.0`).
    ///
    /// # Returns
    ///
    /// - `f32` - Armor defense rating.
    pub const fn armor_points(self) -> f32 {
        match self {
            Self::LeatherHelmet | Self::LeatherBoots => 1.0,
            Self::LeatherLeggings | Self::IronHelmet | Self::IronBoots => 2.0,
            Self::LeatherChestplate | Self::DiamondHelmet | Self::DiamondBoots => 3.0,
            Self::IronLeggings => 5.0,
            Self::IronChestplate | Self::DiamondLeggings => 6.0,
            Self::DiamondChestplate => 8.0,
            _ => 0.0,
        }
    }

    /// Returns the furnace smelting result for this input item, if smeltable.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Output item produced after smelting completes.
    pub const fn smelt_output(self) -> Option<Self> {
        match self {
            Self::RawIron | Self::Block(BlockId::IronOre) => Some(Self::IronIngot),
            Self::Block(BlockId::GoldOre) => Some(Self::GoldIngot),
            Self::Block(BlockId::Sand) => Some(Self::Block(BlockId::Glass)),
            Self::Block(BlockId::Cobblestone) => Some(Self::Block(BlockId::Stone)),
            Self::Block(BlockId::Clay) => Some(Self::Block(BlockId::Brick)),
            Self::Block(BlockId::OakLog)
            | Self::Block(BlockId::BirchLog)
            | Self::Block(BlockId::SpruceLog)
            | Self::Block(BlockId::CherryLog) => Some(Self::Coal),
            Self::RawBeef => Some(Self::CookedSteak),
            _ => None,
        }
    }

    /// Returns furnace burn duration in seconds when consumed as fuel (`0.0` if non-fuel).
    ///
    /// # Returns
    ///
    /// - `f32` - Burn duration in seconds.
    pub const fn fuel_seconds(self) -> f32 {
        match self {
            Self::Coal => 80.0,
            Self::LavaBucket => 1000.0,
            Self::Block(BlockId::OakPlanks)
            | Self::Block(BlockId::BirchPlanks)
            | Self::Block(BlockId::SprucePlanks)
            | Self::Block(BlockId::CherryPlanks)
            | Self::Block(BlockId::OakLog)
            | Self::Block(BlockId::BirchLog)
            | Self::Block(BlockId::SpruceLog)
            | Self::Block(BlockId::CherryLog)
            | Self::Block(BlockId::CraftingTable)
            | Self::Block(BlockId::Chest) => 15.0,
            Self::Stick => 5.0,
            _ => 0.0,
        }
    }
}

/// Inherent implementation of [`BlockId`].
impl BlockId {
    /// Decodes a raw `u8` tag into a [`BlockId`], defaulting unknown tags to `BlockId::Air`.
    ///
    /// # Arguments
    ///
    /// - `u8` - Numeric block tag.
    ///
    /// # Returns
    ///
    /// - `Self` - Decoded block variant.
    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            0 => Self::Air,
            1 => Self::Grass,
            2 => Self::Dirt,
            3 => Self::Stone,
            4 => Self::Cobblestone,
            5 => Self::OakLog,
            6 => Self::OakLeaves,
            7 => Self::OakPlanks,
            8 => Self::Sand,
            9 => Self::Water,
            10 => Self::Bedrock,
            11 => Self::Brick,
            12 => Self::Glass,
            13 => Self::GoldOre,
            14 => Self::DiamondOre,
            15 => Self::Glowstone,
            16 => Self::Snow,
            17 => Self::CherryLog,
            18 => Self::CherryLeaves,
            19 => Self::CherryPlanks,
            20 => Self::Deepslate,
            21 => Self::TuffBricks,
            22 => Self::CopperBlock,
            23 => Self::Amethyst,
            24 => Self::Lantern,
            25 => Self::Lava,
            26 => Self::Ice,
            27 => Self::Obsidian,
            28 => Self::Tnt,
            29 => Self::CoalOre,
            30 => Self::IronOre,
            31 => Self::RedstoneOre,
            32 => Self::LapisOre,
            33 => Self::BirchLog,
            34 => Self::BirchLeaves,
            35 => Self::BirchPlanks,
            36 => Self::SpruceLog,
            37 => Self::SpruceLeaves,
            38 => Self::SprucePlanks,
            39 => Self::Gravel,
            40 => Self::Sandstone,
            41 => Self::Clay,
            42 => Self::Torch,
            43 => Self::CraftingTable,
            44 => Self::Furnace,
            45 => Self::LitFurnace,
            46 => Self::Chest,
            47 => Self::Bed,
            48 => Self::TallGrass,
            49 => Self::Poppy,
            50 => Self::Dandelion,
            _ => Self::Air,
        }
    }

    /// Returns the numeric table index of this block variant.
    ///
    /// # Returns
    ///
    /// - `usize` - Variant index in `0..BLOCK_COUNT`.
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Returns whether this block is empty air.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the block is `BlockId::Air`.
    pub const fn is_air(self) -> bool {
        matches!(self, Self::Air)
    }

    /// Returns whether this block is non-solid surface flora.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for tall grass and wildflowers.
    pub const fn is_flora(self) -> bool {
        matches!(self, Self::TallGrass | Self::Poppy | Self::Dandelion)
    }

    /// Returns whether this block is a tree canopy leaf block.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for all leaf block variants.
    pub const fn is_foliage(self) -> bool {
        matches!(
            self,
            Self::OakLeaves | Self::CherryLeaves | Self::BirchLeaves | Self::SpruceLeaves
        )
    }

    /// Returns whether this block falls under gravity when unsupported.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for sand and gravel.
    pub const fn is_gravity(self) -> bool {
        matches!(self, Self::Sand | Self::Gravel)
    }

    /// Returns whether right-clicking this block opens a station UI or triggers a bed action.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for crafting table, furnaces, chest, and bed.
    pub const fn is_interactive(self) -> bool {
        matches!(
            self,
            Self::CraftingTable | Self::Furnace | Self::LitFurnace | Self::Chest | Self::Bed
        )
    }

    /// Returns whether entities collide solidly with this block.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for solid blocks excluding air, liquids, torches, and flora.
    pub const fn is_solid(self) -> bool {
        !matches!(
            self,
            Self::Air
                | Self::Water
                | Self::Lava
                | Self::Torch
                | Self::TallGrass
                | Self::Poppy
                | Self::Dandelion
        )
    }

    /// Returns whether this block behaves as a flowing liquid.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `BlockId::Water` and `BlockId::Lava`.
    pub const fn is_liquid(self) -> bool {
        matches!(self, Self::Water | Self::Lava)
    }

    /// Returns whether this block fully occludes adjacent faces during greedy meshing.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for opaque solid cube blocks.
    pub const fn is_opaque(self) -> bool {
        !matches!(
            self,
            Self::Air
                | Self::Water
                | Self::Glass
                | Self::Ice
                | Self::Torch
                | Self::TallGrass
                | Self::Poppy
                | Self::Dandelion
        )
    }

    /// Returns whether players can mine and break this block.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for breakable blocks.
    pub const fn is_breakable(self) -> bool {
        !matches!(self, Self::Air | Self::Bedrock | Self::Water | Self::Lava)
    }

    /// Returns the voxel block-light emission level in `0..=15` for BFS light propagation.
    ///
    /// # Returns
    ///
    /// - `u8` - Light level in `0..=15`.
    pub const fn light_emission(self) -> u8 {
        match self {
            Self::Glowstone | Self::Lantern | Self::Lava => 15,
            Self::Torch => 14,
            Self::LitFurnace => 13,
            Self::Amethyst => 7,
            Self::RedstoneOre => 5,
            _ => 0,
        }
    }

    /// Returns light attenuation opacity in `0..=15` (`15` blocks light completely).
    ///
    /// # Returns
    ///
    /// - `u8` - Light attenuation steps subtracted when light passes through this voxel.
    pub const fn light_opacity(self) -> u8 {
        match self {
            Self::Air
            | Self::Glass
            | Self::Torch
            | Self::TallGrass
            | Self::Poppy
            | Self::Dandelion => 0,
            Self::OakLeaves | Self::CherryLeaves | Self::BirchLeaves | Self::SpruceLeaves => 1,
            Self::Water | Self::Ice => 2,
            _ => 15,
        }
    }

    /// Returns the emissive RGB radiance used for local light emission.
    ///
    /// # Returns
    ///
    /// - `[f32; 3]` - Linear RGB emissive radiance.
    pub const fn emissive_rgb(self) -> [f32; 3] {
        match self {
            Self::Glowstone => [1.0, 0.86, 0.50],
            Self::Lantern => [1.0, 0.74, 0.34],
            Self::Torch => [1.0, 0.70, 0.30],
            Self::LitFurnace => [1.0, 0.56, 0.18],
            Self::Lava => [1.0, 0.34, 0.06],
            Self::Amethyst => [0.56, 0.24, 0.82],
            Self::RedstoneOre => [0.76, 0.12, 0.10],
            _ => [0.0, 0.0, 0.0],
        }
    }

    /// Returns whether this block emits light into the surrounding world.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for emissive blocks.
    pub const fn is_emissive(self) -> bool {
        self.light_emission() > 0
    }

    /// Returns the preferred tool kind that accelerates mining this block.
    ///
    /// # Returns
    ///
    /// - `ToolKind` - Preferred tool category.
    pub const fn preferred_tool(self) -> ToolKind {
        match self {
            Self::Stone
            | Self::Cobblestone
            | Self::Brick
            | Self::TuffBricks
            | Self::CopperBlock
            | Self::GoldOre
            | Self::DiamondOre
            | Self::CoalOre
            | Self::IronOre
            | Self::RedstoneOre
            | Self::LapisOre
            | Self::Deepslate
            | Self::Amethyst
            | Self::Obsidian
            | Self::Lantern
            | Self::Ice
            | Self::Sandstone
            | Self::Furnace
            | Self::LitFurnace => ToolKind::Pickaxe,
            Self::OakLog
            | Self::OakPlanks
            | Self::CherryLog
            | Self::CherryPlanks
            | Self::BirchLog
            | Self::BirchPlanks
            | Self::SpruceLog
            | Self::SprucePlanks
            | Self::CraftingTable
            | Self::Chest
            | Self::Bed => ToolKind::Axe,
            Self::Grass | Self::Dirt | Self::Sand | Self::Gravel | Self::Snow | Self::Clay => {
                ToolKind::Shovel
            }
            Self::OakLeaves | Self::CherryLeaves | Self::BirchLeaves | Self::SpruceLeaves => {
                ToolKind::Sword
            }
            _ => ToolKind::None,
        }
    }

    /// Returns the minimum pickaxe tier required to harvest drops from this block.
    ///
    /// # Returns
    ///
    /// - `ToolTier` - Minimum harvest tier.
    pub const fn required_harvest_tier(self) -> ToolTier {
        match self {
            Self::Obsidian => ToolTier::Diamond,
            Self::GoldOre | Self::DiamondOre | Self::RedstoneOre => ToolTier::Iron,
            Self::IronOre | Self::LapisOre | Self::CopperBlock => ToolTier::Stone,
            Self::Stone
            | Self::Cobblestone
            | Self::CoalOre
            | Self::Deepslate
            | Self::Sandstone
            | Self::Brick
            | Self::TuffBricks
            | Self::Furnace
            | Self::LitFurnace => ToolTier::Wood,
            _ => ToolTier::Hand,
        }
    }

    /// Returns whether mining this block with `held` satisfies its harvest tier requirement.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Active held item.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the block yields its normal drop.
    pub const fn can_harvest_with(self, held: HotbarItem) -> bool {
        let req: ToolTier = self.required_harvest_tier();
        if matches!(req, ToolTier::Hand) {
            return true;
        }
        matches!(held.tool_kind(), ToolKind::Pickaxe) && (held.tool_tier() as u8) >= (req as u8)
    }

    /// Returns the survival-mode mining duration in seconds for the active held tool.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Active held item determining tool speed bonus.
    ///
    /// # Returns
    ///
    /// - `f32` - Mining duration in seconds.
    pub const fn mining_time_secs(self, held: HotbarItem) -> f32 {
        if matches!(
            self,
            Self::Torch | Self::TallGrass | Self::Poppy | Self::Dandelion | Self::Tnt
        ) {
            return 0.08;
        }
        let base: f32 = match self {
            Self::Grass
            | Self::Dirt
            | Self::Sand
            | Self::Gravel
            | Self::Clay
            | Self::Snow
            | Self::OakLeaves
            | Self::CherryLeaves
            | Self::BirchLeaves
            | Self::SpruceLeaves => 0.42,
            Self::Glass | Self::Ice | Self::Glowstone => 0.30,
            Self::OakLog
            | Self::OakPlanks
            | Self::CherryLog
            | Self::CherryPlanks
            | Self::BirchLog
            | Self::BirchPlanks
            | Self::SpruceLog
            | Self::SprucePlanks
            | Self::CraftingTable
            | Self::Chest
            | Self::Bed => 0.85,
            Self::Stone
            | Self::Cobblestone
            | Self::Sandstone
            | Self::Brick
            | Self::TuffBricks
            | Self::Lantern
            | Self::Furnace
            | Self::LitFurnace
            | Self::CoalOre => 1.35,
            Self::IronOre
            | Self::LapisOre
            | Self::CopperBlock
            | Self::GoldOre
            | Self::DiamondOre
            | Self::RedstoneOre
            | Self::Deepslate
            | Self::Amethyst => 1.85,
            Self::Obsidian => 4.20,
            _ => 0.45,
        };
        let preferred: ToolKind = self.preferred_tool();
        let matched: bool =
            !matches!(preferred, ToolKind::None) && (held.tool_kind() as u8) == (preferred as u8);
        if matched {
            let speed: f32 = held.tool_tier().speed_multiplier();
            let raw: f32 = base / (0.65 + speed * 0.35);
            if raw < 0.08 { 0.08 } else { raw }
        } else {
            base
        }
    }

    /// Returns the acoustic material family used for procedural sound effects.
    ///
    /// # Returns
    ///
    /// - `SoundMaterial` - Acoustic material category.
    pub(crate) const fn sound_material(self) -> SoundMaterial {
        match self {
            Self::Grass
            | Self::Dirt
            | Self::OakLeaves
            | Self::CherryLeaves
            | Self::BirchLeaves
            | Self::SpruceLeaves
            | Self::Snow
            | Self::TallGrass
            | Self::Poppy
            | Self::Dandelion => SoundMaterial::Grass,
            Self::OakLog
            | Self::OakPlanks
            | Self::CherryLog
            | Self::CherryPlanks
            | Self::BirchLog
            | Self::BirchPlanks
            | Self::SpruceLog
            | Self::SprucePlanks
            | Self::CraftingTable
            | Self::Chest
            | Self::Bed
            | Self::Torch => SoundMaterial::Wood,
            Self::Sand | Self::Gravel | Self::Clay => SoundMaterial::Sand,
            Self::Glass | Self::Ice | Self::Glowstone => SoundMaterial::Glass,
            Self::Water | Self::Lava => SoundMaterial::Water,
            Self::Amethyst => SoundMaterial::Amethyst,
            Self::CopperBlock | Self::Lantern => SoundMaterial::Metal,
            _ => SoundMaterial::Stone,
        }
    }

    /// Returns the localized Chinese name of this block.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized block name.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Air => NAME_AIR,
            Self::Grass => NAME_GRASS,
            Self::Dirt => NAME_DIRT,
            Self::Stone => NAME_STONE,
            Self::Cobblestone => NAME_COBBLESTONE,
            Self::OakLog => NAME_OAK_LOG,
            Self::OakLeaves => NAME_OAK_LEAVES,
            Self::OakPlanks => NAME_OAK_PLANKS,
            Self::Sand => NAME_SAND,
            Self::Water => NAME_WATER,
            Self::Bedrock => NAME_BEDROCK,
            Self::Brick => NAME_BRICK,
            Self::Glass => NAME_GLASS,
            Self::GoldOre => NAME_GOLD_ORE,
            Self::DiamondOre => NAME_DIAMOND_ORE,
            Self::Glowstone => NAME_GLOWSTONE,
            Self::Snow => NAME_SNOW,
            Self::CherryLog => NAME_CHERRY_LOG,
            Self::CherryLeaves => NAME_CHERRY_LEAVES,
            Self::CherryPlanks => NAME_CHERRY_PLANKS,
            Self::Deepslate => NAME_DEEPSLATE,
            Self::TuffBricks => NAME_TUFF_BRICKS,
            Self::CopperBlock => NAME_COPPER_BLOCK,
            Self::Amethyst => NAME_AMETHYST,
            Self::Lantern => NAME_LANTERN,
            Self::Lava => NAME_LAVA,
            Self::Ice => NAME_ICE,
            Self::Obsidian => NAME_OBSIDIAN,
            Self::Tnt => NAME_TNT,
            Self::CoalOre => NAME_COAL_ORE,
            Self::IronOre => NAME_IRON_ORE,
            Self::RedstoneOre => NAME_REDSTONE_ORE,
            Self::LapisOre => NAME_LAPIS_ORE,
            Self::BirchLog => NAME_BIRCH_LOG,
            Self::BirchLeaves => NAME_BIRCH_LEAVES,
            Self::BirchPlanks => NAME_BIRCH_PLANKS,
            Self::SpruceLog => NAME_SPRUCE_LOG,
            Self::SpruceLeaves => NAME_SPRUCE_LEAVES,
            Self::SprucePlanks => NAME_SPRUCE_PLANKS,
            Self::Gravel => NAME_GRAVEL,
            Self::Sandstone => NAME_SANDSTONE,
            Self::Clay => NAME_CLAY,
            Self::Torch => NAME_TORCH,
            Self::CraftingTable => NAME_CRAFTING_TABLE,
            Self::Furnace => NAME_FURNACE,
            Self::LitFurnace => NAME_LIT_FURNACE,
            Self::Chest => NAME_CHEST,
            Self::Bed => NAME_BED,
            Self::TallGrass => NAME_TALL_GRASS,
            Self::Poppy => NAME_POPPY,
            Self::Dandelion => NAME_DANDELION,
        }
    }

    /// Returns the authentic Minecraft dropped item produced when this block is mined.
    ///
    /// # Returns
    ///
    /// - `Option<HotbarItem>` - Dropped item entity, or `None` for blocks that shatter cleanly.
    pub const fn drop_item(self) -> Option<HotbarItem> {
        match self {
            Self::Air
            | Self::Bedrock
            | Self::Water
            | Self::Lava
            | Self::Glass
            | Self::Ice
            | Self::TallGrass => None,
            Self::Grass => Some(HotbarItem::Block(Self::Dirt)),
            Self::Stone => Some(HotbarItem::Block(Self::Cobblestone)),
            Self::LitFurnace => Some(HotbarItem::Block(Self::Furnace)),
            Self::CoalOre => Some(HotbarItem::Coal),
            Self::IronOre => Some(HotbarItem::RawIron),
            Self::DiamondOre => Some(HotbarItem::Diamond),
            Self::RedstoneOre => Some(HotbarItem::Redstone),
            Self::LapisOre => Some(HotbarItem::LapisLazuli),
            other => Some(HotbarItem::Block(other)),
        }
    }

    /// Returns the dropped item using a deterministic seed (allowing leaves to drop apples and gravel to drop flint).
    ///
    /// # Arguments
    ///
    /// - `u32` - Deterministic hash seed for bonus drops.
    ///
    /// # Returns
    ///
    /// - `Option<HotbarItem>` - Dropped item entity.
    pub const fn drop_item_with_seed(self, seed: u32) -> Option<HotbarItem> {
        match self {
            Self::OakLeaves | Self::CherryLeaves | Self::BirchLeaves | Self::SpruceLeaves => {
                if seed.is_multiple_of(4) {
                    Some(HotbarItem::Apple)
                } else if seed.is_multiple_of(7) {
                    Some(HotbarItem::Stick)
                } else {
                    Some(HotbarItem::Block(self))
                }
            }
            Self::Gravel => {
                if seed.is_multiple_of(6) {
                    Some(HotbarItem::Flint)
                } else {
                    Some(HotbarItem::Block(Self::Gravel))
                }
            }
            _ => self.drop_item(),
        }
    }
}
