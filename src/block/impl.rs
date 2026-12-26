use super::*;

/// Inherent implementation of [`ToolTier`].
impl ToolTier {
    /// Returns the mining speed multiplier granted by this tool tier on matching blocks.
    ///
    /// # Returns
    ///
    /// - `f32` - Speed multiplier (`1.0` for hand up to `12.0` for Gravitite).
    pub const fn speed_multiplier(self) -> f32 {
        match self {
            Self::Hand => 1.0,
            Self::Wood => 2.0,
            Self::Stone => 4.0,
            Self::Iron => 6.0,
            Self::Gold => 10.0,
            Self::Diamond => 8.0,
            Self::Netherite => 9.5,
            Self::Zanite => 7.5,
            Self::Gravitite => 12.0,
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
            Self::GoldSword => NAME_GOLD_SWORD,
            Self::GoldPickaxe => NAME_GOLD_PICKAXE,
            Self::GoldAxe => NAME_GOLD_AXE,
            Self::GoldShovel => NAME_GOLD_SHOVEL,
            Self::NetheriteSword => NAME_NETHERITE_SWORD,
            Self::NetheritePickaxe => NAME_NETHERITE_PICKAXE,
            Self::NetheriteAxe => NAME_NETHERITE_AXE,
            Self::NetheriteShovel => NAME_NETHERITE_SHOVEL,
            Self::ZaniteSword => NAME_ZANITE_SWORD,
            Self::ZanitePickaxe => NAME_ZANITE_PICKAXE,
            Self::ZaniteAxe => NAME_ZANITE_AXE,
            Self::ZaniteShovel => NAME_ZANITE_SHOVEL,
            Self::GravititeSword => NAME_GRAVITITE_SWORD,
            Self::GravititePickaxe => NAME_GRAVITITE_PICKAXE,
            Self::GravititeAxe => NAME_GRAVITITE_AXE,
            Self::GravititeShovel => NAME_GRAVITITE_SHOVEL,
            Self::Bow => NAME_BOW,
            Self::Crossbow => NAME_CROSSBOW,
            Self::Trident => NAME_TRIDENT,
            Self::Shield => NAME_SHIELD,
            Self::Elytra => NAME_ELYTRA,
            Self::FlintAndSteel => NAME_FLINT_AND_STEEL,
            Self::EyeOfEnder => NAME_EYE_OF_ENDER,
            Self::EnderPearl => NAME_ENDER_PEARL,
            Self::FireCharge => NAME_FIRE_CHARGE,
            Self::Compass => NAME_COMPASS,
            Self::Clock => NAME_CLOCK,
            Self::EnchantedBook => NAME_ENCHANTED_BOOK,
            Self::TotemOfUndying => NAME_TOTEM_OF_UNDYING,
            Self::Arrow => NAME_ARROW,
            Self::LeatherHelmet => NAME_LEATHER_HELMET,
            Self::LeatherChestplate => NAME_LEATHER_CHEST,
            Self::LeatherLeggings => NAME_LEATHER_LEGS,
            Self::LeatherBoots => NAME_LEATHER_BOOTS,
            Self::IronHelmet => NAME_IRON_HELMET,
            Self::IronChestplate => NAME_IRON_CHEST,
            Self::IronLeggings => NAME_IRON_LEGS,
            Self::IronBoots => NAME_IRON_BOOTS,
            Self::GoldHelmet => NAME_GOLD_HELMET,
            Self::GoldChestplate => NAME_GOLD_CHEST,
            Self::GoldLeggings => NAME_GOLD_LEGS,
            Self::GoldBoots => NAME_GOLD_BOOTS,
            Self::DiamondHelmet => NAME_DIAMOND_HELMET,
            Self::DiamondChestplate => NAME_DIAMOND_CHEST,
            Self::DiamondLeggings => NAME_DIAMOND_LEGS,
            Self::DiamondBoots => NAME_DIAMOND_BOOTS,
            Self::NetheriteHelmet => NAME_NETHERITE_HELMET,
            Self::NetheriteChestplate => NAME_NETHERITE_CHEST,
            Self::NetheriteLeggings => NAME_NETHERITE_LEGS,
            Self::NetheriteBoots => NAME_NETHERITE_BOOTS,
            Self::ZaniteHelmet => NAME_ZANITE_HELMET,
            Self::ZaniteChestplate => NAME_ZANITE_CHEST,
            Self::ZaniteLeggings => NAME_ZANITE_LEGS,
            Self::ZaniteBoots => NAME_ZANITE_BOOTS,
            Self::GravititeHelmet => NAME_GRAVITITE_HELMET,
            Self::GravititeChestplate => NAME_GRAVITITE_CHEST,
            Self::GravititeLeggings => NAME_GRAVITITE_LEGS,
            Self::GravititeBoots => NAME_GRAVITITE_BOOTS,
            Self::Stick => NAME_STICK,
            Self::Coal => NAME_COAL,
            Self::Charcoal => NAME_CHARCOAL,
            Self::RawIron => NAME_RAW_IRON,
            Self::IronIngot => NAME_IRON_INGOT,
            Self::GoldIngot => NAME_GOLD_INGOT,
            Self::Diamond => NAME_DIAMOND,
            Self::Emerald => NAME_EMERALD,
            Self::Redstone => NAME_REDSTONE,
            Self::LapisLazuli => NAME_LAPIS,
            Self::Flint => NAME_FLINT,
            Self::StringItem => NAME_STRING,
            Self::Gunpowder => NAME_GUNPOWDER,
            Self::Bone => NAME_BONE,
            Self::Leather => NAME_LEATHER,
            Self::Wool => NAME_WOOL,
            Self::NetherQuartz => NAME_NETHER_QUARTZ,
            Self::NetherBrickItem => NAME_NETHER_BRICK_ITEM,
            Self::NetheriteScrap => NAME_NETHERITE_SCRAP,
            Self::NetheriteIngot => NAME_NETHERITE_INGOT,
            Self::BlazeRod => NAME_BLAZE_ROD,
            Self::BlazePowder => NAME_BLAZE_POWDER,
            Self::GhastTear => NAME_GHAST_TEAR,
            Self::MagmaCream => NAME_MAGMA_CREAM,
            Self::NetherWart => NAME_NETHER_WART,
            Self::WitherSkull => NAME_WITHER_SKULL,
            Self::NetherStar => NAME_NETHER_STAR,
            Self::GlowstoneDust => NAME_GLOWSTONE_DUST,
            Self::Sugar => NAME_SUGAR,
            Self::SpiderEye => NAME_SPIDER_EYE,
            Self::FermentedSpiderEye => NAME_FERMENTED_SPIDER_EYE,
            Self::Slimeball => NAME_SLIMEBALL,
            Self::PhantomMembrane => NAME_PHANTOM_MEMBRANE,
            Self::PrismarineShard => NAME_PRISMARINE_SHARD,
            Self::Honeycomb => NAME_HONEYCOMB,
            Self::Feather => NAME_FEATHER,
            Self::Paper => NAME_PAPER,
            Self::Book => NAME_BOOK,
            Self::Wheat => NAME_WHEAT,
            Self::Carrot => NAME_CARROT,
            Self::MelonSlice => NAME_MELON_SLICE,
            Self::ShulkerShell => NAME_SHULKER_SHELL,
            Self::ChorusFruit => NAME_CHORUS_FRUIT,
            Self::PoppedChorusFruit => NAME_POPPED_CHORUS_FRUIT,
            Self::DragonBreath => NAME_DRAGON_BREATH,
            Self::AmbrosiumShard => NAME_AMBROSIUM_SHARD,
            Self::ZaniteGem => NAME_ZANITE_GEM,
            Self::GravititeIngot => NAME_GRAVITITE_INGOT,
            Self::SunRelic => NAME_SUN_RELIC,
            Self::Apple => NAME_APPLE,
            Self::Bread => NAME_BREAD,
            Self::RawBeef => NAME_RAW_BEEF,
            Self::CookedSteak => NAME_STEAK,
            Self::RawPorkchop => NAME_RAW_PORKCHOP,
            Self::CookedPorkchop => NAME_PORKCHOP,
            Self::RawChicken => NAME_RAW_CHICKEN,
            Self::CookedChicken => NAME_COOKED_CHICKEN,
            Self::RawMutton => NAME_RAW_MUTTON,
            Self::CookedMutton => NAME_COOKED_MUTTON,
            Self::RawFish => NAME_RAW_FISH,
            Self::CookedFish => NAME_COOKED_FISH,
            Self::GoldenApple => NAME_GOLDEN_APPLE,
            Self::EnchantedGoldenApple => NAME_ENCHANTED_GOLDEN_APPLE,
            Self::GoldenCarrot => NAME_GOLDEN_CARROT,
            Self::GlisteringMelon => NAME_GLISTERING_MELON,
            Self::Cake => NAME_CAKE,
            Self::MushroomStew => NAME_MUSHROOM_STEW,
            Self::GlassBottle => NAME_GLASS_BOTTLE,
            Self::WaterBottle => NAME_WATER_BOTTLE,
            Self::AwkwardPotion => NAME_AWKWARD_POTION,
            Self::PotionHealing => NAME_POTION_HEALING,
            Self::PotionSwiftness => NAME_POTION_SWIFTNESS,
            Self::PotionStrength => NAME_POTION_STRENGTH,
            Self::PotionFireResistance => NAME_POTION_FIRE_RES,
            Self::PotionNightVision => NAME_POTION_NIGHT_VISION,
            Self::PotionRegeneration => NAME_POTION_REGEN,
            Self::PotionSlowFalling => NAME_POTION_SLOW_FALL,
            Self::PotionWaterBreathing => NAME_POTION_WATER_BREATH,
            Self::PotionInvisibility => NAME_POTION_INVISIBILITY,
            Self::SplashPotionHarming => NAME_SPLASH_HARMING,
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
            Self::GoldSword => 309,
            Self::GoldPickaxe => 310,
            Self::GoldAxe => 311,
            Self::GoldShovel => 312,
            Self::GoldHelmet => 313,
            Self::GoldChestplate => 314,
            Self::GoldLeggings => 315,
            Self::GoldBoots => 316,
            Self::NetheriteSword => 317,
            Self::NetheritePickaxe => 318,
            Self::NetheriteAxe => 319,
            Self::NetheriteShovel => 320,
            Self::NetheriteHelmet => 321,
            Self::NetheriteChestplate => 322,
            Self::NetheriteLeggings => 323,
            Self::NetheriteBoots => 324,
            Self::ZaniteSword => 325,
            Self::ZanitePickaxe => 326,
            Self::ZaniteAxe => 327,
            Self::ZaniteShovel => 328,
            Self::ZaniteHelmet => 329,
            Self::ZaniteChestplate => 330,
            Self::ZaniteLeggings => 331,
            Self::ZaniteBoots => 332,
            Self::GravititeSword => 333,
            Self::GravititePickaxe => 334,
            Self::GravititeAxe => 335,
            Self::GravititeShovel => 336,
            Self::GravititeHelmet => 337,
            Self::GravititeChestplate => 338,
            Self::GravititeLeggings => 339,
            Self::GravititeBoots => 340,
            Self::Crossbow => 341,
            Self::Trident => 342,
            Self::Shield => 343,
            Self::Elytra => 344,
            Self::FlintAndSteel => 345,
            Self::EyeOfEnder => 346,
            Self::EnderPearl => 347,
            Self::FireCharge => 348,
            Self::Compass => 349,
            Self::Clock => 350,
            Self::EnchantedBook => 351,
            Self::TotemOfUndying => 352,
            Self::Emerald => 353,
            Self::Charcoal => 354,
            Self::NetherQuartz => 355,
            Self::NetherBrickItem => 356,
            Self::NetheriteScrap => 357,
            Self::NetheriteIngot => 358,
            Self::BlazeRod => 359,
            Self::BlazePowder => 360,
            Self::GhastTear => 361,
            Self::MagmaCream => 362,
            Self::NetherWart => 363,
            Self::WitherSkull => 364,
            Self::NetherStar => 365,
            Self::GlowstoneDust => 366,
            Self::Sugar => 367,
            Self::SpiderEye => 368,
            Self::FermentedSpiderEye => 369,
            Self::Slimeball => 370,
            Self::PhantomMembrane => 371,
            Self::PrismarineShard => 372,
            Self::Honeycomb => 373,
            Self::Feather => 374,
            Self::Paper => 375,
            Self::Book => 376,
            Self::Wheat => 377,
            Self::Carrot => 378,
            Self::MelonSlice => 379,
            Self::ShulkerShell => 380,
            Self::ChorusFruit => 381,
            Self::PoppedChorusFruit => 382,
            Self::DragonBreath => 383,
            Self::AmbrosiumShard => 384,
            Self::ZaniteGem => 385,
            Self::GravititeIngot => 386,
            Self::SunRelic => 387,
            Self::RawPorkchop => 388,
            Self::RawChicken => 389,
            Self::CookedChicken => 390,
            Self::RawMutton => 391,
            Self::CookedMutton => 392,
            Self::RawFish => 393,
            Self::CookedFish => 394,
            Self::GoldenApple => 395,
            Self::EnchantedGoldenApple => 396,
            Self::GoldenCarrot => 397,
            Self::GlisteringMelon => 398,
            Self::Cake => 399,
            Self::MushroomStew => 400,
            Self::GlassBottle => 401,
            Self::WaterBottle => 402,
            Self::AwkwardPotion => 403,
            Self::PotionHealing => 404,
            Self::PotionSwiftness => 405,
            Self::PotionStrength => 406,
            Self::PotionFireResistance => 407,
            Self::PotionNightVision => 408,
            Self::PotionRegeneration => 409,
            Self::PotionSlowFalling => 410,
            Self::PotionWaterBreathing => 411,
            Self::PotionInvisibility => 412,
            Self::SplashPotionHarming => 413,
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
            309 => Some(Self::GoldSword),
            310 => Some(Self::GoldPickaxe),
            311 => Some(Self::GoldAxe),
            312 => Some(Self::GoldShovel),
            313 => Some(Self::GoldHelmet),
            314 => Some(Self::GoldChestplate),
            315 => Some(Self::GoldLeggings),
            316 => Some(Self::GoldBoots),
            317 => Some(Self::NetheriteSword),
            318 => Some(Self::NetheritePickaxe),
            319 => Some(Self::NetheriteAxe),
            320 => Some(Self::NetheriteShovel),
            321 => Some(Self::NetheriteHelmet),
            322 => Some(Self::NetheriteChestplate),
            323 => Some(Self::NetheriteLeggings),
            324 => Some(Self::NetheriteBoots),
            325 => Some(Self::ZaniteSword),
            326 => Some(Self::ZanitePickaxe),
            327 => Some(Self::ZaniteAxe),
            328 => Some(Self::ZaniteShovel),
            329 => Some(Self::ZaniteHelmet),
            330 => Some(Self::ZaniteChestplate),
            331 => Some(Self::ZaniteLeggings),
            332 => Some(Self::ZaniteBoots),
            333 => Some(Self::GravititeSword),
            334 => Some(Self::GravititePickaxe),
            335 => Some(Self::GravititeAxe),
            336 => Some(Self::GravititeShovel),
            337 => Some(Self::GravititeHelmet),
            338 => Some(Self::GravititeChestplate),
            339 => Some(Self::GravititeLeggings),
            340 => Some(Self::GravititeBoots),
            341 => Some(Self::Crossbow),
            342 => Some(Self::Trident),
            343 => Some(Self::Shield),
            344 => Some(Self::Elytra),
            345 => Some(Self::FlintAndSteel),
            346 => Some(Self::EyeOfEnder),
            347 => Some(Self::EnderPearl),
            348 => Some(Self::FireCharge),
            349 => Some(Self::Compass),
            350 => Some(Self::Clock),
            351 => Some(Self::EnchantedBook),
            352 => Some(Self::TotemOfUndying),
            353 => Some(Self::Emerald),
            354 => Some(Self::Charcoal),
            355 => Some(Self::NetherQuartz),
            356 => Some(Self::NetherBrickItem),
            357 => Some(Self::NetheriteScrap),
            358 => Some(Self::NetheriteIngot),
            359 => Some(Self::BlazeRod),
            360 => Some(Self::BlazePowder),
            361 => Some(Self::GhastTear),
            362 => Some(Self::MagmaCream),
            363 => Some(Self::NetherWart),
            364 => Some(Self::WitherSkull),
            365 => Some(Self::NetherStar),
            366 => Some(Self::GlowstoneDust),
            367 => Some(Self::Sugar),
            368 => Some(Self::SpiderEye),
            369 => Some(Self::FermentedSpiderEye),
            370 => Some(Self::Slimeball),
            371 => Some(Self::PhantomMembrane),
            372 => Some(Self::PrismarineShard),
            373 => Some(Self::Honeycomb),
            374 => Some(Self::Feather),
            375 => Some(Self::Paper),
            376 => Some(Self::Book),
            377 => Some(Self::Wheat),
            378 => Some(Self::Carrot),
            379 => Some(Self::MelonSlice),
            380 => Some(Self::ShulkerShell),
            381 => Some(Self::ChorusFruit),
            382 => Some(Self::PoppedChorusFruit),
            383 => Some(Self::DragonBreath),
            384 => Some(Self::AmbrosiumShard),
            385 => Some(Self::ZaniteGem),
            386 => Some(Self::GravititeIngot),
            387 => Some(Self::SunRelic),
            388 => Some(Self::RawPorkchop),
            389 => Some(Self::RawChicken),
            390 => Some(Self::CookedChicken),
            391 => Some(Self::RawMutton),
            392 => Some(Self::CookedMutton),
            393 => Some(Self::RawFish),
            394 => Some(Self::CookedFish),
            395 => Some(Self::GoldenApple),
            396 => Some(Self::EnchantedGoldenApple),
            397 => Some(Self::GoldenCarrot),
            398 => Some(Self::GlisteringMelon),
            399 => Some(Self::Cake),
            400 => Some(Self::MushroomStew),
            401 => Some(Self::GlassBottle),
            402 => Some(Self::WaterBottle),
            403 => Some(Self::AwkwardPotion),
            404 => Some(Self::PotionHealing),
            405 => Some(Self::PotionSwiftness),
            406 => Some(Self::PotionStrength),
            407 => Some(Self::PotionFireResistance),
            408 => Some(Self::PotionNightVision),
            409 => Some(Self::PotionRegeneration),
            410 => Some(Self::PotionSlowFalling),
            411 => Some(Self::PotionWaterBreathing),
            412 => Some(Self::PotionInvisibility),
            413 => Some(Self::SplashPotionHarming),
            _ => None,
        }
    }

