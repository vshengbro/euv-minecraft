use super::*;

/// Inherent implementation of [`MobKind`].
impl MobKind {
    /// Returns the complete ordered roster of all 43 mob and boss species.
    ///
    /// # Returns
    ///
    /// - `&'static [MobKind; 43]` - Slice containing every [`MobKind`] variant.
    pub const fn all() -> &'static [MobKind; 43] {
        &ALL_MOB_KINDS
    }

    /// Returns the behavioral faction governing AI hostility and interaction.
    ///
    /// # Returns
    ///
    /// - `MobFaction` - Species faction classification.
    pub const fn faction(self) -> MobFaction {
        match self {
            Self::Sheep
            | Self::Cow
            | Self::Pig
            | Self::Chicken
            | Self::Fox
            | Self::Squid
            | Self::Turtle
            | Self::Strider
            | Self::Moa
            | Self::Aerwhale => MobFaction::Passive,
            Self::Wolf | Self::Horse | Self::Cat => MobFaction::Tameable,
            Self::Villager => MobFaction::Trader,
            Self::IronGolem
            | Self::Bee
            | Self::Dolphin
            | Self::Piglin
            | Self::ZombifiedPiglin
            | Self::Valkyrie
            | Self::Enderman => MobFaction::Neutral,
            Self::Zombie
            | Self::Skeleton
            | Self::Creeper
            | Self::Spider
            | Self::CaveSpider
            | Self::Witch
            | Self::Slime
            | Self::Phantom
            | Self::Drowned
            | Self::Pillager
            | Self::Warden
            | Self::Ghast
            | Self::Blaze
            | Self::MagmaCube
            | Self::WitherSkeleton
            | Self::Hoglin
            | Self::Zephyr
            | Self::Shulker
            | Self::Endermite => MobFaction::Hostile,
            Self::Wither | Self::SunSpirit | Self::EnderDragon => MobFaction::Boss,
        }
    }

    /// Returns whether this mob species is hostile toward the player on sight.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for hostile enemies and dimensional bosses.
    pub const fn is_hostile(self) -> bool {
        match self {
            Self::Sheep
            | Self::Cow
            | Self::Pig
            | Self::Chicken
            | Self::Wolf
            | Self::Horse
            | Self::Cat
            | Self::Villager
            | Self::IronGolem
            | Self::Bee
            | Self::Fox
            | Self::Squid
            | Self::Dolphin
            | Self::Turtle
            | Self::Piglin
            | Self::ZombifiedPiglin
            | Self::Strider
            | Self::Moa
            | Self::Aerwhale
            | Self::Valkyrie
            | Self::Enderman => false,
            Self::Zombie
            | Self::Skeleton
            | Self::Creeper
            | Self::Spider
            | Self::CaveSpider
            | Self::Witch
            | Self::Slime
            | Self::Phantom
            | Self::Drowned
            | Self::Pillager
            | Self::Warden
            | Self::Ghast
            | Self::Blaze
            | Self::MagmaCube
            | Self::WitherSkeleton
            | Self::Hoglin
            | Self::Wither
            | Self::Zephyr
            | Self::SunSpirit
            | Self::Shulker
            | Self::Endermite
            | Self::EnderDragon => true,
        }
    }

    /// Returns whether this species is a legendary dimensional Boss.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for Wither, Sun Spirit, and Ender Dragon.
    pub const fn is_boss(self) -> bool {
        match self {
            Self::Wither | Self::SunSpirit | Self::EnderDragon => true,
            Self::Sheep
            | Self::Cow
            | Self::Pig
            | Self::Chicken
            | Self::Wolf
            | Self::Zombie
            | Self::Skeleton
            | Self::Creeper
            | Self::Spider
            | Self::Horse
            | Self::Cat
            | Self::Villager
            | Self::IronGolem
            | Self::Bee
            | Self::Fox
            | Self::Squid
            | Self::Dolphin
            | Self::Turtle
            | Self::CaveSpider
            | Self::Witch
            | Self::Slime
            | Self::Phantom
            | Self::Drowned
            | Self::Pillager
            | Self::Warden
            | Self::Piglin
            | Self::ZombifiedPiglin
            | Self::Ghast
            | Self::Blaze
            | Self::MagmaCube
            | Self::WitherSkeleton
            | Self::Strider
            | Self::Hoglin
            | Self::Moa
            | Self::Aerwhale
            | Self::Zephyr
            | Self::Valkyrie
            | Self::Enderman
            | Self::Shulker
            | Self::Endermite => false,
        }
    }

    /// Returns whether this species uses free 3D aerial locomotion.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for flying or hovering creatures and aerial bosses.
    pub const fn is_flying(self) -> bool {
        match self {
            Self::Bee
            | Self::Phantom
            | Self::Ghast
            | Self::Blaze
            | Self::Wither
            | Self::Aerwhale
            | Self::Zephyr
            | Self::Valkyrie
            | Self::SunSpirit
            | Self::EnderDragon => true,
            Self::Sheep
            | Self::Cow
            | Self::Pig
            | Self::Chicken
            | Self::Wolf
            | Self::Zombie
            | Self::Skeleton
            | Self::Creeper
            | Self::Spider
            | Self::Horse
            | Self::Cat
            | Self::Villager
            | Self::IronGolem
            | Self::Fox
            | Self::Squid
            | Self::Dolphin
            | Self::Turtle
            | Self::CaveSpider
            | Self::Witch
            | Self::Slime
            | Self::Drowned
            | Self::Pillager
            | Self::Warden
            | Self::Piglin
            | Self::ZombifiedPiglin
            | Self::MagmaCube
            | Self::WitherSkeleton
            | Self::Strider
            | Self::Hoglin
            | Self::Moa
            | Self::Enderman
            | Self::Shulker
            | Self::Endermite => false,
        }
    }

    /// Returns whether this species is adapted for aquatic swimming locomotion.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for Squid, Dolphin, Turtle, and Drowned.
    pub const fn is_aquatic(self) -> bool {
        match self {
            Self::Squid | Self::Dolphin | Self::Turtle | Self::Drowned => true,
            Self::Sheep
            | Self::Cow
            | Self::Pig
            | Self::Chicken
            | Self::Wolf
            | Self::Zombie
            | Self::Skeleton
            | Self::Creeper
            | Self::Spider
            | Self::Horse
            | Self::Cat
            | Self::Villager
            | Self::IronGolem
            | Self::Bee
            | Self::Fox
            | Self::CaveSpider
            | Self::Witch
            | Self::Slime
            | Self::Phantom
            | Self::Pillager
            | Self::Warden
            | Self::Piglin
            | Self::ZombifiedPiglin
            | Self::Ghast
            | Self::Blaze
            | Self::MagmaCube
            | Self::WitherSkeleton
            | Self::Strider
            | Self::Hoglin
            | Self::Wither
            | Self::Moa
            | Self::Aerwhale
            | Self::Zephyr
            | Self::Valkyrie
            | Self::SunSpirit
            | Self::Enderman
            | Self::Shulker
            | Self::Endermite
            | Self::EnderDragon => false,
        }
    }

    /// Returns whether this species is immune to fire, lava, and sunlight burning.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for Nether fauna, Sun Spirit, and Ender Dragon.
    pub const fn is_fire_immune(self) -> bool {
        match self {
            Self::Piglin
            | Self::ZombifiedPiglin
            | Self::Ghast
            | Self::Blaze
            | Self::MagmaCube
            | Self::WitherSkeleton
            | Self::Strider
            | Self::Hoglin
            | Self::Wither
            | Self::SunSpirit
            | Self::EnderDragon => true,
            Self::Sheep
            | Self::Cow
            | Self::Pig
            | Self::Chicken
            | Self::Wolf
            | Self::Zombie
            | Self::Skeleton
            | Self::Creeper
            | Self::Spider
            | Self::Horse
            | Self::Cat
            | Self::Villager
            | Self::IronGolem
            | Self::Bee
            | Self::Fox
            | Self::Squid
            | Self::Dolphin
            | Self::Turtle
            | Self::CaveSpider
            | Self::Witch
            | Self::Slime
            | Self::Phantom
            | Self::Drowned
            | Self::Pillager
            | Self::Warden
            | Self::Moa
            | Self::Aerwhale
            | Self::Zephyr
            | Self::Valkyrie
            | Self::Enderman
            | Self::Shulker
            | Self::Endermite => false,
        }
    }

    /// Returns the home dimension where this species naturally spawns.
    ///
    /// # Returns
    ///
    /// - `DimensionId` - Native realm identifier.
    pub const fn native_dimension(self) -> DimensionId {
        match self {
            Self::Sheep
            | Self::Cow
            | Self::Pig
            | Self::Chicken
            | Self::Wolf
            | Self::Zombie
            | Self::Skeleton
            | Self::Creeper
            | Self::Spider
            | Self::Horse
            | Self::Cat
            | Self::Villager
            | Self::IronGolem
            | Self::Bee
            | Self::Fox
            | Self::Squid
            | Self::Dolphin
            | Self::Turtle
            | Self::CaveSpider
            | Self::Witch
            | Self::Slime
            | Self::Phantom
            | Self::Drowned
            | Self::Pillager
            | Self::Warden => DimensionId::Overworld,
            Self::Piglin
            | Self::ZombifiedPiglin
            | Self::Ghast
            | Self::Blaze
            | Self::MagmaCube
            | Self::WitherSkeleton
            | Self::Strider
            | Self::Hoglin
            | Self::Wither => DimensionId::Nether,
            Self::Moa | Self::Aerwhale | Self::Zephyr | Self::Valkyrie | Self::SunSpirit => {
                DimensionId::Heaven
            }
            Self::Enderman | Self::Shulker | Self::Endermite | Self::EnderDragon => {
                DimensionId::End
            }
        }
    }

    /// Returns the HUD Boss Bar visual style when this species displays a top boss bar.
    ///
    /// # Returns
    ///
    /// - `Option<BossBarStyle>` - Boss bar style for bosses and Warden, or `None`.
    pub const fn boss_bar_style(self) -> Option<BossBarStyle> {
        match self {
            Self::EnderDragon => Some(BossBarStyle::EnderDragon),
            Self::Wither => Some(BossBarStyle::Wither),
            Self::SunSpirit => Some(BossBarStyle::SunSpirit),
            Self::Warden => Some(BossBarStyle::Warden),
            Self::Sheep
            | Self::Cow
            | Self::Pig
            | Self::Chicken
            | Self::Wolf
            | Self::Zombie
            | Self::Skeleton
            | Self::Creeper
            | Self::Spider
            | Self::Horse
            | Self::Cat
            | Self::Villager
            | Self::IronGolem
            | Self::Bee
            | Self::Fox
            | Self::Squid
            | Self::Dolphin
            | Self::Turtle
            | Self::CaveSpider
            | Self::Witch
            | Self::Slime
            | Self::Phantom
            | Self::Drowned
            | Self::Pillager
            | Self::Piglin
            | Self::ZombifiedPiglin
            | Self::Ghast
            | Self::Blaze
            | Self::MagmaCube
            | Self::WitherSkeleton
            | Self::Strider
            | Self::Hoglin
            | Self::Moa
            | Self::Aerwhale
            | Self::Zephyr
            | Self::Valkyrie
            | Self::Enderman
            | Self::Shulker
            | Self::Endermite => None,
        }
    }

    /// Returns the localized Chinese display name for this mob species.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Species name in Simplified Chinese.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Sheep => MOB_SHEEP_ZH,
            Self::Cow => MOB_COW_ZH,
            Self::Pig => MOB_PIG_ZH,
            Self::Chicken => MOB_CHICKEN_ZH,
            Self::Wolf => MOB_WOLF_ZH,
            Self::Zombie => MOB_ZOMBIE_ZH,
            Self::Skeleton => MOB_SKELETON_ZH,
            Self::Creeper => MOB_CREEPER_ZH,
            Self::Spider => MOB_SPIDER_ZH,
            Self::Horse => MOB_HORSE_ZH,
            Self::Cat => MOB_CAT_ZH,
            Self::Villager => MOB_VILLAGER_ZH,
            Self::IronGolem => MOB_IRON_GOLEM_ZH,
            Self::Bee => MOB_BEE_ZH,
            Self::Fox => MOB_FOX_ZH,
            Self::Squid => MOB_SQUID_ZH,
            Self::Dolphin => MOB_DOLPHIN_ZH,
            Self::Turtle => MOB_TURTLE_ZH,
            Self::CaveSpider => MOB_CAVE_SPIDER_ZH,
            Self::Witch => MOB_WITCH_ZH,
            Self::Slime => MOB_SLIME_ZH,
            Self::Phantom => MOB_PHANTOM_ZH,
            Self::Drowned => MOB_DROWNED_ZH,
            Self::Pillager => MOB_PILLAGER_ZH,
            Self::Warden => MOB_WARDEN_ZH,
            Self::Piglin => MOB_PIGLIN_ZH,
            Self::ZombifiedPiglin => MOB_ZOMBIFIED_PIGLIN_ZH,
            Self::Ghast => MOB_GHAST_ZH,
            Self::Blaze => MOB_BLAZE_ZH,
            Self::MagmaCube => MOB_MAGMA_CUBE_ZH,
            Self::WitherSkeleton => MOB_WITHER_SKELETON_ZH,
            Self::Strider => MOB_STRIDER_ZH,
            Self::Hoglin => MOB_HOGLIN_ZH,
            Self::Wither => MOB_WITHER_ZH,
            Self::Moa => MOB_MOA_ZH,
            Self::Aerwhale => MOB_AERWHALE_ZH,
            Self::Zephyr => MOB_ZEPHYR_ZH,
            Self::Valkyrie => MOB_VALKYRIE_ZH,
            Self::SunSpirit => MOB_SUN_SPIRIT_ZH,
            Self::Enderman => MOB_ENDERMAN_ZH,
            Self::Shulker => MOB_SHULKER_ZH,
            Self::Endermite => MOB_ENDERMITE_ZH,
            Self::EnderDragon => MOB_ENDER_DRAGON_ZH,
        }
    }

    /// Returns maximum health points for this species.
    ///
    /// # Returns
    ///
    /// - `f32` - Maximum health.
    pub const fn max_health(self) -> f32 {
        match self {
            Self::Chicken => 6.0,
            Self::Endermite => 8.0,
            Self::Sheep
            | Self::Pig
            | Self::Wolf
            | Self::Cat
            | Self::Bee
            | Self::Fox
            | Self::Squid => 10.0,
            Self::Cow | Self::CaveSpider => 12.0,
            Self::Dolphin => 14.0,
            Self::Spider | Self::Slime | Self::MagmaCube | Self::Piglin => 16.0,
            Self::Zombie
            | Self::Skeleton
            | Self::Creeper
            | Self::Villager
            | Self::Phantom
            | Self::Drowned
            | Self::ZombifiedPiglin
            | Self::Blaze
            | Self::WitherSkeleton
            | Self::Strider
            | Self::Moa
            | Self::Zephyr => 20.0,
            Self::Ghast => 22.0,
            Self::Pillager => 24.0,
            Self::Horse | Self::Witch => 26.0,
            Self::Turtle | Self::Shulker => 30.0,
            Self::Hoglin | Self::Enderman => 40.0,
            Self::Valkyrie => 60.0,
            Self::Aerwhale => 80.0,
            Self::IronGolem => 100.0,
            Self::Warden => 250.0,
            Self::SunSpirit => 260.0,
            Self::Wither => 300.0,
            Self::EnderDragon => 400.0,
        }
    }

    /// Returns horizontal collision half-width in blocks.
    ///
    /// # Returns
    ///
    /// - `f32` - Half-width in blocks.
    pub const fn half_width(self) -> f32 {
        match self {
            Self::Endermite => 0.22,
            Self::Chicken | Self::Bee => 0.26,
            Self::Cat => 0.28,
            Self::Fox => 0.30,
            Self::Zombie
            | Self::Skeleton
            | Self::Creeper
            | Self::Villager
            | Self::Witch
            | Self::Drowned
            | Self::Pillager
            | Self::Piglin
            | Self::ZombifiedPiglin => 0.35,
            Self::Wolf | Self::Pig | Self::Enderman => 0.36,
            Self::CaveSpider | Self::Blaze => 0.38,
            Self::Squid | Self::WitherSkeleton | Self::Valkyrie => 0.40,
            Self::Sheep | Self::Cow => 0.44,
            Self::Dolphin => 0.45,
            Self::Strider => 0.46,
            Self::Moa => 0.48,
            Self::Shulker => 0.50,
            Self::Turtle | Self::Slime | Self::MagmaCube => 0.52,
            Self::Spider | Self::Phantom => 0.56,
            Self::Horse => 0.58,
            Self::Warden => 0.62,
            Self::Hoglin => 0.66,
            Self::IronGolem => 0.70,
            Self::Zephyr => 0.90,
            Self::Wither => 0.95,
            Self::SunSpirit => 1.35,
            Self::Ghast => 1.80,
            Self::Aerwhale => 2.20,
            Self::EnderDragon => 2.60,
        }
    }

    /// Returns vertical collision height in blocks.
    ///
    /// # Returns
    ///
    /// - `f32` - Height in blocks.
    pub const fn height(self) -> f32 {
        match self {
            Self::Endermite => 0.32,
            Self::Turtle => 0.48,
            Self::Bee => 0.52,
            Self::CaveSpider => 0.55,
            Self::Phantom => 0.58,
            Self::Dolphin => 0.62,
            Self::Fox => 0.66,
            Self::Cat => 0.68,
            Self::Chicken => 0.72,
            Self::Spider => 0.80,
            Self::Wolf => 0.85,
            Self::Squid => 0.86,
            Self::Pig => 0.92,
            Self::Shulker => 1.02,
            Self::Slime | Self::MagmaCube => 1.04,
            Self::Zephyr => 1.20,
            Self::Sheep => 1.25,
            Self::Hoglin => 1.36,
            Self::Cow => 1.38,
            Self::Strider => 1.56,
            Self::Horse => 1.62,
            Self::Creeper => 1.65,
            Self::Moa => 1.68,
            Self::Blaze => 1.80,
            Self::Zombie
            | Self::Skeleton
            | Self::Drowned
            | Self::Pillager
            | Self::Piglin
            | Self::ZombifiedPiglin => 1.90,
            Self::Villager => 1.92,
            Self::Witch => 1.95,
            Self::Valkyrie => 2.05,
            Self::WitherSkeleton => 2.36,
            Self::Aerwhale => 2.40,
            Self::IronGolem => 2.68,
            Self::SunSpirit => 2.80,
            Self::Enderman => 2.85,
            Self::Warden => 2.92,
            Self::Wither | Self::EnderDragon => 3.20,
            Self::Ghast => 3.60,
        }
    }

    /// Returns base horizontal movement speed in blocks per second.
    ///
    /// # Returns
    ///
    /// - `f32` - Base movement speed.
    pub const fn move_speed(self) -> f32 {
        match self {
            Self::Shulker => 0.0,
            Self::Turtle => 1.6,
            Self::Chicken => 2.1,
            Self::Sheep | Self::Cow | Self::Pig => 2.3,
            Self::Villager | Self::Squid => 2.4,
            Self::IronGolem | Self::Slime | Self::MagmaCube => 2.5,
            Self::Ghast => 2.6,
            Self::Witch => 2.7,
            Self::Skeleton | Self::Strider => 2.8,
            Self::Drowned => 2.9,
            Self::Pillager => 3.0,
            Self::Zombie | Self::Creeper => 3.1,
            Self::Blaze | Self::WitherSkeleton | Self::Aerwhale => 3.2,
            Self::Piglin | Self::ZombifiedPiglin => 3.3,
            Self::Bee | Self::Zephyr => 3.4,
            Self::Wolf | Self::Warden | Self::Endermite => 3.6,
            Self::Spider | Self::Cat => 3.8,
            Self::Hoglin => 3.9,
            Self::Enderman => 4.0,
            Self::CaveSpider => 4.1,
            Self::Fox | Self::Valkyrie => 4.2,
            Self::SunSpirit => 4.6,
            Self::Dolphin | Self::Wither | Self::Moa => 4.8,
            Self::Phantom => 5.2,
            Self::Horse => 5.4,
            Self::EnderDragon => 7.5,
        }
    }

    /// Returns the primary 3D loot item dropped when this mob is defeated.
    ///
    /// # Returns
    ///
    /// - `HotbarItem` - Item entity spawned at the mob's defeat position.
    pub const fn loot_drop(self) -> HotbarItem {
        match self {
            Self::Sheep => HotbarItem::Wool,
            Self::Cow => HotbarItem::RawBeef,
            Self::Pig => HotbarItem::RawPorkchop,
            Self::Chicken => HotbarItem::RawChicken,
            Self::Wolf => HotbarItem::Bone,
            Self::Horse | Self::Fox => HotbarItem::Leather,
            Self::Cat | Self::Spider | Self::Strider => HotbarItem::StringItem,
            Self::Villager | Self::Pillager => HotbarItem::Emerald,
            Self::IronGolem | Self::Zombie => HotbarItem::IronIngot,
            Self::Bee => HotbarItem::Honeycomb,
            Self::Squid | Self::Dolphin => HotbarItem::RawFish,
            Self::Turtle | Self::Drowned => HotbarItem::PrismarineShard,
            Self::Skeleton => HotbarItem::Arrow,
            Self::Creeper => HotbarItem::Gunpowder,
            Self::CaveSpider => HotbarItem::SpiderEye,
            Self::Witch => HotbarItem::GlowstoneDust,
            Self::Slime => HotbarItem::Slimeball,
            Self::Phantom => HotbarItem::PhantomMembrane,
            Self::Warden => HotbarItem::Block(BlockId::Sculk),
            Self::Piglin | Self::ZombifiedPiglin => HotbarItem::GoldIngot,
            Self::Ghast => HotbarItem::GhastTear,
            Self::Blaze => HotbarItem::BlazeRod,
            Self::MagmaCube => HotbarItem::MagmaCream,
            Self::WitherSkeleton => HotbarItem::WitherSkull,
            Self::Hoglin => HotbarItem::RawPorkchop,
            Self::Wither => HotbarItem::NetherStar,
            Self::Moa => HotbarItem::Feather,
            Self::Aerwhale => HotbarItem::AmbrosiumShard,
            Self::Zephyr => HotbarItem::Block(BlockId::BlueAercloud),
            Self::Valkyrie => HotbarItem::ZaniteGem,
            Self::SunSpirit => HotbarItem::SunRelic,
            Self::Enderman | Self::Endermite => HotbarItem::EnderPearl,
            Self::Shulker => HotbarItem::ShulkerShell,
            Self::EnderDragon => HotbarItem::DragonBreath,
        }
    }

    /// Returns an optional secondary trophy or material bundle dropped on defeat.
    ///
    /// # Returns
    ///
    /// - `Option<(HotbarItem, u16)>` - Bonus item and stack count when applicable.
    pub const fn bonus_loot_drop(self) -> Option<(HotbarItem, u16)> {
        match self {
            Self::SunSpirit => Some((HotbarItem::GravititeIngot, 4)),
            Self::EnderDragon => Some((HotbarItem::Block(BlockId::DragonEgg), 1)),
            Self::Wither => Some((HotbarItem::NetherStar, 1)),
            Self::Cow => Some((HotbarItem::Leather, 1)),
            Self::Sheep => Some((HotbarItem::RawMutton, 1)),
            Self::Chicken => Some((HotbarItem::Feather, 2)),
            Self::IronGolem => Some((HotbarItem::IronIngot, 4)),
            Self::Villager => Some((HotbarItem::Emerald, 1)),
            Self::Skeleton => Some((HotbarItem::Bone, 2)),
            Self::Spider => Some((HotbarItem::SpiderEye, 1)),
            Self::Witch => Some((HotbarItem::GlassBottle, 2)),
            Self::Drowned => Some((HotbarItem::Trident, 1)),
            Self::Pillager => Some((HotbarItem::Crossbow, 1)),
            Self::Warden => Some((HotbarItem::Diamond, 2)),
            Self::Ghast => Some((HotbarItem::Gunpowder, 2)),
            Self::WitherSkeleton => Some((HotbarItem::Coal, 2)),
            Self::Hoglin => Some((HotbarItem::Leather, 2)),
            Self::Aerwhale => Some((HotbarItem::Block(BlockId::GoldAercloud), 2)),
            Self::Valkyrie => Some((HotbarItem::GoldIngot, 2)),
            Self::Pig
            | Self::Wolf
            | Self::Zombie
            | Self::Creeper
            | Self::Horse
            | Self::Cat
            | Self::Bee
            | Self::Fox
            | Self::Squid
            | Self::Dolphin
            | Self::Turtle
            | Self::CaveSpider
            | Self::Slime
            | Self::Phantom
            | Self::Piglin
            | Self::ZombifiedPiglin
            | Self::Blaze
            | Self::MagmaCube
            | Self::Strider
            | Self::Moa
            | Self::Zephyr
            | Self::Enderman
            | Self::Shulker
            | Self::Endermite => None,
        }
    }

    /// Returns experience points awarded upon defeating this species.
    ///
    /// # Returns
    ///
    /// - `f32` - Experience progress reward.
    pub const fn xp_reward(self) -> f32 {
        match self {
            Self::Sheep
            | Self::Cow
            | Self::Pig
            | Self::Chicken
            | Self::Wolf
            | Self::Horse
            | Self::Cat
            | Self::Villager
            | Self::Bee
            | Self::Fox
            | Self::Squid
            | Self::Dolphin
            | Self::Turtle
            | Self::Strider
            | Self::Moa => 0.25,
            Self::Zombie
            | Self::Skeleton
            | Self::Creeper
            | Self::Spider
            | Self::CaveSpider
            | Self::Slime
            | Self::Phantom
            | Self::Drowned
            | Self::Piglin
            | Self::ZombifiedPiglin
            | Self::MagmaCube
            | Self::Zephyr
            | Self::Endermite => 0.65,
            Self::IronGolem
            | Self::Witch
            | Self::Pillager
            | Self::Ghast
            | Self::Blaze
            | Self::WitherSkeleton
            | Self::Hoglin
            | Self::Enderman
            | Self::Shulker => 1.0,
            Self::Aerwhale | Self::Valkyrie => 2.0,
            Self::Warden => 4.0,
            Self::SunSpirit => 14.0,
            Self::Wither => 18.0,
            Self::EnderDragon => 25.0,
        }
    }

    /// Returns survival hunger restored when hunting this mob.
    ///
    /// # Returns
    ///
    /// - `f32` - Hunger points restored (`0.0` for non-edible or hostile mobs).
    pub const fn hunger_reward(self) -> f32 {
        match self {
            Self::Cow | Self::Pig | Self::Hoglin => 5.0,
            Self::Sheep | Self::Chicken | Self::Moa => 3.5,
            Self::Squid | Self::Dolphin | Self::Turtle => 2.5,
            Self::Wolf
            | Self::Zombie
            | Self::Skeleton
            | Self::Creeper
            | Self::Spider
            | Self::Horse
            | Self::Cat
            | Self::Villager
            | Self::IronGolem
            | Self::Bee
            | Self::Fox
            | Self::CaveSpider
            | Self::Witch
            | Self::Slime
            | Self::Phantom
            | Self::Drowned
            | Self::Pillager
            | Self::Warden
            | Self::Piglin
            | Self::ZombifiedPiglin
            | Self::Ghast
            | Self::Blaze
            | Self::MagmaCube
            | Self::WitherSkeleton
            | Self::Strider
            | Self::Wither
            | Self::Aerwhale
            | Self::Zephyr
            | Self::Valkyrie
            | Self::SunSpirit
            | Self::Enderman
            | Self::Shulker
            | Self::Endermite
            | Self::EnderDragon => 0.0,
        }
    }

    /// Parses a case-insensitive English or Simplified Chinese mob name for `/summon`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Species identifier token or localized Chinese name.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matching mob species when recognized.
    pub fn from_name(token: &str) -> Option<Self> {
        let normalized: String = normalize_mob_token(token);
        if normalized.is_empty() {
            return None;
        }
        for &(key, kind) in MOB_NAME_TABLE {
            if key == normalized {
                return Some(kind);
            }
        }
        None
    }
}

