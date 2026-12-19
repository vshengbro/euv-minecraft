use super::*;

/// Inherent implementation of [`HotbarItem`].
impl HotbarItem {
    /// Returns the localized Chinese display name shown above the hotbar.
    ///
    /// # Returns
    /// - `&'static str` - Localized display name of the hotbar item.
    pub(crate) const fn name_zh(self) -> &'static str {
        match self {
            Self::DiamondSword => NAME_SWORD,
            Self::DiamondPickaxe => NAME_PICKAXE,
            Self::DiamondAxe => NAME_AXE,
            Self::DiamondShovel => NAME_SHOVEL,
            Self::Bow => NAME_BOW,
            Self::Apple => NAME_APPLE,
            Self::CookedSteak => NAME_STEAK,
            Self::EmptyBucket => NAME_EMPTY_BUCKET,
            Self::WaterBucket => NAME_WATER_BUCKET,
            Self::LavaBucket => NAME_LAVA_BUCKET,
            Self::WindCharge => NAME_WIND_CHARGE,
            Self::Block(b) => b.name_zh(),
        }
    }

    /// Returns the maximum stack size for this hotbar item in Survival mode.
    ///
    /// # Returns
    /// - `u16` - Maximum stack count (`1` for tools/buckets, `64` for blocks/food).
    pub const fn max_stack(self) -> u16 {
        match self {
            Self::DiamondSword
            | Self::DiamondPickaxe
            | Self::DiamondAxe
            | Self::DiamondShovel
            | Self::Bow
            | Self::WaterBucket
            | Self::LavaBucket => 1,
            Self::EmptyBucket => 16,
            Self::Apple | Self::CookedSteak | Self::WindCharge | Self::Block(_) => 64,
        }
    }

    /// Returns the melee attack damage dealt when striking a mob with this item.
    ///
    /// # Returns
    /// - `f32` - Base melee damage points before critical multiplier.
    pub const fn melee_damage(self) -> f32 {
        match self {
            Self::DiamondSword => 9.0,
            Self::DiamondAxe => 8.0,
            Self::DiamondPickaxe => 6.0,
            Self::DiamondShovel => 5.0,
            _ => 3.0,
        }
    }

    /// Returns `(hunger_restore, health_restore)` if this item is edible food.
    ///
    /// # Returns
    /// - `Option<(f32, f32)>` - Hunger and immediate health restored when eaten.
    pub const fn food_stats(self) -> Option<(f32, f32)> {
        match self {
            Self::Apple => Some((4.0, 2.0)),
            Self::CookedSteak => Some((8.0, 4.0)),
            _ => None,
        }
    }
}

/// Inherent implementation of [`BlockId`].
impl BlockId {
    /// Returns the numeric table index of this block variant.
    ///
    /// # Returns
    /// - `usize` - Variant index in `0..BLOCK_COUNT`.
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Returns whether this block is empty air.
    ///
    /// # Returns
    /// - `bool` - `true` if the block is `BlockId::Air`.
    pub const fn is_air(self) -> bool {
        matches!(self, Self::Air)
    }

    /// Returns whether entities collide solidly with this block.
    ///
    /// # Returns
    /// - `bool` - `true` for all non-air, non-liquid blocks.
    pub const fn is_solid(self) -> bool {
        !matches!(self, Self::Air | Self::Water | Self::Lava)
    }

    /// Returns whether this block behaves as a flowing liquid.
    ///
    /// # Returns
    /// - `bool` - `true` for `BlockId::Water` and `BlockId::Lava`.
    pub const fn is_liquid(self) -> bool {
        matches!(self, Self::Water | Self::Lava)
    }

    /// Returns whether this block occludes adjacent faces during greedy meshing.
    ///
    /// # Returns
    /// - `bool` - `true` for opaque blocks.
    pub const fn is_opaque(self) -> bool {
        !matches!(self, Self::Air | Self::Water | Self::Glass | Self::Ice)
    }

    /// Returns whether players can mine and break this block.
    ///
    /// # Returns
    /// - `bool` - `true` for breakable solid blocks.
    pub const fn is_breakable(self) -> bool {
        !matches!(self, Self::Air | Self::Bedrock | Self::Water | Self::Lava)
    }

    /// Returns the emissive RGB radiance used for local light emission.
    ///
    /// # Returns
    /// - `[f32; 3]` - Linear RGB emissive radiance.
    pub const fn emissive_rgb(self) -> [f32; 3] {
        match self {
            Self::Glowstone => [1.0, 0.86, 0.46],
            Self::Lantern => [1.0, 0.72, 0.30],
            Self::Lava => [1.0, 0.34, 0.06],
            Self::Amethyst => [0.42, 0.16, 0.62],
            _ => [0.0, 0.0, 0.0],
        }
    }