    /// Returns the maximum stack size for this item in Survival mode.
    ///
    /// # Returns
    ///
    /// - `u16` - Maximum stack count (`1` for tools/armor/buckets/potions, `16` for empty buckets/pearls, `64` otherwise).
    pub const fn max_stack(self) -> u16 {
        if self.max_durability() > 0 {
            return 1;
        }
        match self {
            Self::WaterBucket
            | Self::LavaBucket
            | Self::TotemOfUndying
            | Self::EnchantedBook
            | Self::Cake
            | Self::MushroomStew
            | Self::WaterBottle
            | Self::AwkwardPotion
            | Self::PotionHealing
            | Self::PotionSwiftness
            | Self::PotionStrength
            | Self::PotionFireResistance
            | Self::PotionNightVision
            | Self::PotionRegeneration
            | Self::PotionSlowFalling
            | Self::PotionWaterBreathing
            | Self::PotionInvisibility
            | Self::SplashPotionHarming => 1,
            Self::EmptyBucket | Self::EnderPearl | Self::EyeOfEnder => 16,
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
            Self::GoldSword | Self::GoldPickaxe | Self::GoldAxe | Self::GoldShovel => 64,
            Self::DiamondSword | Self::DiamondPickaxe | Self::DiamondAxe | Self::DiamondShovel => {
                1561
            }
            Self::NetheriteSword
            | Self::NetheritePickaxe
            | Self::NetheriteAxe
            | Self::NetheriteShovel => 2031,
            Self::ZaniteSword | Self::ZanitePickaxe | Self::ZaniteAxe | Self::ZaniteShovel => 750,
            Self::GravititeSword
            | Self::GravititePickaxe
            | Self::GravititeAxe
            | Self::GravititeShovel => 2250,
            Self::Bow => 384,
            Self::Crossbow => 465,
            Self::Trident => 500,
            Self::Shield => 336,
            Self::Elytra => 432,
            Self::FlintAndSteel => 64,
            Self::LeatherHelmet => 55,
            Self::LeatherChestplate => 80,
            Self::LeatherLeggings => 75,
            Self::LeatherBoots => 65,
            Self::GoldHelmet => 77,
            Self::GoldChestplate => 112,
            Self::GoldLeggings => 105,
            Self::GoldBoots => 91,
            Self::IronHelmet => 165,
            Self::IronChestplate => 240,
            Self::IronLeggings => 225,
            Self::IronBoots => 195,
            Self::ZaniteHelmet => 260,
            Self::ZaniteChestplate => 360,
            Self::ZaniteLeggings => 340,
            Self::ZaniteBoots => 290,
            Self::DiamondHelmet => 363,
            Self::DiamondChestplate => 528,
            Self::DiamondLeggings => 495,
            Self::DiamondBoots => 429,
            Self::NetheriteHelmet => 407,
            Self::NetheriteChestplate => 592,
            Self::NetheriteLeggings => 555,
            Self::NetheriteBoots => 481,
            Self::GravititeHelmet => 440,
            Self::GravititeChestplate => 640,
            Self::GravititeLeggings => 600,
            Self::GravititeBoots => 520,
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
            Self::GoldSword | Self::GoldPickaxe | Self::GoldAxe | Self::GoldShovel => {
                ToolTier::Gold
            }
            Self::DiamondSword | Self::DiamondPickaxe | Self::DiamondAxe | Self::DiamondShovel => {
                ToolTier::Diamond
            }
            Self::NetheriteSword
            | Self::NetheritePickaxe
            | Self::NetheriteAxe
            | Self::NetheriteShovel => ToolTier::Netherite,
            Self::ZaniteSword | Self::ZanitePickaxe | Self::ZaniteAxe | Self::ZaniteShovel => {
                ToolTier::Zanite
            }
            Self::GravititeSword
            | Self::GravititePickaxe
            | Self::GravititeAxe
            | Self::GravititeShovel => ToolTier::Gravitite,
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
            Self::WoodSword
            | Self::StoneSword
            | Self::IronSword
            | Self::GoldSword
            | Self::DiamondSword
            | Self::NetheriteSword
            | Self::ZaniteSword
            | Self::GravititeSword => ToolKind::Sword,
            Self::WoodPickaxe
            | Self::StonePickaxe
            | Self::IronPickaxe
            | Self::GoldPickaxe
            | Self::DiamondPickaxe
            | Self::NetheritePickaxe
            | Self::ZanitePickaxe
            | Self::GravititePickaxe => ToolKind::Pickaxe,
            Self::WoodAxe
            | Self::StoneAxe
            | Self::IronAxe
            | Self::GoldAxe
            | Self::DiamondAxe
            | Self::NetheriteAxe
            | Self::ZaniteAxe
            | Self::GravititeAxe => ToolKind::Axe,
            Self::WoodShovel
            | Self::StoneShovel
            | Self::IronShovel
            | Self::GoldShovel
            | Self::DiamondShovel
            | Self::NetheriteShovel
            | Self::ZaniteShovel
            | Self::GravititeShovel => ToolKind::Shovel,
            Self::Bow => ToolKind::Bow,
            Self::Crossbow => ToolKind::Crossbow,
            Self::Trident => ToolKind::Trident,
            Self::FlintAndSteel => ToolKind::FlintAndSteel,
            Self::Shield => ToolKind::Shield,
            Self::PotionHealing
            | Self::PotionSwiftness
            | Self::PotionStrength
            | Self::PotionFireResistance
            | Self::PotionNightVision
            | Self::PotionRegeneration
            | Self::PotionSlowFalling
            | Self::PotionWaterBreathing
            | Self::PotionInvisibility
            | Self::SplashPotionHarming => ToolKind::Potion,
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
            Self::GravititeSword => 12.0,
            Self::NetheriteSword | Self::GravititeAxe => 11.0,
            Self::NetheriteAxe | Self::Trident => 10.0,
            Self::DiamondSword | Self::ZaniteSword => 9.0,
            Self::DiamondAxe | Self::ZaniteAxe => 8.0,
            Self::IronSword | Self::NetheritePickaxe | Self::GravititePickaxe => 7.0,
            Self::IronAxe | Self::DiamondPickaxe | Self::ZanitePickaxe => 6.0,
            Self::StoneSword
            | Self::StoneAxe
            | Self::GoldSword
            | Self::DiamondShovel
            | Self::NetheriteShovel
            | Self::GravititeShovel => 5.0,
            Self::WoodSword | Self::IronPickaxe | Self::GoldAxe => 4.5,
            Self::WoodAxe | Self::StonePickaxe | Self::IronShovel | Self::ZaniteShovel => 4.0,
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
            Self::Apple | Self::ChorusFruit => Some((4.0, 2.0)),
            Self::Carrot | Self::MelonSlice | Self::RawFish => Some((3.0, 1.5)),
            Self::Bread | Self::CookedFish => Some((5.0, 2.5)),
            Self::RawBeef | Self::RawPorkchop | Self::RawChicken | Self::RawMutton => {
                Some((3.0, 1.0))
            }
            Self::CookedChicken | Self::CookedMutton | Self::MushroomStew => Some((6.0, 3.0)),
            Self::CookedSteak | Self::CookedPorkchop | Self::GoldenCarrot => Some((8.0, 4.0)),
            Self::Cake => Some((10.0, 4.0)),
            Self::GoldenApple => Some((6.0, 6.0)),
            Self::EnchantedGoldenApple => Some((10.0, 12.0)),
            Self::AmbrosiumShard => Some((2.0, 4.0)),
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
            Self::Apple | Self::ChorusFruit | Self::AmbrosiumShard => 2.4,
            Self::Carrot | Self::MelonSlice => 3.6,
            Self::Bread | Self::CookedFish => 6.0,
            Self::RawBeef | Self::RawPorkchop | Self::RawChicken | Self::RawMutton => 1.8,
            Self::CookedChicken | Self::CookedMutton | Self::MushroomStew => 7.2,
            Self::CookedSteak | Self::CookedPorkchop | Self::Cake => 12.8,
            Self::GoldenApple | Self::GoldenCarrot => 14.4,
            Self::EnchantedGoldenApple => 20.0,
            _ => 0.0,
        }
    }