/// Inherent implementation of [`BossBarSnapshot`].
impl BossBarSnapshot {
    /// Returns the normalized remaining health fraction in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `f32` - Clamped remaining health ratio.
    pub fn health_ratio(&self) -> f32 {
        (self.get_health() / self.get_max_health().max(1.0)).clamp(0.0, 1.0)
    }
}

/// Inherent implementation of [`MobHitResult`].
impl MobHitResult {
    /// Returns any optional secondary bonus loot stack dropped by a slain mob.
    ///
    /// # Returns
    ///
    /// - `Option<(HotbarItem, u16)>` - Bonus item and quantity if present.
    pub fn bonus_loot(&self) -> Option<(HotbarItem, u16)> {
        *self.try_get_bonus_loot()
    }

    /// Returns the defeated boss species when this hit slew a dimensional boss.
    ///
    /// # Returns
    ///
    /// - `Option<MobKind>` - Boss kind defeated, or `None`.
    pub fn boss_defeated(&self) -> Option<MobKind> {
        *self.try_get_boss_defeated()
    }
}

/// Inherent implementation of [`Mob`].
impl Mob {
    /// Constructs a new mob instance with default variant scale and clean timers.
    ///
    /// # Arguments
    ///
    /// - `MobKind` - Species to instantiate.
    /// - `[f32; 3]` - World-space feet position.
    /// - `f32` - Initial facing yaw in radians.
    /// - `f32` - Initial AI wander timer in seconds.
    /// - `bool` - Whether the mob begins moving immediately.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized mob entity.
    pub(crate) fn spawn_entry(
        kind: MobKind,
        pos: [f32; 3],
        yaw: f32,
        ai_timer: f32,
        moving: bool,
    ) -> Self {
        Self {
            kind,
            pos,
            vel: [0.0; 3],
            yaw,
            target_yaw: yaw,
            walk_phase: 0.0,
            health: kind.max_health(),
            hurt_timer: 0.0,
            ai_timer,
            moving,
            flee_timer: 0.0,
            attack_cooldown: 0.0,
            fuse_timer: 0.0,
            on_ground: !kind.is_flying(),
            tamed: false,
            variant_scale: 1.0,
            burn_timer: 0.0,
            angry_timer: 0.0,
            orbit_angle: yaw,
        }
    }

    /// Appends all articulated 3D voxel limbs for this mob to the instanced PBR collector.
    ///
    /// # Arguments
    ///
    /// - `MobPartFn<'_>` - Closure emitting one articulated local-space voxel box.
    /// - `f32` - Oscillating limb swing phase in radians.
    pub(crate) fn append_model_parts(&self, add_part: MobPartFn<'_>, swing: f32) {
        let orbit: f32 = self.get_orbit_angle();
        let phase: f32 = self.get_walk_phase();
        let tamed: bool = self.get_tamed();
        match self.get_kind() {
            MobKind::Sheep
            | MobKind::Cow
            | MobKind::Pig
            | MobKind::Chicken
            | MobKind::Wolf
            | MobKind::Horse
            | MobKind::Cat
            | MobKind::Villager
            | MobKind::IronGolem
            | MobKind::Bee
            | MobKind::Fox
            | MobKind::Squid
            | MobKind::Dolphin
            | MobKind::Turtle => {
                self.append_overworld_passive_model(add_part, swing, phase, tamed);
            }
            MobKind::Zombie
            | MobKind::Skeleton
            | MobKind::Creeper
            | MobKind::Spider
            | MobKind::CaveSpider
            | MobKind::Witch
            | MobKind::Slime
            | MobKind::Phantom
            | MobKind::Drowned
            | MobKind::Pillager
            | MobKind::Warden => {
                self.append_overworld_hostile_model(add_part, swing, phase);
            }
            MobKind::Piglin
            | MobKind::ZombifiedPiglin
            | MobKind::Ghast
            | MobKind::Blaze
            | MobKind::MagmaCube
            | MobKind::WitherSkeleton
            | MobKind::Strider
            | MobKind::Hoglin
            | MobKind::Wither => {
                self.append_nether_model(add_part, swing, phase, orbit);
            }
            MobKind::Moa
            | MobKind::Aerwhale
            | MobKind::Zephyr
            | MobKind::Valkyrie
            | MobKind::SunSpirit
            | MobKind::Enderman
            | MobKind::Shulker
            | MobKind::Endermite
            | MobKind::EnderDragon => {
                self.append_heaven_end_model(add_part, swing, phase, orbit);
            }
        }
    }