    /// Returns whether this block emits light into the surrounding world.
    ///
    /// # Returns
    /// - `bool` - `true` for emissive blocks.
    pub const fn is_emissive(self) -> bool {
        matches!(
            self,
            Self::Glowstone | Self::Lantern | Self::Lava | Self::Amethyst
        )
    }

    /// Returns the survival-mode mining duration in seconds for the active held tool.
    ///
    /// # Arguments
    /// - `HotbarItem` - Active held item determining tool speed bonus.
    ///
    /// # Returns
    /// - `f32` - Mining duration in seconds.
    pub const fn mining_time_secs(self, held: HotbarItem) -> f32 {
        let base: f32 = match self {
            Self::Grass
            | Self::Dirt
            | Self::Sand
            | Self::Snow
            | Self::OakLeaves
            | Self::CherryLeaves
            | Self::Tnt => 0.35,
            Self::Glass | Self::Ice | Self::Glowstone => 0.28,
            Self::OakLog | Self::OakPlanks | Self::CherryLog | Self::CherryPlanks => 0.65,
            Self::Stone | Self::Cobblestone | Self::Brick | Self::TuffBricks | Self::Lantern => {
                0.95
            }
            Self::CopperBlock
            | Self::GoldOre
            | Self::DiamondOre
            | Self::Deepslate
            | Self::Amethyst => 1.30,
            Self::Obsidian => 2.40,
            _ => 0.40,
        };
        let fast_pick: bool = matches!(held, HotbarItem::DiamondPickaxe)
            && matches!(
                self,
                Self::Stone
                    | Self::Cobblestone
                    | Self::Brick
                    | Self::TuffBricks
                    | Self::CopperBlock
                    | Self::GoldOre
                    | Self::DiamondOre
                    | Self::Deepslate
                    | Self::Amethyst
                    | Self::Obsidian
                    | Self::Lantern
                    | Self::Ice
            );
        let fast_axe: bool = matches!(held, HotbarItem::DiamondAxe)
            && matches!(
                self,
                Self::OakLog | Self::OakPlanks | Self::CherryLog | Self::CherryPlanks
            );
        let fast_shovel: bool = matches!(held, HotbarItem::DiamondShovel)
            && matches!(self, Self::Grass | Self::Dirt | Self::Sand | Self::Snow);
        let mut is_fast: bool = fast_pick;
        if fast_axe {
            is_fast = true;
        }
        if fast_shovel {
            is_fast = true;
        }
        if is_fast { base * 0.34 } else { base }
    }

    /// Returns the acoustic material family used for procedural sound effects.
    ///
    /// # Returns
    /// - `SoundMaterial` - Acoustic material category.
    pub(crate) const fn sound_material(self) -> SoundMaterial {
        match self {
            Self::Grass | Self::Dirt | Self::OakLeaves | Self::CherryLeaves | Self::Snow => {
                SoundMaterial::Grass
            }
            Self::OakLog | Self::OakPlanks | Self::CherryLog | Self::CherryPlanks => {
                SoundMaterial::Wood
            }
            Self::Sand => SoundMaterial::Sand,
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
        }
    }

    /// Returns the authentic Minecraft dropped item produced when this block is mined.
    ///
    /// # Returns
    /// - `Option<HotbarItem>` - Dropped item entity, or `None` for blocks that shatter cleanly.
    pub const fn drop_item(self) -> Option<HotbarItem> {
        match self {
            Self::Air | Self::Bedrock | Self::Water | Self::Lava | Self::Glass | Self::Ice => None,
            Self::Grass => Some(HotbarItem::Block(Self::Dirt)),
            Self::Stone => Some(HotbarItem::Block(Self::Cobblestone)),
            other => Some(HotbarItem::Block(other)),
        }
    }

    /// Returns the dropped item using a deterministic seed (allowing leaves to drop apples).
    ///
    /// # Arguments
    /// - `u32` - Deterministic hash seed for bonus leaf drops.
    ///
    /// # Returns
    /// - `Option<HotbarItem>` - Dropped item entity.
    pub const fn drop_item_with_seed(self, seed: u32) -> Option<HotbarItem> {
        match self {
            Self::OakLeaves | Self::CherryLeaves => {
                if seed.is_multiple_of(4) {
                    Some(HotbarItem::Apple)
                } else {
                    Some(HotbarItem::Block(self))
                }
            }
            _ => self.drop_item(),
        }
    }
}