    /// Returns the wearable armor slot if this item is armor or Elytra.
    ///
    /// # Returns
    ///
    /// - `Option<ArmorSlot>` - Target armor slot, or `None`.
    pub const fn armor_slot(self) -> Option<ArmorSlot> {
        match self {
            Self::LeatherHelmet
            | Self::IronHelmet
            | Self::GoldHelmet
            | Self::DiamondHelmet
            | Self::NetheriteHelmet
            | Self::ZaniteHelmet
            | Self::GravititeHelmet => Some(ArmorSlot::Helmet),
            Self::LeatherChestplate
            | Self::IronChestplate
            | Self::GoldChestplate
            | Self::DiamondChestplate
            | Self::NetheriteChestplate
            | Self::ZaniteChestplate
            | Self::GravititeChestplate
            | Self::Elytra => Some(ArmorSlot::Chestplate),
            Self::LeatherLeggings
            | Self::IronLeggings
            | Self::GoldLeggings
            | Self::DiamondLeggings
            | Self::NetheriteLeggings
            | Self::ZaniteLeggings
            | Self::GravititeLeggings => Some(ArmorSlot::Leggings),
            Self::LeatherBoots
            | Self::IronBoots
            | Self::GoldBoots
            | Self::DiamondBoots
            | Self::NetheriteBoots
            | Self::ZaniteBoots
            | Self::GravititeBoots => Some(ArmorSlot::Boots),
            _ => None,
        }
    }