    /// Emits articulated 3D voxel geometry for all 14 Overworld passive, tameable, and utility species.
    ///
    /// # Arguments
    ///
    /// - `MobPartFn<'_>` - Closure emitting one articulated local-space voxel box.
    /// - `f32` - Oscillating leg swing angle in radians.
    /// - `f32` - Continuous animation phase in radians.
    /// - `bool` - Whether the mob is currently tamed by the player.
    fn append_overworld_passive_model(
        &self,
        add_part: MobPartFn<'_>,
        swing: f32,
        phase: f32,
        tamed: bool,
    ) {
        let df: [u8; 3] = MOB_DEFAULT_FINISH;
        let mf: [u8; 3] = MOB_METAL_FINISH;
        let gf: [u8; 3] = MOB_GLOW_FINISH;
        match self.get_kind() {
            MobKind::Sheep => {
                add_part(
                    [0.0, 0.72, 0.0],
                    [0.68, 0.56, 1.05],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [238, 236, 228],
                    df,
                );
                add_part(
                    [0.0, 0.92, 0.62],
                    [0.42, 0.42, 0.44],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [214, 186, 162],
                    df,
                );
                add_part(
                    [0.0, 1.02, 0.56],
                    [0.44, 0.22, 0.36],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [242, 240, 234],
                    df,
                );
                for &(lx, lz, sgn) in &[
                    (-0.20, 0.34, 1.0),
                    (0.20, 0.34, -1.0),
                    (-0.20, -0.34, -1.0),
                    (0.20, -0.34, 1.0),
                ] {
                    add_part(
                        [lx, 0.24, lz],
                        [0.18, 0.48, 0.18],
                        swing * sgn,
                        0.0,
                        [lx, 0.48, lz],
                        [186, 160, 138],
                        df,
                    );
                }
            }
            MobKind::Cow => {
                add_part(
                    [0.0, 0.80, 0.0],
                    [0.72, 0.60, 1.18],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [92, 62, 42],
                    df,
                );
                add_part(
                    [0.16, 0.88, 0.18],
                    [0.44, 0.32, 0.42],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [228, 224, 214],
                    df,
                );
                add_part(
                    [0.0, 0.98, 0.72],
                    [0.46, 0.44, 0.42],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [86, 58, 40],
                    df,
                );
                add_part(
                    [-0.24, 1.22, 0.66],
                    [0.08, 0.18, 0.08],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [204, 198, 184],
                    df,
                );
                add_part(
                    [0.24, 1.22, 0.66],
                    [0.08, 0.18, 0.08],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [204, 198, 184],
                    df,
                );
                for &(lx, lz, sgn) in &[
                    (-0.22, 0.40, 1.0),
                    (0.22, 0.40, -1.0),
                    (-0.22, -0.40, -1.0),
                    (0.22, -0.40, 1.0),
                ] {
                    add_part(
                        [lx, 0.27, lz],
                        [0.19, 0.54, 0.19],
                        swing * sgn,
                        0.0,
                        [lx, 0.54, lz],
                        [76, 52, 36],
                        df,
                    );
                }
            }
            MobKind::Pig => {
                add_part(
                    [0.0, 0.54, 0.0],
                    [0.62, 0.48, 0.94],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [242, 166, 174],
                    df,
                );
                add_part(
                    [0.0, 0.68, 0.56],
                    [0.44, 0.42, 0.42],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [246, 174, 182],
                    df,
                );
                add_part(
                    [0.0, 0.62, 0.80],
                    [0.22, 0.16, 0.10],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [228, 134, 146],
                    df,
                );
                for &(lx, lz, sgn) in &[
                    (-0.19, 0.30, 1.0),
                    (0.19, 0.30, -1.0),
                    (-0.19, -0.30, -1.0),
                    (0.19, -0.30, 1.0),
                ] {
                    add_part(
                        [lx, 0.17, lz],
                        [0.17, 0.34, 0.17],
                        swing * sgn,
                        0.0,
                        [lx, 0.34, lz],
                        [234, 152, 162],
                        df,
                    );
                }
            }
            MobKind::Chicken => {
                add_part(
                    [0.0, 0.40, 0.0],
                    [0.36, 0.32, 0.48],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [246, 246, 242],
                    df,
                );
                add_part(
                    [-0.22, 0.42, 0.0],
                    [0.08, 0.22, 0.36],
                    0.0,
                    swing * 0.6,
                    [-0.18, 0.52, 0.0],
                    [232, 232, 226],
                    df,
                );
                add_part(
                    [0.22, 0.42, 0.0],
                    [0.08, 0.22, 0.36],
                    0.0,
                    -swing * 0.6,
                    [0.18, 0.52, 0.0],
                    [232, 232, 226],
                    df,
                );
                add_part(
                    [0.0, 0.64, 0.24],
                    [0.24, 0.26, 0.24],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [248, 248, 244],
                    df,
                );
                add_part(
                    [0.0, 0.62, 0.40],
                    [0.12, 0.08, 0.14],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [242, 198, 62],
                    df,
                );
                add_part(
                    [0.0, 0.54, 0.36],
                    [0.08, 0.10, 0.08],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [218, 44, 44],
                    df,
                );
                add_part(
                    [-0.10, 0.12, 0.0],
                    [0.07, 0.24, 0.07],
                    swing,
                    0.0,
                    [-0.10, 0.24, 0.0],
                    [228, 184, 52],
                    df,
                );
                add_part(
                    [0.10, 0.12, 0.0],
                    [0.07, 0.24, 0.07],
                    -swing,
                    0.0,
                    [0.10, 0.24, 0.0],
                    [228, 184, 52],
                    df,
                );
            }
            MobKind::Wolf => {
                add_part(
                    [0.0, 0.52, -0.02],
                    [0.42, 0.38, 0.82],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [214, 212, 206],
                    df,
                );
                add_part(
                    [0.0, 0.62, 0.48],
                    [0.34, 0.32, 0.34],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [202, 198, 192],
                    df,
                );
                add_part(
                    [-0.12, 0.82, 0.46],
                    [0.08, 0.12, 0.08],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [186, 182, 176],
                    df,
                );
                add_part(
                    [0.12, 0.82, 0.46],
                    [0.08, 0.12, 0.08],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [186, 182, 176],
                    df,
                );
                add_part(
                    [0.0, 0.56, 0.70],
                    [0.18, 0.14, 0.18],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [164, 158, 152],
                    df,
                );
                if tamed {
                    add_part(
                        [0.0, 0.58, 0.34],
                        [0.44, 0.40, 0.12],
                        0.0,
                        0.0,
                        [0.0; 3],
                        [218, 38, 42],
                        df,
                    );
                }
                add_part(
                    [0.0, 0.58, -0.54],
                    [0.12, 0.12, 0.34],
                    -0.4,
                    0.0,
                    [0.0, 0.58, -0.40],
                    [188, 186, 180],
                    df,
                );
                for &(lx, lz, sgn) in &[
                    (-0.14, 0.26, 1.0),
                    (0.14, 0.26, -1.0),
                    (-0.14, -0.26, -1.0),
                    (0.14, -0.26, 1.0),
                ] {
                    add_part(
                        [lx, 0.18, lz],
                        [0.13, 0.36, 0.13],
                        swing * sgn,
                        0.0,
                        [lx, 0.36, lz],
                        [192, 188, 182],
                        df,
                    );
                }
            }
            MobKind::Horse => {
                add_part(
                    [0.0, 0.96, 0.0],
                    [0.64, 0.56, 1.38],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [148, 86, 46],
                    df,
                );
                add_part(
                    [0.0, 1.34, 0.62],
                    [0.30, 0.62, 0.36],
                    0.36,
                    0.0,
                    [0.0, 1.10, 0.56],
                    [136, 78, 42],
                    df,
                );
                add_part(
                    [0.0, 1.62, 0.88],
                    [0.32, 0.28, 0.54],
                    0.20,
                    0.0,
                    [0.0, 1.56, 0.72],
                    [144, 82, 44],
                    df,
                );
                add_part(
                    [0.0, 1.46, 0.46],
                    [0.12, 0.56, 0.16],
                    0.34,
                    0.0,
                    [0.0, 1.24, 0.46],
                    [42, 26, 18],
                    df,
                );
                add_part(
                    [-0.11, 1.80, 0.76],
                    [0.07, 0.18, 0.07],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [122, 68, 36],
                    df,
                );
                add_part(
                    [0.11, 1.80, 0.76],
                    [0.07, 0.18, 0.07],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [122, 68, 36],
                    df,
                );
                add_part(
                    [0.0, 0.82, -0.78],
                    [0.14, 0.58, 0.16],
                    -0.28,
                    0.0,
                    [0.0, 1.10, -0.68],
                    [40, 24, 16],
                    df,
                );
                for &(lx, lz, sgn) in &[
                    (-0.22, 0.48, 1.0),
                    (0.22, 0.48, -1.0),
                    (-0.22, -0.48, -1.0),
                    (0.22, -0.48, 1.0),
                ] {
                    add_part(
                        [lx, 0.36, lz],
                        [0.18, 0.72, 0.18],
                        swing * sgn,
                        0.0,
                        [lx, 0.72, lz],
                        [126, 72, 38],
                        df,
                    );
                    add_part(
                        [lx, 0.06, lz],
                        [0.20, 0.12, 0.20],
                        swing * sgn,
                        0.0,
                        [lx, 0.72, lz],
                        [36, 28, 24],
                        df,
                    );
                }
            }
            MobKind::Cat => {
                add_part(
                    [0.0, 0.38, 0.0],
                    [0.28, 0.28, 0.68],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [228, 146, 62],
                    df,
                );
                add_part(
                    [0.0, 0.46, 0.44],
                    [0.28, 0.24, 0.28],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [236, 158, 72],
                    df,
                );
                add_part(
                    [-0.10, 0.62, 0.42],
                    [0.07, 0.10, 0.07],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [210, 128, 48],
                    df,
                );
                add_part(
                    [0.10, 0.62, 0.42],
                    [0.07, 0.10, 0.07],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [210, 128, 48],
                    df,
                );
                add_part(
                    [0.0, 0.42, 0.60],
                    [0.14, 0.10, 0.08],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [244, 232, 218],
                    df,
                );
                add_part(
                    [0.0, 0.56, -0.44],
                    [0.08, 0.38, 0.08],
                    -0.55,
                    0.0,
                    [0.0, 0.44, -0.32],
                    [218, 134, 52],
                    df,
                );
                for &(lx, lz, sgn) in &[
                    (-0.10, 0.24, 1.0),
                    (0.10, 0.24, -1.0),
                    (-0.10, -0.24, -1.0),
                    (0.10, -0.24, 1.0),
                ] {
                    add_part(
                        [lx, 0.14, lz],
                        [0.09, 0.28, 0.09],
                        swing * sgn,
                        0.0,
                        [lx, 0.28, lz],
                        [244, 236, 224],
                        df,
                    );
                }
            }
            MobKind::Villager => {
                add_part(
                    [-0.13, 0.34, 0.0],
                    [0.22, 0.68, 0.22],
                    swing * 0.7,
                    0.0,
                    [-0.13, 0.68, 0.0],
                    [92, 62, 42],
                    df,
                );
                add_part(
                    [0.13, 0.34, 0.0],
                    [0.22, 0.68, 0.22],
                    -swing * 0.7,
                    0.0,
                    [0.13, 0.68, 0.0],
                    [92, 62, 42],
                    df,
                );
                add_part(
                    [0.0, 1.02, 0.0],
                    [0.48, 0.74, 0.32],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [126, 84, 52],
                    df,
                );
                add_part(
                    [0.0, 0.86, 0.0],
                    [0.50, 0.12, 0.34],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [46, 168, 86],
                    df,
                );
                add_part(
                    [0.0, 1.12, 0.22],
                    [0.54, 0.20, 0.22],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [116, 76, 46],
                    df,
                );
                add_part(
                    [0.0, 1.66, 0.0],
                    [0.42, 0.54, 0.42],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [210, 162, 132],
                    df,
                );
                add_part(
                    [0.0, 1.54, 0.26],
                    [0.12, 0.22, 0.14],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [192, 142, 114],
                    df,
                );
                add_part(
                    [0.0, 1.78, 0.22],
                    [0.36, 0.08, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [86, 56, 36],
                    df,
                );
            }
            MobKind::IronGolem => {
                add_part(
                    [-0.26, 0.46, 0.0],
                    [0.30, 0.92, 0.30],
                    swing * 0.6,
                    0.0,
                    [-0.26, 0.92, 0.0],
                    [186, 184, 178],
                    mf,
                );
                add_part(
                    [0.26, 0.46, 0.0],
                    [0.30, 0.92, 0.30],
                    -swing * 0.6,
                    0.0,
                    [0.26, 0.92, 0.0],
                    [186, 184, 178],
                    mf,
                );
                add_part(
                    [0.0, 1.12, 0.0],
                    [0.64, 0.42, 0.38],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [174, 172, 166],
                    mf,
                );
                add_part(
                    [0.0, 1.72, 0.0],
                    [1.08, 0.82, 0.58],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [206, 202, 194],
                    mf,
                );
                add_part(
                    [0.22, 1.68, 0.30],
                    [0.34, 0.44, 0.06],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [74, 134, 62],
                    df,
                );
                add_part(
                    [-0.72, 1.38, 0.06],
                    [0.28, 1.36, 0.32],
                    -swing * 0.85,
                    0.0,
                    [-0.72, 2.02, 0.0],
                    [198, 194, 186],
                    mf,
                );
                add_part(
                    [0.72, 1.38, 0.06],
                    [0.28, 1.36, 0.32],
                    swing * 0.85,
                    0.0,
                    [0.72, 2.02, 0.0],
                    [198, 194, 186],
                    mf,
                );
                add_part(
                    [0.0, 2.38, 0.10],
                    [0.48, 0.54, 0.48],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [212, 208, 200],
                    mf,
                );
                add_part(
                    [0.0, 2.26, 0.38],
                    [0.12, 0.24, 0.14],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [188, 184, 174],
                    mf,
                );
                add_part(
                    [-0.12, 2.42, 0.35],
                    [0.09, 0.07, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [220, 68, 42],
                    gf,
                );
                add_part(
                    [0.12, 2.42, 0.35],
                    [0.09, 0.07, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [220, 68, 42],
                    gf,
                );
            }
            MobKind::Bee => {
                let flap: f32 = (phase * 4.2).sin() * 0.72;
                add_part(
                    [0.0, 0.28, 0.0],
                    [0.36, 0.34, 0.52],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [244, 194, 44],
                    df,
                );
                add_part(
                    [0.0, 0.28, -0.02],
                    [0.38, 0.36, 0.11],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [36, 30, 26],
                    df,
                );
                add_part(
                    [0.0, 0.28, -0.18],
                    [0.38, 0.36, 0.10],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [36, 30, 26],
                    df,
                );
                add_part(
                    [-0.10, 0.38, 0.32],
                    [0.04, 0.04, 0.14],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [32, 28, 24],
                    df,
                );
                add_part(
                    [0.10, 0.38, 0.32],
                    [0.04, 0.04, 0.14],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [32, 28, 24],
                    df,
                );
                add_part(
                    [-0.28, 0.46, 0.02],
                    [0.30, 0.03, 0.22],
                    0.0,
                    0.35 + flap,
                    [-0.14, 0.46, 0.02],
                    [222, 240, 248],
                    df,
                );
                add_part(
                    [0.28, 0.46, 0.02],
                    [0.30, 0.03, 0.22],
                    0.0,
                    -0.35 - flap,
                    [0.14, 0.46, 0.02],
                    [222, 240, 248],
                    df,
                );
            }
            MobKind::Fox => {
                add_part(
                    [0.0, 0.36, 0.0],
                    [0.34, 0.30, 0.68],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [218, 108, 36],
                    df,
                );
                add_part(
                    [0.0, 0.42, 0.44],
                    [0.32, 0.28, 0.30],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [226, 116, 40],
                    df,
                );
                add_part(
                    [0.0, 0.36, 0.64],
                    [0.16, 0.12, 0.18],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [244, 240, 234],
                    df,
                );
                add_part(
                    [-0.12, 0.60, 0.44],
                    [0.08, 0.12, 0.07],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [52, 34, 26],
                    df,
                );
                add_part(
                    [0.12, 0.60, 0.44],
                    [0.08, 0.12, 0.07],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [52, 34, 26],
                    df,
                );
                add_part(
                    [0.0, 0.34, -0.50],
                    [0.20, 0.20, 0.42],
                    -0.18,
                    0.0,
                    [0.0, 0.36, -0.34],
                    [218, 108, 36],
                    df,
                );
                add_part(
                    [0.0, 0.32, -0.72],
                    [0.18, 0.18, 0.14],
                    -0.18,
                    0.0,
                    [0.0, 0.36, -0.34],
                    [246, 244, 240],
                    df,
                );
                for &(lx, lz, sgn) in &[
                    (-0.11, 0.24, 1.0),
                    (0.11, 0.24, -1.0),
                    (-0.11, -0.24, -1.0),
                    (0.11, -0.24, 1.0),
                ] {
                    add_part(
                        [lx, 0.13, lz],
                        [0.10, 0.26, 0.10],
                        swing * sgn,
                        0.0,
                        [lx, 0.26, lz],
                        [44, 34, 30],
                        df,
                    );
                }
            }
            MobKind::Squid => {
                add_part(
                    [0.0, 0.54, 0.0],
                    [0.54, 0.68, 0.54],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [36, 56, 86],
                    df,
                );
                add_part(
                    [-0.16, 0.52, 0.28],
                    [0.12, 0.12, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [228, 232, 236],
                    df,
                );
                add_part(
                    [0.16, 0.52, 0.28],
                    [0.12, 0.12, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [228, 232, 236],
                    df,
                );
                for ti in 0..8_u8 {
                    let ang: f32 = (ti as f32 / 8.0) * TAU;
                    let tx: f32 = ang.cos() * 0.20;
                    let tz: f32 = ang.sin() * 0.20;
                    let wave: f32 = (phase * 1.4 + ang).sin() * 0.38;
                    add_part(
                        [tx, 0.12, tz],
                        [0.09, 0.44, 0.09],
                        wave,
                        0.0,
                        [tx, 0.30, tz],
                        [48, 72, 108],
                        df,
                    );
                }
            }
            MobKind::Dolphin => {
                add_part(
                    [0.0, 0.34, 0.0],
                    [0.42, 0.38, 1.12],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [142, 174, 206],
                    df,
                );
                add_part(
                    [0.0, 0.26, 0.02],
                    [0.36, 0.14, 0.96],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [218, 230, 240],
                    df,
                );
                add_part(
                    [0.0, 0.32, 0.70],
                    [0.18, 0.14, 0.34],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [134, 166, 198],
                    df,
                );
                add_part(
                    [0.0, 0.62, -0.02],
                    [0.08, 0.28, 0.26],
                    -0.35,
                    0.0,
                    [0.0, 0.50, -0.02],
                    [118, 150, 184],
                    df,
                );
                add_part(
                    [-0.34, 0.26, 0.16],
                    [0.30, 0.07, 0.20],
                    0.0,
                    -0.38,
                    [-0.18, 0.28, 0.16],
                    [126, 158, 192],
                    df,
                );
                add_part(
                    [0.34, 0.26, 0.16],
                    [0.30, 0.07, 0.20],
                    0.0,
                    0.38,
                    [0.18, 0.28, 0.16],
                    [126, 158, 192],
                    df,
                );
                add_part(
                    [0.0, 0.34, -0.82],
                    [0.58, 0.08, 0.26],
                    swing * 0.7,
                    0.0,
                    [0.0, 0.34, -0.56],
                    [124, 156, 190],
                    df,
                );
            }
            MobKind::Turtle => {
                add_part(
                    [0.0, 0.24, 0.0],
                    [0.84, 0.32, 0.96],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [58, 134, 72],
                    df,
                );
                add_part(
                    [0.0, 0.38, 0.0],
                    [0.64, 0.14, 0.74],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [46, 108, 58],
                    df,
                );
                add_part(
                    [0.0, 0.24, 0.64],
                    [0.28, 0.22, 0.30],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [86, 162, 88],
                    df,
                );
                for &(lx, lz, sgn) in &[
                    (-0.54, 0.30, 1.0),
                    (0.54, 0.30, -1.0),
                    (-0.48, -0.36, -1.0),
                    (0.48, -0.36, 1.0),
                ] {
                    add_part(
                        [lx, 0.12, lz],
                        [0.32, 0.08, 0.18],
                        0.0,
                        swing * sgn * 0.45,
                        [lx * 0.6, 0.14, lz],
                        [76, 148, 78],
                        df,
                    );
                }
            }
            MobKind::Zombie
            | MobKind::Skeleton
            | MobKind::Creeper
            | MobKind::Spider
            | MobKind::CaveSpider
            | MobKind::Witch
            | MobKind::Slime
            | MobKind::Phantom
            | MobKind::Drowned
            | MobKind::Pillager
            | MobKind::Warden
            | MobKind::Piglin
            | MobKind::ZombifiedPiglin
            | MobKind::Ghast
            | MobKind::Blaze
            | MobKind::MagmaCube
            | MobKind::WitherSkeleton
            | MobKind::Strider
            | MobKind::Hoglin
            | MobKind::Wither
            | MobKind::Moa
            | MobKind::Aerwhale
            | MobKind::Zephyr
            | MobKind::Valkyrie
            | MobKind::SunSpirit
            | MobKind::Enderman
            | MobKind::Shulker
            | MobKind::Endermite
            | MobKind::EnderDragon => {}
        }
    }

    /// Emits articulated 3D voxel geometry for all 11 Overworld hostile and Deep Dark species.
    ///
    /// # Arguments
    ///
    /// - `MobPartFn<'_>` - Closure emitting one articulated local-space voxel box.
    /// - `f32` - Oscillating limb swing angle in radians.
    /// - `f32` - Continuous animation phase in radians.
    fn append_overworld_hostile_model(&self, add_part: MobPartFn<'_>, swing: f32, phase: f32) {
        let df: [u8; 3] = MOB_DEFAULT_FINISH;
        let gf: [u8; 3] = MOB_GLOW_FINISH;
        match self.get_kind() {
            MobKind::Zombie => {
                add_part(
                    [-0.14, 0.36, 0.0],
                    [0.22, 0.72, 0.22],
                    swing,
                    0.0,
                    [-0.14, 0.72, 0.0],
                    [64, 62, 148],
                    df,
                );
                add_part(
                    [0.14, 0.36, 0.0],
                    [0.22, 0.72, 0.22],
                    -swing,
                    0.0,
                    [0.14, 0.72, 0.0],
                    [64, 62, 148],
                    df,
                );
                add_part(
                    [0.0, 1.06, 0.0],
                    [0.48, 0.68, 0.26],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [44, 154, 158],
                    df,
                );
                add_part(
                    [0.0, 1.62, 0.0],
                    [0.44, 0.44, 0.44],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [92, 148, 76],
                    df,
                );
                add_part(
                    [-0.36, 1.24, 0.28],
                    [0.20, 0.20, 0.66],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [84, 138, 70],
                    df,
                );
                add_part(
                    [0.36, 1.24, 0.28],
                    [0.20, 0.20, 0.66],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [84, 138, 70],
                    df,
                );
            }
            MobKind::Skeleton => {
                add_part(
                    [-0.14, 0.36, 0.0],
                    [0.12, 0.72, 0.12],
                    swing,
                    0.0,
                    [-0.14, 0.72, 0.0],
                    [220, 218, 210],
                    df,
                );
                add_part(
                    [0.14, 0.36, 0.0],
                    [0.12, 0.72, 0.12],
                    -swing,
                    0.0,
                    [0.14, 0.72, 0.0],
                    [220, 218, 210],
                    df,
                );
                add_part(
                    [0.0, 1.06, 0.0],
                    [0.40, 0.66, 0.20],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [210, 208, 200],
                    df,
                );
                add_part(
                    [0.0, 1.62, 0.0],
                    [0.42, 0.42, 0.42],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [232, 230, 224],
                    df,
                );
                add_part(
                    [-0.30, 1.18, 0.18],
                    [0.11, 0.11, 0.56],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [216, 214, 206],
                    df,
                );
                add_part(
                    [0.30, 1.18, 0.18],
                    [0.11, 0.11, 0.56],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [216, 214, 206],
                    df,
                );
                add_part(
                    [0.30, 1.24, 0.52],
                    [0.06, 0.58, 0.10],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [118, 82, 46],
                    df,
                );
            }
            MobKind::Creeper => {
                add_part(
                    [0.0, 0.88, 0.0],
                    [0.46, 0.82, 0.30],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [68, 178, 56],
                    df,
                );
                add_part(
                    [0.0, 1.50, 0.0],
                    [0.46, 0.46, 0.46],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [76, 192, 62],
                    df,
                );
                add_part(
                    [0.0, 1.48, 0.24],
                    [0.28, 0.24, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [22, 32, 20],
                    df,
                );
                for &(lx, lz, sgn) in &[
                    (-0.15, 0.18, 1.0),
                    (0.15, 0.18, -1.0),
                    (-0.15, -0.18, -1.0),
                    (0.15, -0.18, 1.0),
                ] {
                    add_part(
                        [lx, 0.24, lz],
                        [0.20, 0.48, 0.20],
                        swing * sgn,
                        0.0,
                        [lx, 0.48, lz],
                        [58, 158, 48],
                        df,
                    );
                }
            }
            MobKind::Spider => {
                add_part(
                    [0.0, 0.42, 0.34],
                    [0.44, 0.36, 0.42],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [38, 34, 42],
                    df,
                );
                add_part(
                    [0.0, 0.44, 0.0],
                    [0.34, 0.30, 0.32],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [46, 40, 50],
                    df,
                );
                add_part(
                    [0.0, 0.48, -0.44],
                    [0.62, 0.48, 0.68],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [32, 28, 36],
                    df,
                );
                add_part(
                    [-0.12, 0.46, 0.56],
                    [0.10, 0.08, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [218, 32, 36],
                    gf,
                );
                add_part(
                    [0.12, 0.46, 0.56],
                    [0.10, 0.08, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [218, 32, 36],
                    gf,
                );
                for &(lx, lz, sgn) in &[
                    (-0.46, 0.24, 1.0),
                    (0.46, 0.24, -1.0),
                    (-0.52, 0.06, -1.0),
                    (0.52, 0.06, 1.0),
                    (-0.52, -0.14, 1.0),
                    (0.52, -0.14, -1.0),
                    (-0.46, -0.34, -1.0),
                    (0.46, -0.34, 1.0),
                ] {
                    add_part(
                        [lx, 0.20, lz],
                        [0.46, 0.11, 0.11],
                        swing * sgn * 0.75,
                        0.0,
                        [lx * 0.4, 0.36, lz],
                        [42, 38, 46],
                        df,
                    );
                }
            }
            MobKind::CaveSpider => {
                add_part(
                    [0.0, 0.30, 0.24],
                    [0.32, 0.26, 0.30],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [24, 62, 74],
                    df,
                );
                add_part(
                    [0.0, 0.32, 0.0],
                    [0.24, 0.22, 0.24],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [28, 72, 84],
                    df,
                );
                add_part(
                    [0.0, 0.34, -0.32],
                    [0.44, 0.34, 0.48],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [18, 52, 64],
                    df,
                );
                add_part(
                    [-0.09, 0.34, 0.40],
                    [0.08, 0.06, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [238, 38, 42],
                    gf,
                );
                add_part(
                    [0.09, 0.34, 0.40],
                    [0.08, 0.06, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [238, 38, 42],
                    gf,
                );
                for &(lx, lz, sgn) in &[
                    (-0.34, 0.18, 1.0),
                    (0.34, 0.18, -1.0),
                    (-0.38, 0.04, -1.0),
                    (0.38, 0.04, 1.0),
                    (-0.38, -0.10, 1.0),
                    (0.38, -0.10, -1.0),
                    (-0.34, -0.24, -1.0),
                    (0.34, -0.24, 1.0),
                ] {
                    add_part(
                        [lx, 0.15, lz],
                        [0.34, 0.08, 0.08],
                        swing * sgn * 0.85,
                        0.0,
                        [lx * 0.4, 0.26, lz],
                        [22, 58, 70],
                        df,
                    );
                }
            }
            MobKind::Witch => {
                add_part(
                    [-0.13, 0.34, 0.0],
                    [0.20, 0.68, 0.20],
                    swing * 0.7,
                    0.0,
                    [-0.13, 0.68, 0.0],
                    [54, 34, 72],
                    df,
                );
                add_part(
                    [0.13, 0.34, 0.0],
                    [0.20, 0.68, 0.20],
                    -swing * 0.7,
                    0.0,
                    [0.13, 0.68, 0.0],
                    [54, 34, 72],
                    df,
                );
                add_part(
                    [0.0, 1.02, 0.0],
                    [0.46, 0.76, 0.30],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [78, 44, 108],
                    df,
                );
                add_part(
                    [0.0, 1.62, 0.0],
                    [0.40, 0.48, 0.40],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [194, 168, 148],
                    df,
                );
                add_part(
                    [0.0, 1.52, 0.24],
                    [0.10, 0.20, 0.12],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [176, 150, 130],
                    df,
                );
                add_part(
                    [0.0, 1.90, 0.0],
                    [0.64, 0.08, 0.64],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [36, 30, 42],
                    df,
                );
                add_part(
                    [0.0, 2.08, -0.02],
                    [0.36, 0.28, 0.36],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [46, 126, 62],
                    df,
                );
                add_part(
                    [0.0, 2.34, -0.06],
                    [0.20, 0.28, 0.20],
                    -0.18,
                    0.0,
                    [0.0, 2.22, -0.04],
                    [34, 28, 40],
                    df,
                );
                add_part(
                    [0.30, 1.12, 0.32],
                    [0.16, 0.22, 0.16],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [88, 224, 96],
                    gf,
                );
            }
            MobKind::Slime => {
                let squish: f32 = (phase * 1.8).sin() * 0.08;
                add_part(
                    [0.0, 0.50 - squish * 0.5, 0.0],
                    [1.02 + squish, 0.96 - squish, 1.02 + squish],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [116, 214, 96],
                    df,
                );
                add_part(
                    [0.0, 0.50, 0.0],
                    [0.68, 0.64, 0.68],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [78, 174, 62],
                    df,
                );
                add_part(
                    [-0.20, 0.60, 0.52],
                    [0.16, 0.16, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [28, 62, 24],
                    df,
                );
                add_part(
                    [0.20, 0.60, 0.52],
                    [0.16, 0.16, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [28, 62, 24],
                    df,
                );
                add_part(
                    [0.0, 0.36, 0.52],
                    [0.16, 0.10, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [28, 62, 24],
                    df,
                );
            }
            MobKind::Phantom => {
                let flap: f32 = (phase * 1.9).sin() * 0.52;
                add_part(
                    [0.0, 0.34, 0.0],
                    [0.46, 0.22, 0.78],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [68, 86, 134],
                    df,
                );
                add_part(
                    [0.0, 0.32, 0.52],
                    [0.42, 0.24, 0.34],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [78, 96, 146],
                    df,
                );
                add_part(
                    [-0.12, 0.34, 0.70],
                    [0.10, 0.07, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [112, 248, 96],
                    gf,
                );
                add_part(
                    [0.12, 0.34, 0.70],
                    [0.10, 0.07, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [112, 248, 96],
                    gf,
                );
                add_part(
                    [-0.68, 0.34, 0.04],
                    [0.92, 0.08, 0.52],
                    0.0,
                    flap,
                    [-0.22, 0.34, 0.04],
                    [58, 74, 118],
                    df,
                );
                add_part(
                    [0.68, 0.34, 0.04],
                    [0.92, 0.08, 0.52],
                    0.0,
                    -flap,
                    [0.22, 0.34, 0.04],
                    [58, 74, 118],
                    df,
                );
                add_part(
                    [0.0, 0.32, -0.66],
                    [0.24, 0.12, 0.56],
                    (phase * 1.9).cos() * 0.22,
                    0.0,
                    [0.0, 0.32, -0.38],
                    [52, 66, 106],
                    df,
                );
            }
            MobKind::Drowned => {
                add_part(
                    [-0.14, 0.36, 0.0],
                    [0.22, 0.72, 0.22],
                    swing,
                    0.0,
                    [-0.14, 0.72, 0.0],
                    [54, 108, 106],
                    df,
                );
                add_part(
                    [0.14, 0.36, 0.0],
                    [0.22, 0.72, 0.22],
                    -swing,
                    0.0,
                    [0.14, 0.72, 0.0],
                    [54, 108, 106],
                    df,
                );
                add_part(
                    [0.0, 1.06, 0.0],
                    [0.48, 0.68, 0.26],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [64, 134, 128],
                    df,
                );
                add_part(
                    [0.0, 1.62, 0.0],
                    [0.44, 0.44, 0.44],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [78, 156, 146],
                    df,
                );
                add_part(
                    [-0.11, 1.66, 0.23],
                    [0.09, 0.06, 0.03],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [110, 246, 232],
                    gf,
                );
                add_part(
                    [0.11, 1.66, 0.23],
                    [0.09, 0.06, 0.03],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [110, 246, 232],
                    gf,
                );
                add_part(
                    [-0.36, 1.24, 0.26],
                    [0.20, 0.20, 0.64],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [72, 146, 138],
                    df,
                );
                add_part(
                    [0.36, 1.24, 0.26],
                    [0.20, 0.20, 0.64],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [72, 146, 138],
                    df,
                );
                add_part(
                    [0.38, 1.38, 0.56],
                    [0.07, 1.18, 0.07],
                    0.32,
                    0.0,
                    [0.38, 1.24, 0.52],
                    [86, 206, 192],
                    df,
                );
            }
            MobKind::Pillager => {
                add_part(
                    [-0.14, 0.36, 0.0],
                    [0.22, 0.72, 0.22],
                    swing,
                    0.0,
                    [-0.14, 0.72, 0.0],
                    [52, 54, 62],
                    df,
                );
                add_part(
                    [0.14, 0.36, 0.0],
                    [0.22, 0.72, 0.22],
                    -swing,
                    0.0,
                    [0.14, 0.72, 0.0],
                    [52, 54, 62],
                    df,
                );
                add_part(
                    [0.0, 1.06, 0.0],
                    [0.48, 0.72, 0.28],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [108, 42, 46],
                    df,
                );
                add_part(
                    [0.0, 1.64, 0.0],
                    [0.42, 0.48, 0.42],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [148, 152, 154],
                    df,
                );
                add_part(
                    [0.0, 1.54, 0.24],
                    [0.11, 0.20, 0.12],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [134, 138, 140],
                    df,
                );
                add_part(
                    [-0.34, 1.18, 0.24],
                    [0.18, 0.18, 0.56],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [72, 68, 74],
                    df,
                );
                add_part(
                    [0.34, 1.18, 0.24],
                    [0.18, 0.18, 0.56],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [72, 68, 74],
                    df,
                );
                add_part(
                    [0.0, 1.18, 0.56],
                    [0.58, 0.08, 0.12],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [116, 78, 42],
                    df,
                );
            }
            MobKind::Warden => {
                let pulse: f32 = (phase * 1.4).sin().abs();
                let glow_col: [u8; 3] = [
                    (46.0 + pulse * 52.0) as u8,
                    (204.0 + pulse * 48.0) as u8,
                    (226.0 + pulse * 26.0) as u8,
                ];
                add_part(
                    [-0.28, 0.48, 0.0],
                    [0.34, 0.96, 0.36],
                    swing * 0.7,
                    0.0,
                    [-0.28, 0.96, 0.0],
                    [20, 44, 52],
                    df,
                );
                add_part(
                    [0.28, 0.48, 0.0],
                    [0.34, 0.96, 0.36],
                    -swing * 0.7,
                    0.0,
                    [0.28, 0.96, 0.0],
                    [20, 44, 52],
                    df,
                );
                add_part(
                    [0.0, 1.62, 0.0],
                    [1.02, 1.32, 0.62],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [18, 52, 62],
                    df,
                );
                add_part(
                    [0.0, 1.66, 0.32],
                    [0.56, 0.62, 0.08],
                    0.0,
                    0.0,
                    [0.0; 3],
                    glow_col,
                    gf,
                );
                add_part(
                    [-0.70, 1.44, 0.12],
                    [0.32, 1.46, 0.34],
                    -swing * 0.9,
                    0.0,
                    [-0.70, 2.12, 0.0],
                    [24, 62, 72],
                    df,
                );
                add_part(
                    [0.70, 1.44, 0.12],
                    [0.32, 1.46, 0.34],
                    swing * 0.9,
                    0.0,
                    [0.70, 2.12, 0.0],
                    [24, 62, 72],
                    df,
                );
                add_part(
                    [0.0, 2.54, 0.06],
                    [0.68, 0.56, 0.54],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [22, 58, 68],
                    df,
                );
                add_part(
                    [-0.46, 2.84, 0.04],
                    [0.28, 0.42, 0.10],
                    0.0,
                    0.32,
                    [-0.34, 2.66, 0.04],
                    glow_col,
                    gf,
                );
                add_part(
                    [0.46, 2.84, 0.04],
                    [0.28, 0.42, 0.10],
                    0.0,
                    -0.32,
                    [0.34, 2.66, 0.04],
                    glow_col,
                    gf,
                );
            }
            MobKind::Sheep
            | MobKind::Cow
            | MobKind::Pig
            | MobKind::Chicken
            | MobKind::Wolf
            | MobKind::Horse
            | MobKind::Cat
            | MobKind::Villager
            | MobKind::IronGolem
            | MobKind::Bee
            | MobKind::Fox
            | MobKind::Squid
            | MobKind::Dolphin
            | MobKind::Turtle
            | MobKind::Piglin
            | MobKind::ZombifiedPiglin
            | MobKind::Ghast
            | MobKind::Blaze
            | MobKind::MagmaCube
            | MobKind::WitherSkeleton
            | MobKind::Strider
            | MobKind::Hoglin
            | MobKind::Wither
            | MobKind::Moa
            | MobKind::Aerwhale
            | MobKind::Zephyr
            | MobKind::Valkyrie
            | MobKind::SunSpirit
            | MobKind::Enderman
            | MobKind::Shulker
            | MobKind::Endermite
            | MobKind::EnderDragon => {}
        }
    }

    /// Emits articulated 3D voxel geometry for all 9 volcanic Nether species and the Wither Boss.
    ///
    /// # Arguments
    ///
    /// - `MobPartFn<'_>` - Closure emitting one articulated local-space voxel box.
    /// - `f32` - Oscillating limb swing angle in radians.
    /// - `f32` - Continuous animation phase in radians.
    /// - `f32` - Orbital rotation angle in radians for Blaze rods and Wither aura.
    fn append_nether_model(&self, add_part: MobPartFn<'_>, swing: f32, phase: f32, orbit: f32) {
        let df: [u8; 3] = MOB_DEFAULT_FINISH;
        let mf: [u8; 3] = MOB_METAL_FINISH;
        let gf: [u8; 3] = MOB_GLOW_FINISH;
        let sf: [u8; 3] = MOB_SOLAR_FINISH;
        match self.get_kind() {
            MobKind::Piglin => {
                add_part(
                    [-0.14, 0.36, 0.0],
                    [0.22, 0.72, 0.22],
                    swing,
                    0.0,
                    [-0.14, 0.72, 0.0],
                    [116, 72, 48],
                    df,
                );
                add_part(
                    [0.14, 0.36, 0.0],
                    [0.22, 0.72, 0.22],
                    -swing,
                    0.0,
                    [0.14, 0.72, 0.0],
                    [116, 72, 48],
                    df,
                );
                add_part(
                    [0.0, 1.06, 0.0],
                    [0.48, 0.68, 0.28],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [228, 186, 58],
                    mf,
                );
                add_part(
                    [0.0, 1.62, 0.0],
                    [0.46, 0.44, 0.44],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [234, 172, 152],
                    df,
                );
                add_part(
                    [0.0, 1.56, 0.26],
                    [0.22, 0.16, 0.10],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [214, 138, 128],
                    df,
                );
                add_part(
                    [-0.28, 1.64, 0.0],
                    [0.10, 0.28, 0.16],
                    0.0,
                    0.42,
                    [-0.22, 1.74, 0.0],
                    [224, 156, 138],
                    df,
                );
                add_part(
                    [0.28, 1.64, 0.0],
                    [0.10, 0.28, 0.16],
                    0.0,
                    -0.42,
                    [0.22, 1.74, 0.0],
                    [224, 156, 138],
                    df,
                );
                add_part(
                    [-0.34, 1.12, 0.0],
                    [0.18, 0.62, 0.18],
                    -swing,
                    0.0,
                    [-0.34, 1.38, 0.0],
                    [228, 166, 146],
                    df,
                );
                add_part(
                    [0.34, 1.12, 0.14],
                    [0.18, 0.62, 0.18],
                    swing,
                    0.0,
                    [0.34, 1.38, 0.0],
                    [228, 166, 146],
                    df,
                );
                add_part(
                    [0.38, 1.18, 0.48],
                    [0.07, 0.14, 0.72],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [244, 206, 62],
                    mf,
                );
            }
            MobKind::ZombifiedPiglin => {
                add_part(
                    [-0.14, 0.36, 0.0],
                    [0.22, 0.72, 0.22],
                    swing,
                    0.0,
                    [-0.14, 0.72, 0.0],
                    [116, 144, 88],
                    df,
                );
                add_part(
                    [0.14, 0.36, 0.0],
                    [0.22, 0.72, 0.22],
                    -swing,
                    0.0,
                    [0.14, 0.72, 0.0],
                    [116, 144, 88],
                    df,
                );
                add_part(
                    [0.0, 1.06, 0.0],
                    [0.48, 0.68, 0.26],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [198, 142, 134],
                    df,
                );
                add_part(
                    [0.0, 0.86, 0.0],
                    [0.50, 0.22, 0.28],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [112, 74, 44],
                    df,
                );
                add_part(
                    [0.0, 1.62, 0.0],
                    [0.44, 0.44, 0.44],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [148, 174, 114],
                    df,
                );
                add_part(
                    [0.10, 1.66, 0.06],
                    [0.22, 0.34, 0.36],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [224, 162, 156],
                    df,
                );
                add_part(
                    [-0.34, 1.22, 0.24],
                    [0.18, 0.18, 0.60],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [156, 178, 116],
                    df,
                );
                add_part(
                    [0.34, 1.22, 0.24],
                    [0.18, 0.18, 0.60],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [156, 178, 116],
                    df,
                );
                add_part(
                    [0.36, 1.32, 0.62],
                    [0.07, 0.68, 0.12],
                    0.35,
                    0.0,
                    [0.36, 1.22, 0.54],
                    [244, 204, 62],
                    mf,
                );
            }
            MobKind::Ghast => {
                add_part(
                    [0.0, 2.30, 0.0],
                    [2.90, 2.90, 2.90],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [238, 236, 240],
                    df,
                );
                add_part(
                    [-0.68, 2.52, 1.47],
                    [0.54, 0.22, 0.05],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [58, 52, 62],
                    df,
                );
                add_part(
                    [0.68, 2.52, 1.47],
                    [0.54, 0.22, 0.05],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [58, 52, 62],
                    df,
                );
                add_part(
                    [-0.68, 2.02, 1.46],
                    [0.16, 0.72, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [148, 152, 166],
                    df,
                );
                add_part(
                    [0.68, 2.02, 1.46],
                    [0.16, 0.72, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [148, 152, 166],
                    df,
                );
                add_part(
                    [0.0, 1.76, 1.47],
                    [0.62, 0.68, 0.06],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [232, 68, 36],
                    gf,
                );
                for ti in 0..9_u8 {
                    let gx: f32 = ((ti % 3) as f32 - 1.0) * 0.92;
                    let gz: f32 = ((ti / 3) as f32 - 1.0) * 0.92;
                    let sway: f32 = (phase * 1.4 + ti as f32 * 0.75).sin() * 0.32;
                    add_part(
                        [gx, 0.44, gz],
                        [0.24, 1.10, 0.24],
                        sway,
                        0.0,
                        [gx, 0.96, gz],
                        [218, 216, 224],
                        df,
                    );
                }
            }
            MobKind::Blaze => {
                add_part(
                    [0.0, 1.48, 0.0],
                    [0.46, 0.46, 0.46],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [244, 198, 48],
                    sf,
                );
                add_part(
                    [0.0, 1.02, 0.0],
                    [0.26, 0.56, 0.26],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [62, 46, 38],
                    df,
                );
                for ri in 0..4_u8 {
                    let a1: f32 = orbit * 2.4 + (ri as f32 * PI * 0.5);
                    add_part(
                        [a1.cos() * 0.58, 1.18, a1.sin() * 0.58],
                        [0.12, 0.54, 0.12],
                        0.0,
                        0.0,
                        [0.0; 3],
                        [250, 210, 56],
                        sf,
                    );
                    let a2: f32 = -orbit * 1.8 + (ri as f32 * PI * 0.5) + 0.4;
                    add_part(
                        [a2.cos() * 0.42, 0.62, a2.sin() * 0.42],
                        [0.11, 0.48, 0.11],
                        0.0,
                        0.0,
                        [0.0; 3],
                        [242, 142, 34],
                        sf,
                    );
                }
            }
            MobKind::MagmaCube => {
                let hop: f32 = (phase * 2.2).sin().abs() * 0.28;
                add_part(
                    [0.0, 0.46 + hop * 0.5, 0.0],
                    [0.64, 0.68, 0.64],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [252, 138, 24],
                    sf,
                );
                for slice in 0..4_u8 {
                    let sy_off: f32 = 0.14 + (slice as f32) * (0.24 + hop * 0.22);
                    add_part(
                        [0.0, sy_off, 0.0],
                        [0.96, 0.18, 0.96],
                        0.0,
                        0.0,
                        [0.0; 3],
                        [48, 26, 24],
                        df,
                    );
                }
                add_part(
                    [-0.22, 0.68 + hop * 0.5, 0.49],
                    [0.18, 0.14, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [255, 224, 52],
                    sf,
                );
                add_part(
                    [0.22, 0.68 + hop * 0.5, 0.49],
                    [0.18, 0.14, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [255, 224, 52],
                    sf,
                );
            }
            MobKind::WitherSkeleton => {
                add_part(
                    [-0.16, 0.48, 0.0],
                    [0.14, 0.96, 0.14],
                    swing,
                    0.0,
                    [-0.16, 0.96, 0.0],
                    [44, 42, 46],
                    df,
                );
                add_part(
                    [0.16, 0.48, 0.0],
                    [0.14, 0.96, 0.14],
                    -swing,
                    0.0,
                    [0.16, 0.96, 0.0],
                    [44, 42, 46],
                    df,
                );
                add_part(
                    [0.0, 1.38, 0.0],
                    [0.46, 0.84, 0.22],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [36, 34, 38],
                    df,
                );
                add_part(
                    [0.0, 2.04, 0.0],
                    [0.46, 0.46, 0.46],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [48, 46, 50],
                    df,
                );
                add_part(
                    [-0.11, 2.06, 0.24],
                    [0.09, 0.06, 0.03],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [218, 222, 232],
                    gf,
                );
                add_part(
                    [0.11, 2.06, 0.24],
                    [0.09, 0.06, 0.03],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [218, 222, 232],
                    gf,
                );
                add_part(
                    [-0.34, 1.52, 0.22],
                    [0.13, 0.13, 0.68],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [42, 40, 44],
                    df,
                );
                add_part(
                    [0.34, 1.52, 0.22],
                    [0.13, 0.13, 0.68],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [42, 40, 44],
                    df,
                );
                add_part(
                    [0.38, 1.66, 0.66],
                    [0.08, 0.94, 0.14],
                    0.36,
                    0.0,
                    [0.38, 1.52, 0.56],
                    [94, 96, 102],
                    mf,
                );
            }
            MobKind::Strider => {
                add_part(
                    [0.0, 1.04, 0.0],
                    [0.88, 0.78, 0.88],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [166, 56, 74],
                    df,
                );
                add_part(
                    [-0.50, 1.24, 0.0],
                    [0.14, 0.10, 0.78],
                    0.0,
                    0.35,
                    [-0.44, 1.28, 0.0],
                    [214, 206, 212],
                    df,
                );
                add_part(
                    [0.50, 1.24, 0.0],
                    [0.14, 0.10, 0.78],
                    0.0,
                    -0.35,
                    [0.44, 1.28, 0.0],
                    [214, 206, 212],
                    df,
                );
                add_part(
                    [-0.24, 0.34, 0.0],
                    [0.22, 0.68, 0.22],
                    swing,
                    0.0,
                    [-0.24, 0.68, 0.0],
                    [116, 42, 54],
                    df,
                );
                add_part(
                    [0.24, 0.34, 0.0],
                    [0.22, 0.68, 0.22],
                    -swing,
                    0.0,
                    [0.24, 0.68, 0.0],
                    [116, 42, 54],
                    df,
                );
            }
            MobKind::Hoglin => {
                add_part(
                    [0.0, 0.78, 0.0],
                    [0.92, 0.76, 1.38],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [182, 102, 86],
                    df,
                );
                add_part(
                    [0.0, 1.24, 0.12],
                    [0.16, 0.22, 1.06],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [226, 214, 194],
                    df,
                );
                add_part(
                    [0.0, 0.82, 0.86],
                    [0.76, 0.62, 0.56],
                    0.42,
                    0.0,
                    [0.0, 0.94, 0.66],
                    [192, 112, 94],
                    df,
                );
                add_part(
                    [-0.38, 0.78, 1.12],
                    [0.12, 0.34, 0.14],
                    -0.45,
                    0.0,
                    [-0.38, 0.68, 1.08],
                    [242, 236, 218],
                    df,
                );
                add_part(
                    [0.38, 0.78, 1.12],
                    [0.12, 0.34, 0.14],
                    -0.45,
                    0.0,
                    [0.38, 0.68, 1.08],
                    [242, 236, 218],
                    df,
                );
                for &(lx, lz, sgn) in &[
                    (-0.30, 0.46, 1.0),
                    (0.30, 0.46, -1.0),
                    (-0.30, -0.46, -1.0),
                    (0.30, -0.46, 1.0),
                ] {
                    add_part(
                        [lx, 0.24, lz],
                        [0.24, 0.48, 0.24],
                        swing * sgn,
                        0.0,
                        [lx, 0.48, lz],
                        [148, 82, 68],
                        df,
                    );
                }
            }
            MobKind::Wither => {
                let sway: f32 = (phase * 1.4).sin() * 0.14;
                add_part(
                    [0.0, 2.28, 0.0],
                    [1.62, 0.30, 0.30],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [32, 30, 36],
                    df,
                );
                add_part(
                    [0.0, 1.42, -0.06],
                    [0.30, 1.48, 0.26],
                    sway,
                    0.0,
                    [0.0, 2.12, 0.0],
                    [28, 26, 32],
                    df,
                );
                for ri in 0..3_u8 {
                    let ry: f32 = 1.94 - (ri as f32) * 0.34;
                    add_part(
                        [0.0, ry, 0.02],
                        [0.96 - (ri as f32) * 0.14, 0.14, 0.36],
                        sway,
                        0.0,
                        [0.0, 2.12, 0.0],
                        [42, 40, 48],
                        df,
                    );
                }
                add_part(
                    [0.0, 0.56, -0.22],
                    [0.22, 0.64, 0.22],
                    -0.35 + sway,
                    0.0,
                    [0.0, 0.88, -0.08],
                    [24, 22, 28],
                    df,
                );
                add_part(
                    [0.0, 2.74, 0.08],
                    [0.64, 0.64, 0.64],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [38, 36, 44],
                    df,
                );
                add_part(
                    [-0.15, 2.78, 0.41],
                    [0.12, 0.08, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [154, 222, 255],
                    gf,
                );
                add_part(
                    [0.15, 2.78, 0.41],
                    [0.12, 0.08, 0.04],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [154, 222, 255],
                    gf,
                );
                for &sx in &[-0.86_f32, 0.86_f32] {
                    add_part(
                        [sx, 2.54, 0.12],
                        [0.48, 0.48, 0.48],
                        0.0,
                        0.0,
                        [0.0; 3],
                        [34, 32, 40],
                        df,
                    );
                    add_part(
                        [sx - 0.10, 2.58, 0.37],
                        [0.09, 0.07, 0.04],
                        0.0,
                        0.0,
                        [0.0; 3],
                        [154, 222, 255],
                        gf,
                    );
                    add_part(
                        [sx + 0.10, 2.58, 0.37],
                        [0.09, 0.07, 0.04],
                        0.0,
                        0.0,
                        [0.0; 3],
                        [154, 222, 255],
                        gf,
                    );
                }
                let a_x: f32 = orbit.cos() * 0.96;
                let a_z: f32 = orbit.sin() * 0.96;
                add_part(
                    [a_x, 1.56, a_z],
                    [0.16, 0.46, 0.16],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [126, 198, 252],
                    gf,
                );
            }
            MobKind::Sheep
            | MobKind::Cow
            | MobKind::Pig
            | MobKind::Chicken
            | MobKind::Wolf
            | MobKind::Zombie
            | MobKind::Skeleton
            | MobKind::Creeper
            | MobKind::Spider
            | MobKind::Horse
            | MobKind::Cat
            | MobKind::Villager
            | MobKind::IronGolem
            | MobKind::Bee
            | MobKind::Fox
            | MobKind::Squid
            | MobKind::Dolphin
            | MobKind::Turtle
            | MobKind::CaveSpider
            | MobKind::Witch
            | MobKind::Slime
            | MobKind::Phantom
            | MobKind::Drowned
            | MobKind::Pillager
            | MobKind::Warden
            | MobKind::Moa
            | MobKind::Aerwhale
            | MobKind::Zephyr
            | MobKind::Valkyrie
            | MobKind::SunSpirit
            | MobKind::Enderman
            | MobKind::Shulker
            | MobKind::Endermite
            | MobKind::EnderDragon => {}
        }
    }

    /// Emits articulated 3D voxel geometry for all 5 Heaven Aether species and 4 End species including both bosses.
    ///
    /// # Arguments
    ///
    /// - `MobPartFn<'_>` - Closure emitting one articulated local-space voxel box.
    /// - `f32` - Oscillating limb swing angle in radians.
    /// - `f32` - Continuous animation phase in radians.
    /// - `f32` - Orbital rotation angle in radians for Sun Spirit corona and boss sweeps.
    fn append_heaven_end_model(&self, add_part: MobPartFn<'_>, swing: f32, phase: f32, orbit: f32) {
        let df: [u8; 3] = MOB_DEFAULT_FINISH;
        let mf: [u8; 3] = MOB_METAL_FINISH;
        let gf: [u8; 3] = MOB_GLOW_FINISH;
        let sf: [u8; 3] = MOB_SOLAR_FINISH;
        match self.get_kind() {
            MobKind::Moa => {
                add_part(
                    [0.0, 0.92, 0.0],
                    [0.56, 0.50, 0.92],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [74, 152, 232],
                    df,
                );
                add_part(
                    [-0.34, 0.94, -0.04],
                    [0.10, 0.36, 0.66],
                    0.0,
                    swing * 0.45,
                    [-0.28, 1.08, -0.04],
                    [58, 128, 212],
                    df,
                );
                add_part(
                    [0.34, 0.94, -0.04],
                    [0.10, 0.36, 0.66],
                    0.0,
                    -swing * 0.45,
                    [0.28, 1.08, -0.04],
                    [58, 128, 212],
                    df,
                );
                add_part(
                    [0.0, 1.38, 0.44],
                    [0.18, 0.62, 0.18],
                    0.22,
                    0.0,
                    [0.0, 1.12, 0.40],
                    [82, 162, 238],
                    df,
                );
                add_part(
                    [0.0, 1.72, 0.54],
                    [0.28, 0.28, 0.32],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [92, 174, 246],
                    df,
                );
                add_part(
                    [0.0, 1.88, 0.48],
                    [0.08, 0.16, 0.26],
                    -0.25,
                    0.0,
                    [0.0, 1.82, 0.48],
                    [244, 206, 86],
                    df,
                );
                add_part(
                    [0.0, 1.68, 0.78],
                    [0.14, 0.10, 0.22],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [246, 204, 72],
                    df,
                );
                add_part(
                    [-0.16, 0.38, 0.02],
                    [0.10, 0.76, 0.10],
                    swing,
                    0.0,
                    [-0.16, 0.76, 0.02],
                    [236, 188, 66],
                    df,
                );
                add_part(
                    [0.16, 0.38, 0.02],
                    [0.10, 0.76, 0.10],
                    -swing,
                    0.0,
                    [0.16, 0.76, 0.02],
                    [236, 188, 66],
                    df,
                );
            }
            MobKind::Aerwhale => {
                let glide: f32 = (phase * 0.8).sin() * 0.24;
                add_part(
                    [0.0, 1.24, 0.40],
                    [2.10, 1.62, 2.80],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [236, 244, 250],
                    df,
                );
                add_part(
                    [0.0, 0.72, 0.30],
                    [1.74, 0.44, 2.30],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [134, 224, 244],
                    gf,
                );
                add_part(
                    [0.0, 1.20, -1.56],
                    [1.46, 1.12, 1.56],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [220, 236, 246],
                    df,
                );
                add_part(
                    [0.0, 1.16, -2.86],
                    [2.46, 0.24, 0.96],
                    glide,
                    0.0,
                    [0.0, 1.16, -2.20],
                    [186, 228, 246],
                    df,
                );
                add_part(
                    [-1.96, 1.12, 0.26],
                    [1.92, 0.22, 1.26],
                    0.0,
                    glide,
                    [-1.02, 1.12, 0.26],
                    [208, 236, 248],
                    df,
                );
                add_part(
                    [1.96, 1.12, 0.26],
                    [1.92, 0.22, 1.26],
                    0.0,
                    -glide,
                    [1.02, 1.12, 0.26],
                    [208, 236, 248],
                    df,
                );
            }
            MobKind::Zephyr => {
                let bob: f32 = (phase * 1.5).sin() * 0.12;
                add_part(
                    [0.0, 0.76 + bob, 0.0],
                    [1.46, 0.92, 1.46],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [226, 242, 252],
                    df,
                );
                add_part(
                    [-0.58, 0.64 + bob, -0.34],
                    [0.68, 0.56, 0.68],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [206, 232, 248],
                    df,
                );
                add_part(
                    [0.58, 0.64 + bob, -0.34],
                    [0.68, 0.56, 0.68],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [206, 232, 248],
                    df,
                );
                add_part(
                    [0.0, 0.52 + bob, -0.96],
                    [0.76, 0.44, 0.84],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [194, 226, 246],
                    df,
                );
                add_part(
                    [-0.32, 0.88 + bob, 0.75],
                    [0.22, 0.16, 0.05],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [78, 178, 248],
                    gf,
                );
                add_part(
                    [0.32, 0.88 + bob, 0.75],
                    [0.22, 0.16, 0.05],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [78, 178, 248],
                    gf,
                );
                add_part(
                    [0.0, 0.56 + bob, 0.75],
                    [0.36, 0.20, 0.05],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [116, 152, 186],
                    df,
                );
            }
            MobKind::Valkyrie => {
                let flap: f32 = (phase * 1.8).sin() * 0.36;
                add_part(
                    [-0.14, 0.38, 0.0],
                    [0.20, 0.76, 0.20],
                    swing,
                    0.0,
                    [-0.14, 0.76, 0.0],
                    [238, 236, 232],
                    df,
                );
                add_part(
                    [0.14, 0.38, 0.0],
                    [0.20, 0.76, 0.20],
                    -swing,
                    0.0,
                    [0.14, 0.76, 0.0],
                    [238, 236, 232],
                    df,
                );
                add_part(
                    [0.0, 1.12, 0.0],
                    [0.50, 0.76, 0.28],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [246, 244, 238],
                    mf,
                );
                add_part(
                    [0.0, 1.16, 0.15],
                    [0.36, 0.52, 0.06],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [244, 206, 78],
                    mf,
                );
                add_part(
                    [0.0, 1.72, 0.0],
                    [0.42, 0.44, 0.42],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [242, 212, 188],
                    df,
                );
                add_part(
                    [0.0, 1.98, 0.0],
                    [0.46, 0.16, 0.46],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [246, 208, 72],
                    mf,
                );
                add_part(
                    [-0.74, 1.32, -0.22],
                    [1.08, 0.62, 0.10],
                    0.0,
                    0.28 + flap,
                    [-0.20, 1.32, -0.22],
                    [248, 248, 244],
                    df,
                );
                add_part(
                    [0.74, 1.32, -0.22],
                    [1.08, 0.62, 0.10],
                    0.0,
                    -0.28 - flap,
                    [0.20, 1.32, -0.22],
                    [248, 248, 244],
                    df,
                );
                add_part(
                    [0.38, 1.24, 0.68],
                    [0.08, 0.08, 1.44],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [250, 216, 86],
                    mf,
                );
            }
            MobKind::SunSpirit => {
                add_part(
                    [0.0, 1.56, 0.0],
                    [1.44, 1.44, 1.44],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [255, 242, 184],
                    sf,
                );
                add_part(
                    [0.0, 1.56, 0.0],
                    [1.62, 1.16, 1.16],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [255, 198, 66],
                    sf,
                );
                add_part(
                    [-0.34, 1.72, 0.74],
                    [0.24, 0.16, 0.06],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [255, 255, 248],
                    sf,
                );
                add_part(
                    [0.34, 1.72, 0.74],
                    [0.24, 0.16, 0.06],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [255, 255, 248],
                    sf,
                );
                add_part(
                    [0.0, 1.28, 0.74],
                    [0.58, 0.16, 0.06],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [255, 118, 28],
                    sf,
                );
                for ci in 0..8_u8 {
                    let ang: f32 = orbit * 1.6 + (ci as f32 / 8.0) * TAU;
                    let sx: f32 = ang.cos() * 1.42;
                    let sy_off: f32 = 1.56 + (ang * 2.0).sin() * 0.42;
                    let sz: f32 = ang.sin() * 1.42;
                    add_part(
                        [sx, sy_off, sz],
                        [0.28, 0.56, 0.28],
                        0.0,
                        ang,
                        [sx, sy_off, sz],
                        [255, 174, 42],
                        sf,
                    );
                }
                add_part(
                    [0.0, 2.62, 0.0],
                    [0.36, 0.62, 0.36],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [255, 224, 108],
                    sf,
                );
                add_part(
                    [0.0, 0.50, 0.0],
                    [0.36, 0.62, 0.36],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [255, 152, 34],
                    sf,
                );
            }
            MobKind::Enderman => {
                add_part(
                    [-0.14, 0.68, 0.0],
                    [0.14, 1.36, 0.14],
                    swing,
                    0.0,
                    [-0.14, 1.36, 0.0],
                    [20, 18, 24],
                    df,
                );
                add_part(
                    [0.14, 0.68, 0.0],
                    [0.14, 1.36, 0.14],
                    -swing,
                    0.0,
                    [0.14, 1.36, 0.0],
                    [20, 18, 24],
                    df,
                );
                add_part(
                    [0.0, 1.84, 0.0],
                    [0.46, 0.88, 0.24],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [24, 22, 30],
                    df,
                );
                add_part(
                    [-0.34, 1.46, 0.0],
                    [0.13, 1.48, 0.13],
                    -swing * 0.7,
                    0.0,
                    [-0.34, 2.20, 0.0],
                    [18, 16, 22],
                    df,
                );
                add_part(
                    [0.34, 1.46, 0.0],
                    [0.13, 1.48, 0.13],
                    swing * 0.7,
                    0.0,
                    [0.34, 2.20, 0.0],
                    [18, 16, 22],
                    df,
                );
                add_part(
                    [0.0, 2.54, 0.0],
                    [0.46, 0.48, 0.46],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [22, 20, 28],
                    df,
                );
                add_part(
                    [-0.13, 2.54, 0.24],
                    [0.13, 0.06, 0.03],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [228, 92, 255],
                    gf,
                );
                add_part(
                    [0.13, 2.54, 0.24],
                    [0.13, 0.06, 0.03],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [228, 92, 255],
                    gf,
                );
            }
            MobKind::Shulker => {
                let lid: f32 = (phase * 1.1).sin().abs() * 0.34;
                add_part(
                    [0.0, 0.26, 0.0],
                    [0.96, 0.52, 0.96],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [148, 102, 152],
                    df,
                );
                add_part(
                    [0.0, 0.52 + lid * 0.4, 0.0],
                    [0.44, 0.44, 0.44],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [236, 226, 186],
                    df,
                );
                add_part(
                    [-0.10, 0.54 + lid * 0.4, 0.23],
                    [0.08, 0.08, 0.03],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [32, 26, 36],
                    df,
                );
                add_part(
                    [0.10, 0.54 + lid * 0.4, 0.23],
                    [0.08, 0.08, 0.03],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [32, 26, 36],
                    df,
                );
                add_part(
                    [0.0, 0.78 + lid, 0.0],
                    [0.98, 0.48, 0.98],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [164, 114, 168],
                    df,
                );
            }
            MobKind::Endermite => {
                let wiggle: f32 = (phase * 3.0).sin() * 0.08;
                add_part(
                    [0.0, 0.14, 0.18],
                    [0.24, 0.20, 0.22],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [78, 42, 112],
                    df,
                );
                add_part(
                    [wiggle, 0.13, -0.02],
                    [0.32, 0.22, 0.24],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [58, 32, 86],
                    df,
                );
                add_part(
                    [-wiggle, 0.10, -0.22],
                    [0.20, 0.16, 0.20],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [46, 26, 68],
                    df,
                );
                add_part(
                    [0.0, 0.16, 0.30],
                    [0.09, 0.06, 0.03],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [238, 86, 212],
                    gf,
                );
            }
            MobKind::EnderDragon => {
                let flap: f32 = (phase * 1.4).sin() * 0.56;
                let jaw: f32 = (phase * 1.8).sin().abs() * 0.26;
                add_part(
                    [0.0, 1.72, 0.0],
                    [1.64, 1.38, 3.10],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [24, 22, 30],
                    df,
                );
                for di in 0..4_u8 {
                    let dz: f32 = 1.0 - (di as f32) * 0.68;
                    add_part(
                        [0.0, 2.54, dz],
                        [0.18, 0.34, 0.36],
                        0.0,
                        0.0,
                        [0.0; 3],
                        [96, 92, 108],
                        mf,
                    );
                }
                for ni in 0..3_u8 {
                    let nz: f32 = 1.86 + (ni as f32) * 0.62;
                    let ny: f32 =
                        1.86 + (ni as f32) * 0.16 + (phase * 1.4 + ni as f32 * 0.4).sin() * 0.08;
                    add_part(
                        [0.0, ny, nz],
                        [0.68, 0.64, 0.66],
                        0.0,
                        0.0,
                        [0.0; 3],
                        [28, 26, 36],
                        df,
                    );
                    add_part(
                        [0.0, ny + 0.42, nz],
                        [0.14, 0.22, 0.24],
                        0.0,
                        0.0,
                        [0.0; 3],
                        [96, 92, 108],
                        mf,
                    );
                }
                add_part(
                    [0.0, 2.28, 3.86],
                    [0.98, 0.72, 1.24],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [22, 20, 28],
                    df,
                );
                add_part(
                    [0.0, 2.18, 4.74],
                    [0.66, 0.36, 0.76],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [26, 24, 34],
                    df,
                );
                add_part(
                    [0.0, 1.86, 4.54],
                    [0.62, 0.22, 0.96],
                    jaw,
                    0.0,
                    [0.0, 1.94, 4.06],
                    [18, 16, 24],
                    df,
                );
                add_part(
                    [-0.32, 2.38, 4.48],
                    [0.22, 0.14, 0.06],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [228, 68, 255],
                    gf,
                );
                add_part(
                    [0.32, 2.38, 4.48],
                    [0.22, 0.14, 0.06],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [228, 68, 255],
                    gf,
                );
                add_part(
                    [-0.34, 2.74, 3.46],
                    [0.16, 0.34, 0.36],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [94, 90, 106],
                    mf,
                );
                add_part(
                    [0.34, 2.74, 3.46],
                    [0.16, 0.34, 0.36],
                    0.0,
                    0.0,
                    [0.0; 3],
                    [94, 90, 106],
                    mf,
                );
                add_part(
                    [-2.16, 2.14, 0.42],
                    [2.76, 0.24, 1.66],
                    0.0,
                    flap,
                    [-0.82, 2.14, 0.42],
                    [30, 26, 38],
                    df,
                );
                add_part(
                    [-4.46, 2.14, 0.14],
                    [2.36, 0.16, 1.38],
                    0.0,
                    flap * 1.25,
                    [-0.82, 2.14, 0.42],
                    [44, 36, 56],
                    df,
                );
                add_part(
                    [2.16, 2.14, 0.42],
                    [2.76, 0.24, 1.66],
                    0.0,
                    -flap,
                    [0.82, 2.14, 0.42],
                    [30, 26, 38],
                    df,
                );
                add_part(
                    [4.46, 2.14, 0.14],
                    [2.36, 0.16, 1.38],
                    0.0,
                    -flap * 1.25,
                    [0.82, 2.14, 0.42],
                    [44, 36, 56],
                    df,
                );
                for &(lx, lz) in &[(-0.76, 0.96), (0.76, 0.96), (-0.76, -0.96), (0.76, -0.96)] {
                    add_part(
                        [lx, 0.96, lz],
                        [0.34, 0.84, 0.34],
                        -0.45,
                        0.0,
                        [lx, 1.34, lz],
                        [26, 24, 32],
                        df,
                    );
                }
                for ti in 0..5_u8 {
                    let tz: f32 = -1.96 - (ti as f32) * 0.78;
                    let ty: f32 = 1.64 + (phase * 1.4 - ti as f32 * 0.55).sin() * 0.22;
                    let tw: f32 = (0.78 - (ti as f32) * 0.10).max(0.28);
                    add_part(
                        [0.0, ty, tz],
                        [tw, tw, 0.72],
                        0.0,
                        0.0,
                        [0.0; 3],
                        [24, 22, 32],
                        df,
                    );
                    add_part(
                        [0.0, ty + tw * 0.62, tz],
                        [0.12, 0.22, 0.24],
                        0.0,
                        0.0,
                        [0.0; 3],
                        [96, 92, 108],
                        mf,
                    );
                }
            }
            MobKind::Sheep
            | MobKind::Cow
            | MobKind::Pig
            | MobKind::Chicken
            | MobKind::Wolf
            | MobKind::Zombie
            | MobKind::Skeleton
            | MobKind::Creeper
            | MobKind::Spider
            | MobKind::Horse
            | MobKind::Cat
            | MobKind::Villager
            | MobKind::IronGolem
            | MobKind::Bee
            | MobKind::Fox
            | MobKind::Squid
            | MobKind::Dolphin
            | MobKind::Turtle
            | MobKind::CaveSpider
            | MobKind::Witch
            | MobKind::Slime
            | MobKind::Phantom
            | MobKind::Drowned
            | MobKind::Pillager
            | MobKind::Warden
            | MobKind::Piglin
            | MobKind::ZombifiedPiglin
            | MobKind::Ghast
            | MobKind::Blaze
            | MobKind::MagmaCube
            | MobKind::WitherSkeleton
            | MobKind::Strider
            | MobKind::Hoglin
            | MobKind::Wither => {}
        }
    }
}

/// Default construction for [`MobSystem`].
impl Default for MobSystem {
    /// Creates an empty mob ecosystem with the default seed.
    ///
    /// # Returns
    ///
    /// - `Self` - Default mob manager.
    fn default() -> Self {
        Self::new(0)
    }
}

/// Inherent implementation of [`MobSystem`].
impl MobSystem {
    /// Creates an empty mob ecosystem seeded from the world seed.
    ///
    /// # Arguments
    ///
    /// - `u32` - Deterministic world seed.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized mob manager.
    pub fn new(seed: u32) -> Self {
        Self {
            mobs: Vec::with_capacity(48),
            rng_state: seed ^ 0x5A17_9C3B,
            spawn_timer: 0.2,
            dragon_defeated: false,
            sun_spirit_defeated: false,
            wither_defeated: false,
        }
    }

    /// Generates the next pseudo-random scalar in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `f32` - Normalized pseudo-random value.
    fn rand01(&mut self) -> f32 {
        let mut x: u32 = self.get_rng_state();
        if x == 0 {
            x = 0x5A17_9C3B;
        }
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.set_rng_state(x);
        (x & 0x00FF_FFFF) as f32 / 16_777_215.0
    }

    /// Returns the number of currently active mobs.
    ///
    /// # Returns
    ///
    /// - `usize` - Active mob count.
    pub fn count(&self) -> usize {
        self.get_mobs().len()
    }

    /// Removes all currently active mobs and resets the dynamic spawn timer.
    pub fn clear_all(&mut self) {
        self.get_mut_mobs().clear();
        self.set_spawn_timer(0.2);
    }

    /// Populates initial wildlife and realm guardians around the spawn point for the active dimension.
    ///
    /// # Arguments
    ///
    /// - `&InfiniteWorld` - World used to locate valid terrain and active dimension.
    /// - `[f32; 3]` - Spawn center position.
    pub fn populate_initial(&mut self, world: &InfiniteWorld, center: [f32; 3]) {
        self.populate_for_dimension(world, center, world.active_dimension());
    }

    /// Populates initial wildlife, creatures, and dimensional bosses for the specified realm.
    ///
    /// # Arguments
    ///
    /// - `&InfiniteWorld` - World used to locate terrain surfaces and water columns.
    /// - `[f32; 3]` - Center world position around which to spawn mobs.
    /// - `DimensionId` - Dimension determining the native species roster.
    pub fn populate_for_dimension(
        &mut self,
        world: &InfiniteWorld,
        center: [f32; 3],
        dim: DimensionId,
    ) {
        let ref_y: i32 = center[1].floor() as i32;
        match dim {
            DimensionId::Overworld => {
                let starters: [MobKind; 11] = [
                    MobKind::Sheep,
                    MobKind::Cow,
                    MobKind::Pig,
                    MobKind::Chicken,
                    MobKind::Horse,
                    MobKind::Wolf,
                    MobKind::Cat,
                    MobKind::Villager,
                    MobKind::IronGolem,
                    MobKind::Bee,
                    MobKind::Fox,
                ];
                self.spawn_roster_ring(world, center, ref_y, dim, &starters);
                let aquatics: [MobKind; 3] = [MobKind::Squid, MobKind::Dolphin, MobKind::Turtle];
                self.spawn_aquatic_ring(world, center, &aquatics);
            }
            DimensionId::Nether => {
                let starters: [MobKind; 8] = [
                    MobKind::Piglin,
                    MobKind::ZombifiedPiglin,
                    MobKind::Ghast,
                    MobKind::Blaze,
                    MobKind::MagmaCube,
                    MobKind::WitherSkeleton,
                    MobKind::Strider,
                    MobKind::Hoglin,
                ];
                self.spawn_roster_ring(world, center, ref_y, dim, &starters);
            }
            DimensionId::Heaven => {
                let starters: [MobKind; 5] = [
                    MobKind::Moa,
                    MobKind::Moa,
                    MobKind::Aerwhale,
                    MobKind::Zephyr,
                    MobKind::Valkyrie,
                ];
                self.spawn_roster_ring(world, center, ref_y, dim, &starters);
                let has_sun_spirit: bool = self
                    .get_mobs()
                    .iter()
                    .any(|m: &Mob| m.get_kind() == MobKind::SunSpirit);
                if !self.get_sun_spirit_defeated() && !has_sun_spirit {
                    let boss_y: f32 = (center[1] + 9.0).clamp(58.0, 108.0);
                    self.spawn_kind_at(
                        MobKind::SunSpirit,
                        [center[0] + 18.0, boss_y, center[2] - 12.0],
                    );
                }
            }
            DimensionId::End => {
                let starters: [MobKind; 5] = [
                    MobKind::Enderman,
                    MobKind::Enderman,
                    MobKind::Enderman,
                    MobKind::Shulker,
                    MobKind::Shulker,
                ];
                self.spawn_roster_ring(world, center, ref_y, dim, &starters);
                let has_dragon: bool = self
                    .get_mobs()
                    .iter()
                    .any(|m: &Mob| m.get_kind() == MobKind::EnderDragon);
                if !self.get_dragon_defeated() && !has_dragon {
                    self.spawn_kind_at(MobKind::EnderDragon, [22.0, 80.0, 0.0]);
                }
            }
        }
    }

    /// Places a ring of realm-appropriate ground and flying mobs around a center coordinate.
    ///
    /// # Arguments
    ///
    /// - `&InfiniteWorld` - World queried for terrain elevations.
    /// - `[f32; 3]` - Spawn center position.
    /// - `i32` - Reference integer Y elevation.
    /// - `DimensionId` - Realm governing floor search rules.
    /// - `&[MobKind]` - Ordered list of species to place.
    fn spawn_roster_ring(
        &mut self,
        world: &InfiniteWorld,
        center: [f32; 3],
        ref_y: i32,
        dim: DimensionId,
        starters: &[MobKind],
    ) {
        let count_f: f32 = (starters.len().max(1)) as f32;
        for (i, &kind) in starters.iter().enumerate() {
            let base_ang: f32 = (i as f32 / count_f) * TAU + 0.35;
            let base_dist: f32 = 10.0 + (i as f32 * 2.1);
            if kind.is_flying() {
                let wx: f32 = center[0] + base_ang.cos() * base_dist;
                let wz: f32 = center[2] + base_ang.sin() * base_dist;
                let hover_add: f32 = match kind {
                    MobKind::Aerwhale => 14.0,
                    MobKind::Ghast => 11.0,
                    MobKind::Zephyr => 7.5,
                    MobKind::Blaze => 4.5,
                    MobKind::Valkyrie => 3.5,
                    _ => 3.0,
                };
                let sy: f32 = world.surface_y(wx.floor() as i32, wz.floor() as i32) as f32;
                let wy: f32 = (sy.max(center[1]) + hover_add).clamp(16.0, 114.0);
                let yaw: f32 = self.rand01() * TAU;
                let ai_timer: f32 = 1.0 + self.rand01() * 3.0;
                self.get_mut_mobs()
                    .push(Mob::spawn_entry(kind, [wx, wy, wz], yaw, ai_timer, true));
                continue;
            }
            for attempt in 0..8_u32 {
                let ang: f32 = base_ang + (attempt as f32) * 0.48;
                let dist: f32 = base_dist + (attempt as f32) * 2.0;
                let wx: i32 = (center[0] + ang.cos() * dist).floor() as i32;
                let wz: i32 = (center[2] + ang.sin() * dist).floor() as i32;
                if let Some(sy) = find_spawn_floor_y(world, wx, wz, ref_y, dim, false) {
                    let yaw: f32 = self.rand01() * TAU;
                    let ai_timer: f32 = 1.0 + self.rand01() * 3.0;
                    self.get_mut_mobs().push(Mob::spawn_entry(
                        kind,
                        [wx as f32 + 0.5, sy as f32 + 1.02, wz as f32 + 0.5],
                        yaw,
                        ai_timer,
                        true,
                    ));
                    break;
                }
            }
        }
    }

    /// Attempts to place aquatic Overworld wildlife in nearby water columns.
    ///
    /// # Arguments
    ///
    /// - `&InfiniteWorld` - World queried for water columns.
    /// - `[f32; 3]` - Center world position.
    /// - `&[MobKind]` - Aquatic species to attempt placing.
    fn spawn_aquatic_ring(
        &mut self,
        world: &InfiniteWorld,
        center: [f32; 3],
        aquatics: &[MobKind],
    ) {
        for (i, &kind) in aquatics.iter().enumerate() {
            let base_ang: f32 = (i as f32 / 3.0) * TAU + 0.9;
            for attempt in 0..10_u32 {
                let ang: f32 = base_ang + (attempt as f32) * 0.52;
                let dist: f32 = 14.0 + (attempt as f32) * 3.5;
                let wx: i32 = (center[0] + ang.cos() * dist).floor() as i32;
                let wz: i32 = (center[2] + ang.sin() * dist).floor() as i32;
                if let Some(sy) =
                    find_spawn_floor_y(world, wx, wz, SEA_LEVEL, DimensionId::Overworld, true)
                {
                    let yaw: f32 = self.rand01() * TAU;
                    let ai_timer: f32 = 1.5 + self.rand01() * 3.0;
                    self.get_mut_mobs().push(Mob::spawn_entry(
                        kind,
                        [wx as f32 + 0.5, sy as f32 + 0.5, wz as f32 + 0.5],
                        yaw,
                        ai_timer,
                        true,
                    ));
                    break;
                }
            }
        }
    }

    /// Spawns a specific mob species at the given world position.
    ///
    /// # Arguments
    ///
    /// - `MobKind` - Species to spawn.
    /// - `[f32; 3]` - World-space feet position.
    pub fn spawn_kind_at(&mut self, kind: MobKind, pos: [f32; 3]) {
        let yaw: f32 = self.rand01() * TAU;
        self.get_mut_mobs()
            .push(Mob::spawn_entry(kind, pos, yaw, 1.5, false));
    }

    /// Spawns two half-scale split children when a full-size Slime or MagmaCube is defeated.
    ///
    /// # Arguments
    ///
    /// - `MobKind` - Defeated species (`Slime` or `MagmaCube`).
    /// - `[f32; 3]` - Defeat world position.
    /// - `f32` - Variant scale of the defeated parent.
    fn maybe_spawn_split_children(&mut self, kind: MobKind, pos: [f32; 3], scale: f32) {
        if !matches!(kind, MobKind::Slime | MobKind::MagmaCube)
            || scale <= MOB_SPLIT_SCALE_THRESHOLD
        {
            return;
        }
        for &offset_x in &[-0.45_f32, 0.45_f32] {
            let yaw: f32 = self.rand01() * TAU;
            let mut child: Mob = Mob::spawn_entry(
                kind,
                [pos[0] + offset_x, pos[1] + 0.25, pos[2]],
                yaw,
                1.0,
                true,
            );
            child.set_variant_scale(MOB_SPLIT_CHILD_SCALE);
            child.set_health(kind.max_health() * 0.45);
            child.set_vel([offset_x * 4.5, 4.2, 0.0]);
            self.get_mut_mobs().push(child);
        }
    }

    /// Advances mob spawning, despawning, terrain and fluid physics, and combat AI.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    /// - `&InfiniteWorld` - World used for terrain and fluid checks.
    /// - `[f32; 3]` - Current player feet position.
    /// - `f32` - Normalized time of day in `[0.0, 1.0)`.
    /// - `bool` - Whether hostile mobs deal damage to the player.
    ///
    /// # Returns
    ///
    /// - `MobUpdateOutcome` - Damage, knockback, projectiles, effects, and beams this tick.
    pub fn update(
        &mut self,
        dt: f32,
        world: &InfiniteWorld,
        player_pos: [f32; 3],
        time_of_day: f32,
        allow_hostile: bool,
    ) -> MobUpdateOutcome {
        self.update_with_context(
            world,
            MobUpdateContext::new(dt, player_pos, time_of_day, allow_hostile, &[], false),
        )
    }

    /// Advances all 43 species' AI, boss healing beams, ally defense, projectiles, and status effects.
    ///
    /// # Arguments
    ///
    /// - `&InfiniteWorld` - World used for terrain, biome, dimension, and fluid checks.
    /// - `MobUpdateContext<'_>` - Per-tick delta time, player position, crystals, and stealth flags.
    ///
    /// # Returns
    ///
    /// - `MobUpdateOutcome` - Aggregated player damage, knockback, detonations, projectiles, effects, and crystal beams.
    pub fn update_with_context(
        &mut self,
        world: &InfiniteWorld,
        ctx: MobUpdateContext<'_>,
    ) -> MobUpdateOutcome {
        let dt: f32 = ctx.get_dt();
        let player_pos: [f32; 3] = ctx.get_player_pos();
        let time_of_day: f32 = ctx.get_time_of_day();
        let allow_hostile: bool = ctx.get_allow_hostile();
        let end_crystals: &[[f32; 3]] = ctx.get_end_crystals();
        let player_invisible: bool = ctx.get_player_invisible();
        let dim: DimensionId = world.active_dimension();
        let sun_y: f32 = (time_of_day * TAU).sin();
        let is_night: bool = sun_y < -0.08;
        let detect_scale: f32 = if player_invisible {
            MOB_INVISIBLE_DETECT_SCALE
        } else {
            1.0
        };
        self.get_mut_mobs().retain_mut(|m: &mut Mob| {
            let kind: MobKind = m.get_kind();
            let pos: [f32; 3] = m.get_pos();
            let d: f32 = (pos[0] - player_pos[0]).hypot(pos[2] - player_pos[2]);
            let max_r: f32 = if kind.is_boss() || m.get_tamed() {
                MOB_BOSS_DESPAWN_RADIUS
            } else {
                MOB_DESPAWN_RADIUS
            };
            if d > max_r || (!kind.is_flying() && pos[1] < 2.0) {
                return false;
            }
            let undead_burns: bool = matches!(
                kind,
                MobKind::Zombie | MobKind::Skeleton | MobKind::Phantom | MobKind::Drowned
            );
            let in_water: bool = world.get_block(
                pos[0].floor() as i32,
                (pos[1] + 0.35).floor() as i32,
                pos[2].floor() as i32,
            ) == BlockId::Water;
            if dim == DimensionId::Overworld
                && !is_night
                && undead_burns
                && !in_water
                && sun_y > 0.25
            {
                m.set_burn_timer(m.get_burn_timer().max(0.5));
                let hp: f32 = m.get_health() - dt * 3.0;
                m.set_health(hp);
                m.set_hurt_timer(0.25);
                if hp <= 0.0 {
                    return false;
                }
            }
            let in_lava: bool = world.get_block(
                pos[0].floor() as i32,
                (pos[1] + 0.25).floor() as i32,
                pos[2].floor() as i32,
            ) == BlockId::Lava;
            if in_lava && !kind.is_fire_immune() {
                m.set_burn_timer(3.0);
                let hp: f32 = m.get_health() - dt * 6.0;
                m.set_health(hp);
                m.set_hurt_timer(0.25);
                if hp <= 0.0 {
                    return false;
                }
            } else if m.get_burn_timer() > 0.0 && !kind.is_fire_immune() {
                m.set_burn_timer((m.get_burn_timer() - dt).max(0.0));
                let hp: f32 = m.get_health() - dt * 2.0;
                m.set_health(hp);
                if hp <= 0.0 {
                    return false;
                }
            }
            true
        });
        self.tick_dynamic_spawning(dt, world, player_pos, dim, is_night);
        let cat_positions: Vec<[f32; 3]> = self
            .get_mobs()
            .iter()
            .filter(|m: &&Mob| m.get_kind() == MobKind::Cat)
            .map(|m: &Mob| m.get_pos())
            .collect();
        let hostile_targets: Vec<(usize, [f32; 3])> = self
            .get_mobs()
            .iter()
            .enumerate()
            .filter(|(_, m): &(usize, &Mob)| m.get_kind().is_hostile())
            .map(|(idx, m): (usize, &Mob)| (idx, m.get_pos()))
            .collect();
        let step_ctx: MobStepCtx<'_> = MobStepCtx {
            dt,
            world,
            player_pos,
            allow_hostile,
            detect_scale,
            end_crystals,
            cat_positions: &cat_positions,
            hostile_targets: &hostile_targets,
        };
        let mut ally_strikes: Vec<(usize, f32, [f32; 3])> = Vec::new();
        let mut outcome: MobUpdateOutcome = MobUpdateOutcome::new(
            0.0,
            [0.0; 3],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        );
        for m in self.get_mut_mobs() {
            m.set_hurt_timer((m.get_hurt_timer() - dt).max(0.0));
            m.set_flee_timer((m.get_flee_timer() - dt).max(0.0));
            m.set_angry_timer((m.get_angry_timer() - dt).max(0.0));
            m.set_attack_cooldown((m.get_attack_cooldown() - dt).max(0.0));
            m.set_ai_timer(m.get_ai_timer() - dt);
            if m.get_kind().is_flying() {
                Self::step_flying_mob(m, &step_ctx, &mut outcome);
            } else {
                Self::step_ground_mob(m, &step_ctx, &mut outcome, &mut ally_strikes);
            }
        }
        let mut split_queue: Vec<(MobKind, [f32; 3], f32)> = Vec::new();
        for (target_idx, dmg, kb) in ally_strikes {
            let mobs: &mut Vec<Mob> = self.get_mut_mobs();
            if let Some(target) = mobs.get_mut(target_idx) {
                let hp: f32 = target.get_health() - dmg;
                target.set_health(hp);
                target.set_hurt_timer(0.35);
                let mut tv: [f32; 3] = target.get_vel();
                tv[0] += kb[0];
                tv[1] += kb[1];
                tv[2] += kb[2];
                target.set_vel(tv);
                if hp <= 0.0 {
                    split_queue.push((
                        target.get_kind(),
                        target.get_pos(),
                        target.get_variant_scale(),
                    ));
                }
            }
        }
        let mut dead_bosses: Vec<MobKind> = Vec::new();
        self.get_mut_mobs().retain(|m: &Mob| {
            if m.get_health() <= 0.0 {
                if m.get_kind().is_boss() {
                    dead_bosses.push(m.get_kind());
                }
                return false;
            }
            true
        });
        for boss in dead_bosses {
            self.mark_boss_defeated(boss);
        }
        for (kind, pos, scale) in split_queue {
            self.maybe_spawn_split_children(kind, pos, scale);
        }
        outcome
    }

    /// Advances one flying or hovering mob's 3D navigation, boss crystal beams, and aerial attacks.
    ///
    /// # Arguments
    ///
    /// - `&mut Mob` - Flying mob entity to update.
    /// - `&MobStepCtx<'_>` - Read-only per-tick world, player, and crystal context.
    /// - `&mut MobUpdateOutcome` - Mutable tick outcome accumulator.
    fn step_flying_mob(m: &mut Mob, ctx: &MobStepCtx<'_>, out: &mut MobUpdateOutcome) {
        let dt: f32 = ctx.get_dt();
        let world: &InfiniteWorld = ctx.get_world();
        let player_pos: [f32; 3] = ctx.get_player_pos();
        let allow_hostile: bool = ctx.get_allow_hostile();
        let detect_scale: f32 = ctx.get_detect_scale();
        let end_crystals: &[[f32; 3]] = ctx.get_end_crystals();
        let kind: MobKind = m.get_kind();
        let mut pos: [f32; 3] = m.get_pos();
        let mut vel: [f32; 3] = m.get_vel();
        let orbit_rate: f32 = match kind {
            MobKind::EnderDragon => 0.42,
            MobKind::SunSpirit => 0.72,
            MobKind::Wither => 0.58,
            MobKind::Blaze => 0.95,
            MobKind::Phantom => 0.88,
            MobKind::Aerwhale => 0.16,
            _ => 0.48,
        };
        let orbit: f32 = (m.get_orbit_angle() + dt * orbit_rate).rem_euclid(TAU);
        m.set_orbit_angle(orbit);
        m.set_walk_phase(m.get_walk_phase() + dt * 5.2);
        let dist3: f32 = mob_dist3(pos, player_pos);
        let dx_p: f32 = player_pos[0] - pos[0];
        let dz_p: f32 = player_pos[2] - pos[2];
        let aggro: bool = (kind.is_hostile() || m.get_angry_timer() > 0.0)
            && allow_hostile
            && dist3 < 58.0 * detect_scale;
        if kind == MobKind::EnderDragon {
            let mut best_crystal: Option<([f32; 3], f32)> = None;
            for &cpos in end_crystals {
                let cd: f32 = mob_dist3(pos, cpos);
                if cd <= MOB_CRYSTAL_HEAL_RANGE
                    && best_crystal.is_none_or(|(_, bd): ([f32; 3], f32)| cd < bd)
                {
                    best_crystal = Some((cpos, cd));
                }
            }
            if let Some((cpos, _)) = best_crystal {
                let healed: f32 =
                    (m.get_health() + MOB_CRYSTAL_HEAL_RATE * dt).min(kind.max_health());
                m.set_health(healed);
                out.get_mut_crystal_beams()
                    .push((cpos, [pos[0], pos[1] + 1.6, pos[2]]));
            }
        }
        let ground_y: f32 = world.surface_y(pos[0].floor() as i32, pos[2].floor() as i32) as f32;
        let goal: [f32; 3] = match kind {
            MobKind::EnderDragon => {
                let swoop: bool = aggro && orbit.sin() > 0.78;
                if swoop {
                    [player_pos[0], player_pos[1] + 3.2, player_pos[2]]
                } else {
                    [
                        orbit.cos() * 26.0,
                        78.0 + (orbit * 2.0).sin() * 5.5,
                        orbit.sin() * 26.0,
                    ]
                }
            }
            MobKind::SunSpirit => [
                player_pos[0] + orbit.cos() * 14.0,
                (player_pos[1] + 5.5).max(ground_y + 4.5),
                player_pos[2] + orbit.sin() * 14.0,
            ],
            MobKind::Wither => [
                player_pos[0] + orbit.cos() * 11.0,
                (player_pos[1] + 5.0).max(ground_y + 4.5),
                player_pos[2] + orbit.sin() * 11.0,
            ],
            MobKind::Phantom => {
                if aggro && orbit.sin() > 0.45 {
                    [player_pos[0], player_pos[1] + 1.2, player_pos[2]]
                } else {
                    [
                        player_pos[0] + orbit.cos() * 12.0,
                        (player_pos[1] + 9.0).max(ground_y + 8.0),
                        player_pos[2] + orbit.sin() * 12.0,
                    ]
                }
            }
            MobKind::Blaze => {
                if aggro {
                    [
                        player_pos[0] + orbit.cos() * 9.0,
                        (player_pos[1] + 3.2).max(ground_y + 2.5),
                        player_pos[2] + orbit.sin() * 9.0,
                    ]
                } else {
                    [
                        pos[0] + orbit.cos() * 4.0,
                        ground_y + 3.5,
                        pos[2] + orbit.sin() * 4.0,
                    ]
                }
            }
            MobKind::Ghast => [
                pos[0] + orbit.cos() * 6.0,
                (ground_y + 10.5 + orbit.sin() * 2.0).clamp(24.0, 110.0),
                pos[2] + orbit.sin() * 6.0,
            ],
            MobKind::Aerwhale => [
                pos[0] + orbit.cos() * 18.0,
                (ground_y + 15.0 + orbit.sin() * 2.5).clamp(54.0, 114.0),
                pos[2] + orbit.sin() * 18.0,
            ],
            MobKind::Zephyr => [
                pos[0] + orbit.cos() * 8.0,
                (ground_y + 7.5 + orbit.sin() * 1.5).clamp(32.0, 110.0),
                pos[2] + orbit.sin() * 8.0,
            ],
            MobKind::Valkyrie => {
                if m.get_angry_timer() > 0.0 && allow_hostile {
                    [player_pos[0], player_pos[1] + 1.4, player_pos[2]]
                } else {
                    [
                        pos[0] + orbit.cos() * 5.0,
                        (ground_y + 2.6 + orbit.sin() * 0.8).clamp(20.0, 110.0),
                        pos[2] + orbit.sin() * 5.0,
                    ]
                }
            }
            _ => [
                pos[0] + orbit.cos() * 3.0,
                (ground_y + 2.2 + (orbit * 2.0).sin() * 0.5).clamp(10.0, 110.0),
                pos[2] + orbit.sin() * 3.0,
            ],
        };
        let gdx: f32 = goal[0] - pos[0];
        let gdy: f32 = goal[1] - pos[1];
        let gdz: f32 = goal[2] - pos[2];
        let glen: f32 = (gdx * gdx + gdy * gdy + gdz * gdz).sqrt().max(1e-3);
        let spd: f32 = kind.move_speed();
        let wish_x: f32 = (gdx / glen) * spd;
        let wish_y: f32 = (gdy / glen) * (spd * 0.65);
        let wish_z: f32 = (gdz / glen) * spd;
        let blend: f32 = (4.0 * dt).clamp(0.0, 1.0);
        vel[0] += (wish_x - vel[0]) * blend;
        vel[1] += (wish_y - vel[1]) * blend;
        vel[2] += (wish_z - vel[2]) * blend;
        pos[0] += vel[0] * dt;
        pos[1] = (pos[1] + vel[1] * dt).clamp(8.0, 122.0);
        pos[2] += vel[2] * dt;
        let aim_yaw: f32 = if aggro {
            dx_p.atan2(dz_p)
        } else {
            vel[0].atan2(vel[2])
        };
        m.set_target_yaw(aim_yaw);
        m.set_yaw(aim_yaw.rem_euclid(TAU));
        m.set_pos(pos);
        m.set_vel(vel);
        m.set_on_ground(false);
        m.set_moving(true);
        if !allow_hostile || m.get_attack_cooldown() > 0.0 {
            return;
        }
        let target_chest: [f32; 3] = [player_pos[0], player_pos[1] + 1.1, player_pos[2]];
        let origin_mid: [f32; 3] = [pos[0], pos[1] + kind.height() * 0.55, pos[2]];
        match kind {
            MobKind::EnderDragon if dist3 < 56.0 * detect_scale => {
                if dist3 < 4.5 {
                    m.set_attack_cooldown(1.5);
                    out.set_player_damage(out.get_player_damage() + 8.0);
                    let inv: f32 = 1.0 / dist3.max(0.2);
                    let mut kb: [f32; 3] = out.get_player_knockback();
                    kb[0] += dx_p * inv * 10.0;
                    kb[1] += 6.5;
                    kb[2] += dz_p * inv * 10.0;
                    out.set_player_knockback(kb);
                } else {
                    m.set_attack_cooldown(3.2);
                    let pv: [f32; 3] = mob_aim_velocity(origin_mid, target_chest, 24.0, 0.02);
                    out.get_mut_projectiles().push(MobProjectileEvent::new(
                        MobProjectileKind::DragonBreath,
                        origin_mid,
                        pv,
                        6.0,
                    ));
                }
            }
            MobKind::Wither if dist3 < 48.0 * detect_scale => {
                m.set_attack_cooldown(2.2);
                let pv: [f32; 3] = mob_aim_velocity(origin_mid, target_chest, 22.0, 0.01);
                out.get_mut_projectiles().push(MobProjectileEvent::new(
                    MobProjectileKind::WitherSkull,
                    origin_mid,
                    pv,
                    7.0,
                ));
                if dist3 < 10.0 {
                    out.get_mut_inflicted_effects()
                        .push((PotionEffectKind::Wither, 6.0, 1));
                }
            }
            MobKind::SunSpirit if dist3 < 44.0 * detect_scale => {
                m.set_attack_cooldown(2.4);
                let pv: [f32; 3] = mob_aim_velocity(origin_mid, target_chest, 24.0, 0.01);
                out.get_mut_projectiles().push(MobProjectileEvent::new(
                    MobProjectileKind::SolarFlare,
                    origin_mid,
                    pv,
                    6.5,
                ));
            }
            MobKind::Ghast if dist3 < 40.0 * detect_scale => {
                m.set_attack_cooldown(3.2);
                let pv: [f32; 3] = mob_aim_velocity(origin_mid, target_chest, 18.0, 0.0);
                out.get_mut_projectiles().push(MobProjectileEvent::new(
                    MobProjectileKind::GhastFireball,
                    origin_mid,
                    pv,
                    7.0,
                ));
            }
            MobKind::Blaze if dist3 < 26.0 * detect_scale => {
                m.set_attack_cooldown(2.0);
                let pv: [f32; 3] = mob_aim_velocity(origin_mid, target_chest, 22.0, 0.02);
                out.get_mut_projectiles().push(MobProjectileEvent::new(
                    MobProjectileKind::BlazeBolt,
                    origin_mid,
                    pv,
                    4.5,
                ));
            }
            MobKind::Zephyr if dist3 < 28.0 * detect_scale => {
                m.set_attack_cooldown(2.6);
                let pv: [f32; 3] = mob_aim_velocity(origin_mid, target_chest, 20.0, 0.02);
                out.get_mut_projectiles().push(MobProjectileEvent::new(
                    MobProjectileKind::ZephyrGust,
                    origin_mid,
                    pv,
                    2.5,
                ));
            }
            MobKind::Phantom if dist3 < 2.2 => {
                m.set_attack_cooldown(1.4);
                out.set_player_damage(out.get_player_damage() + 4.0);
            }
            MobKind::Valkyrie if m.get_angry_timer() > 0.0 && dist3 < 2.4 => {
                m.set_attack_cooldown(1.1);
                out.set_player_damage(out.get_player_damage() + 6.0);
            }
            MobKind::Bee if m.get_angry_timer() > 0.0 && dist3 < 1.8 => {
                m.set_attack_cooldown(1.4);
                out.set_player_damage(out.get_player_damage() + 2.0);
                out.get_mut_inflicted_effects()
                    .push((PotionEffectKind::Poison, 4.0, 0));
            }
            _ => {}
        }
    }

    /// Advances one ground or aquatic mob's physics, ally combat, status effects, and ranged attacks.
    ///
    /// # Arguments
    ///
    /// - `&mut Mob` - Ground or aquatic mob entity to update.
    /// - `&MobStepCtx<'_>` - Read-only per-tick world, player, cat, and hostile context.
    /// - `&mut MobUpdateOutcome` - Mutable tick outcome accumulator.
    /// - `&mut Vec<(usize, f32, [f32; 3])>` - Queued melee strikes dealt by allies onto hostile mobs.
    fn step_ground_mob(
        m: &mut Mob,
        ctx: &MobStepCtx<'_>,
        out: &mut MobUpdateOutcome,
        ally_strikes: &mut Vec<(usize, f32, [f32; 3])>,
    ) {
        let dt: f32 = ctx.get_dt();
        let world: &InfiniteWorld = ctx.get_world();
        let player_pos: [f32; 3] = ctx.get_player_pos();
        let allow_hostile: bool = ctx.get_allow_hostile();
        let detect_scale: f32 = ctx.get_detect_scale();
        let cat_positions: &[[f32; 3]] = ctx.get_cat_positions();
        let hostile_targets: &[(usize, [f32; 3])] = ctx.get_hostile_targets();
        let mut pos: [f32; 3] = m.get_pos();
        let mut vel: [f32; 3] = m.get_vel();
        let kind: MobKind = m.get_kind();
        let scale: f32 = m.get_variant_scale();
        let dx_p: f32 = player_pos[0] - pos[0];
        let dz_p: f32 = player_pos[2] - pos[2];
        let dist_p: f32 = dx_p.hypot(dz_p);
        let hostile_active: bool = kind.is_hostile() || m.get_angry_timer() > 0.0;
        let aggro_range: f32 = match kind {
            MobKind::Warden | MobKind::Pillager | MobKind::Shulker => 24.0 * detect_scale,
            _ => 20.0 * detect_scale,
        };
        let is_protector: bool =
            kind == MobKind::IronGolem || (kind == MobKind::Wolf && m.get_tamed());
        let mut protector_target: Option<(usize, [f32; 3], f32)> = None;
        if is_protector {
            let max_r: f32 = if kind == MobKind::IronGolem {
                16.0
            } else {
                14.0
            };
            for &(h_idx, h_pos) in hostile_targets {
                let hd: f32 = (h_pos[0] - pos[0]).hypot(h_pos[2] - pos[2]);
                if hd < max_r
                    && protector_target.is_none_or(|(_, _, bd): (usize, [f32; 3], f32)| hd < bd)
                {
                    protector_target = Some((h_idx, h_pos, hd));
                }
            }
        }
        let creeper_scared_cat: Option<[f32; 3]> = if kind == MobKind::Creeper {
            cat_positions
                .iter()
                .copied()
                .find(|cpos: &[f32; 3]| (cpos[0] - pos[0]).hypot(cpos[2] - pos[2]) < 7.0)
        } else {
            None
        };
        let speed_mul: f32 = if kind == MobKind::Shulker {
            m.set_target_yaw(dx_p.atan2(dz_p));
            m.set_moving(false);
            m.set_walk_phase(m.get_walk_phase() + dt * 2.0);
            0.0
        } else if let Some(cpos) = creeper_scared_cat {
            m.set_target_yaw((pos[0] - cpos[0]).atan2(pos[2] - cpos[2]));
            m.set_moving(true);
            1.45
        } else if let Some((t_idx, t_pos, td)) = protector_target {
            let tdx: f32 = t_pos[0] - pos[0];
            let tdz: f32 = t_pos[2] - pos[2];
            m.set_target_yaw(tdx.atan2(tdz));
            m.set_moving(td > 1.4);
            if td < 2.1 && m.get_attack_cooldown() <= 0.0 {
                let dmg: f32 = if kind == MobKind::IronGolem {
                    12.0
                } else {
                    4.5
                };
                let up: f32 = if kind == MobKind::IronGolem { 7.8 } else { 3.2 };
                let inv: f32 = 1.0 / td.max(0.2);
                m.set_attack_cooldown(1.0);
                ally_strikes.push((t_idx, dmg, [tdx * inv * 5.0, up, tdz * inv * 5.0]));
            }
            1.25
        } else if kind == MobKind::Wolf && m.get_tamed() {
            if dist_p > 24.0 {
                pos = [player_pos[0] + 1.5, player_pos[1], player_pos[2] + 1.5];
                m.set_moving(false);
                0.0
            } else if dist_p > 4.5 {
                m.set_target_yaw(dx_p.atan2(dz_p));
                m.set_moving(true);
                1.35
            } else {
                m.set_moving(false);
                0.0
            }
        } else if matches!(kind, MobKind::Skeleton | MobKind::Pillager | MobKind::Witch)
            && dist_p >= 5.0
            && dist_p <= aggro_range
        {
            m.set_target_yaw(dx_p.atan2(dz_p));
            m.set_moving(false);
            0.0
        } else if hostile_active && dist_p < aggro_range && dist_p > 0.8 {
            m.set_target_yaw(dx_p.atan2(dz_p));
            m.set_moving(true);
            1.18
        } else if m.get_flee_timer() > 0.0 {
            m.set_target_yaw((-dx_p).atan2(-dz_p));
            m.set_moving(true);
            1.65
        } else {
            let ai_timer: f32 = m.get_ai_timer();
            if ai_timer <= 0.0 {
                let r1: f32 = fast_mob_hash(pos[0], pos[2], m.get_walk_phase());
                let r2: f32 = fast_mob_hash(pos[2], pos[0], ai_timer);
                m.set_ai_timer(2.0 + r1 * 4.5);
                let mv: bool = r2 > 0.34;
                m.set_moving(mv);
                if mv {
                    m.set_target_yaw((m.get_yaw() + (r1 - 0.5) * 2.6).rem_euclid(TAU));
                }
            }
            1.0
        };
        let cur_yaw: f32 = m.get_yaw();
        let diff: f32 =
            ((m.get_target_yaw() - cur_yaw + PI).rem_euclid(TAU) - PI).clamp(-5.0 * dt, 5.0 * dt);
        let yaw: f32 = (cur_yaw + diff).rem_euclid(TAU);
        m.set_yaw(yaw);
        let in_water: bool = world.get_block(
            pos[0].floor() as i32,
            (pos[1] + 0.35).floor() as i32,
            pos[2].floor() as i32,
        ) == BlockId::Water;
        let water_mul: f32 = if in_water {
            if kind.is_aquatic() { 1.15 } else { 0.58 }
        } else if matches!(kind, MobKind::Squid | MobKind::Dolphin) {
            0.25
        } else {
            1.0
        };
        let spd: f32 = kind.move_speed() * speed_mul * water_mul;
        let wish_x: f32 = if m.get_moving() { yaw.sin() * spd } else { 0.0 };
        let wish_z: f32 = if m.get_moving() { yaw.cos() * spd } else { 0.0 };
        let blend: f32 = (8.0 * dt).clamp(0.0, 1.0);
        vel[0] += (wish_x - vel[0]) * blend;
        vel[2] += (wish_z - vel[2]) * blend;
        if in_water {
            if kind.is_aquatic() {
                vel[1] = (m.get_walk_phase() * 0.6).sin() * 0.7;
            } else {
                let flow: [f32; 3] = fluid_flow_vector(
                    world,
                    pos[0].floor() as i32,
                    (pos[1] + 0.35).floor() as i32,
                    pos[2].floor() as i32,
                );
                vel[0] += flow[0] * dt * 2.0;
                vel[2] += flow[2] * dt * 2.0;
                vel[1] = (vel[1] + 12.0 * dt).min(2.6);
            }
        } else {
            vel[1] = (vel[1] - 24.0 * dt).max(-36.0);
        }
        let hw: f32 = kind.half_width() * scale;
        let h: f32 = kind.height() * scale;
        let lava_walk: bool = kind == MobKind::Strider;
        let old_x: f32 = pos[0];
        let old_z: f32 = pos[2];
        let mut blocked: bool = false;
        let try_x: f32 = pos[0] + vel[0] * dt;
        if !mob_collides_with_lava(try_x, pos[1], pos[2], hw, h, world, lava_walk) {
            pos[0] = try_x;
        } else {
            vel[0] = 0.0;
            blocked = true;
        }
        let try_z: f32 = pos[2] + vel[2] * dt;
        if !mob_collides_with_lava(pos[0], pos[1], try_z, hw, h, world, lava_walk) {
            pos[2] = try_z;
        } else {
            vel[2] = 0.0;
            blocked = true;
        }
        if blocked && m.get_moving() {
            if matches!(kind, MobKind::Spider | MobKind::CaveSpider) {
                vel[1] = 5.4;
            } else if m.get_on_ground() {
                vel[1] = 7.8;
            }
        }
        if matches!(kind, MobKind::Slime | MobKind::MagmaCube)
            && m.get_on_ground()
            && m.get_moving()
            && m.get_ai_timer() < 1.2
        {
            vel[1] = 6.2;
        }
        if matches!(kind, MobKind::Spider | MobKind::CaveSpider)
            && allow_hostile
            && m.get_on_ground()
            && dist_p > 1.8
            && dist_p < 5.2 * detect_scale
            && m.get_attack_cooldown() <= 0.0
        {
            let inv_d: f32 = 1.0 / dist_p.max(0.2);
            vel[0] = dx_p * inv_d * 7.2;
            vel[1] = 6.2;
            vel[2] = dz_p * inv_d * 7.2;
            m.set_attack_cooldown(1.4);
        }
        let try_y: f32 = pos[1] + vel[1] * dt;
        let mut on_ground: bool = false;
        if !mob_collides_with_lava(pos[0], try_y, pos[2], hw, h, world, lava_walk) {
            pos[1] = try_y;
        } else {
            if vel[1] < 0.0 {
                on_ground = true;
                pos[1] = try_y.floor() + 1.0 + 1e-4;
            }
            vel[1] = 0.0;
        }
        m.set_pos(pos);
        m.set_vel(vel);
        m.set_on_ground(on_ground);
        let moved: f32 = (pos[0] - old_x).hypot(pos[2] - old_z);
        if moved > 1e-4 {
            m.set_walk_phase(m.get_walk_phase() + moved * 4.2);
        }
        let target_chest: [f32; 3] = [player_pos[0], player_pos[1] + 1.1, player_pos[2]];
        if kind == MobKind::Creeper {
            if allow_hostile && dist_p < 3.2 && (player_pos[1] - pos[1]).abs() < 2.2 {
                let fuse: f32 = m.get_fuse_timer() + dt;
                m.set_fuse_timer(fuse);
                if fuse >= 1.5 {
                    out.get_mut_creeper_blasts().push([
                        pos[0].floor() as i32,
                        (pos[1] + 0.5).floor() as i32,
                        pos[2].floor() as i32,
                    ]);
                    m.set_health(0.0);
                }
            } else if dist_p > 5.0 || !allow_hostile {
                m.set_fuse_timer((m.get_fuse_timer() - dt * 1.5).max(0.0));
            }
        } else if allow_hostile
            && kind == MobKind::Skeleton
            && (4.5..=18.0 * detect_scale).contains(&dist_p)
            && m.get_attack_cooldown() <= 0.0
        {
            m.set_attack_cooldown(2.2);
            let shoot_from: [f32; 3] = [pos[0], pos[1] + 1.45, pos[2]];
            let aim_dy: f32 = (player_pos[1] + 1.15 - shoot_from[1]) + dist_p * 0.08;
            out.get_mut_skeleton_shots()
                .push((shoot_from, [dx_p, aim_dy, dz_p]));
        } else if allow_hostile
            && kind == MobKind::Pillager
            && (4.0..=22.0 * detect_scale).contains(&dist_p)
            && m.get_attack_cooldown() <= 0.0
        {
            m.set_attack_cooldown(2.4);
            let shoot_from: [f32; 3] = [pos[0], pos[1] + 1.35, pos[2]];
            let pv: [f32; 3] = mob_aim_velocity(shoot_from, target_chest, 28.0, 0.04);
            out.get_mut_projectiles().push(MobProjectileEvent::new(
                MobProjectileKind::Arrow,
                shoot_from,
                pv,
                4.5,
            ));
        } else if allow_hostile
            && kind == MobKind::Witch
            && dist_p <= 16.0 * detect_scale
            && m.get_attack_cooldown() <= 0.0
        {
            m.set_attack_cooldown(2.8);
            let shoot_from: [f32; 3] = [pos[0], pos[1] + 1.45, pos[2]];
            let pv: [f32; 3] = mob_aim_velocity(shoot_from, target_chest, 16.0, 0.12);
            out.get_mut_projectiles().push(MobProjectileEvent::new(
                MobProjectileKind::WitchPotion,
                shoot_from,
                pv,
                3.0,
            ));
            if dist_p < 5.0 {
                out.get_mut_inflicted_effects()
                    .push((PotionEffectKind::Poison, 5.0, 0));
            }
        } else if allow_hostile
            && kind == MobKind::Shulker
            && dist_p <= 20.0 * detect_scale
            && m.get_attack_cooldown() <= 0.0
        {
            m.set_attack_cooldown(2.6);
            let shoot_from: [f32; 3] = [pos[0], pos[1] + 0.72, pos[2]];
            let pv: [f32; 3] = mob_aim_velocity(shoot_from, target_chest, 12.0, 0.0);
            out.get_mut_projectiles().push(MobProjectileEvent::new(
                MobProjectileKind::ShulkerBullet,
                shoot_from,
                pv,
                4.0,
            ));
            if dist_p < 9.0 {
                out.get_mut_inflicted_effects()
                    .push((PotionEffectKind::Levitation, 5.0, 0));
            }
        } else if allow_hostile
            && kind == MobKind::Warden
            && (4.2..=20.0 * detect_scale).contains(&dist_p)
            && m.get_attack_cooldown() <= 0.0
        {
            m.set_attack_cooldown(3.4);
            let shoot_from: [f32; 3] = [pos[0], pos[1] + 1.72, pos[2]];
            let pv: [f32; 3] = mob_aim_velocity(shoot_from, target_chest, 34.0, 0.0);
            out.get_mut_projectiles().push(MobProjectileEvent::new(
                MobProjectileKind::SonicBoom,
                shoot_from,
                pv,
                9.0,
            ));
        } else if allow_hostile
            && hostile_active
            && dist_p < 1.85
            && (player_pos[1] - pos[1]).abs() < 2.2
            && m.get_attack_cooldown() <= 0.0
        {
            m.set_attack_cooldown(1.25);
            let melee_dmg: f32 = match kind {
                MobKind::Warden => 10.0,
                MobKind::IronGolem => 8.0,
                MobKind::Hoglin => 5.5,
                MobKind::Enderman | MobKind::WitherSkeleton => 4.5,
                MobKind::Piglin | MobKind::ZombifiedPiglin | MobKind::Drowned => 3.5,
                MobKind::Endermite => 1.5,
                MobKind::Slime | MobKind::MagmaCube => 2.5 * scale,
                _ => 2.5,
            };
            out.set_player_damage(out.get_player_damage() + melee_dmg);
            let inv: f32 = 1.0 / dist_p.max(0.2);
            let kb_up: f32 = if kind == MobKind::Hoglin { 7.5 } else { 4.2 };
            let mut kb: [f32; 3] = out.get_player_knockback();
            kb[0] += dx_p * inv * 6.0;
            kb[1] += kb_up;
            kb[2] += dz_p * inv * 6.0;
            out.set_player_knockback(kb);
            if kind == MobKind::CaveSpider {
                out.get_mut_inflicted_effects()
                    .push((PotionEffectKind::Poison, 6.0, 0));
            } else if kind == MobKind::WitherSkeleton {
                out.get_mut_inflicted_effects()
                    .push((PotionEffectKind::Wither, 7.0, 0));
            }
        }
    }

    /// Periodically spawns dimension-appropriate wildlife and hostiles around the player.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    /// - `&InfiniteWorld` - World queried for biome and terrain surfaces.
    /// - `[f32; 3]` - Current player position.
    /// - `DimensionId` - Active dimension.
    /// - `bool` - Whether Overworld night-time spawning is active.
    fn tick_dynamic_spawning(
        &mut self,
        dt: f32,
        world: &InfiniteWorld,
        player_pos: [f32; 3],
        dim: DimensionId,
        is_night: bool,
    ) {
        let st: f32 = self.get_spawn_timer() - dt;
        if st > 0.0 {
            self.set_spawn_timer(st);
            return;
        }
        self.set_spawn_timer(1.8);
        let passive_count: usize = self
            .get_mobs()
            .iter()
            .filter(|m: &&Mob| !m.get_kind().is_hostile())
            .count();
        let hostile_count: usize = self
            .get_mobs()
            .iter()
            .filter(|m: &&Mob| m.get_kind().is_hostile())
            .count();
        if passive_count < 16 {
            self.try_spawn_near_for_dim(world, player_pos, dim, false);
        }
        let allow_hostile_spawn: bool = match dim {
            DimensionId::Overworld => is_night,
            DimensionId::Nether | DimensionId::Heaven | DimensionId::End => true,
        };
        if allow_hostile_spawn && hostile_count < 10 {
            self.try_spawn_near_for_dim(world, player_pos, dim, true);
        }
    }

    /// Attempts to spawn one biome- and dimension-appropriate mob near the player.
    ///
    /// # Arguments
    ///
    /// - `&InfiniteWorld` - World used for biome and surface lookup.
    /// - `[f32; 3]` - Current player position.
    /// - `DimensionId` - Active dimension.
    /// - `bool` - Whether to spawn a hostile mob.
    fn try_spawn_near_for_dim(
        &mut self,
        world: &InfiniteWorld,
        player_pos: [f32; 3],
        dim: DimensionId,
        hostile: bool,
    ) {
        let ang: f32 = self.rand01() * TAU;
        let dist: f32 = 16.0 + self.rand01() * 24.0;
        let wx: i32 = (player_pos[0] + ang.cos() * dist).floor() as i32;
        let wz: i32 = (player_pos[2] + ang.sin() * dist).floor() as i32;
        let biome: BiomeId = world.biome_at(wx, wz);
        let r: f32 = self.rand01();
        let kind: MobKind = match dim {
            DimensionId::Overworld => {
                if hostile {
                    match biome {
                        BiomeId::DeepDark => {
                            if r < 0.25 {
                                MobKind::Warden
                            } else if r < 0.65 {
                                MobKind::CaveSpider
                            } else {
                                MobKind::Zombie
                            }
                        }
                        BiomeId::Swamp => {
                            if r < 0.45 {
                                MobKind::Slime
                            } else if r < 0.78 {
                                MobKind::Witch
                            } else {
                                MobKind::Zombie
                            }
                        }
                        BiomeId::Ocean | BiomeId::River => {
                            if r < 0.65 {
                                MobKind::Drowned
                            } else {
                                MobKind::Phantom
                            }
                        }
                        _ => {
                            if r < 0.22 {
                                MobKind::Zombie
                            } else if r < 0.40 {
                                MobKind::Skeleton
                            } else if r < 0.56 {
                                MobKind::Creeper
                            } else if r < 0.68 {
                                MobKind::Spider
                            } else if r < 0.76 {
                                MobKind::CaveSpider
                            } else if r < 0.83 {
                                MobKind::Witch
                            } else if r < 0.90 {
                                MobKind::Slime
                            } else if r < 0.95 {
                                MobKind::Pillager
                            } else {
                                MobKind::Phantom
                            }
                        }
                    }
                } else {
                    match biome {
                        BiomeId::Ocean | BiomeId::River => {
                            if r < 0.40 {
                                MobKind::Squid
                            } else if r < 0.75 {
                                MobKind::Dolphin
                            } else {
                                MobKind::Turtle
                            }
                        }
                        BiomeId::OakForest
                        | BiomeId::BirchForest
                        | BiomeId::Taiga
                        | BiomeId::CherryGrove => {
                            if r < 0.22 {
                                MobKind::Wolf
                            } else if r < 0.42 {
                                MobKind::Fox
                            } else if r < 0.58 {
                                MobKind::Bee
                            } else if r < 0.78 {
                                MobKind::Sheep
                            } else {
                                MobKind::Pig
                            }
                        }
                        BiomeId::SnowyPeaks => {
                            if r < 0.45 {
                                MobKind::Wolf
                            } else if r < 0.75 {
                                MobKind::Fox
                            } else {
                                MobKind::Sheep
                            }
                        }
                        _ => {
                            if r < 0.20 {
                                MobKind::Sheep
                            } else if r < 0.38 {
                                MobKind::Cow
                            } else if r < 0.54 {
                                MobKind::Pig
                            } else if r < 0.68 {
                                MobKind::Chicken
                            } else if r < 0.80 {
                                MobKind::Horse
                            } else if r < 0.88 {
                                MobKind::Cat
                            } else if r < 0.95 {
                                MobKind::Villager
                            } else {
                                MobKind::Bee
                            }
                        }
                    }
                }
            }
            DimensionId::Nether => {
                if hostile {
                    match biome {
                        BiomeId::CrimsonForest => {
                            if r < 0.55 {
                                MobKind::Hoglin
                            } else {
                                MobKind::Blaze
                            }
                        }
                        BiomeId::SoulSandValley => {
                            if r < 0.55 {
                                MobKind::Ghast
                            } else {
                                MobKind::WitherSkeleton
                            }
                        }
                        BiomeId::BasaltDeltas => {
                            if r < 0.60 {
                                MobKind::MagmaCube
                            } else {
                                MobKind::Ghast
                            }
                        }
                        _ => {
                            if r < 0.28 {
                                MobKind::Ghast
                            } else if r < 0.54 {
                                MobKind::Blaze
                            } else if r < 0.78 {
                                MobKind::MagmaCube
                            } else {
                                MobKind::WitherSkeleton
                            }
                        }
                    }
                } else if r < 0.36 {
                    MobKind::Piglin
                } else if r < 0.72 {
                    MobKind::ZombifiedPiglin
                } else {
                    MobKind::Strider
                }
            }
            DimensionId::Heaven => {
                if hostile {
                    MobKind::Zephyr
                } else if r < 0.44 {
                    MobKind::Moa
                } else if r < 0.74 {
                    MobKind::Aerwhale
                } else {
                    MobKind::Valkyrie
                }
            }
            DimensionId::End => {
                if hostile {
                    if r < 0.75 {
                        MobKind::Shulker
                    } else {
                        MobKind::Endermite
                    }
                } else {
                    MobKind::Enderman
                }
            }
        };
        if kind.is_flying() {
            let hover: f32 = if kind == MobKind::Phantom {
                11.0
            } else if kind == MobKind::Aerwhale {
                14.0
            } else {
                8.0
            };
            let wy: f32 = (player_pos[1] + hover).clamp(16.0, 114.0);
            let yaw: f32 = self.rand01() * TAU;
            let ai_timer: f32 = 1.5 + self.rand01() * 3.0;
            self.get_mut_mobs().push(Mob::spawn_entry(
                kind,
                [wx as f32 + 0.5, wy, wz as f32 + 0.5],
                yaw,
                ai_timer,
                true,
            ));
            return;
        }
        let ref_y: i32 = player_pos[1].floor() as i32;
        if let Some(sy) = find_spawn_floor_y(world, wx, wz, ref_y, dim, kind.is_aquatic()) {
            let yaw: f32 = self.rand01() * TAU;
            let ai_timer: f32 = 1.5 + self.rand01() * 3.0;
            self.get_mut_mobs().push(Mob::spawn_entry(
                kind,
                [wx as f32 + 0.5, sy as f32 + 1.02, wz as f32 + 0.5],
                yaw,
                ai_timer,
                true,
            ));
        }
    }

    /// Marks the corresponding persistent boss-defeat flag when a dimensional boss is slain.
    ///
    /// # Arguments
    ///
    /// - `MobKind` - Defeated species.
    fn mark_boss_defeated(&mut self, kind: MobKind) {
        match kind {
            MobKind::EnderDragon => {
                self.set_dragon_defeated(true);
            }
            MobKind::SunSpirit => {
                self.set_sun_spirit_defeated(true);
            }
            MobKind::Wither => {
                self.set_wither_defeated(true);
            }
            _ => {}
        }
    }

    /// Returns a HUD Boss Health Bar snapshot for the nearest active boss or Warden within range.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Current player position.
    ///
    /// # Returns
    ///
    /// - `Option<BossBarSnapshot>` - Closest boss bar snapshot if any boss is nearby.
    pub fn active_boss_bar(&self, player_pos: [f32; 3]) -> Option<BossBarSnapshot> {
        let mut best: Option<(f32, BossBarSnapshot)> = None;
        for m in self.get_mobs() {
            let kind: MobKind = m.get_kind();
            let Some(style) = kind.boss_bar_style() else {
                continue;
            };
            let max_range: f32 = if kind.is_boss() { 160.0 } else { 96.0 };
            let dist: f32 = mob_dist3(m.get_pos(), player_pos);
            if dist <= max_range && best.is_none_or(|(bd, _): (f32, BossBarSnapshot)| dist < bd) {
                best = Some((
                    dist,
                    BossBarSnapshot::new(
                        kind,
                        kind.name_zh(),
                        m.get_health().max(0.0),
                        kind.max_health(),
                        style,
                    ),
                ));
            }
        }
        best.map(|(_, snap): (f32, BossBarSnapshot)| snap)
    }

    /// Attempts to tame the nearest untamed Wolf within interaction distance.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Current player position.
    /// - `f32` - Maximum interaction radius in blocks.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an untamed wolf was found and tamed.
    pub fn try_tame_nearest_wolf(&mut self, player_pos: [f32; 3], max_dist: f32) -> bool {
        let mut best: Option<(usize, f32)> = None;
        for (i, m) in self.get_mobs().iter().enumerate() {
            if m.get_kind() == MobKind::Wolf && !m.get_tamed() {
                let d: f32 = mob_dist3(m.get_pos(), player_pos);
                if d <= max_dist && best.is_none_or(|(_, bd): (usize, f32)| d < bd) {
                    best = Some((i, d));
                }
            }
        }
        let Some((idx, _)) = best else {
            return false;
        };
        let wolf: &mut Mob = &mut self.get_mut_mobs()[idx];
        wolf.set_tamed(true);
        wolf.set_flee_timer(0.0);
        wolf.set_angry_timer(0.0);
        wolf.set_health(20.0);
        true
    }

    /// Checks whether a trading Villager is within interaction distance of the player.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Current player position.
    /// - `f32` - Maximum interaction radius in blocks.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one Villager is within `max_dist`.
    pub fn find_nearest_villager(&self, player_pos: [f32; 3], max_dist: f32) -> bool {
        self.get_mobs().iter().any(|m: &Mob| {
            m.get_kind() == MobKind::Villager && mob_dist3(m.get_pos(), player_pos) <= max_dist
        })
    }

    /// Attempts to mount and tame the nearest Horse within interaction distance.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Current player position.
    /// - `f32` - Maximum interaction radius in blocks.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a Horse was found within range.
    pub fn try_mount_nearest_horse(&mut self, player_pos: [f32; 3], max_dist: f32) -> bool {
        let mut best: Option<(usize, f32)> = None;
        for (i, m) in self.get_mobs().iter().enumerate() {
            if m.get_kind() == MobKind::Horse {
                let d: f32 = mob_dist3(m.get_pos(), player_pos);
                if d <= max_dist && best.is_none_or(|(_, bd): (usize, f32)| d < bd) {
                    best = Some((i, d));
                }
            }
        }
        let Some((idx, _)) = best else {
            return false;
        };
        self.get_mut_mobs()[idx].set_tamed(true);
        true
    }

    /// Deals feedback shock damage to any Ender Dragon tethered near a shattered End Crystal.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - World position of the shattered End Crystal.
    pub fn damage_ender_dragon_crystal_shock(&mut self, crystal_pos: [f32; 3]) {
        let mut slew_dragon: bool = false;
        for m in self.get_mut_mobs() {
            if m.get_kind() == MobKind::EnderDragon
                && mob_dist3(m.get_pos(), crystal_pos) <= MOB_CRYSTAL_SHOCK_RANGE
            {
                let hp: f32 = m.get_health() - MOB_CRYSTAL_SHOCK_DAMAGE;
                m.set_health(hp);
                m.set_hurt_timer(0.65);
                if hp <= 0.0 {
                    slew_dragon = true;
                }
            }
        }
        if slew_dragon {
            self.set_dragon_defeated(true);
            self.get_mut_mobs().retain(|m: &Mob| m.get_health() > 0.0);
        }
    }

    /// Applies strike damage, provocation, Enderman teleportation, boss defeat tracking, and slime splitting.
    ///
    /// # Arguments
    ///
    /// - `usize` - Index of the struck mob inside the active roster.
    /// - `[f32; 3]` - World-space hit impact point.
    /// - `[f32; 3]` - Horizontal knockback impulse vector.
    /// - `f32` - Damage to subtract from mob health.
    ///
    /// # Returns
    ///
    /// - `MobHitResult` - Outcome with XP, bonus loot, and boss-defeat metadata.
    fn resolve_mob_damage(
        &mut self,
        idx: usize,
        hit_pos: [f32; 3],
        knockback: [f32; 3],
        damage: f32,
    ) -> MobHitResult {
        let tele_angle: f32 = self.rand01() * TAU;
        let tele_dist: f32 = 5.0 + self.rand01() * 4.0;
        let mobs: &mut Vec<Mob> = self.get_mut_mobs();
        let m: &mut Mob = &mut mobs[idx];
        let kind: MobKind = m.get_kind();
        let scale: f32 = m.get_variant_scale();
        let death_pos: [f32; 3] = m.get_pos();
        let hp: f32 = m.get_health() - damage;
        m.set_health(hp);
        m.set_hurt_timer(0.35);
        if kind.faction() == MobFaction::Neutral || (kind == MobKind::Wolf && !m.get_tamed()) {
            m.set_angry_timer(20.0);
        } else if kind.faction() == MobFaction::Passive {
            m.set_flee_timer(5.5);
        }
        let mut vel: [f32; 3] = m.get_vel();
        vel[0] += knockback[0];
        vel[1] = knockback[1];
        vel[2] += knockback[2];
        m.set_vel(vel);
        let killed: bool = hp <= 0.0;
        if killed {
            let _: Mob = mobs.swap_remove(idx);
            let boss_defeated: Option<MobKind> = if kind.is_boss() { Some(kind) } else { None };
            self.mark_boss_defeated(kind);
            self.maybe_spawn_split_children(kind, death_pos, scale);
            return MobHitResult::new(
                hit_pos,
                true,
                kind,
                kind.xp_reward(),
                kind.bonus_loot_drop(),
                boss_defeated,
            );
        }
        if kind == MobKind::Enderman {
            let mut pos: [f32; 3] = m.get_pos();
            pos[0] += tele_angle.cos() * tele_dist;
            pos[2] += tele_angle.sin() * tele_dist;
            m.set_pos(pos);
        }
        MobHitResult::new(hit_pos, false, kind, 0.0, None, None)
    }

    /// Raycasts against active mob bounding boxes and damages the closest hit mob.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Ray origin in world space.
    /// - `[f32; 3]` - Normalized ray direction.
    /// - `f32` - Maximum melee reach in blocks.
    /// - `f32` - Melee damage to apply on hit.
    ///
    /// # Returns
    ///
    /// - `Option<MobHitResult>` - Hit details if a mob was struck.
    pub fn try_melee_hit(
        &mut self,
        origin: [f32; 3],
        dir: [f32; 3],
        max_dist: f32,
        damage: f32,
    ) -> Option<MobHitResult> {
        let mut best: Option<(usize, f32, [f32; 3])> = None;
        for (i, m) in self.get_mobs().iter().enumerate() {
            let pos: [f32; 3] = m.get_pos();
            let scale: f32 = m.get_variant_scale();
            let hw: f32 = m.get_kind().half_width() * scale + 0.14;
            let h: f32 = m.get_kind().height() * scale + 0.08;
            let bmin: [f32; 3] = [pos[0] - hw, pos[1], pos[2] - hw];
            let bmax: [f32; 3] = [pos[0] + hw, pos[1] + h, pos[2] + hw];
            if let Some(t) = ray_aabb_intersect(origin, dir, bmin, bmax, max_dist)
                && best.is_none_or(|(_, bt, _): (usize, f32, [f32; 3])| t < bt)
            {
                let hit_p: [f32; 3] = [
                    origin[0] + dir[0] * t,
                    origin[1] + dir[1] * t,
                    origin[2] + dir[2] * t,
                ];
                best = Some((i, t, hit_p));
            }
        }
        let (idx, _, hit_pos): (usize, f32, [f32; 3]) = best?;
        let len: f32 = dir[0].hypot(dir[2]).max(0.01);
        let kb: [f32; 3] = [(dir[0] / len) * 6.8, 4.6, (dir[2] / len) * 6.8];
        Some(self.resolve_mob_damage(idx, hit_pos, kb, damage))
    }

    /// Checks whether a flying arrow point intersects any active mob and applies damage.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Current world-space position of the arrow.
    /// - `f32` - Damage to apply on impact.
    ///
    /// # Returns
    ///
    /// - `Option<MobHitResult>` - Hit details if a mob was struck.
    pub fn try_arrow_hit(&mut self, arrow_pos: [f32; 3], damage: f32) -> Option<MobHitResult> {
        let mut hit_idx: Option<usize> = None;
        for (i, m) in self.get_mobs().iter().enumerate() {
            let pos: [f32; 3] = m.get_pos();
            let scale: f32 = m.get_variant_scale();
            let hw: f32 = m.get_kind().half_width() * scale + 0.25;
            let h: f32 = m.get_kind().height() * scale + 0.15;
            if (arrow_pos[0] - pos[0]).abs() <= hw
                && (arrow_pos[2] - pos[2]).abs() <= hw
                && arrow_pos[1] >= pos[1] - 0.1
                && arrow_pos[1] <= pos[1] + h
            {
                hit_idx = Some(i);
                break;
            }
        }
        let idx: usize = hit_idx?;
        Some(self.resolve_mob_damage(idx, arrow_pos, [0.0, 3.6, 0.0], damage))
    }

    /// Appends instanced articulated 3D boxy PBR limbs for all nearby mobs across all 43 species.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Current camera world position for distance culling.
    /// - `&mut DynamicPbrFrame<'_>` - Mutable frame instance, material, and batch buffers.
    pub fn append_pbr_meshes(&self, cam_pos: [f32; 3], frame: &mut DynamicPbrFrame<'_>) {
        for m in self.get_mobs() {
            let kind: MobKind = m.get_kind();
            let pos: [f32; 3] = m.get_pos();
            let is_giant: bool = kind.is_boss()
                || kind == MobKind::Aerwhale
                || kind == MobKind::Ghast
                || kind == MobKind::Warden;
            let max_dist: f32 = if is_giant {
                MOB_RENDER_DIST_GIANT
            } else {
                MOB_RENDER_DIST_NORMAL
            };
            let d2: f32 = (pos[0] - cam_pos[0]).powi(2) + (pos[2] - cam_pos[2]).powi(2);
            if d2 > max_dist * max_dist {
                continue;
            }
            let hurt: bool = m.get_hurt_timer() > 0.02;
            let fuse_flash: bool = kind == MobKind::Creeper
                && m.get_fuse_timer() > 0.05
                && ((m.get_fuse_timer() * 12.0) as i32 % 2 == 0);
            let swing: f32 = m.get_walk_phase().sin() * 0.48;
            let cy: f32 = m.get_yaw().cos();
            let sy: f32 = m.get_yaw().sin();
            let scale: f32 = m.get_variant_scale();
            let add_part: MobPartFn<'_> =
                &mut |center: [f32; 3],
                      size: [f32; 3],
                      pitch_x: f32,
                      roll_z: f32,
                      pivot: [f32; 3],
                      rgb: [u8; 3],
                      finish: [u8; 3]| {
                    let col: [u8; 4] = if fuse_flash {
                        [255, 255, 255, 255]
                    } else if hurt {
                        [
                            (rgb[0] as u16 + 140).min(255) as u8,
                            (rgb[1] / 2).max(20),
                            (rgb[2] / 2).max(20),
                            255,
                        ]
                    } else {
                        [rgb[0], rgb[1], rgb[2], 255]
                    };
                    let spec: MobBoxSpec = MobBoxSpec {
                        mob_pos: pos,
                        cy,
                        sy,
                        scale,
                        center,
                        size,
                        pitch_x,
                        roll_z,
                        pivot,
                        color: col,
                        finish,
                    };
                    emit_mob_box_instance(frame, spec);
                };
            m.append_model_parts(add_part, swing);
        }
    }
}