    /// Returns armor defense points contributed while equipped (`0.0..=9.0`).
    ///
    /// # Returns
    ///
    /// - `f32` - Armor defense rating.
    pub const fn armor_points(self) -> f32 {
        match self {
            Self::LeatherHelmet | Self::LeatherBoots | Self::GoldBoots => 1.0,
            Self::LeatherLeggings
            | Self::IronHelmet
            | Self::IronBoots
            | Self::GoldHelmet
            | Self::Elytra => 2.0,
            Self::LeatherChestplate
            | Self::GoldLeggings
            | Self::DiamondHelmet
            | Self::DiamondBoots
            | Self::ZaniteHelmet
            | Self::ZaniteBoots => 3.0,
            Self::NetheriteHelmet
            | Self::NetheriteBoots
            | Self::GravititeHelmet
            | Self::GravititeBoots => 4.0,
            Self::IronLeggings | Self::GoldChestplate | Self::ZaniteLeggings => 5.0,
            Self::IronChestplate | Self::DiamondLeggings | Self::ZaniteChestplate => 6.0,
            Self::NetheriteLeggings | Self::GravititeLeggings => 7.0,
            Self::DiamondChestplate => 8.0,
            Self::NetheriteChestplate | Self::GravititeChestplate => 9.0,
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
            Self::Block(BlockId::GoldOre) | Self::Block(BlockId::NetherGoldOre) => {
                Some(Self::GoldIngot)
            }
            Self::Block(BlockId::AncientDebris) => Some(Self::NetheriteScrap),
            Self::Block(BlockId::NetherQuartzOre) => Some(Self::NetherQuartz),
            Self::Block(BlockId::Netherrack) => Some(Self::NetherBrickItem),
            Self::Block(BlockId::GravititeOre) => Some(Self::GravititeIngot),
            Self::Block(BlockId::Holystone) => Some(Self::Block(BlockId::HolystoneBricks)),
            Self::Block(BlockId::Sand) => Some(Self::Block(BlockId::Glass)),
            Self::Block(BlockId::Cobblestone) => Some(Self::Block(BlockId::Stone)),
            Self::Block(BlockId::Clay) => Some(Self::Block(BlockId::Brick)),
            Self::Block(BlockId::OakLog)
            | Self::Block(BlockId::BirchLog)
            | Self::Block(BlockId::SpruceLog)
            | Self::Block(BlockId::CherryLog)
            | Self::Block(BlockId::GoldenOakLog)
            | Self::Block(BlockId::SkyrootLog) => Some(Self::Charcoal),
            Self::ChorusFruit => Some(Self::PoppedChorusFruit),
            Self::RawBeef => Some(Self::CookedSteak),
            Self::RawPorkchop => Some(Self::CookedPorkchop),
            Self::RawChicken => Some(Self::CookedChicken),
            Self::RawMutton => Some(Self::CookedMutton),
            Self::RawFish => Some(Self::CookedFish),
            _ => None,
        }
    }

    /// Returns whether this item qualifies for 2x fast ore smelting in a Blast Furnace.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for raw ores and mineral blocks.
    pub const fn is_ore_smeltable(self) -> bool {
        matches!(
            self,
            Self::RawIron
                | Self::Block(BlockId::IronOre)
                | Self::Block(BlockId::GoldOre)
                | Self::Block(BlockId::NetherGoldOre)
                | Self::Block(BlockId::AncientDebris)
                | Self::Block(BlockId::NetherQuartzOre)
                | Self::Block(BlockId::GravititeOre)
        )
    }

    /// Returns whether this item qualifies for 2x fast culinary cooking in a Smoker.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for raw meats and fish.
    pub const fn is_food_smeltable(self) -> bool {
        matches!(
            self,
            Self::RawBeef | Self::RawPorkchop | Self::RawChicken | Self::RawMutton | Self::RawFish
        )
    }

    /// Returns furnace burn duration in seconds when consumed as fuel (`0.0` if non-fuel).
    ///
    /// # Returns
    ///
    /// - `f32` - Burn duration in seconds.
    pub const fn fuel_seconds(self) -> f32 {
        match self {
            Self::LavaBucket => 1000.0,
            Self::BlazeRod => 120.0,
            Self::Coal | Self::Charcoal | Self::AmbrosiumShard => 80.0,
            Self::Block(BlockId::OakPlanks)
            | Self::Block(BlockId::BirchPlanks)
            | Self::Block(BlockId::SprucePlanks)
            | Self::Block(BlockId::CherryPlanks)
            | Self::Block(BlockId::GoldenOakPlanks)
            | Self::Block(BlockId::OakLog)
            | Self::Block(BlockId::BirchLog)
            | Self::Block(BlockId::SpruceLog)
            | Self::Block(BlockId::CherryLog)
            | Self::Block(BlockId::GoldenOakLog)
            | Self::Block(BlockId::SkyrootLog)
            | Self::Block(BlockId::CraftingTable)
            | Self::Block(BlockId::Chest)
            | Self::Block(BlockId::Bookshelf) => 15.0,
            Self::Stick => 5.0,
            _ => 0.0,
        }
    }

    /// Returns whether this item is a drinkable or splash brewed potion.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for completed effect potions.
    pub const fn is_potion(self) -> bool {
        matches!(self.tool_kind(), ToolKind::Potion)
    }

    /// Returns whether this item can receive arcane enchantments at an Enchanting Table.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for tools, weapons, bows, crossbows, tridents, armor, or plain books.
    pub const fn is_enchantable(self) -> bool {
        self.armor_slot().is_some()
            || matches!(
                self.tool_kind(),
                ToolKind::Sword
                    | ToolKind::Pickaxe
                    | ToolKind::Axe
                    | ToolKind::Shovel
                    | ToolKind::Bow
                    | ToolKind::Crossbow
                    | ToolKind::Trident
            )
            || matches!(self, Self::Book)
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
            51 => Self::NetherPortal,
            52 => Self::HeavenPortal,
            53 => Self::EndPortal,
            54 => Self::Netherrack,
            55 => Self::SoulSand,
            56 => Self::SoulSoil,
            57 => Self::Basalt,
            58 => Self::Blackstone,
            59 => Self::NetherBricks,
            60 => Self::MagmaBlock,
            61 => Self::NetherQuartzOre,
            62 => Self::NetherGoldOre,
            63 => Self::AncientDebris,
            64 => Self::CrimsonNylium,
            65 => Self::CrimsonStem,
            66 => Self::NetherWartBlock,
            67 => Self::WarpedNylium,
            68 => Self::WarpedStem,
            69 => Self::WarpedWartBlock,
            70 => Self::AetherGrass,
            71 => Self::AetherDirt,
            72 => Self::Holystone,
            73 => Self::HolystoneBricks,
            74 => Self::GoldenOakLog,
            75 => Self::GoldenOakLeaves,
            76 => Self::GoldenOakPlanks,
            77 => Self::SkyrootLog,
            78 => Self::SkyrootLeaves,
            79 => Self::BlueAercloud,
            80 => Self::GoldAercloud,
            81 => Self::AmbrosiumOre,
            82 => Self::ZaniteOre,
            83 => Self::GravititeOre,
            84 => Self::AetherMarble,
            85 => Self::Sunstone,
            86 => Self::EndStone,
            87 => Self::EndStoneBricks,
            88 => Self::PurpurBlock,
            89 => Self::ChorusPlant,
            90 => Self::ChorusFlower,
            91 => Self::EndRod,
            92 => Self::EndPortalFrame,
            93 => Self::EndPortalFrameLit,
            94 => Self::EndCrystal,
            95 => Self::DragonEgg,
            96 => Self::Sculk,
            97 => Self::MossBlock,
            98 => Self::Bookshelf,
            99 => Self::EnchantingTable,
            100 => Self::BrewingStand,
            101 => Self::Anvil,
            102 => Self::SmithingTable,
            103 => Self::Stonecutter,
            104 => Self::BlastFurnace,
            105 => Self::Smoker,
            106 => Self::Beacon,
            107 => Self::EnderChest,
            108 => Self::ShulkerBox,
            109 => Self::SoulTorch,
            110 => Self::Campfire,
            111 => Self::RedstoneBlock,
            112 => Self::Piston,
            113 => Self::Rail,
            114 => Self::EmeraldOre,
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

    /// Returns whether this block is a dimensional portal vortex block.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for Nether, Heaven, and End portal blocks.
    pub const fn is_portal(self) -> bool {
        matches!(
            self,
            Self::NetherPortal | Self::HeavenPortal | Self::EndPortal
        )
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
    /// - `bool` - `true` for all leaf block variants across dimensions.
    pub const fn is_foliage(self) -> bool {
        matches!(
            self,
            Self::OakLeaves
                | Self::CherryLeaves
                | Self::BirchLeaves
                | Self::SpruceLeaves
                | Self::GoldenOakLeaves
                | Self::SkyrootLeaves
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

    /// Returns whether right-clicking this block opens a station UI or triggers a special action.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for all interactive crafting, smelting, brewing, enchanting, and storage blocks.
    pub const fn is_interactive(self) -> bool {
        matches!(
            self,
            Self::CraftingTable
                | Self::Furnace
                | Self::LitFurnace
                | Self::BlastFurnace
                | Self::Smoker
                | Self::Chest
                | Self::EnderChest
                | Self::ShulkerBox
                | Self::Bed
                | Self::EnchantingTable
                | Self::BrewingStand
                | Self::Anvil
                | Self::SmithingTable
                | Self::Stonecutter
                | Self::EndPortalFrame
        )
    }

    /// Returns whether entities collide solidly with this block.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for solid blocks excluding air, liquids, portals, torches, rails, and flora.
    pub const fn is_solid(self) -> bool {
        !matches!(
            self,
            Self::Air
                | Self::Water
                | Self::Lava
                | Self::Torch
                | Self::SoulTorch
                | Self::Rail
                | Self::TallGrass
                | Self::Poppy
                | Self::Dandelion
                | Self::NetherPortal
                | Self::HeavenPortal
                | Self::EndPortal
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
                | Self::SoulTorch
                | Self::Rail
                | Self::TallGrass
                | Self::Poppy
                | Self::Dandelion
                | Self::NetherPortal
                | Self::HeavenPortal
                | Self::EndPortal
                | Self::BlueAercloud
                | Self::GoldAercloud
                | Self::EndRod
                | Self::EndCrystal
                | Self::DragonEgg
                | Self::BrewingStand
                | Self::Beacon
        )
    }

    /// Returns whether players can mine and break this block.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for breakable blocks.
    pub const fn is_breakable(self) -> bool {
        !matches!(
            self,
            Self::Air
                | Self::Bedrock
                | Self::Water
                | Self::Lava
                | Self::NetherPortal
                | Self::HeavenPortal
                | Self::EndPortal
                | Self::EndPortalFrame
                | Self::EndPortalFrameLit
        )
    }

    /// Returns the voxel block-light emission level in `0..=15` for BFS light propagation.
    ///
    /// # Returns
    ///
    /// - `u8` - Light level in `0..=15`.
    pub const fn light_emission(self) -> u8 {
        match self {
            Self::Glowstone
            | Self::Lantern
            | Self::Lava
            | Self::Sunstone
            | Self::Beacon
            | Self::EndPortal => 15,
            Self::Torch | Self::EndRod | Self::Campfire | Self::HeavenPortal => 14,
            Self::LitFurnace | Self::NetherPortal | Self::EndCrystal => 13,
            Self::SoulTorch | Self::BlastFurnace | Self::Smoker => 12,
            Self::EndPortalFrameLit => 8,
            Self::Amethyst
            | Self::AmbrosiumOre
            | Self::EnchantingTable
            | Self::EnderChest
            | Self::RedstoneBlock => 7,
            Self::MagmaBlock | Self::ChorusFlower => 6,
            Self::RedstoneOre | Self::GoldenOakLeaves | Self::BrewingStand | Self::DragonEgg => 5,
            Self::Sculk => 4,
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
            | Self::SoulTorch
            | Self::Rail
            | Self::TallGrass
            | Self::Poppy
            | Self::Dandelion
            | Self::NetherPortal
            | Self::HeavenPortal
            | Self::EndPortal
            | Self::EndRod
            | Self::EndCrystal
            | Self::BrewingStand
            | Self::Beacon => 0,
            Self::OakLeaves
            | Self::CherryLeaves
            | Self::BirchLeaves
            | Self::SpruceLeaves
            | Self::GoldenOakLeaves
            | Self::SkyrootLeaves
            | Self::BlueAercloud
            | Self::GoldAercloud => 1,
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
            Self::Glowstone | Self::Sunstone => [1.0, 0.86, 0.50],
            Self::Lantern | Self::Campfire => [1.0, 0.74, 0.34],
            Self::Torch => [1.0, 0.70, 0.30],
            Self::SoulTorch => [0.22, 0.88, 0.96],
            Self::LitFurnace | Self::BlastFurnace | Self::Smoker => [1.0, 0.56, 0.18],
            Self::Lava | Self::MagmaBlock => [1.0, 0.34, 0.06],
            Self::NetherPortal | Self::EndCrystal => [0.76, 0.24, 0.98],
            Self::HeavenPortal => [0.36, 0.88, 1.0],
            Self::EndPortal | Self::EnderChest => [0.28, 0.16, 0.58],
            Self::Amethyst | Self::ChorusFlower | Self::DragonEgg => [0.56, 0.24, 0.82],
            Self::EndRod | Self::Beacon => [0.94, 0.96, 1.0],
            Self::AmbrosiumOre | Self::GoldenOakLeaves => [0.98, 0.84, 0.26],
            Self::EndPortalFrameLit => [0.26, 0.88, 0.62],
            Self::Sculk => [0.08, 0.54, 0.62],
            Self::RedstoneOre | Self::RedstoneBlock => [0.82, 0.14, 0.12],
            Self::EnchantingTable | Self::BrewingStand => [0.68, 0.42, 0.96],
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
            | Self::EmeraldOre
            | Self::Deepslate
            | Self::Amethyst
            | Self::Obsidian
            | Self::Lantern
            | Self::Ice
            | Self::Sandstone
            | Self::Furnace
            | Self::LitFurnace
            | Self::BlastFurnace
            | Self::Smoker
            | Self::Netherrack
            | Self::Basalt
            | Self::Blackstone
            | Self::NetherBricks
            | Self::MagmaBlock
            | Self::NetherQuartzOre
            | Self::NetherGoldOre
            | Self::AncientDebris
            | Self::CrimsonNylium
            | Self::WarpedNylium
            | Self::Holystone
            | Self::HolystoneBricks
            | Self::AmbrosiumOre
            | Self::ZaniteOre
            | Self::GravititeOre
            | Self::AetherMarble
            | Self::Sunstone
            | Self::EndStone
            | Self::EndStoneBricks
            | Self::PurpurBlock
            | Self::EnchantingTable
            | Self::BrewingStand
            | Self::Anvil
            | Self::Stonecutter
            | Self::Beacon
            | Self::EnderChest
            | Self::ShulkerBox
            | Self::RedstoneBlock
            | Self::Piston
            | Self::Rail => ToolKind::Pickaxe,
            Self::OakLog
            | Self::OakPlanks
            | Self::CherryLog
            | Self::CherryPlanks
            | Self::BirchLog
            | Self::BirchPlanks
            | Self::SpruceLog
            | Self::SprucePlanks
            | Self::CrimsonStem
            | Self::WarpedStem
            | Self::GoldenOakLog
            | Self::GoldenOakPlanks
            | Self::SkyrootLog
            | Self::ChorusPlant
            | Self::CraftingTable
            | Self::Chest
            | Self::Bed
            | Self::Bookshelf
            | Self::SmithingTable
            | Self::Campfire => ToolKind::Axe,
            Self::Grass
            | Self::Dirt
            | Self::Sand
            | Self::Gravel
            | Self::Snow
            | Self::Clay
            | Self::SoulSand
            | Self::SoulSoil
            | Self::AetherGrass
            | Self::AetherDirt
            | Self::MossBlock
            | Self::Sculk => ToolKind::Shovel,
            Self::OakLeaves
            | Self::CherryLeaves
            | Self::BirchLeaves
            | Self::SpruceLeaves
            | Self::GoldenOakLeaves
            | Self::SkyrootLeaves
            | Self::NetherWartBlock
            | Self::WarpedWartBlock => ToolKind::Sword,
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
            Self::Obsidian | Self::AncientDebris | Self::GravititeOre => ToolTier::Diamond,
            Self::GoldOre
            | Self::DiamondOre
            | Self::RedstoneOre
            | Self::EmeraldOre
            | Self::ZaniteOre => ToolTier::Iron,
            Self::IronOre | Self::LapisOre | Self::CopperBlock | Self::NetherGoldOre => {
                ToolTier::Stone
            }
            Self::Stone
            | Self::Cobblestone
            | Self::CoalOre
            | Self::Deepslate
            | Self::Sandstone
            | Self::Brick
            | Self::TuffBricks
            | Self::Furnace
            | Self::LitFurnace
            | Self::BlastFurnace
            | Self::Smoker
            | Self::Netherrack
            | Self::Basalt
            | Self::Blackstone
            | Self::NetherBricks
            | Self::NetherQuartzOre
            | Self::Holystone
            | Self::HolystoneBricks
            | Self::AmbrosiumOre
            | Self::AetherMarble
            | Self::EndStone
            | Self::EndStoneBricks
            | Self::PurpurBlock => ToolTier::Wood,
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
            Self::Torch
                | Self::SoulTorch
                | Self::TallGrass
                | Self::Poppy
                | Self::Dandelion
                | Self::Tnt
                | Self::EndRod
                | Self::EndCrystal
                | Self::ChorusFlower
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
            | Self::SoulSand
            | Self::SoulSoil
            | Self::AetherGrass
            | Self::AetherDirt
            | Self::MossBlock
            | Self::Sculk
            | Self::BlueAercloud
            | Self::GoldAercloud
            | Self::OakLeaves
            | Self::CherryLeaves
            | Self::BirchLeaves
            | Self::SpruceLeaves
            | Self::GoldenOakLeaves
            | Self::SkyrootLeaves
            | Self::Netherrack => 0.42,
            Self::Glass | Self::Ice | Self::Glowstone | Self::Rail => 0.30,
            Self::OakLog
            | Self::OakPlanks
            | Self::CherryLog
            | Self::CherryPlanks
            | Self::BirchLog
            | Self::BirchPlanks
            | Self::SpruceLog
            | Self::SprucePlanks
            | Self::CrimsonStem
            | Self::WarpedStem
            | Self::GoldenOakLog
            | Self::GoldenOakPlanks
            | Self::SkyrootLog
            | Self::ChorusPlant
            | Self::CraftingTable
            | Self::Chest
            | Self::Bed
            | Self::Bookshelf
            | Self::SmithingTable
            | Self::Campfire => 0.85,
            Self::Stone
            | Self::Cobblestone
            | Self::Sandstone
            | Self::Brick
            | Self::TuffBricks
            | Self::Lantern
            | Self::Furnace
            | Self::LitFurnace
            | Self::BlastFurnace
            | Self::Smoker
            | Self::CoalOre
            | Self::Basalt
            | Self::Blackstone
            | Self::NetherBricks
            | Self::MagmaBlock
            | Self::Holystone
            | Self::HolystoneBricks
            | Self::AetherMarble
            | Self::EndStone
            | Self::EndStoneBricks
            | Self::PurpurBlock
            | Self::Stonecutter
            | Self::BrewingStand
            | Self::ShulkerBox
            | Self::RedstoneBlock
            | Self::Piston => 1.35,
            Self::IronOre
            | Self::LapisOre
            | Self::CopperBlock
            | Self::GoldOre
            | Self::DiamondOre
            | Self::RedstoneOre
            | Self::EmeraldOre
            | Self::NetherQuartzOre
            | Self::NetherGoldOre
            | Self::AmbrosiumOre
            | Self::ZaniteOre
            | Self::GravititeOre
            | Self::Deepslate
            | Self::Amethyst
            | Self::Sunstone
            | Self::Anvil
            | Self::Beacon
            | Self::DragonEgg => 1.85,
            Self::Obsidian | Self::AncientDebris | Self::EnchantingTable | Self::EnderChest => 4.20,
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
            | Self::AetherGrass
            | Self::AetherDirt
            | Self::MossBlock
            | Self::BlueAercloud
            | Self::GoldAercloud
            | Self::OakLeaves
            | Self::CherryLeaves
            | Self::BirchLeaves
            | Self::SpruceLeaves
            | Self::GoldenOakLeaves
            | Self::SkyrootLeaves
            | Self::NetherWartBlock
            | Self::WarpedWartBlock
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
            | Self::CrimsonStem
            | Self::WarpedStem
            | Self::GoldenOakLog
            | Self::GoldenOakPlanks
            | Self::SkyrootLog
            | Self::CraftingTable
            | Self::Chest
            | Self::Bed
            | Self::Bookshelf
            | Self::SmithingTable
            | Self::Torch
            | Self::SoulTorch
            | Self::Campfire => SoundMaterial::Wood,
            Self::Sand | Self::Gravel | Self::Clay | Self::SoulSand | Self::SoulSoil => {
                SoundMaterial::Sand
            }
            Self::Glass | Self::Ice | Self::Glowstone | Self::Beacon | Self::EndRod => {
                SoundMaterial::Glass
            }
            Self::Water | Self::Lava => SoundMaterial::Water,
            Self::Amethyst
            | Self::NetherPortal
            | Self::HeavenPortal
            | Self::EndPortal
            | Self::EndCrystal
            | Self::Sculk
            | Self::ZaniteOre
            | Self::GravititeOre => SoundMaterial::Amethyst,
            Self::CopperBlock
            | Self::Lantern
            | Self::Anvil
            | Self::BrewingStand
            | Self::Rail
            | Self::Piston => SoundMaterial::Metal,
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
            Self::NetherPortal => NAME_NETHER_PORTAL,
            Self::HeavenPortal => NAME_HEAVEN_PORTAL,
            Self::EndPortal => NAME_END_PORTAL,
            Self::Netherrack => NAME_NETHERRACK,
            Self::SoulSand => NAME_SOUL_SAND,
            Self::SoulSoil => NAME_SOUL_SOIL,
            Self::Basalt => NAME_BASALT,
            Self::Blackstone => NAME_BLACKSTONE,
            Self::NetherBricks => NAME_NETHER_BRICKS,
            Self::MagmaBlock => NAME_MAGMA_BLOCK,
            Self::NetherQuartzOre => NAME_NETHER_QUARTZ_ORE,
            Self::NetherGoldOre => NAME_NETHER_GOLD_ORE,
            Self::AncientDebris => NAME_ANCIENT_DEBRIS,
            Self::CrimsonNylium => NAME_CRIMSON_NYLIUM,
            Self::CrimsonStem => NAME_CRIMSON_STEM,
            Self::NetherWartBlock => NAME_NETHER_WART_BLOCK,
            Self::WarpedNylium => NAME_WARPED_NYLIUM,
            Self::WarpedStem => NAME_WARPED_STEM,
            Self::WarpedWartBlock => NAME_WARPED_WART_BLOCK,
            Self::AetherGrass => NAME_AETHER_GRASS,
            Self::AetherDirt => NAME_AETHER_DIRT,
            Self::Holystone => NAME_HOLYSTONE,
            Self::HolystoneBricks => NAME_HOLYSTONE_BRICKS,
            Self::GoldenOakLog => NAME_GOLDEN_OAK_LOG,
            Self::GoldenOakLeaves => NAME_GOLDEN_OAK_LEAVES,
            Self::GoldenOakPlanks => NAME_GOLDEN_OAK_PLANKS,
            Self::SkyrootLog => NAME_SKYROOT_LOG,
            Self::SkyrootLeaves => NAME_SKYROOT_LEAVES,
            Self::BlueAercloud => NAME_BLUE_AERCLOUD,
            Self::GoldAercloud => NAME_GOLD_AERCLOUD,
            Self::AmbrosiumOre => NAME_AMBROSIUM_ORE,
            Self::ZaniteOre => NAME_ZANITE_ORE,
            Self::GravititeOre => NAME_GRAVITITE_ORE,
            Self::AetherMarble => NAME_AETHER_MARBLE,
            Self::Sunstone => NAME_SUNSTONE,
            Self::EndStone => NAME_END_STONE,
            Self::EndStoneBricks => NAME_END_STONE_BRICKS,
            Self::PurpurBlock => NAME_PURPUR_BLOCK,
            Self::ChorusPlant => NAME_CHORUS_PLANT,
            Self::ChorusFlower => NAME_CHORUS_FLOWER,
            Self::EndRod => NAME_END_ROD,
            Self::EndPortalFrame => NAME_END_PORTAL_FRAME,
            Self::EndPortalFrameLit => NAME_END_PORTAL_FRAME_LIT,
            Self::EndCrystal => NAME_END_CRYSTAL,
            Self::DragonEgg => NAME_DRAGON_EGG,
            Self::Sculk => NAME_SCULK,
            Self::MossBlock => NAME_MOSS_BLOCK,
            Self::Bookshelf => NAME_BOOKSHELF,
            Self::EnchantingTable => NAME_ENCHANTING_TABLE,
            Self::BrewingStand => NAME_BREWING_STAND,
            Self::Anvil => NAME_ANVIL,
            Self::SmithingTable => NAME_SMITHING_TABLE,
            Self::Stonecutter => NAME_STONECUTTER,
            Self::BlastFurnace => NAME_BLAST_FURNACE,
            Self::Smoker => NAME_SMOKER,
            Self::Beacon => NAME_BEACON,
            Self::EnderChest => NAME_ENDER_CHEST,
            Self::ShulkerBox => NAME_SHULKER_BOX,
            Self::SoulTorch => NAME_SOUL_TORCH,
            Self::Campfire => NAME_CAMPFIRE,
            Self::RedstoneBlock => NAME_REDSTONE_BLOCK,
            Self::Piston => NAME_PISTON,
            Self::Rail => NAME_RAIL,
            Self::EmeraldOre => NAME_EMERALD_ORE,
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
            | Self::TallGrass
            | Self::NetherPortal
            | Self::HeavenPortal
            | Self::EndPortal
            | Self::EndCrystal => None,
            Self::Grass => Some(HotbarItem::Block(Self::Dirt)),
            Self::AetherGrass => Some(HotbarItem::Block(Self::AetherDirt)),
            Self::Stone => Some(HotbarItem::Block(Self::Cobblestone)),
            Self::LitFurnace => Some(HotbarItem::Block(Self::Furnace)),
            Self::CoalOre => Some(HotbarItem::Coal),
            Self::IronOre => Some(HotbarItem::RawIron),
            Self::DiamondOre => Some(HotbarItem::Diamond),
            Self::EmeraldOre => Some(HotbarItem::Emerald),
            Self::RedstoneOre => Some(HotbarItem::Redstone),
            Self::LapisOre => Some(HotbarItem::LapisLazuli),
            Self::NetherQuartzOre => Some(HotbarItem::NetherQuartz),
            Self::NetherGoldOre => Some(HotbarItem::GoldIngot),
            Self::AmbrosiumOre => Some(HotbarItem::AmbrosiumShard),
            Self::ZaniteOre => Some(HotbarItem::ZaniteGem),
            Self::Glowstone => Some(HotbarItem::GlowstoneDust),
            Self::NetherWartBlock => Some(HotbarItem::NetherWart),
            Self::ChorusPlant | Self::ChorusFlower => Some(HotbarItem::ChorusFruit),
            Self::Bookshelf => Some(HotbarItem::Book),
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
            Self::OakLeaves
            | Self::CherryLeaves
            | Self::BirchLeaves
            | Self::SpruceLeaves
            | Self::SkyrootLeaves => {
                if seed.is_multiple_of(4) {
                    Some(HotbarItem::Apple)
                } else if seed.is_multiple_of(7) {
                    Some(HotbarItem::Stick)
                } else {
                    Some(HotbarItem::Block(self))
                }
            }
            Self::GoldenOakLeaves => {
                if seed.is_multiple_of(5) {
                    Some(HotbarItem::GoldenApple)
                } else {
                    Some(HotbarItem::AmbrosiumShard)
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
