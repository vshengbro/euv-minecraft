use super::*;

/// Inherent implementation of [`FurnaceKind`].
impl FurnaceKind {
    /// Returns the smelting speed multiplier granted by this furnace specialization.
    ///
    /// # Returns
    ///
    /// - `f32` - `1.0` for standard furnaces, `2.0` for Blast Furnaces and Smokers.
    pub const fn speed_multiplier(self) -> f32 {
        match self {
            Self::Standard => 1.0,
            Self::BlastFurnace | Self::Smoker => 2.0,
        }
    }

    /// Returns whether `item` is a valid smelting input for this furnace specialization.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Candidate input item.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when this furnace can smelt `item`.
    pub const fn accepts_input(self, item: HotbarItem) -> bool {
        if item.smelt_output().is_none() {
            return false;
        }
        match self {
            Self::Standard => true,
            Self::BlastFurnace => item.is_ore_smeltable(),
            Self::Smoker => item.is_food_smeltable(),
        }
    }

    /// Encodes this furnace kind as a stable persistence byte (`0..=2`).
    ///
    /// # Returns
    ///
    /// - `u8` - Numeric furnace kind discriminant.
    pub const fn encode_u8(self) -> u8 {
        self as u8
    }

    /// Decodes a persistence byte back into a [`FurnaceKind`], defaulting unknown tags to `Standard`.
    ///
    /// # Arguments
    ///
    /// - `u8` - Encoded furnace kind discriminant.
    ///
    /// # Returns
    ///
    /// - `Self` - Decoded furnace kind.
    pub const fn decode_u8(raw: u8) -> Self {
        match raw {
            1 => Self::BlastFurnace,
            2 => Self::Smoker,
            _ => Self::Standard,
        }
    }
}

/// Inherent implementation of [`EnchantmentKind`].
impl EnchantmentKind {
    /// Returns the localized Simplified Chinese display name for this enchantment.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized enchantment label.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Sharpness => ENCH_SHARPNESS_ZH,
            Self::Efficiency => ENCH_EFFICIENCY_ZH,
            Self::Unbreaking => ENCH_UNBREAKING_ZH,
            Self::Fortune => ENCH_FORTUNE_ZH,
            Self::Protection => ENCH_PROTECTION_ZH,
            Self::FeatherFalling => ENCH_FEATHER_FALLING_ZH,
            Self::FireAspect => ENCH_FIRE_ASPECT_ZH,
            Self::Power => ENCH_POWER_ZH,
            Self::Looting => ENCH_LOOTING_ZH,
            Self::Mending => ENCH_MENDING_ZH,
        }
    }

    /// Returns the maximum legitimate tier level attainable for this enchantment.
    ///
    /// # Returns
    ///
    /// - `u8` - Maximum enchantment level (`1..=5`).
    pub const fn max_level(self) -> u8 {
        match self {
            Self::Sharpness | Self::Efficiency | Self::Power => 5,
            Self::Protection | Self::FeatherFalling => 4,
            Self::Unbreaking | Self::Fortune | Self::Looting => 3,
            Self::FireAspect => 2,
            Self::Mending => 1,
        }
    }

    /// Encodes this enchantment variant as a stable persistence byte (`1..=10`).
    ///
    /// # Returns
    ///
    /// - `u8` - Numeric enchantment discriminant.
    pub const fn encode_u8(self) -> u8 {
        self as u8
    }

    /// Decodes a persistence byte back into an [`EnchantmentKind`].
    ///
    /// # Arguments
    ///
    /// - `u8` - Numeric enchantment discriminant.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matching enchantment variant, or `None` if out of range.
    pub const fn decode_u8(raw: u8) -> Option<Self> {
        match raw {
            1 => Some(Self::Sharpness),
            2 => Some(Self::Efficiency),
            3 => Some(Self::Unbreaking),
            4 => Some(Self::Fortune),
            5 => Some(Self::Protection),
            6 => Some(Self::FeatherFalling),
            7 => Some(Self::FireAspect),
            8 => Some(Self::Power),
            9 => Some(Self::Looting),
            10 => Some(Self::Mending),
            _ => None,
        }
    }
}

/// Inherent implementation of [`ItemEnchantments`].
impl ItemEnchantments {
    /// Returns whether no enchantments are currently stored in this set.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when all four slots are empty.
    pub fn is_empty(&self) -> bool {
        self.get_entries().iter().all(Option::is_none)
    }

    /// Returns the number of active enchantments stored in this set (`0..=4`).
    ///
    /// # Returns
    ///
    /// - `usize` - Count of occupied enchantment entries.
    pub fn count(&self) -> usize {
        self.get_entries()
            .iter()
            .filter(|e: &&Option<EnchantEntry>| e.is_some())
            .count()
    }

    /// Returns the active tier level of `kind`, or `0` when absent.
    ///
    /// # Arguments
    ///
    /// - `EnchantmentKind` - Enchantment kind to query.
    ///
    /// # Returns
    ///
    /// - `u8` - Active level (`1..=5`), or `0` if not present.
    pub fn level_of(&self, kind: EnchantmentKind) -> u8 {
        for entry in self.get_entries().iter().flatten() {
            if entry.get_kind() == kind {
                return entry.get_level();
            }
        }
        0
    }

    /// Adds `kind` at `level` or upgrades an existing matching enchantment up to `kind.max_level()`.
    ///
    /// # Arguments
    ///
    /// - `EnchantmentKind` - Enchantment kind to infuse.
    /// - `u8` - Requested enchantment level.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the enchantment set changed.
    pub fn add_or_upgrade(&mut self, kind: EnchantmentKind, level: u8) -> bool {
        if level == 0 {
            return false;
        }
        let max_lvl: u8 = kind.max_level();
        let clamped: u8 = level.min(max_lvl);
        for slot in self.get_mut_entries().iter_mut() {
            if let Some(existing) = slot
                && existing.get_kind() == kind
            {
                let cur: u8 = existing.get_level();
                let next: u8 = if cur == clamped && clamped < max_lvl {
                    clamped + 1
                } else if clamped > cur {
                    clamped
                } else {
                    return false;
                };
                existing.set_level(next);
                return true;
            }
        }
        for slot in self.get_mut_entries().iter_mut() {
            if slot.is_none() {
                *slot = Some(EnchantEntry::new(kind, clamped));
                return true;
            }
        }
        false
    }

    /// Merges all enchantments from `other` into `self` using authentic Anvil combine rules.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source enchantment set to merge from.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if at least one enchantment was added or upgraded.
    pub fn merge_from(&mut self, other: &Self) -> bool {
        let mut changed: bool = false;
        for entry in other.get_entries().iter().flatten() {
            if self.add_or_upgrade(entry.get_kind(), entry.get_level()) {
                changed = true;
            }
        }
        changed
    }
}

/// Inherent implementation of [`PotionEffectKind`].
impl PotionEffectKind {
    /// Returns the localized Simplified Chinese display name for this status effect.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized status effect label.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Swiftness => EFF_SWIFTNESS_ZH,
            Self::Strength => EFF_STRENGTH_ZH,
            Self::FireResistance => EFF_FIRE_RESISTANCE_ZH,
            Self::NightVision => EFF_NIGHT_VISION_ZH,
            Self::Regeneration => EFF_REGENERATION_ZH,
            Self::SlowFalling => EFF_SLOW_FALLING_ZH,
            Self::WaterBreathing => EFF_WATER_BREATHING_ZH,
            Self::Invisibility => EFF_INVISIBILITY_ZH,
            Self::Poison => EFF_POISON_ZH,
            Self::Wither => EFF_WITHER_ZH,
            Self::Levitation => EFF_LEVITATION_ZH,
            Self::Resistance => EFF_RESISTANCE_ZH,
        }
    }

    /// Encodes this status effect variant as a stable persistence byte (`1..=12`).
    ///
    /// # Returns
    ///
    /// - `u8` - Numeric status effect discriminant.
    pub const fn encode_u8(self) -> u8 {
        self as u8
    }

    /// Decodes a persistence byte back into a [`PotionEffectKind`].
    ///
    /// # Arguments
    ///
    /// - `u8` - Numeric status effect discriminant.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matching status effect variant, or `None` if out of range.
    pub const fn decode_u8(raw: u8) -> Option<Self> {
        match raw {
            1 => Some(Self::Swiftness),
            2 => Some(Self::Strength),
            3 => Some(Self::FireResistance),
            4 => Some(Self::NightVision),
            5 => Some(Self::Regeneration),
            6 => Some(Self::SlowFalling),
            7 => Some(Self::WaterBreathing),
            8 => Some(Self::Invisibility),
            9 => Some(Self::Poison),
            10 => Some(Self::Wither),
            11 => Some(Self::Levitation),
            12 => Some(Self::Resistance),
            _ => None,
        }
    }

    /// Returns whether this status effect is harmful to the affected player.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for Poison, Wither, and Levitation.
    pub const fn is_harmful(self) -> bool {
        matches!(self, Self::Poison | Self::Wither | Self::Levitation)
    }

    /// Returns the distinct RGB badge color used to render this status effect on the HUD.
    ///
    /// # Returns
    ///
    /// - `[u8; 3]` - sRGB badge color triple.
    pub const fn badge_rgb(self) -> [u8; 3] {
        match self {
            Self::Swiftness => [124, 175, 198],
            Self::Strength => [147, 36, 35],
            Self::FireResistance => [228, 154, 58],
            Self::NightVision => [31, 31, 161],
            Self::Regeneration => [205, 92, 171],
            Self::SlowFalling => [247, 248, 224],
            Self::WaterBreathing => [46, 82, 153],
            Self::Invisibility => [127, 131, 146],
            Self::Poison => [78, 147, 49],
            Self::Wither => [53, 42, 39],
            Self::Levitation => [206, 255, 255],
            Self::Resistance => [153, 69, 58],
        }
    }
}

/// Inherent implementation of [`StatusEffectManager`].
impl StatusEffectManager {
    /// Applies or refreshes a timed status effect, preserving the highest amplifier and longest duration.
    ///
    /// # Arguments
    ///
    /// - `PotionEffectKind` - Effect kind to activate.
    /// - `f32` - Effect duration in seconds.
    /// - `u8` - Effect potency amplifier (`>= 1`).
    pub fn apply(&mut self, kind: PotionEffectKind, duration_secs: f32, amplifier: u8) {
        if !duration_secs.is_finite() || duration_secs <= 0.0 {
            return;
        }
        let amp: u8 = amplifier.max(1);
        for active in self.get_mut_effects().iter_mut() {
            if active.get_kind() == kind {
                let next_dur: f32 = active.get_remaining_secs().max(duration_secs);
                let next_amp: u8 = active.get_amplifier().max(amp);
                active.set_remaining_secs(next_dur);
                active.set_amplifier(next_amp);
                return;
            }
        }
        self.get_mut_effects()
            .push(ActivePotionEffect::new(kind, duration_secs, amp));
    }

    /// Advances all active status effect timers by `dt` seconds and returns `(heal_hp, damage_hp)` accumulated.
    ///
    /// # Arguments
    ///
    /// - `f32` - Elapsed simulation time in seconds.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - `(heal_hp, damage_hp)` produced by Regeneration, Poison, and Wither during `dt`.
    pub fn tick(&mut self, dt: f32) -> (f32, f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return (0.0, 0.0);
        }
        let mut heal_hp: f32 = 0.0;
        let mut damage_hp: f32 = 0.0;
        for active in self.get_mut_effects().iter_mut() {
            let rem: f32 = active.get_remaining_secs().max(0.0);
            let step: f32 = dt.min(rem);
            let amp: f32 = active.get_amplifier().max(1) as f32;
            match active.get_kind() {
                PotionEffectKind::Regeneration => {
                    heal_hp += REGEN_HP_PER_SEC * amp * step;
                }
                PotionEffectKind::Poison => {
                    damage_hp += POISON_DMG_PER_SEC * amp * step;
                }
                PotionEffectKind::Wither => {
                    damage_hp += WITHER_DMG_PER_SEC * amp * step;
                }
                _ => {}
            }
            active.set_remaining_secs((rem - dt).max(0.0));
        }
        self.get_mut_effects()
            .retain(|e: &ActivePotionEffect| e.get_remaining_secs() > EFFECT_EPSILON);
        (heal_hp, damage_hp)
    }

    /// Removes all active status effects immediately.
    pub fn clear(&mut self) {
        self.get_mut_effects().clear();
    }

    /// Returns whether `kind` is currently active on the player.
    ///
    /// # Arguments
    ///
    /// - `PotionEffectKind` - Status effect to check.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `kind` has positive remaining duration.
    pub fn has(&self, kind: PotionEffectKind) -> bool {
        self.get_effects()
            .iter()
            .any(|e: &ActivePotionEffect| e.get_kind() == kind && e.get_remaining_secs() > 0.0)
    }

    /// Returns the active amplifier level of `kind`, or `0` when not active.
    ///
    /// # Arguments
    ///
    /// - `PotionEffectKind` - Status effect to query.
    ///
    /// # Returns
    ///
    /// - `u8` - Active amplifier (`1..=255`), or `0` if absent.
    pub fn amplifier_of(&self, kind: PotionEffectKind) -> u8 {
        for active in self.get_effects() {
            if active.get_kind() == kind && active.get_remaining_secs() > 0.0 {
                return active.get_amplifier().max(1);
            }
        }
        0
    }

    /// Returns the horizontal movement speed multiplier granted by active Swiftness effects.
    ///
    /// # Returns
    ///
    /// - `f32` - Movement speed multiplier (`1.0` baseline).
    pub fn speed_multiplier(&self) -> f32 {
        let amp: u8 = self.amplifier_of(PotionEffectKind::Swiftness);
        1.0 + (amp as f32) * SWIFTNESS_BONUS_PER_AMP
    }

    /// Returns the flat melee attack damage bonus granted by active Strength effects.
    ///
    /// # Returns
    ///
    /// - `f32` - Bonus melee damage points.
    pub fn melee_damage_bonus(&self) -> f32 {
        let amp: u8 = self.amplifier_of(PotionEffectKind::Strength);
        (amp as f32) * STRENGTH_DMG_PER_AMP
    }

    /// Returns the incoming damage multiplier granted by active Resistance effects (`0.20..=1.0`).
    ///
    /// # Returns
    ///
    /// - `f32` - Damage multiplier (`1.0` when no Resistance is active).
    pub fn damage_reduction_mult(&self) -> f32 {
        let amp: u8 = self.amplifier_of(PotionEffectKind::Resistance);
        (1.0 - (amp as f32) * RESISTANCE_REDUCTION_PER_AMP).clamp(MIN_ARMOR_DAMAGE_MULT, 1.0)
    }

    /// Returns whether Fire Resistance immunity is active.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when immune to fire and lava damage.
    pub fn has_fire_resistance(&self) -> bool {
        self.has(PotionEffectKind::FireResistance)
    }

    /// Returns whether Slow Falling descent damping is active.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when Slow Falling is active.
    pub fn has_slow_falling(&self) -> bool {
        self.has(PotionEffectKind::SlowFalling)
    }

    /// Returns whether underwater Water Breathing immunity is active.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when Water Breathing is active.
    pub fn has_water_breathing(&self) -> bool {
        self.has(PotionEffectKind::WaterBreathing)
    }

    /// Returns whether Night Vision dark-cavern illumination is active.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when Night Vision is active.
    pub fn has_night_vision(&self) -> bool {
        self.has(PotionEffectKind::NightVision)
    }

    /// Returns whether Invisibility mob-aggro stealth is active.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when Invisibility is active.
    pub fn has_invisibility(&self) -> bool {
        self.has(PotionEffectKind::Invisibility)
    }

    /// Returns upward vertical velocity forced by active Levitation effects (`0.0` when inactive).
    ///
    /// # Returns
    ///
    /// - `f32` - Upward velocity in blocks per second.
    pub fn levitation_vy(&self) -> f32 {
        let amp: u8 = self.amplifier_of(PotionEffectKind::Levitation);
        (amp as f32) * LEVITATION_VY_PER_AMP
    }

    /// Consumes a brewed potion or golden apple item, activating its status effects and returning instant healing HP.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Consumed potion or golden food item.
    ///
    /// # Returns
    ///
    /// - `f32` - Immediate health points restored (`8.0` for `PotionHealing`, `0.0` for timed-only potions).
    pub fn apply_potion_item(&mut self, item: HotbarItem) -> f32 {
        match item {
            HotbarItem::PotionHealing => POTION_HEALING_INSTANT_HP,
            HotbarItem::PotionSwiftness => {
                self.apply(PotionEffectKind::Swiftness, POTION_DURATION_LONG_SECS, 1);
                0.0
            }
            HotbarItem::PotionStrength => {
                self.apply(PotionEffectKind::Strength, POTION_DURATION_LONG_SECS, 1);
                0.0
            }
            HotbarItem::PotionFireResistance => {
                self.apply(
                    PotionEffectKind::FireResistance,
                    POTION_DURATION_LONG_SECS,
                    1,
                );
                0.0
            }
            HotbarItem::PotionNightVision => {
                self.apply(PotionEffectKind::NightVision, POTION_DURATION_LONG_SECS, 1);
                0.0
            }
            HotbarItem::PotionRegeneration => {
                self.apply(
                    PotionEffectKind::Regeneration,
                    POTION_DURATION_REGEN_SECS,
                    1,
                );
                0.0
            }
            HotbarItem::PotionSlowFalling => {
                self.apply(PotionEffectKind::SlowFalling, POTION_DURATION_MED_SECS, 1);
                0.0
            }
            HotbarItem::PotionWaterBreathing => {
                self.apply(
                    PotionEffectKind::WaterBreathing,
                    POTION_DURATION_LONG_SECS,
                    1,
                );
                0.0
            }
            HotbarItem::PotionInvisibility => {
                self.apply(PotionEffectKind::Invisibility, POTION_DURATION_LONG_SECS, 1);
                0.0
            }
            HotbarItem::GoldenApple => {
                self.apply(PotionEffectKind::Regeneration, 5.0, 2);
                self.apply(PotionEffectKind::Resistance, 120.0, 1);
                GOLDEN_APPLE_INSTANT_HP
            }
            HotbarItem::EnchantedGoldenApple => {
                self.apply(PotionEffectKind::Regeneration, 20.0, 2);
                self.apply(PotionEffectKind::Resistance, 300.0, 2);
                self.apply(PotionEffectKind::FireResistance, 300.0, 1);
                POTION_HEALING_INSTANT_HP
            }
            _ => 0.0,
        }
    }
}

/// Inherent implementation of [`RecipeCategory`].
impl RecipeCategory {
    /// Returns the ordered slice of all eight recipe book tabs.
    ///
    /// # Returns
    ///
    /// - `&'static [RecipeCategory]` - Complete recipe category tab list.
    pub const fn all() -> &'static [RecipeCategory] {
        ALL_RECIPE_CATEGORIES
    }

    /// Returns the localized Simplified Chinese display label for this recipe category.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized category name.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Basics => CAT_BASICS_ZH,
            Self::Tools => CAT_TOOLS_ZH,
            Self::Combat => CAT_COMBAT_ZH,
            Self::Armor => CAT_ARMOR_ZH,
            Self::Blocks => CAT_BLOCKS_ZH,
            Self::Stations => CAT_STATIONS_ZH,
            Self::Brewing => CAT_BREWING_ZH,
            Self::Dimensions => CAT_DIMENSIONS_ZH,
        }
    }
}

/// Inherent implementation of [`ContainerSlotRef`].
impl ContainerSlotRef {
    /// Returns whether `stack` is allowed to be placed into this container slot.
    ///
    /// # Arguments
    ///
    /// - `ItemStack` - Candidate item stack being placed.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when placement is permitted by slot rules.
    pub(crate) fn can_accept(self, stack: ItemStack) -> bool {
        match self {
            Self::CraftOutput | Self::FurnaceOutput | Self::AnvilOutput | Self::SmithOutput => {
                false
            }
            Self::Armor(idx) => {
                if let Some(slot) = stack.get_item().armor_slot() {
                    armor_slot_index(slot) == idx
                } else {
                    false
                }
            }
            Self::FurnaceFuel => stack.get_item().fuel_seconds() > 0.0,
            Self::BrewFuel => stack.get_item() == HotbarItem::BlazePowder,
            Self::BrewBottle(idx) => {
                idx < BREW_BOTTLE_SLOTS && is_brew_bottle_item(stack.get_item())
            }
            Self::EnchantTarget => stack.get_item().is_enchantable(),
            Self::EnchantLapis => stack.get_item() == HotbarItem::LapisLazuli,
            Self::Inventory(idx) => idx < INVENTORY_SLOTS,
            Self::CraftGrid(idx) => idx < CRAFT_GRID_SLOTS,
            Self::ChestSlot(idx) => idx < CHEST_SLOTS,
            Self::Offhand
            | Self::FurnaceInput
            | Self::BrewReagent
            | Self::AnvilLeft
            | Self::AnvilRight
            | Self::SmithBase
            | Self::SmithUpgrade
            | Self::StonecutterInput => true,
        }
    }
}

/// Inherent implementation of [`ItemStack`].
impl ItemStack {
    /// Creates a new item stack initialized with full durability for durable items.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Item or block variant.
    /// - `u16` - Stack quantity (clamped to `item.max_stack()`).
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized item stack with full durability.
    pub const fn new_full(item: HotbarItem, count: u16) -> Self {
        let max_stack: u16 = item.max_stack();
        let clamped_count: u16 = if count > max_stack { max_stack } else { count };
        Self {
            item,
            count: clamped_count,
            durability: item.max_durability(),
            enchants: ItemEnchantments { entries: [None; 4] },
        }
    }

    /// Creates a new item stack with an explicit durability value clamped to the item's maximum.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Item or block variant.
    /// - `u16` - Stack quantity (clamped to `item.max_stack()`).
    /// - `u16` - Remaining durability value.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized item stack with bounded durability.
    pub const fn new_with_durability(item: HotbarItem, count: u16, durability: u16) -> Self {
        Self::new_enchanted(
            item,
            count,
            durability,
            ItemEnchantments { entries: [None; 4] },
        )
    }

    /// Creates a new item stack with explicit durability and arcane enchantments.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Item or block variant.
    /// - `u16` - Stack quantity (clamped to `item.max_stack()`).
    /// - `u16` - Remaining durability value (clamped to `item.max_durability()`).
    /// - `ItemEnchantments` - Infused enchantment set.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized item stack carrying the supplied enchantments.
    pub const fn new_enchanted(
        item: HotbarItem,
        count: u16,
        durability: u16,
        enchants: ItemEnchantments,
    ) -> Self {
        let max_stack: u16 = item.max_stack();
        let clamped_count: u16 = if count > max_stack { max_stack } else { count };
        let max_dur: u16 = item.max_durability();
        let clamped_dur: u16 = if max_dur == 0 {
            0
        } else if durability > max_dur {
            max_dur
        } else {
            durability
        };
        Self {
            item,
            count: clamped_count,
            durability: clamped_dur,
            enchants,
        }
    }

    /// Returns whether this item stack carries at least one arcane enchantment.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `enchants` is non-empty.
    pub fn is_enchanted(&self) -> bool {
        !self.get_enchants().is_empty()
    }

    /// Returns the tier level of `kind` infused on this item stack (`0` if absent).
    ///
    /// # Arguments
    ///
    /// - `EnchantmentKind` - Enchantment kind to query.
    ///
    /// # Returns
    ///
    /// - `u8` - Active level (`1..=5`), or `0` when absent.
    pub fn enchant_level(&self, kind: EnchantmentKind) -> u8 {
        self.get_enchants().level_of(kind)
    }

    /// Infuses or upgrades `kind` at `level` on this item stack.
    ///
    /// # Arguments
    ///
    /// - `EnchantmentKind` - Enchantment kind to add or upgrade.
    /// - `u8` - Requested enchantment level.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the item's enchantment set was modified.
    pub fn add_enchantment(&mut self, kind: EnchantmentKind, level: u8) -> bool {
        self.get_mut_enchants().add_or_upgrade(kind, level)
    }

    /// Returns total melee damage including any Sharpness enchantment bonus.
    ///
    /// # Returns
    ///
    /// - `f32` - Effective melee attack damage.
    pub fn effective_melee_damage(&self) -> f32 {
        let sharp: u8 = self.enchant_level(EnchantmentKind::Sharpness);
        self.get_item().melee_damage() + (sharp as f32) * SHARPNESS_DMG_PER_LVL
    }

    /// Returns the mining speed multiplier contributed by Efficiency enchantments (`1.0` when unenchanted).
    ///
    /// # Returns
    ///
    /// - `f32` - Mining speed multiplier (`1.0..=2.4`).
    pub fn effective_mining_speed_mult(&self) -> f32 {
        let eff: u8 = self.enchant_level(EnchantmentKind::Efficiency);
        1.0 + (eff as f32) * EFFICIENCY_SPEED_PER_LVL
    }

    /// Returns effective armor protection points including any Protection enchantment bonus.
    ///
    /// # Returns
    ///
    /// - `f32` - Effective armor protection value.
    pub fn effective_armor_protection(&self) -> f32 {
        let prot: u8 = self.enchant_level(EnchantmentKind::Protection);
        self.get_item().armor_points() + (prot as f32) * PROTECTION_POINTS_PER_LVL
    }

    /// Returns fractional fall damage reduction granted by Feather Falling (`0.0..=0.48`).
    ///
    /// # Returns
    ///
    /// - `f32` - Fall damage reduction fraction.
    pub fn feather_falling_reduction(&self) -> f32 {
        let ff: u8 = self.enchant_level(EnchantmentKind::FeatherFalling);
        ((ff as f32) * FEATHER_FALLING_REDUCTION_PER_LVL).clamp(0.0, MAX_FEATHER_FALLING_REDUCTION)
    }

    /// Computes deterministic extra mineral drops granted by Fortune using `seed`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Deterministic block-harvest seed.
    ///
    /// # Returns
    ///
    /// - `u16` - Bonus drop count in `0..=fortune_level`.
    pub fn fortune_extra_rolls(&self, seed: u32) -> u16 {
        let fortune: u8 = self.enchant_level(EnchantmentKind::Fortune);
        if fortune == 0 {
            return 0;
        }
        let roll: u32 = hash_u32(seed) % ((fortune as u32) + 2);
        if roll < 2 { 0 } else { (roll - 1) as u16 }
    }

    /// Returns the remaining durability ratio in `0.0..=1.0` (`1.0` for non-durable or undamaged items).
    ///
    /// # Returns
    ///
    /// - `f32` - Normalized remaining durability ratio.
    pub fn durability_ratio(&self) -> f32 {
        let max_dur: u16 = self.get_item().max_durability();
        if max_dur == 0 {
            return 1.0;
        }
        (self.get_durability() as f32 / max_dur as f32).clamp(0.0, 1.0)
    }

    /// Consumes one point of durability from a durable item, returning `true` when it breaks.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if a durable item reached zero durability and broke.
    pub fn damage_one(&mut self) -> bool {
        let max_dur: u16 = self.get_item().max_durability();
        if max_dur == 0 {
            return false;
        }
        let current: u16 = self.get_durability();
        if current <= 1 {
            self.set_durability(0);
            return true;
        }
        self.set_durability(current - 1);
        false
    }

    /// Applies one durability wear roll respecting Unbreaking enchantment odds using `seed`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Deterministic wear roll seed.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the durable item broke on this use.
    pub fn damage_one_with_seed(&mut self, seed: u32) -> bool {
        let max_dur: u16 = self.get_item().max_durability();
        if max_dur == 0 {
            return false;
        }
        let unbreaking: u8 = self.enchant_level(EnchantmentKind::Unbreaking);
        if unbreaking > 0 && !hash_u32(seed).is_multiple_of((unbreaking as u32) + 1) {
            return false;
        }
        self.damage_one()
    }

    /// Returns whether this stack can merge with `other` inside a single inventory slot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Candidate stack to test compatibility against.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when both stacks share item, durability, enchantments, and support stacking (`max_stack > 1`).
    pub fn can_stack_with(&self, other: &Self) -> bool {
        self.get_item() == other.get_item()
            && self.get_item().max_stack() > 1
            && self.get_durability() == other.get_durability()
            && self.get_enchants() == other.get_enchants()
    }
}

/// Inherent implementation of [`CraftRecipe`].
impl CraftRecipe {
    /// Returns the complete static slice of authentic crafting recipes.
    ///
    /// # Returns
    ///
    /// - `&'static [CraftRecipe]` - Global recipe catalog.
    pub const fn all() -> &'static [CraftRecipe] {
        RECIPES
    }

    /// Returns whether this recipe matches a user search query by recipe label or output item name.
    ///
    /// # Arguments
    ///
    /// - `&str` - Search filter query string.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `query` is empty or matches case-insensitively.
    pub fn matches_query(&self, query: &str) -> bool {
        let trimmed: &str = query.trim();
        if trimmed.is_empty() {
            return true;
        }
        let needle: String = trimmed.to_lowercase();
        self.get_name_zh().to_lowercase().contains(&needle)
            || self
                .get_output_item()
                .name_zh()
                .to_lowercase()
                .contains(&needle)
    }
}

/// Default empty 27-slot chest initialization.
impl Default for ChestState {
    /// Creates an empty 27-slot chest.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty chest container.
    fn default() -> Self {
        Self {
            slots: [None; CHEST_SLOTS],
        }
    }
}

/// Default Enchanting Table initialization with deterministic initial seed.
impl Default for EnchantingState {
    /// Creates an empty Enchanting Table with its default deterministic seed.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized Enchanting Table state.
    fn default() -> Self {
        Self {
            target: None,
            lapis: None,
            seed: DEFAULT_ENCHANT_SEED,
            bookshelf_count: 0,
        }
    }
}

/// Default empty 36-slot player inventory initialization.
impl Default for PlayerInventory {
    /// Creates an empty player inventory with slot `0` selected.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty player inventory.
    fn default() -> Self {
        Self {
            slots: [None; INVENTORY_SLOTS],
            armor: [None; ARMOR_SLOTS],
            offhand: None,
            cursor: None,
            selected_hotbar: 0,
            craft_grid: [None; CRAFT_GRID_SLOTS],
        }
    }
}

/// Inherent implementation of [`PlayerInventory`].
impl PlayerInventory {
    /// Creates an authentic survival starter inventory with wooden tools, torches, food, planks, and a crafting table.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated survival starter inventory.
    pub fn starter_survival() -> Self {
        let mut inv: Self = Self::default();
        let slots: &mut [Option<ItemStack>; INVENTORY_SLOTS] = inv.get_mut_slots();
        slots[0] = Some(ItemStack::new_full(HotbarItem::WoodPickaxe, 1));
        slots[1] = Some(ItemStack::new_full(HotbarItem::WoodAxe, 1));
        slots[2] = Some(ItemStack::new_full(HotbarItem::WoodSword, 1));
        slots[3] = Some(ItemStack::new_full(HotbarItem::Block(BlockId::Torch), 16));
        slots[4] = Some(ItemStack::new_full(HotbarItem::Apple, 6));
        slots[5] = Some(ItemStack::new_full(HotbarItem::Bread, 4));
        slots[6] = Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::OakPlanks),
            16,
        ));
        slots[7] = Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::CraftingTable),
            1,
        ));
        inv
    }

    /// Creates a creative starter inventory loaded with diamond tools, bow, food, buckets, stations, and building blocks.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated creative starter inventory.
    pub fn starter_creative() -> Self {
        let mut inv: Self = Self::default();
        let slots: &mut [Option<ItemStack>; INVENTORY_SLOTS] = inv.get_mut_slots();
        slots[0] = Some(ItemStack::new_full(HotbarItem::DiamondSword, 1));
        slots[1] = Some(ItemStack::new_full(HotbarItem::DiamondPickaxe, 1));
        slots[2] = Some(ItemStack::new_full(HotbarItem::DiamondAxe, 1));
        slots[3] = Some(ItemStack::new_full(HotbarItem::Bow, 1));
        slots[4] = Some(ItemStack::new_full(HotbarItem::CookedSteak, 64));
        slots[5] = Some(ItemStack::new_full(HotbarItem::Block(BlockId::Torch), 64));
        slots[6] = Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::OakPlanks),
            64,
        ));
        slots[7] = Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::CraftingTable),
            16,
        ));
        slots[8] = Some(ItemStack::new_full(HotbarItem::Block(BlockId::Furnace), 16));
        slots[9] = Some(ItemStack::new_full(HotbarItem::DiamondShovel, 1));
        slots[10] = Some(ItemStack::new_full(HotbarItem::WaterBucket, 1));
        slots[11] = Some(ItemStack::new_full(HotbarItem::LavaBucket, 1));
        slots[12] = Some(ItemStack::new_full(HotbarItem::Arrow, 64));
        slots[13] = Some(ItemStack::new_full(HotbarItem::Block(BlockId::Chest), 16));
        slots[14] = Some(ItemStack::new_full(HotbarItem::Block(BlockId::Bed), 4));
        slots[15] = Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::Cobblestone),
            64,
        ));
        slots[16] = Some(ItemStack::new_full(HotbarItem::Block(BlockId::Stone), 64));
        slots[17] = Some(ItemStack::new_full(HotbarItem::Block(BlockId::Glass), 64));
        slots[18] = Some(ItemStack::new_full(HotbarItem::Block(BlockId::Lantern), 64));
        slots[19] = Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::Glowstone),
            64,
        ));
        slots[20] = Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::Obsidian),
            64,
        ));
        slots[21] = Some(ItemStack::new_full(HotbarItem::Block(BlockId::Tnt), 64));
        slots[22] = Some(ItemStack::new_full(HotbarItem::Block(BlockId::OakLog), 64));
        slots[23] = Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::BirchPlanks),
            64,
        ));
        slots[24] = Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::SprucePlanks),
            64,
        ));
        slots[25] = Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::CherryPlanks),
            64,
        ));
        slots[26] = Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::Sandstone),
            64,
        ));
        slots[27] = Some(ItemStack::new_full(
            HotbarItem::Block(BlockId::TuffBricks),
            64,
        ));
        slots[28] = Some(ItemStack::new_full(HotbarItem::Block(BlockId::Brick), 64));
        slots[29] = Some(ItemStack::new_full(HotbarItem::IronIngot, 64));
        slots[30] = Some(ItemStack::new_full(HotbarItem::Coal, 64));
        slots[31] = Some(ItemStack::new_full(HotbarItem::Diamond, 64));
        slots[32] = Some(ItemStack::new_full(HotbarItem::Apple, 64));
        slots[33] = Some(ItemStack::new_full(HotbarItem::WindCharge, 64));
        inv
    }

    /// Returns the item stack currently selected on the hotbar, if any.
    ///
    /// # Returns
    ///
    /// - `Option<ItemStack>` - Selected hotbar stack, or `None` when empty.
    pub fn selected_stack(&self) -> Option<ItemStack> {
        let idx: usize = self.get_selected_hotbar().min(HOTBAR_SLOTS - 1);
        self.get_slots()[idx]
    }

    /// Returns the [`HotbarItem`] variant in the active hotbar slot, if any.
    ///
    /// # Returns
    ///
    /// - `Option<HotbarItem>` - Active hotbar item variant.
    pub fn selected_item(&self) -> Option<HotbarItem> {
        self.selected_stack().map(|s: ItemStack| s.get_item())
    }

    /// Adds `count` full-durability units of `item`, stacking existing slots first, then empty hotbar and backpack slots.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Item kind to add.
    /// - `u16` - Number of items to add.
    ///
    /// # Returns
    ///
    /// - `u16` - Overflow quantity that could not fit into the inventory.
    pub fn add_item(&mut self, item: HotbarItem, count: u16) -> u16 {
        if count == 0 {
            return 0;
        }
        let max_stack: u16 = item.max_stack();
        let mut remaining: u16 = count;
        while remaining > 0 {
            let chunk: u16 = remaining.min(max_stack);
            let stack: ItemStack = ItemStack::new_full(item, chunk);
            if let Some(leftover) = self.add_stack(stack) {
                let not_added: u16 = leftover.get_count();
                remaining = remaining.saturating_sub(chunk - not_added);
                return remaining;
            }
            remaining -= chunk;
        }
        0
    }

    /// Inserts `stack` preserving durability and enchantments, merging compatible stacks first.
    ///
    /// # Arguments
    ///
    /// - `ItemStack` - Item stack to insert.
    ///
    /// # Returns
    ///
    /// - `Option<ItemStack>` - Remaining overflow stack, or `None` when fully inserted.
    pub fn add_stack(&mut self, stack: ItemStack) -> Option<ItemStack> {
        insert_stack_into_slice(self.get_mut_slots(), stack)
    }

    /// Counts total units of `item` across all 36 main inventory slots.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Item kind to count.
    ///
    /// # Returns
    ///
    /// - `u16` - Saturating total count across hotbar and backpack.
    pub fn count_item(&self, item: HotbarItem) -> u16 {
        let mut total: u16 = 0;
        for slot in self.get_slots() {
            if let Some(stack) = slot
                && stack.get_item() == item
            {
                total = total.saturating_add(stack.get_count());
            }
        }
        total
    }

    /// Atomically consumes `count` units of `item` from the 36 inventory slots when enough exist.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Item kind to consume.
    /// - `u16` - Quantity required.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `count` items were deducted; `false` with no mutation if insufficient.
    pub fn consume_item(&mut self, item: HotbarItem, count: u16) -> bool {
        if count == 0 {
            return true;
        }
        if self.count_item(item) < count {
            return false;
        }
        let mut remaining: u16 = count;
        for slot in self.get_mut_slots().iter_mut() {
            if remaining == 0 {
                break;
            }
            if let Some(stack) = slot
                && stack.get_item() == item
            {
                let take: u16 = stack.get_count().min(remaining);
                remaining -= take;
                let left: u16 = stack.get_count() - take;
                if left == 0 {
                    *slot = None;
                } else {
                    stack.set_count(left);
                }
            }
        }
        true
    }

    /// Decrements durability by one on the selected hotbar tool, clearing the slot if it breaks.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the selected tool broke and was removed.
    pub fn damage_selected_tool(&mut self) -> bool {
        let idx: usize = self.get_selected_hotbar().min(HOTBAR_SLOTS - 1);
        let Some(mut stack) = self.get_slots()[idx] else {
            return false;
        };
        let broke: bool = stack.damage_one();
        if broke {
            self.get_mut_slots()[idx] = None;
        } else {
            self.get_mut_slots()[idx] = Some(stack);
        }
        broke
    }

    /// Applies `amount` durability wear to every equipped armor piece and removes broken pieces.
    ///
    /// # Arguments
    ///
    /// - `u16` - Durability damage points to subtract from each equipped armor piece.
    pub fn damage_armor(&mut self, amount: u16) {
        if amount == 0 {
            return;
        }
        for slot in self.get_mut_armor().iter_mut() {
            if let Some(mut piece) = *slot {
                let mut broke: bool = false;
                for _ in 0..amount {
                    if piece.damage_one() {
                        broke = true;
                        break;
                    }
                }
                if broke {
                    *slot = None;
                } else {
                    *slot = Some(piece);
                }
            }
        }
    }

    /// Computes total defense points contributed by all equipped armor pieces (`0.0..=20.0`).
    ///
    /// # Returns
    ///
    /// - `f32` - Total armor rating clamped to `0.0..=20.0`.
    pub fn total_armor_points(&self) -> f32 {
        let mut points: f32 = 0.0;
        for piece in self.get_armor().iter().flatten() {
            points += piece.get_item().armor_points();
        }
        points.clamp(0.0, MAX_ARMOR_POINTS)
    }

    /// Computes the incoming damage multiplier granted by equipped armor and Protection enchantments.
    ///
    /// # Returns
    ///
    /// - `f32` - Damage multiplier applied to incoming attacks.
    pub fn armor_damage_multiplier(&self) -> f32 {
        let reduction: f32 =
            (self.total_armor_points() * ARMOR_POINT_REDUCTION).min(MAX_ARMOR_REDUCTION);
        let base_mult: f32 = (1.0 - reduction).clamp(MIN_ARMOR_DAMAGE_MULT, 1.0);
        let mut prot_levels: u32 = 0;
        for piece in self.get_armor().iter().flatten() {
            prot_levels += piece.enchant_level(EnchantmentKind::Protection) as u32;
        }
        if prot_levels == 0 {
            return base_mult;
        }
        let extra_red: f32 = ((prot_levels as f32) * PROTECTION_REDUCTION_PER_LVL)
            .min(MAX_PROTECTION_EXTRA_REDUCTION);
        (base_mult * (1.0 - extra_red)).clamp(MIN_ENCHANTED_ARMOR_DAMAGE_MULT, 1.0)
    }

    /// Computes total fall damage reduction from Feather Falling boots (`0.0..=0.48`).
    ///
    /// # Returns
    ///
    /// - `f32` - Fall damage reduction fraction.
    pub fn total_feather_falling_reduction(&self) -> f32 {
        self.get_armor()[armor_slot_index(ArmorSlot::Boots)]
            .map_or(0.0, |boots: ItemStack| boots.feather_falling_reduction())
    }

    /// Swaps the active hotbar slot with the player's offhand slot.
    pub fn swap_offhand(&mut self) {
        let idx: usize = self.get_selected_hotbar().min(HOTBAR_SLOTS - 1);
        let main_stack: Option<ItemStack> = self.get_slots()[idx];
        let off_stack: Option<ItemStack> = self.get_offhand();
        self.get_mut_slots()[idx] = off_stack;
        self.set_offhand(main_stack);
    }

    /// Reads the item stack currently stored in `slot`.
    ///
    /// # Arguments
    ///
    /// - `ContainerSlotRef` - Slot reference to inspect.
    /// - `Option<&ChestState>` - Optional open chest.
    /// - `Option<&FurnaceState>` - Optional open furnace.
    ///
    /// # Returns
    ///
    /// - `Option<ItemStack>` - Stored stack if slot exists and is occupied.
    pub(crate) fn read_slot(
        &self,
        slot: ContainerSlotRef,
        chest: Option<&ChestState>,
        furnace: Option<&FurnaceState>,
    ) -> Option<ItemStack> {
        match slot {
            ContainerSlotRef::Inventory(idx) => self.get_slots().get(idx).copied().flatten(),
            ContainerSlotRef::Armor(idx) => self.get_armor().get(idx).copied().flatten(),
            ContainerSlotRef::Offhand => self.get_offhand(),
            ContainerSlotRef::CraftGrid(idx) => self.get_craft_grid().get(idx).copied().flatten(),
            ContainerSlotRef::CraftOutput => None,
            ContainerSlotRef::FurnaceInput => furnace.and_then(FurnaceState::try_get_input),
            ContainerSlotRef::FurnaceFuel => furnace.and_then(FurnaceState::try_get_fuel),
            ContainerSlotRef::FurnaceOutput => furnace.and_then(FurnaceState::try_get_output),
            ContainerSlotRef::ChestSlot(idx) => {
                chest.and_then(|c: &ChestState| c.get_slots().get(idx).copied().flatten())
            }
            _ => None,
        }
    }

    /// Writes `value` into `slot` when the slot reference is valid and writable.
    ///
    /// # Arguments
    ///
    /// - `ContainerSlotRef` - Target slot reference.
    /// - `Option<ItemStack>` - New stack value.
    /// - `Option<&mut ChestState>` - Optional open chest.
    /// - `Option<&mut FurnaceState>` - Optional open furnace.
    fn write_slot(
        &mut self,
        slot: ContainerSlotRef,
        value: Option<ItemStack>,
        chest: Option<&mut ChestState>,
        furnace: Option<&mut FurnaceState>,
    ) {
        match slot {
            ContainerSlotRef::Inventory(idx) => {
                if let Some(cell) = self.get_mut_slots().get_mut(idx) {
                    *cell = value;
                }
            }
            ContainerSlotRef::Armor(idx) => {
                if let Some(cell) = self.get_mut_armor().get_mut(idx) {
                    *cell = value;
                }
            }
            ContainerSlotRef::Offhand => {
                self.set_offhand(value);
            }
            ContainerSlotRef::CraftGrid(idx) => {
                if let Some(cell) = self.get_mut_craft_grid().get_mut(idx) {
                    *cell = value;
                }
            }
            ContainerSlotRef::CraftOutput => {}
            ContainerSlotRef::FurnaceInput => {
                if let Some(f) = furnace {
                    f.set_input(value);
                }
            }
            ContainerSlotRef::FurnaceFuel => {
                if let Some(f) = furnace {
                    f.set_fuel(value);
                }
            }
            ContainerSlotRef::FurnaceOutput => {
                if let Some(f) = furnace {
                    f.set_output(value);
                }
            }
            ContainerSlotRef::ChestSlot(idx) => {
                if let Some(c) = chest
                    && let Some(cell) = c.get_mut_slots().get_mut(idx)
                {
                    *cell = value;
                }
            }
            _ => {}
        }
    }

    /// Infers the active crafting grid kind based on occupied `craft_grid` cells.
    ///
    /// # Returns
    ///
    /// - `CraftingKind` - `Player2x2` if a 2x2 recipe matches within `0,1,3,4`, else `Table3x3`.
    fn inferred_grid_kind(&self) -> CraftingKind {
        let grid: &[Option<ItemStack>; CRAFT_GRID_SLOTS] = self.get_craft_grid();
        let has_outer: bool = grid[2].is_some()
            || grid[5].is_some()
            || grid[6].is_some()
            || grid[7].is_some()
            || grid[8].is_some();
        if !has_outer && self.evaluate_grid_recipe(CraftingKind::Player2x2).is_some() {
            CraftingKind::Player2x2
        } else {
            CraftingKind::Table3x3
        }
    }

    /// Handles a crafting output click into the UI cursor without consuming grid inputs if cursor cannot hold the output.
    fn take_craft_output_to_cursor(&mut self) {
        let kind: CraftingKind = self.inferred_grid_kind();
        let Some((out_item, out_count)) = self.evaluate_grid_recipe(kind) else {
            return;
        };
        let preview: ItemStack = ItemStack::new_full(out_item, out_count);
        match self.get_cursor() {
            None => {
                let produced: Option<ItemStack> = self.take_grid_craft_output(kind);
                self.set_cursor(produced);
            }
            Some(mut cur) => {
                if cur.can_stack_with(&preview)
                    && cur.get_count().saturating_add(preview.get_count())
                        <= cur.get_item().max_stack()
                    && let Some(produced) = self.take_grid_craft_output(kind)
                {
                    let next_count: u16 = cur.get_count() + produced.get_count();
                    cur.set_count(next_count);
                    self.set_cursor(Some(cur));
                }
            }
        }
    }

    /// Performs a generic left-click pickup, place, merge, or swap on a single mutable workstation slot.
    ///
    /// # Arguments
    ///
    /// - `ContainerSlotRef` - Slot validation reference.
    /// - `&mut Option<ItemStack>` - Mutable slot reference inside the workstation.
    fn left_click_single_slot(&mut self, slot: ContainerSlotRef, target: &mut Option<ItemStack>) {
        let existing: Option<ItemStack> = *target;
        let cursor: Option<ItemStack> = self.get_cursor();
        match (existing, cursor) {
            (None, None) => {}
            (Some(s), None) => {
                self.set_cursor(Some(s));
                *target = None;
            }
            (None, Some(c)) => {
                if slot.can_accept(c) {
                    *target = Some(c);
                    self.set_cursor(None);
                }
            }
            (Some(mut s), Some(mut c)) => {
                if !slot.can_accept(c) {
                    return;
                }
                if s.can_stack_with(&c) {
                    let max_stack: u16 = s.get_item().max_stack();
                    let space: u16 = max_stack.saturating_sub(s.get_count());
                    let moved: u16 = space.min(c.get_count());
                    if moved > 0 {
                        let next_count: u16 = s.get_count() + moved;
                        s.set_count(next_count);
                        let left: u16 = c.get_count() - moved;
                        *target = Some(s);
                        if left == 0 {
                            self.set_cursor(None);
                        } else {
                            c.set_count(left);
                            self.set_cursor(Some(c));
                        }
                    }
                } else {
                    *target = Some(c);
                    self.set_cursor(Some(s));
                }
            }
        }
    }

    /// Performs a generic right-click split or single-item place on a single mutable workstation slot.
    ///
    /// # Arguments
    ///
    /// - `ContainerSlotRef` - Slot validation reference.
    /// - `&mut Option<ItemStack>` - Mutable slot reference inside the workstation.
    fn right_click_single_slot(&mut self, slot: ContainerSlotRef, target: &mut Option<ItemStack>) {
        let existing: Option<ItemStack> = *target;
        let cursor: Option<ItemStack> = self.get_cursor();
        match (existing, cursor) {
            (None, None) => {}
            (Some(s), None) => {
                let take: u16 = s.get_count().div_ceil(2);
                let rem: u16 = s.get_count() - take;
                self.set_cursor(Some(ItemStack::new_enchanted(
                    s.get_item(),
                    take,
                    s.get_durability(),
                    s.get_enchants(),
                )));
                *target = if rem == 0 {
                    None
                } else {
                    Some(ItemStack::new_enchanted(
                        s.get_item(),
                        rem,
                        s.get_durability(),
                        s.get_enchants(),
                    ))
                };
            }
            (None, Some(mut c)) => {
                if !slot.can_accept(c) {
                    return;
                }
                let one: ItemStack =
                    ItemStack::new_enchanted(c.get_item(), 1, c.get_durability(), c.get_enchants());
                *target = Some(one);
                let left: u16 = c.get_count().saturating_sub(1);
                if left == 0 {
                    self.set_cursor(None);
                } else {
                    c.set_count(left);
                    self.set_cursor(Some(c));
                }
            }
            (Some(mut s), Some(mut c)) => {
                if !slot.can_accept(c) {
                    return;
                }
                if s.can_stack_with(&c) && s.get_count() < s.get_item().max_stack() {
                    let next_count: u16 = s.get_count() + 1;
                    s.set_count(next_count);
                    *target = Some(s);
                    let left: u16 = c.get_count().saturating_sub(1);
                    if left == 0 {
                        self.set_cursor(None);
                    } else {
                        c.set_count(left);
                        self.set_cursor(Some(c));
                    }
                } else if !s.can_stack_with(&c) {
                    *target = Some(c);
                    self.set_cursor(Some(s));
                }
            }
        }
    }

    /// Handles a left-click interaction between the UI `cursor` and `slot` (pick up, place, merge, or swap).
    ///
    /// # Arguments
    ///
    /// - `ContainerSlotRef` - Clicked container slot.
    /// - `Option<&mut ChestState>` - Optional open chest state.
    /// - `Option<&mut FurnaceState>` - Optional open furnace state.
    pub fn click_slot_left(
        &mut self,
        slot: ContainerSlotRef,
        chest: Option<&mut ChestState>,
        furnace: Option<&mut FurnaceState>,
    ) {
        if matches!(slot, ContainerSlotRef::CraftOutput) {
            self.take_craft_output_to_cursor();
            return;
        }
        if matches!(slot, ContainerSlotRef::FurnaceOutput) {
            let Some(f) = furnace else {
                return;
            };
            let Some(mut out_stack) = f.get_output() else {
                return;
            };
            match self.get_cursor() {
                None => {
                    self.set_cursor(Some(out_stack));
                    f.set_output(None);
                }
                Some(mut cur) if cur.can_stack_with(&out_stack) => {
                    let space: u16 = cur.get_item().max_stack().saturating_sub(cur.get_count());
                    let moved: u16 = space.min(out_stack.get_count());
                    if moved > 0 {
                        let next_count: u16 = cur.get_count() + moved;
                        cur.set_count(next_count);
                        self.set_cursor(Some(cur));
                        let left: u16 = out_stack.get_count() - moved;
                        if left == 0 {
                            f.set_output(None);
                        } else {
                            out_stack.set_count(left);
                            f.set_output(Some(out_stack));
                        }
                    }
                }
                Some(_) => {}
            }
            return;
        }
        let existing: Option<ItemStack> =
            self.read_slot(slot, chest.as_deref(), furnace.as_deref());
        let cursor: Option<ItemStack> = self.get_cursor();
        match (existing, cursor) {
            (None, None) => {}
            (Some(s), None) => {
                self.set_cursor(Some(s));
                self.write_slot(slot, None, chest, furnace);
            }
            (None, Some(c)) => {
                if slot.can_accept(c) {
                    self.write_slot(slot, Some(c), chest, furnace);
                    self.set_cursor(None);
                }
            }
            (Some(mut s), Some(mut c)) => {
                if !slot.can_accept(c) {
                    return;
                }
                if s.can_stack_with(&c) {
                    let max_stack: u16 = s.get_item().max_stack();
                    let space: u16 = max_stack.saturating_sub(s.get_count());
                    let moved: u16 = space.min(c.get_count());
                    if moved > 0 {
                        let next_count: u16 = s.get_count() + moved;
                        s.set_count(next_count);
                        let left: u16 = c.get_count() - moved;
                        self.write_slot(slot, Some(s), chest, furnace);
                        if left == 0 {
                            self.set_cursor(None);
                        } else {
                            c.set_count(left);
                            self.set_cursor(Some(c));
                        }
                    }
                } else {
                    self.write_slot(slot, Some(c), chest, furnace);
                    self.set_cursor(Some(s));
                }
            }
        }
    }

    /// Handles a right-click interaction between the UI `cursor` and `slot` (split half into cursor or place 1 item).
    ///
    /// # Arguments
    ///
    /// - `ContainerSlotRef` - Clicked container slot.
    /// - `Option<&mut ChestState>` - Optional open chest state.
    /// - `Option<&mut FurnaceState>` - Optional open furnace state.
    pub fn click_slot_right(
        &mut self,
        slot: ContainerSlotRef,
        chest: Option<&mut ChestState>,
        furnace: Option<&mut FurnaceState>,
    ) {
        if matches!(slot, ContainerSlotRef::CraftOutput) {
            self.take_craft_output_to_cursor();
            return;
        }
        if matches!(slot, ContainerSlotRef::FurnaceOutput) {
            let Some(f) = furnace else {
                return;
            };
            let Some(out_stack) = f.get_output() else {
                return;
            };
            if self.get_cursor().is_none() {
                let take: u16 = out_stack.get_count().div_ceil(2);
                let rem: u16 = out_stack.get_count() - take;
                self.set_cursor(Some(ItemStack::new_enchanted(
                    out_stack.get_item(),
                    take,
                    out_stack.get_durability(),
                    out_stack.get_enchants(),
                )));
                if rem == 0 {
                    f.set_output(None);
                } else {
                    f.set_output(Some(ItemStack::new_enchanted(
                        out_stack.get_item(),
                        rem,
                        out_stack.get_durability(),
                        out_stack.get_enchants(),
                    )));
                }
            }
            return;
        }
        let existing: Option<ItemStack> =
            self.read_slot(slot, chest.as_deref(), furnace.as_deref());
        let cursor: Option<ItemStack> = self.get_cursor();
        match (existing, cursor) {
            (None, None) => {}
            (Some(s), None) => {
                let take: u16 = s.get_count().div_ceil(2);
                let rem: u16 = s.get_count() - take;
                self.set_cursor(Some(ItemStack::new_enchanted(
                    s.get_item(),
                    take,
                    s.get_durability(),
                    s.get_enchants(),
                )));
                let next_slot: Option<ItemStack> = if rem == 0 {
                    None
                } else {
                    Some(ItemStack::new_enchanted(
                        s.get_item(),
                        rem,
                        s.get_durability(),
                        s.get_enchants(),
                    ))
                };
                self.write_slot(slot, next_slot, chest, furnace);
            }
            (None, Some(mut c)) => {
                if !slot.can_accept(c) {
                    return;
                }
                let one: ItemStack =
                    ItemStack::new_enchanted(c.get_item(), 1, c.get_durability(), c.get_enchants());
                self.write_slot(slot, Some(one), chest, furnace);
                let left: u16 = c.get_count().saturating_sub(1);
                if left == 0 {
                    self.set_cursor(None);
                } else {
                    c.set_count(left);
                    self.set_cursor(Some(c));
                }
            }
            (Some(mut s), Some(mut c)) => {
                if !slot.can_accept(c) {
                    return;
                }
                if s.can_stack_with(&c) && s.get_count() < s.get_item().max_stack() {
                    let next_count: u16 = s.get_count() + 1;
                    s.set_count(next_count);
                    self.write_slot(slot, Some(s), chest, furnace);
                    let left: u16 = c.get_count().saturating_sub(1);
                    if left == 0 {
                        self.set_cursor(None);
                    } else {
                        c.set_count(left);
                        self.set_cursor(Some(c));
                    }
                } else if !s.can_stack_with(&c) {
                    self.write_slot(slot, Some(c), chest, furnace);
                    self.set_cursor(Some(s));
                }
            }
        }
    }

    /// Merges `stack` into a single optional target slot, returning any unplaced remainder.
    ///
    /// # Arguments
    ///
    /// - `&mut Option<ItemStack>` - Target container slot.
    /// - `ItemStack` - Stack to insert.
    ///
    /// # Returns
    ///
    /// - `Option<ItemStack>` - Remaining overflow stack, or `None` when completely placed.
    fn merge_into_single_slot(
        target: &mut Option<ItemStack>,
        stack: ItemStack,
    ) -> Option<ItemStack> {
        match target {
            None => {
                *target = Some(stack);
                None
            }
            Some(existing) if existing.can_stack_with(&stack) => {
                let max_stack: u16 = existing.get_item().max_stack();
                let space: u16 = max_stack.saturating_sub(existing.get_count());
                let moved: u16 = space.min(stack.get_count());
                let next_count: u16 = existing.get_count() + moved;
                existing.set_count(next_count);
                let left: u16 = stack.get_count() - moved;
                if left == 0 {
                    None
                } else {
                    Some(ItemStack::new_enchanted(
                        stack.get_item(),
                        left,
                        stack.get_durability(),
                        stack.get_enchants(),
                    ))
                }
            }
            Some(_) => Some(stack),
        }
    }

    /// Handles a shift-click quick-move transfer between hotbar, backpack, armor, chest, and furnace slots.
    ///
    /// # Arguments
    ///
    /// - `ContainerSlotRef` - Source slot clicked with Shift held.
    /// - `Option<&mut ChestState>` - Optional open chest state.
    /// - `Option<&mut FurnaceState>` - Optional open furnace state.
    pub fn shift_click_slot(
        &mut self,
        slot: ContainerSlotRef,
        chest: Option<&mut ChestState>,
        furnace: Option<&mut FurnaceState>,
    ) {
        if matches!(slot, ContainerSlotRef::CraftOutput) {
            let kind: CraftingKind = self.inferred_grid_kind();
            let Some((out_item, out_count)) = self.evaluate_grid_recipe(kind) else {
                return;
            };
            if can_fit_in_slice(self.get_slots(), out_item, out_count)
                && let Some(produced) = self.take_grid_craft_output(kind)
            {
                let _: Option<ItemStack> = self.add_stack(produced);
            }
            return;
        }
        match slot {
            ContainerSlotRef::ChestSlot(idx) => {
                let Some(c) = chest else {
                    return;
                };
                if idx >= CHEST_SLOTS {
                    return;
                }
                let Some(stack) = c.get_slots()[idx] else {
                    return;
                };
                let leftover: Option<ItemStack> = self.add_stack(stack);
                c.get_mut_slots()[idx] = leftover;
            }
            ContainerSlotRef::FurnaceInput => {
                let Some(f) = furnace else {
                    return;
                };
                if let Some(stack) = f.get_input() {
                    let leftover: Option<ItemStack> = self.add_stack(stack);
                    f.set_input(leftover);
                }
            }
            ContainerSlotRef::FurnaceFuel => {
                let Some(f) = furnace else {
                    return;
                };
                if let Some(stack) = f.get_fuel() {
                    let leftover: Option<ItemStack> = self.add_stack(stack);
                    f.set_fuel(leftover);
                }
            }
            ContainerSlotRef::FurnaceOutput => {
                let Some(f) = furnace else {
                    return;
                };
                if let Some(stack) = f.get_output() {
                    let leftover: Option<ItemStack> = self.add_stack(stack);
                    f.set_output(leftover);
                }
            }
            ContainerSlotRef::Armor(idx) => {
                if idx >= ARMOR_SLOTS {
                    return;
                }
                if let Some(stack) = self.get_armor()[idx] {
                    let leftover: Option<ItemStack> = self.add_stack(stack);
                    self.get_mut_armor()[idx] = leftover;
                }
            }
            ContainerSlotRef::Offhand => {
                if let Some(stack) = self.get_offhand() {
                    let leftover: Option<ItemStack> = self.add_stack(stack);
                    self.set_offhand(leftover);
                }
            }
            ContainerSlotRef::CraftGrid(idx) => {
                if idx >= CRAFT_GRID_SLOTS {
                    return;
                }
                if let Some(stack) = self.get_craft_grid()[idx] {
                    let leftover: Option<ItemStack> = self.add_stack(stack);
                    self.get_mut_craft_grid()[idx] = leftover;
                }
            }
            ContainerSlotRef::Inventory(idx) => {
                if idx >= INVENTORY_SLOTS {
                    return;
                }
                let Some(stack) = self.get_slots()[idx] else {
                    return;
                };
                if let Some(c) = chest {
                    let leftover: Option<ItemStack> =
                        insert_stack_into_slice(c.get_mut_slots(), stack);
                    self.get_mut_slots()[idx] = leftover;
                    return;
                }
                if let Some(f) = furnace {
                    let item: HotbarItem = stack.get_item();
                    let is_smeltable: bool = f.get_kind().accepts_input(item);
                    let is_fuel: bool = item.fuel_seconds() > 0.0;
                    if is_smeltable {
                        let mut rem: Option<ItemStack> =
                            Self::merge_into_single_slot(f.get_mut_input(), stack);
                        if let Some(left) = rem
                            && is_fuel
                        {
                            rem = Self::merge_into_single_slot(f.get_mut_fuel(), left);
                        }
                        self.get_mut_slots()[idx] = rem;
                        return;
                    }
                    if is_fuel {
                        let rem: Option<ItemStack> =
                            Self::merge_into_single_slot(f.get_mut_fuel(), stack);
                        self.get_mut_slots()[idx] = rem;
                        return;
                    }
                }
                if let Some(armor_slot) = stack.get_item().armor_slot() {
                    let a_idx: usize = armor_slot_index(armor_slot);
                    if self.get_armor()[a_idx].is_none() {
                        self.get_mut_armor()[a_idx] = Some(stack);
                        self.get_mut_slots()[idx] = None;
                        return;
                    }
                }
                self.get_mut_slots()[idx] = None;
                let leftover: Option<ItemStack> = if idx < HOTBAR_SLOTS {
                    insert_stack_into_slice(&mut self.get_mut_slots()[HOTBAR_SLOTS..], stack)
                } else {
                    insert_stack_into_slice(&mut self.get_mut_slots()[..HOTBAR_SLOTS], stack)
                };
                self.get_mut_slots()[idx] = leftover;
            }
            _ => {}
        }
    }

    /// Handles a left-click interaction across all inventory, chest, furnace, brewing, enchanting, anvil, smithing, and stonecutter slots.
    ///
    /// # Arguments
    ///
    /// - `ContainerSlotRef` - Clicked slot reference.
    /// - `&mut BlockEntityStore` - World block entity container store.
    /// - `ContainerScreen` - Currently open workstation or container screen.
    /// - `&mut u32` - Mutable player XP level for Anvil outputs.
    /// - `bool` - Whether Creative mode bypasses XP costs.
    pub fn click_workstation_left(
        &mut self,
        slot: ContainerSlotRef,
        entities: &mut BlockEntityStore,
        screen: ContainerScreen,
        xp_level: &mut u32,
        creative: bool,
    ) {
        match (screen, slot) {
            (ContainerScreen::Chest(pos), _) => {
                let chest: &mut ChestState = entities.get_or_create_chest(pos);
                self.click_slot_left(slot, Some(chest), None);
            }
            (ContainerScreen::Furnace(pos), _) => {
                let furn: &mut FurnaceState = entities.get_or_create_furnace(pos);
                self.click_slot_left(slot, None, Some(furn));
            }
            (ContainerScreen::BrewingStand(pos), ContainerSlotRef::BrewReagent) => {
                let stand: &mut BrewingStandState = entities.get_or_create_brewing_stand(pos);
                self.left_click_single_slot(slot, stand.get_mut_reagent());
            }
            (ContainerScreen::BrewingStand(pos), ContainerSlotRef::BrewFuel) => {
                let stand: &mut BrewingStandState = entities.get_or_create_brewing_stand(pos);
                self.left_click_single_slot(slot, stand.get_mut_fuel());
            }
            (ContainerScreen::BrewingStand(pos), ContainerSlotRef::BrewBottle(idx)) => {
                if idx < BREW_BOTTLE_SLOTS {
                    let stand: &mut BrewingStandState = entities.get_or_create_brewing_stand(pos);
                    self.left_click_single_slot(slot, &mut stand.get_mut_bottles()[idx]);
                }
            }
            (ContainerScreen::EnchantingTable(pos), ContainerSlotRef::EnchantTarget) => {
                let table: &mut EnchantingState = entities.get_or_create_enchanting_table(pos);
                self.left_click_single_slot(slot, table.get_mut_target());
            }
            (ContainerScreen::EnchantingTable(pos), ContainerSlotRef::EnchantLapis) => {
                let table: &mut EnchantingState = entities.get_or_create_enchanting_table(pos);
                self.left_click_single_slot(slot, table.get_mut_lapis());
            }
            (ContainerScreen::Anvil(pos), ContainerSlotRef::AnvilLeft) => {
                let anvil: &mut AnvilState = entities.get_or_create_anvil(pos);
                self.left_click_single_slot(slot, anvil.get_mut_left());
            }
            (ContainerScreen::Anvil(pos), ContainerSlotRef::AnvilRight) => {
                let anvil: &mut AnvilState = entities.get_or_create_anvil(pos);
                self.left_click_single_slot(slot, anvil.get_mut_right());
            }
            (ContainerScreen::Anvil(pos), ContainerSlotRef::AnvilOutput) => {
                if self.get_cursor().is_none() {
                    let anvil: &mut AnvilState = entities.get_or_create_anvil(pos);
                    if let Some(out) = anvil.take_output(xp_level, creative) {
                        self.set_cursor(Some(out));
                    }
                }
            }
            (ContainerScreen::SmithingTable(pos), ContainerSlotRef::SmithBase) => {
                let smith: &mut SmithingState = entities.get_or_create_smithing_table(pos);
                self.left_click_single_slot(slot, smith.get_mut_base());
            }
            (ContainerScreen::SmithingTable(pos), ContainerSlotRef::SmithUpgrade) => {
                let smith: &mut SmithingState = entities.get_or_create_smithing_table(pos);
                self.left_click_single_slot(slot, smith.get_mut_upgrade());
            }
            (ContainerScreen::SmithingTable(pos), ContainerSlotRef::SmithOutput) => {
                if self.get_cursor().is_none() {
                    let smith: &mut SmithingState = entities.get_or_create_smithing_table(pos);
                    if let Some(out) = smith.take_output() {
                        self.set_cursor(Some(out));
                    }
                }
            }
            (ContainerScreen::Stonecutter(pos), ContainerSlotRef::StonecutterInput) => {
                let input: &mut Option<ItemStack> = entities.get_or_create_stonecutter(pos);
                self.left_click_single_slot(slot, input);
            }
            _ => {
                self.click_slot_left(slot, None, None);
            }
        }
    }

    /// Handles a right-click interaction across all inventory, chest, furnace, and interactive workstation slots.
    ///
    /// # Arguments
    ///
    /// - `ContainerSlotRef` - Clicked slot reference.
    /// - `&mut BlockEntityStore` - World block entity container store.
    /// - `ContainerScreen` - Currently open workstation or container screen.
    /// - `&mut u32` - Mutable player XP level for Anvil outputs.
    /// - `bool` - Whether Creative mode bypasses XP costs.
    pub fn click_workstation_right(
        &mut self,
        slot: ContainerSlotRef,
        entities: &mut BlockEntityStore,
        screen: ContainerScreen,
        xp_level: &mut u32,
        creative: bool,
    ) {
        match (screen, slot) {
            (ContainerScreen::Chest(pos), _) => {
                let chest: &mut ChestState = entities.get_or_create_chest(pos);
                self.click_slot_right(slot, Some(chest), None);
            }
            (ContainerScreen::Furnace(pos), _) => {
                let furn: &mut FurnaceState = entities.get_or_create_furnace(pos);
                self.click_slot_right(slot, None, Some(furn));
            }
            (ContainerScreen::BrewingStand(pos), ContainerSlotRef::BrewReagent) => {
                let stand: &mut BrewingStandState = entities.get_or_create_brewing_stand(pos);
                self.right_click_single_slot(slot, stand.get_mut_reagent());
            }
            (ContainerScreen::BrewingStand(pos), ContainerSlotRef::BrewFuel) => {
                let stand: &mut BrewingStandState = entities.get_or_create_brewing_stand(pos);
                self.right_click_single_slot(slot, stand.get_mut_fuel());
            }
            (ContainerScreen::BrewingStand(pos), ContainerSlotRef::BrewBottle(idx)) => {
                if idx < BREW_BOTTLE_SLOTS {
                    let stand: &mut BrewingStandState = entities.get_or_create_brewing_stand(pos);
                    self.right_click_single_slot(slot, &mut stand.get_mut_bottles()[idx]);
                }
            }
            (ContainerScreen::EnchantingTable(pos), ContainerSlotRef::EnchantTarget) => {
                let table: &mut EnchantingState = entities.get_or_create_enchanting_table(pos);
                self.right_click_single_slot(slot, table.get_mut_target());
            }
            (ContainerScreen::EnchantingTable(pos), ContainerSlotRef::EnchantLapis) => {
                let table: &mut EnchantingState = entities.get_or_create_enchanting_table(pos);
                self.right_click_single_slot(slot, table.get_mut_lapis());
            }
            (ContainerScreen::Anvil(pos), ContainerSlotRef::AnvilLeft) => {
                let anvil: &mut AnvilState = entities.get_or_create_anvil(pos);
                self.right_click_single_slot(slot, anvil.get_mut_left());
            }
            (ContainerScreen::Anvil(pos), ContainerSlotRef::AnvilRight) => {
                let anvil: &mut AnvilState = entities.get_or_create_anvil(pos);
                self.right_click_single_slot(slot, anvil.get_mut_right());
            }
            (ContainerScreen::Anvil(pos), ContainerSlotRef::AnvilOutput) => {
                if self.get_cursor().is_none() {
                    let anvil: &mut AnvilState = entities.get_or_create_anvil(pos);
                    if let Some(out) = anvil.take_output(xp_level, creative) {
                        self.set_cursor(Some(out));
                    }
                }
            }
            (ContainerScreen::SmithingTable(pos), ContainerSlotRef::SmithBase) => {
                let smith: &mut SmithingState = entities.get_or_create_smithing_table(pos);
                self.right_click_single_slot(slot, smith.get_mut_base());
            }
            (ContainerScreen::SmithingTable(pos), ContainerSlotRef::SmithUpgrade) => {
                let smith: &mut SmithingState = entities.get_or_create_smithing_table(pos);
                self.right_click_single_slot(slot, smith.get_mut_upgrade());
            }
            (ContainerScreen::SmithingTable(pos), ContainerSlotRef::SmithOutput) => {
                if self.get_cursor().is_none() {
                    let smith: &mut SmithingState = entities.get_or_create_smithing_table(pos);
                    if let Some(out) = smith.take_output() {
                        self.set_cursor(Some(out));
                    }
                }
            }
            (ContainerScreen::Stonecutter(pos), ContainerSlotRef::StonecutterInput) => {
                let input: &mut Option<ItemStack> = entities.get_or_create_stonecutter(pos);
                self.right_click_single_slot(slot, input);
            }
            _ => {
                self.click_slot_right(slot, None, None);
            }
        }
    }

    /// Handles a shift-click quick-move interaction across all inventory and workstation slots.
    ///
    /// # Arguments
    ///
    /// - `ContainerSlotRef` - Source slot clicked with Shift held.
    /// - `&mut BlockEntityStore` - World block entity container store.
    /// - `ContainerScreen` - Currently open workstation or container screen.
    /// - `&mut u32` - Mutable player XP level for Anvil outputs.
    /// - `bool` - Whether Creative mode bypasses XP costs.
    pub fn click_workstation_shift(
        &mut self,
        slot: ContainerSlotRef,
        entities: &mut BlockEntityStore,
        screen: ContainerScreen,
        xp_level: &mut u32,
        creative: bool,
    ) {
        match (screen, slot) {
            (ContainerScreen::Chest(pos), _) => {
                let chest: &mut ChestState = entities.get_or_create_chest(pos);
                self.shift_click_slot(slot, Some(chest), None);
            }
            (ContainerScreen::Furnace(pos), _) => {
                let furn: &mut FurnaceState = entities.get_or_create_furnace(pos);
                self.shift_click_slot(slot, None, Some(furn));
            }
            (ContainerScreen::BrewingStand(pos), ContainerSlotRef::BrewReagent) => {
                let stand: &mut BrewingStandState = entities.get_or_create_brewing_stand(pos);
                if let Some(stack) = stand.get_reagent() {
                    let leftover: Option<ItemStack> = self.add_stack(stack);
                    stand.set_reagent(leftover);
                }
            }
            (ContainerScreen::BrewingStand(pos), ContainerSlotRef::BrewFuel) => {
                let stand: &mut BrewingStandState = entities.get_or_create_brewing_stand(pos);
                if let Some(stack) = stand.get_fuel() {
                    let leftover: Option<ItemStack> = self.add_stack(stack);
                    stand.set_fuel(leftover);
                }
            }
            (ContainerScreen::BrewingStand(pos), ContainerSlotRef::BrewBottle(idx)) => {
                if idx < BREW_BOTTLE_SLOTS {
                    let stand: &mut BrewingStandState = entities.get_or_create_brewing_stand(pos);
                    if let Some(stack) = stand.get_bottles()[idx] {
                        let leftover: Option<ItemStack> = self.add_stack(stack);
                        stand.get_mut_bottles()[idx] = leftover;
                    }
                }
            }
            (ContainerScreen::BrewingStand(pos), ContainerSlotRef::Inventory(idx)) => {
                if idx >= INVENTORY_SLOTS {
                    return;
                }
                let Some(stack) = self.get_slots()[idx] else {
                    return;
                };
                let stand: &mut BrewingStandState = entities.get_or_create_brewing_stand(pos);
                let item: HotbarItem = stack.get_item();
                if item == HotbarItem::BlazePowder {
                    let mut rem: Option<ItemStack> =
                        Self::merge_into_single_slot(stand.get_mut_fuel(), stack);
                    if let Some(left) = rem {
                        rem = Self::merge_into_single_slot(stand.get_mut_reagent(), left);
                    }
                    self.get_mut_slots()[idx] = rem;
                } else if is_brew_bottle_item(item) {
                    let mut rem: Option<ItemStack> = Some(stack);
                    for bottle_slot in stand.get_mut_bottles().iter_mut() {
                        if let Some(cur) = rem {
                            rem = Self::merge_into_single_slot(bottle_slot, cur);
                        }
                    }
                    self.get_mut_slots()[idx] = rem;
                } else {
                    let rem: Option<ItemStack> =
                        Self::merge_into_single_slot(stand.get_mut_reagent(), stack);
                    self.get_mut_slots()[idx] = rem;
                }
            }
            (ContainerScreen::EnchantingTable(pos), ContainerSlotRef::EnchantTarget) => {
                let table: &mut EnchantingState = entities.get_or_create_enchanting_table(pos);
                if let Some(stack) = table.get_target() {
                    let leftover: Option<ItemStack> = self.add_stack(stack);
                    table.set_target(leftover);
                }
            }
            (ContainerScreen::EnchantingTable(pos), ContainerSlotRef::EnchantLapis) => {
                let table: &mut EnchantingState = entities.get_or_create_enchanting_table(pos);
                if let Some(stack) = table.get_lapis() {
                    let leftover: Option<ItemStack> = self.add_stack(stack);
                    table.set_lapis(leftover);
                }
            }
            (ContainerScreen::EnchantingTable(pos), ContainerSlotRef::Inventory(idx)) => {
                if idx >= INVENTORY_SLOTS {
                    return;
                }
                let Some(stack) = self.get_slots()[idx] else {
                    return;
                };
                let table: &mut EnchantingState = entities.get_or_create_enchanting_table(pos);
                if stack.get_item() == HotbarItem::LapisLazuli {
                    let rem: Option<ItemStack> =
                        Self::merge_into_single_slot(table.get_mut_lapis(), stack);
                    self.get_mut_slots()[idx] = rem;
                } else if stack.get_item().is_enchantable() && table.get_target().is_none() {
                    table.set_target(Some(stack));
                    self.get_mut_slots()[idx] = None;
                }
            }
            (ContainerScreen::Anvil(pos), ContainerSlotRef::AnvilLeft) => {
                let anvil: &mut AnvilState = entities.get_or_create_anvil(pos);
                if let Some(stack) = anvil.get_left() {
                    let leftover: Option<ItemStack> = self.add_stack(stack);
                    anvil.set_left(leftover);
                }
            }
            (ContainerScreen::Anvil(pos), ContainerSlotRef::AnvilRight) => {
                let anvil: &mut AnvilState = entities.get_or_create_anvil(pos);
                if let Some(stack) = anvil.get_right() {
                    let leftover: Option<ItemStack> = self.add_stack(stack);
                    anvil.set_right(leftover);
                }
            }
            (ContainerScreen::Anvil(pos), ContainerSlotRef::AnvilOutput) => {
                let anvil: &mut AnvilState = entities.get_or_create_anvil(pos);
                if let Some((preview, _)) = anvil.preview_output()
                    && can_fit_stack_in_slice(self.get_slots(), preview)
                    && let Some(out) = anvil.take_output(xp_level, creative)
                {
                    let _: Option<ItemStack> = self.add_stack(out);
                }
            }
            (ContainerScreen::Anvil(pos), ContainerSlotRef::Inventory(idx)) => {
                if idx >= INVENTORY_SLOTS {
                    return;
                }
                let Some(stack) = self.get_slots()[idx] else {
                    return;
                };
                let anvil: &mut AnvilState = entities.get_or_create_anvil(pos);
                if anvil.get_left().is_none() {
                    anvil.set_left(Some(stack));
                    self.get_mut_slots()[idx] = None;
                } else {
                    let rem: Option<ItemStack> =
                        Self::merge_into_single_slot(anvil.get_mut_right(), stack);
                    self.get_mut_slots()[idx] = rem;
                }
            }
            (ContainerScreen::SmithingTable(pos), ContainerSlotRef::SmithBase) => {
                let smith: &mut SmithingState = entities.get_or_create_smithing_table(pos);
                if let Some(stack) = smith.get_base() {
                    let leftover: Option<ItemStack> = self.add_stack(stack);
                    smith.set_base(leftover);
                }
            }
            (ContainerScreen::SmithingTable(pos), ContainerSlotRef::SmithUpgrade) => {
                let smith: &mut SmithingState = entities.get_or_create_smithing_table(pos);
                if let Some(stack) = smith.get_upgrade() {
                    let leftover: Option<ItemStack> = self.add_stack(stack);
                    smith.set_upgrade(leftover);
                }
            }
            (ContainerScreen::SmithingTable(pos), ContainerSlotRef::SmithOutput) => {
                let smith: &mut SmithingState = entities.get_or_create_smithing_table(pos);
                if let Some(preview) = smith.preview_output()
                    && can_fit_stack_in_slice(self.get_slots(), preview)
                    && let Some(out) = smith.take_output()
                {
                    let _: Option<ItemStack> = self.add_stack(out);
                }
            }
            (ContainerScreen::SmithingTable(pos), ContainerSlotRef::Inventory(idx)) => {
                if idx >= INVENTORY_SLOTS {
                    return;
                }
                let Some(stack) = self.get_slots()[idx] else {
                    return;
                };
                let smith: &mut SmithingState = entities.get_or_create_smithing_table(pos);
                let item: HotbarItem = stack.get_item();
                if matches!(
                    item,
                    HotbarItem::NetheriteIngot | HotbarItem::GravititeIngot
                ) {
                    let rem: Option<ItemStack> =
                        Self::merge_into_single_slot(smith.get_mut_upgrade(), stack);
                    self.get_mut_slots()[idx] = rem;
                } else if smith.get_base().is_none() {
                    smith.set_base(Some(stack));
                    self.get_mut_slots()[idx] = None;
                }
            }
            (ContainerScreen::Stonecutter(pos), ContainerSlotRef::StonecutterInput) => {
                let input: &mut Option<ItemStack> = entities.get_or_create_stonecutter(pos);
                if let Some(stack) = *input {
                    let leftover: Option<ItemStack> = self.add_stack(stack);
                    *input = leftover;
                }
            }
            (ContainerScreen::Stonecutter(pos), ContainerSlotRef::Inventory(idx)) => {
                if idx >= INVENTORY_SLOTS {
                    return;
                }
                let Some(stack) = self.get_slots()[idx] else {
                    return;
                };
                if !StonecutterOffer::stonecutter_outputs(stack.get_item()).is_empty() {
                    let input: &mut Option<ItemStack> = entities.get_or_create_stonecutter(pos);
                    let rem: Option<ItemStack> = Self::merge_into_single_slot(input, stack);
                    self.get_mut_slots()[idx] = rem;
                }
            }
            _ => {
                self.shift_click_slot(slot, None, None);
            }
        }
    }

    /// Carves one input block from the Stonecutter at `pos` into the `offer_idx` masonry output.
    ///
    /// # Arguments
    ///
    /// - `[i32; 3]` - World block coordinates of the Stonecutter.
    /// - `usize` - Index into [`StonecutterOffer::stonecutter_outputs`].
    /// - `&mut BlockEntityStore` - World block entity store.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if one input block was carved and the output was inserted into inventory.
    pub fn carve_stonecutter(
        &mut self,
        pos: [i32; 3],
        offer_idx: usize,
        entities: &mut BlockEntityStore,
    ) -> bool {
        let input_slot: &mut Option<ItemStack> = entities.get_or_create_stonecutter(pos);
        let Some(mut input_stack) = *input_slot else {
            return false;
        };
        let outputs: Vec<(HotbarItem, u16)> =
            StonecutterOffer::stonecutter_outputs(input_stack.get_item());
        let Some(&(out_item, out_count)) = outputs.get(offer_idx) else {
            return false;
        };
        if !can_fit_in_slice(self.get_slots(), out_item, out_count) {
            return false;
        }
        let left: u16 = input_stack.get_count().saturating_sub(1);
        if left == 0 {
            *input_slot = None;
        } else {
            input_stack.set_count(left);
            *input_slot = Some(input_stack);
        }
        self.add_item(out_item, out_count) == 0
    }

    /// Executes the Villager Emerald trade at `idx`, deducting cost items and granting the rewarded stack.
    ///
    /// # Arguments
    ///
    /// - `usize` - Index into [`VillagerTrade::all`].
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the player had sufficient currency and inventory space to complete the trade.
    pub fn execute_villager_trade(&mut self, idx: usize) -> bool {
        let Some(trade) = VillagerTrade::all().get(idx) else {
            return false;
        };
        let cost_item: HotbarItem = trade.get_cost_item();
        let cost_count: u16 = trade.get_cost_count();
        if self.count_item(cost_item) < cost_count {
            return false;
        }
        let reward_item: HotbarItem = trade.get_reward_item();
        let reward_count: u16 = trade.get_reward_count();
        let mut reward_stack: ItemStack = ItemStack::new_full(reward_item, reward_count);
        if let Some(ench) = trade.get_reward_enchant() {
            let _: bool = reward_stack.add_enchantment(ench.get_kind(), ench.get_level());
        }
        if !can_fit_stack_in_slice(self.get_slots(), reward_stack) {
            return false;
        }
        if !self.consume_item(cost_item, cost_count) {
            return false;
        }
        self.add_stack(reward_stack).is_none()
    }

    /// Returns any item stack currently carried on the UI cursor back into the player's inventory.
    pub fn return_cursor_to_inventory(&mut self) {
        if let Some(cur) = self.get_cursor() {
            let leftover: Option<ItemStack> = self.add_stack(cur);
            self.set_cursor(leftover);
        }
    }

    /// Counts inventory units matching a recipe ingredient (treating all plank variants as interchangeable for oak planks).
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Required ingredient item.
    ///
    /// # Returns
    ///
    /// - `u16` - Saturating total matching units across all 36 inventory slots.
    fn count_ingredient(&self, required: HotbarItem) -> u16 {
        let mut total: u16 = 0;
        for slot in self.get_slots() {
            if let Some(stack) = slot
                && ingredient_matches(required, stack.get_item())
            {
                total = total.saturating_add(stack.get_count());
            }
        }
        total
    }

    /// Consumes `count` units of a recipe ingredient, preferring exact matches before interchangeable plank variants.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Required ingredient item.
    /// - `u16` - Quantity to deduct.
    fn consume_ingredient(&mut self, required: HotbarItem, count: u16) {
        let mut remaining: u16 = count;
        for pass in 0..2 {
            for slot in self.get_mut_slots().iter_mut() {
                if remaining == 0 {
                    return;
                }
                if let Some(stack) = slot {
                    let matched: bool = if pass == 0 {
                        stack.get_item() == required
                    } else {
                        ingredient_matches(required, stack.get_item())
                    };
                    if matched {
                        let take: u16 = stack.get_count().min(remaining);
                        remaining -= take;
                        let left: u16 = stack.get_count() - take;
                        if left == 0 {
                            *slot = None;
                        } else {
                            stack.set_count(left);
                        }
                    }
                }
            }
        }
    }

    /// Returns whether the player currently meets table and ingredient requirements to craft `recipe`.
    ///
    /// # Arguments
    ///
    /// - `&CraftRecipe` - Recipe definition to validate.
    /// - `bool` - Whether a 3x3 crafting table is currently open.
    /// - `bool` - Whether Creative mode is active (bypassing ingredient consumption).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the recipe can be crafted now.
    pub fn can_craft_recipe(&self, recipe: &CraftRecipe, table_open: bool, creative: bool) -> bool {
        if recipe.get_requires_table() && !table_open && !creative {
            return false;
        }
        if creative {
            return true;
        }
        let inputs: [(HotbarItem, u16); 3] = recipe.get_inputs();
        let count: usize = recipe.get_input_count().min(inputs.len());
        for input in inputs.iter().take(count) {
            if input.1 > 0 && self.count_ingredient(input.0) < input.1 {
                return false;
            }
        }
        true
    }

    /// Crafts the recipe at `recipe_idx` from the global recipe book, consuming ingredients and inserting the output.
    ///
    /// # Arguments
    ///
    /// - `usize` - Index into [`CraftRecipe::all`].
    /// - `bool` - Whether a 3x3 crafting table is open.
    /// - `bool` - Whether Creative mode is active.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if crafting succeeded and output was added to inventory.
    pub fn craft_recipe(&mut self, recipe_idx: usize, table_open: bool, creative: bool) -> bool {
        let Some(recipe) = CraftRecipe::all().get(recipe_idx) else {
            return false;
        };
        if !self.can_craft_recipe(recipe, table_open, creative) {
            return false;
        }
        let out_item: HotbarItem = recipe.get_output_item();
        let out_count: u16 = recipe.get_output_count();
        if !can_fit_in_slice(self.get_slots(), out_item, out_count) {
            return false;
        }
        if !creative {
            let inputs: [(HotbarItem, u16); 3] = recipe.get_inputs();
            let count: usize = recipe.get_input_count().min(inputs.len());
            for input in inputs.iter().take(count) {
                if input.1 > 0 {
                    self.consume_ingredient(input.0, input.1);
                }
            }
        }
        let overflow: u16 = self.add_item(out_item, out_count);
        overflow == 0
    }

    /// Evaluates the active `2x2` or `3x3` crafting grid against shaped tool patterns and the recipe book.
    ///
    /// # Arguments
    ///
    /// - `CraftingKind` - Active crafting grid dimensions (`Player2x2` or `Table3x3`).
    ///
    /// # Returns
    ///
    /// - `Option<(HotbarItem, u16)>` - Resulting `(output_item, output_count)` if the grid matches a valid recipe.
    pub fn evaluate_grid_recipe(&self, kind: CraftingKind) -> Option<(HotbarItem, u16)> {
        let indices: &[usize] = match kind {
            CraftingKind::Player2x2 => &GRID_2X2_INDICES,
            CraftingKind::Table3x3 => &GRID_3X3_INDICES,
        };
        let grid: &[Option<ItemStack>; CRAFT_GRID_SLOTS] = self.get_craft_grid();
        let mut norm_cells: [Option<HotbarItem>; CRAFT_GRID_SLOTS] = [None; CRAFT_GRID_SLOTS];
        let mut raw_counts: Vec<(HotbarItem, u16)> = Vec::new();
        let mut norm_counts: Vec<(HotbarItem, u16)> = Vec::new();
        for &idx in indices {
            if let Some(stack) = grid[idx]
                && stack.get_count() > 0
            {
                let raw_item: HotbarItem = stack.get_item();
                let norm_item: HotbarItem = normalize_craft_item(raw_item);
                norm_cells[idx] = Some(norm_item);
                if let Some(entry) = raw_counts
                    .iter_mut()
                    .find(|e: &&mut (HotbarItem, u16)| e.0 == raw_item)
                {
                    entry.1 = entry.1.saturating_add(1);
                } else {
                    raw_counts.push((raw_item, 1));
                }
                if let Some(entry) = norm_counts
                    .iter_mut()
                    .find(|e: &&mut (HotbarItem, u16)| e.0 == norm_item)
                {
                    entry.1 = entry.1.saturating_add(1);
                } else {
                    norm_counts.push((norm_item, 1));
                }
            }
        }
        if raw_counts.is_empty() {
            return None;
        }
        if matches!(kind, CraftingKind::Table3x3)
            && let Some(shaped) = match_shaped_tool_3x3(&norm_cells)
        {
            return Some(shaped);
        }
        for recipe in CraftRecipe::all() {
            if matches!(kind, CraftingKind::Player2x2) && recipe.get_requires_table() {
                continue;
            }
            let inputs: [(HotbarItem, u16); 3] = recipe.get_inputs();
            let count: usize = recipe.get_input_count().min(inputs.len());
            let mut expected_distinct: usize = 0;
            let mut matched_exact: bool = true;
            let mut matched_norm: bool = true;
            for input in inputs.iter().take(count) {
                if input.1 == 0 {
                    continue;
                }
                expected_distinct += 1;
                let exact_qty: u16 = raw_counts
                    .iter()
                    .find(|e: &&(HotbarItem, u16)| e.0 == input.0)
                    .map_or(0, |e: &(HotbarItem, u16)| e.1);
                if exact_qty != input.1 {
                    matched_exact = false;
                }
                let norm_req: HotbarItem = normalize_craft_item(input.0);
                let norm_qty: u16 = norm_counts
                    .iter()
                    .find(|e: &&(HotbarItem, u16)| e.0 == norm_req)
                    .map_or(0, |e: &(HotbarItem, u16)| e.1);
                if norm_qty != input.1 {
                    matched_norm = false;
                }
            }
            if (matched_exact && raw_counts.len() == expected_distinct)
                || (matched_norm && norm_counts.len() == expected_distinct)
            {
                return Some((recipe.get_output_item(), recipe.get_output_count()));
            }
        }
        None
    }

    /// Consumes one item from each occupied cell in the active crafting grid and produces the crafted output stack.
    ///
    /// # Arguments
    ///
    /// - `CraftingKind` - Active crafting grid dimensions (`Player2x2` or `Table3x3`).
    ///
    /// # Returns
    ///
    /// - `Option<ItemStack>` - Crafted output stack, or `None` if no valid recipe matches.
    pub fn take_grid_craft_output(&mut self, kind: CraftingKind) -> Option<ItemStack> {
        let (out_item, out_count): (HotbarItem, u16) = self.evaluate_grid_recipe(kind)?;
        let indices: &[usize] = match kind {
            CraftingKind::Player2x2 => &GRID_2X2_INDICES,
            CraftingKind::Table3x3 => &GRID_3X3_INDICES,
        };
        let grid: &mut [Option<ItemStack>; CRAFT_GRID_SLOTS] = self.get_mut_craft_grid();
        for &idx in indices {
            if let Some(mut stack) = grid[idx] {
                let left: u16 = stack.get_count().saturating_sub(1);
                if left == 0 {
                    grid[idx] = None;
                } else {
                    stack.set_count(left);
                    grid[idx] = Some(stack);
                }
            }
        }
        Some(ItemStack::new_full(out_item, out_count))
    }
}

/// Inherent implementation of [`FurnaceState`].
impl FurnaceState {
    /// Returns whether the furnace currently has active burning fuel.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `burn_remaining > 0.0`.
    pub fn is_lit(&self) -> bool {
        self.get_burn_remaining() > 0.0
    }

    /// Returns the duration in seconds required to smelt one item in this furnace specialization.
    ///
    /// # Returns
    ///
    /// - `f32` - `8.0` seconds for standard furnaces, `4.0` seconds for Blast Furnaces and Smokers.
    pub fn smelt_duration(&self) -> f32 {
        FURNACE_SMELT_SECS / self.get_kind().speed_multiplier()
    }

    /// Returns the normalized remaining fuel burn progress in `0.0..=1.0`.
    ///
    /// # Returns
    ///
    /// - `f32` - Remaining flame fraction (`0.0` when unlit).
    pub fn burn_ratio(&self) -> f32 {
        let max_burn: f32 = self.get_burn_max();
        if max_burn <= 0.0 {
            return 0.0;
        }
        (self.get_burn_remaining() / max_burn).clamp(0.0, 1.0)
    }

    /// Returns the normalized item smelting progress in `0.0..=1.0`.
    ///
    /// # Returns
    ///
    /// - `f32` - Smelt completion fraction.
    pub fn smelt_ratio(&self) -> f32 {
        (self.get_smelt_progress() / self.smelt_duration()).clamp(0.0, 1.0)
    }

    /// Resolves the output item when `input` is smeltable by this furnace kind and `output` has capacity.
    ///
    /// # Returns
    ///
    /// - `Option<HotbarItem>` - Produced output item if smelting can progress.
    fn smeltable_output(&self) -> Option<HotbarItem> {
        let inp: ItemStack = self.try_get_input()?;
        if inp.get_count() == 0 {
            return None;
        }
        let item: HotbarItem = inp.get_item();
        if !self.get_kind().accepts_input(item) {
            return None;
        }
        let out_item: HotbarItem = item.smelt_output()?;
        match self.get_output() {
            None => Some(out_item),
            Some(existing) => {
                if existing.get_item() == out_item && existing.get_count() < out_item.max_stack() {
                    Some(out_item)
                } else {
                    None
                }
            }
        }
    }

    /// Consumes one unit of fuel from the fuel slot to ignite the furnace when fuel is present.
    fn try_consume_fuel(&mut self) {
        let Some(mut fuel_stack) = self.get_fuel() else {
            return;
        };
        if fuel_stack.get_count() == 0 {
            self.set_fuel(None);
            return;
        }
        let burn_secs: f32 = fuel_stack.get_item().fuel_seconds();
        if burn_secs <= 0.0 {
            return;
        }
        if fuel_stack.get_item() == HotbarItem::LavaBucket {
            self.set_fuel(Some(ItemStack::new_full(HotbarItem::EmptyBucket, 1)));
        } else {
            let left: u16 = fuel_stack.get_count().saturating_sub(1);
            if left == 0 {
                self.set_fuel(None);
            } else {
                fuel_stack.set_count(left);
                self.set_fuel(Some(fuel_stack));
            }
        }
        self.set_burn_remaining(burn_secs);
        self.set_burn_max(burn_secs);
    }

    /// Completes one smelted item, deducting one input unit and incrementing the output stack.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Smelted output item produced.
    fn complete_one_smelt(&mut self, out_item: HotbarItem) {
        self.set_smelt_progress(0.0);
        if let Some(mut inp) = self.get_input() {
            let left: u16 = inp.get_count().saturating_sub(1);
            if left == 0 {
                self.set_input(None);
            } else {
                inp.set_count(left);
                self.set_input(Some(inp));
            }
        }
        match self.get_output() {
            None => {
                self.set_output(Some(ItemStack::new_full(out_item, 1)));
            }
            Some(mut existing) => {
                let next_count: u16 = existing.get_count().saturating_add(1);
                existing.set_count(next_count);
                self.set_output(Some(existing));
            }
        }
    }

    /// Advances fuel combustion and smelting progress by `dt` seconds, returning `true` if lit status toggled.
    ///
    /// # Arguments
    ///
    /// - `f32` - Elapsed simulation time in seconds.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the furnace transitioned between lit and unlit states.
    pub fn tick(&mut self, dt: f32) -> bool {
        if !dt.is_finite() || dt <= 0.0 {
            return false;
        }
        let was_lit: bool = self.is_lit();
        let target_secs: f32 = self.smelt_duration();
        let mut remaining_dt: f32 = dt;
        while remaining_dt > FURNACE_EPSILON {
            let target_output: Option<HotbarItem> = self.smeltable_output();
            if !self.is_lit() && target_output.is_some() {
                self.try_consume_fuel();
            }
            if !self.is_lit() {
                let cooled: f32 =
                    (self.get_smelt_progress() - remaining_dt * FURNACE_COOLDOWN_RATE).max(0.0);
                self.set_smelt_progress(cooled);
                self.set_burn_max(0.0);
                break;
            }
            let burn_left: f32 = self.get_burn_remaining();
            if let Some(out_item) = target_output {
                let smelt_needed: f32 = (target_secs - self.get_smelt_progress()).max(0.0);
                let step: f32 = remaining_dt.min(burn_left).min(smelt_needed);
                let next_burn: f32 = burn_left - step;
                let next_smelt: f32 = self.get_smelt_progress() + step;
                self.set_burn_remaining(if next_burn <= FURNACE_EPSILON {
                    0.0
                } else {
                    next_burn
                });
                self.set_smelt_progress(next_smelt);
                remaining_dt -= step;
                if next_smelt + FURNACE_EPSILON >= target_secs {
                    self.complete_one_smelt(out_item);
                }
                if self.get_burn_remaining() <= 0.0 {
                    self.set_burn_max(0.0);
                }
            } else {
                let step: f32 = remaining_dt.min(burn_left);
                let next_burn: f32 = burn_left - step;
                self.set_burn_remaining(if next_burn <= FURNACE_EPSILON {
                    0.0
                } else {
                    next_burn
                });
                let cooled: f32 =
                    (self.get_smelt_progress() - step * FURNACE_COOLDOWN_RATE).max(0.0);
                self.set_smelt_progress(cooled);
                remaining_dt -= step;
                if self.get_burn_remaining() <= 0.0 {
                    self.set_burn_max(0.0);
                }
            }
        }
        self.is_lit() != was_lit
    }
}

/// Inherent implementation of [`BrewingStandState`].
impl BrewingStandState {
    /// Resolves the brewed output potion produced by combining `bottle` with `reagent`.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Existing bottle item in a stand slot.
    /// - `HotbarItem` - Reagent item in the top ingredient slot.
    ///
    /// # Returns
    ///
    /// - `Option<HotbarItem>` - Resulting transformed potion item, or `None` if invalid.
    pub const fn brew_result(bottle: HotbarItem, reagent: HotbarItem) -> Option<HotbarItem> {
        match (bottle, reagent) {
            (HotbarItem::WaterBottle, HotbarItem::NetherWart) => Some(HotbarItem::AwkwardPotion),
            (HotbarItem::AwkwardPotion, HotbarItem::GlisteringMelon) => {
                Some(HotbarItem::PotionHealing)
            }
            (HotbarItem::AwkwardPotion, HotbarItem::Sugar) => Some(HotbarItem::PotionSwiftness),
            (HotbarItem::AwkwardPotion, HotbarItem::BlazePowder) => {
                Some(HotbarItem::PotionStrength)
            }
            (HotbarItem::AwkwardPotion, HotbarItem::MagmaCream) => {
                Some(HotbarItem::PotionFireResistance)
            }
            (HotbarItem::AwkwardPotion, HotbarItem::GoldenCarrot) => {
                Some(HotbarItem::PotionNightVision)
            }
            (HotbarItem::AwkwardPotion, HotbarItem::GhastTear) => {
                Some(HotbarItem::PotionRegeneration)
            }
            (HotbarItem::AwkwardPotion, HotbarItem::PhantomMembrane) => {
                Some(HotbarItem::PotionSlowFalling)
            }
            (HotbarItem::AwkwardPotion, HotbarItem::RawFish) => {
                Some(HotbarItem::PotionWaterBreathing)
            }
            (
                HotbarItem::AwkwardPotion | HotbarItem::PotionHealing,
                HotbarItem::FermentedSpiderEye,
            ) => Some(HotbarItem::SplashPotionHarming),
            (HotbarItem::PotionNightVision, HotbarItem::FermentedSpiderEye) => {
                Some(HotbarItem::PotionInvisibility)
            }
            _ => None,
        }
    }

    /// Returns whether at least one bottle can be transformed by the current reagent.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when brewing can proceed given fuel charges.
    pub fn can_brew(&self) -> bool {
        let Some(reagent) = self.get_reagent() else {
            return false;
        };
        if reagent.get_count() == 0 {
            return false;
        }
        let reagent_item: HotbarItem = reagent.get_item();
        self.get_bottles().iter().flatten().any(|b: &ItemStack| {
            b.get_count() > 0 && Self::brew_result(b.get_item(), reagent_item).is_some()
        })
    }

    /// Refills `fuel_charges` to 20 by consuming one `BlazePowder` from the fuel slot when empty.
    fn try_refill_fuel(&mut self) {
        if self.get_fuel_charges() > 0 {
            return;
        }
        let Some(mut fuel_stack) = self.get_fuel() else {
            return;
        };
        if fuel_stack.get_item() != HotbarItem::BlazePowder || fuel_stack.get_count() == 0 {
            return;
        }
        let left: u16 = fuel_stack.get_count().saturating_sub(1);
        if left == 0 {
            self.set_fuel(None);
        } else {
            fuel_stack.set_count(left);
            self.set_fuel(Some(fuel_stack));
        }
        self.set_fuel_charges(BREW_FUEL_CHARGES_PER_POWDER);
    }

    /// Returns normalized brewing completion progress in `0.0..=1.0`.
    ///
    /// # Returns
    ///
    /// - `f32` - Normalized brew ratio.
    pub fn brew_ratio(&self) -> f32 {
        (self.get_brew_progress() / BREW_DURATION_SECS).clamp(0.0, 1.0)
    }

    /// Advances alchemy fuel consumption and brewing progress by `dt` seconds.
    ///
    /// # Arguments
    ///
    /// - `f32` - Elapsed simulation time in seconds.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if one or more brew cycles completed during `dt`.
    pub fn tick(&mut self, dt: f32) -> bool {
        if !dt.is_finite() || dt <= 0.0 {
            return false;
        }
        let mut completed: bool = false;
        let mut remaining: f32 = dt;
        while remaining > FURNACE_EPSILON {
            if !self.can_brew() {
                self.set_brew_progress(0.0);
                break;
            }
            if self.get_fuel_charges() == 0 {
                self.try_refill_fuel();
            }
            if self.get_fuel_charges() == 0 {
                self.set_brew_progress(0.0);
                break;
            }
            let needed: f32 = (BREW_DURATION_SECS - self.get_brew_progress()).max(0.0);
            let step: f32 = remaining.min(needed);
            let next_prog: f32 = self.get_brew_progress() + step;
            self.set_brew_progress(next_prog);
            remaining -= step;
            if next_prog + FURNACE_EPSILON >= BREW_DURATION_SECS {
                if let Some(mut reagent) = self.get_reagent() {
                    let reagent_item: HotbarItem = reagent.get_item();
                    for bottle_slot in self.get_mut_bottles().iter_mut() {
                        if let Some(bottle) = *bottle_slot
                            && let Some(out_item) =
                                Self::brew_result(bottle.get_item(), reagent_item)
                        {
                            *bottle_slot = Some(ItemStack::new_full(out_item, 1));
                        }
                    }
                    let left: u16 = reagent.get_count().saturating_sub(1);
                    if left == 0 {
                        self.set_reagent(None);
                    } else {
                        reagent.set_count(left);
                        self.set_reagent(Some(reagent));
                    }
                }
                let next_charges: u8 = self.get_fuel_charges().saturating_sub(1);
                self.set_fuel_charges(next_charges);
                self.set_brew_progress(0.0);
                completed = true;
            }
        }
        completed
    }
}

/// Inherent implementation of [`EnchantingState`].
impl EnchantingState {
    /// Generates three deterministic enchantment offers scaled by nearby bookshelf count (`0..=15`).
    ///
    /// # Returns
    ///
    /// - `[Option<EnchantOffer>; 3]` - Tier 1, Tier 2, and Tier 3 offers, or `[None; 3]` if target cannot be enchanted.
    pub fn offers(&self) -> [Option<EnchantOffer>; 3] {
        let Some(target) = self.get_target() else {
            return [None; 3];
        };
        let item: HotbarItem = target.get_item();
        if !item.is_enchantable() || (target.is_enchanted() && item != HotbarItem::Book) {
            return [None; 3];
        }
        if item == HotbarItem::Book && target.get_count() != 1 {
            return [None; 3];
        }
        let pool: &'static [EnchantmentKind] = applicable_enchantments(item);
        if pool.is_empty() {
            return [None; 3];
        }
        let shelves: u8 = self.get_bookshelf_count().min(MAX_ENCHANT_BOOKSHELVES);
        let base_hash: u32 = hash_u32(self.get_seed() ^ ((item.encode_u16() as u32) << 11));
        let start_idx: usize = (base_hash as usize) % pool.len();
        let mut out: [Option<EnchantOffer>; 3] = [None; 3];
        for (tier_idx, slot) in out.iter_mut().enumerate() {
            let enchant: EnchantmentKind = pool[(start_idx + tier_idx) % pool.len()];
            let raw_level: u8 = match tier_idx {
                0 => 1 + (shelves / 8),
                1 => 1 + ((shelves + 2) / 5),
                _ => 1 + ((shelves + 4) / 4),
            };
            let level: u8 = raw_level.clamp(1, enchant.max_level());
            let xp_cost: u32 = (tier_idx as u32) + 1;
            let lapis_cost: u16 = (tier_idx as u16) + 1;
            *slot = Some(EnchantOffer::new(enchant, level, xp_cost, lapis_cost));
        }
        out
    }

    /// Applies the selected tier offer (`0..3`) to `target`, deducting XP levels and Lapis Lazuli in Survival.
    ///
    /// # Arguments
    ///
    /// - `usize` - Tier offer index (`0`, `1`, or `2`).
    /// - `&mut u32` - Mutable player experience level counter.
    /// - `bool` - Whether Creative mode bypasses XP and Lapis costs.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the item was enchanted successfully.
    pub fn apply_offer(
        &mut self,
        tier_idx: usize,
        player_xp_level: &mut u32,
        creative: bool,
    ) -> bool {
        if tier_idx >= 3 {
            return false;
        }
        let Some(offer) = self.offers()[tier_idx] else {
            return false;
        };
        let Some(target) = self.get_target() else {
            return false;
        };
        if !creative {
            if *player_xp_level < offer.get_xp_cost() {
                return false;
            }
            let Some(lap) = self.get_lapis() else {
                return false;
            };
            if lap.get_item() != HotbarItem::LapisLazuli || lap.get_count() < offer.get_lapis_cost()
            {
                return false;
            }
        }
        let mut result: ItemStack = if target.get_item() == HotbarItem::Book {
            ItemStack::new_full(HotbarItem::EnchantedBook, 1)
        } else {
            target
        };
        let _: bool = result.add_enchantment(offer.get_enchant(), offer.get_level());
        if tier_idx == 2
            && self.get_bookshelf_count() >= 12
            && target.get_item() != HotbarItem::Book
            && offer.get_enchant() != EnchantmentKind::Unbreaking
        {
            let _: bool = result.add_enchantment(EnchantmentKind::Unbreaking, 2);
        }
        if !creative {
            *player_xp_level -= offer.get_xp_cost();
            if let Some(mut lap) = self.get_lapis() {
                let left: u16 = lap.get_count().saturating_sub(offer.get_lapis_cost());
                if left == 0 {
                    self.set_lapis(None);
                } else {
                    lap.set_count(left);
                    self.set_lapis(Some(lap));
                }
            }
        }
        self.set_target(Some(result));
        let next_seed: u32 = hash_u32(self.get_seed().wrapping_add(1));
        self.set_seed(next_seed);
        true
    }
}

/// Inherent implementation of [`AnvilState`].
impl AnvilState {
    /// Computes the preview output stack and XP level cost for material repair, gear combine, or Enchanted Book infusion.
    ///
    /// # Returns
    ///
    /// - `Option<(ItemStack, u32)>` - Preview `(result_stack, xp_cost)`, or `None` when inputs cannot combine.
    pub fn preview_output(&self) -> Option<(ItemStack, u32)> {
        let left: ItemStack = self.try_get_left()?;
        let right: ItemStack = self.try_get_right()?;
        if left.get_count() == 0 || right.get_count() == 0 {
            return None;
        }
        let left_item: HotbarItem = left.get_item();
        let right_item: HotbarItem = right.get_item();
        if right_item == HotbarItem::EnchantedBook && right.is_enchanted() {
            let can_infuse: bool = (left_item.is_enchantable() && left_item != HotbarItem::Book)
                || matches!(
                    left_item,
                    HotbarItem::EnchantedBook | HotbarItem::Shield | HotbarItem::Elytra
                );
            if !can_infuse {
                return None;
            }
            let mut out: ItemStack = left;
            if !out.get_mut_enchants().merge_from(&right.get_enchants()) {
                return None;
            }
            let xp_cost: u32 = (2 + out.get_enchants().count() as u32).min(15);
            return Some((out, xp_cost));
        }
        if left_item == right_item && left_item.max_durability() > 0 {
            let max_dur: u16 = left_item.max_durability();
            let bonus: u16 = (max_dur / 8).max(1);
            let combined_dur: u16 = left
                .get_durability()
                .saturating_add(right.get_durability())
                .saturating_add(bonus)
                .min(max_dur);
            let mut out: ItemStack = left;
            let dur_improved: bool = combined_dur > left.get_durability();
            out.set_durability(combined_dur);
            let ench_changed: bool = out.get_mut_enchants().merge_from(&right.get_enchants());
            if !dur_improved && !ench_changed {
                return None;
            }
            let xp_cost: u32 = (2 + out.get_enchants().count() as u32).min(15);
            return Some((out, xp_cost));
        }
        let max_dur: u16 = left_item.max_durability();
        if max_dur > 0 && left.get_durability() < max_dur {
            let mat: HotbarItem = repair_material_for(left_item)?;
            if ingredient_matches(mat, right_item) {
                let restore: u16 = ((max_dur as f32 * ANVIL_REPAIR_FRACTION).ceil() as u16).max(1);
                let repaired_dur: u16 = left.get_durability().saturating_add(restore).min(max_dur);
                let mut out: ItemStack = left;
                out.set_durability(repaired_dur);
                let xp_cost: u32 = 1 + (out.get_enchants().count() as u32);
                return Some((out, xp_cost));
            }
        }
        None
    }

    /// Consumes the Anvil inputs, deducts XP cost in Survival, and returns the forged output stack.
    ///
    /// # Arguments
    ///
    /// - `&mut u32` - Mutable player experience level counter.
    /// - `bool` - Whether Creative mode bypasses XP costs.
    ///
    /// # Returns
    ///
    /// - `Option<ItemStack>` - Forged output item, or `None` if invalid or insufficient XP.
    pub fn take_output(&mut self, player_xp_level: &mut u32, creative: bool) -> Option<ItemStack> {
        let (out, xp_cost): (ItemStack, u32) = self.preview_output()?;
        if !creative {
            if *player_xp_level < xp_cost {
                return None;
            }
            *player_xp_level -= xp_cost;
        }
        self.set_left(None);
        if let Some(mut right) = self.get_right() {
            let left_cnt: u16 = right.get_count().saturating_sub(1);
            if left_cnt == 0 {
                self.set_right(None);
            } else {
                right.set_count(left_cnt);
                self.set_right(Some(right));
            }
        }
        Some(out)
    }
}

/// Inherent implementation of [`SmithingState`].
impl SmithingState {
    /// Computes the preview Netherite or Gravitite upgrade preserving enchantments and durability ratio.
    ///
    /// # Returns
    ///
    /// - `Option<ItemStack>` - Upgraded equipment stack preview, or `None` when incompatible.
    pub fn preview_output(&self) -> Option<ItemStack> {
        let base: ItemStack = self.try_get_base()?;
        let upgrade: ItemStack = self.try_get_upgrade()?;
        if base.get_count() == 0 || upgrade.get_count() == 0 {
            return None;
        }
        let target_item: HotbarItem = smithing_upgrade_item(base.get_item(), upgrade.get_item())?;
        let target_max_dur: u16 = target_item.max_durability();
        let ratio: f32 = base.durability_ratio();
        let scaled_dur: u16 = ((target_max_dur as f32 * ratio).round() as u16)
            .max(1)
            .min(target_max_dur);
        Some(ItemStack::new_enchanted(
            target_item,
            1,
            scaled_dur,
            base.get_enchants(),
        ))
    }

    /// Consumes the base gear and one upgrade ingot, returning the upgraded equipment stack.
    ///
    /// # Returns
    ///
    /// - `Option<ItemStack>` - Upgraded equipment stack, or `None` when incompatible.
    pub fn take_output(&mut self) -> Option<ItemStack> {
        let out: ItemStack = self.preview_output()?;
        self.set_base(None);
        if let Some(mut upg) = self.get_upgrade() {
            let left: u16 = upg.get_count().saturating_sub(1);
            if left == 0 {
                self.set_upgrade(None);
            } else {
                upg.set_count(left);
                self.set_upgrade(Some(upg));
            }
        }
        Some(out)
    }
}

/// Inherent implementation of [`StonecutterOffer`].
impl StonecutterOffer {
    /// Returns all instant precision masonry outputs carvable from one `input` block.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Raw masonry block placed in the Stonecutter.
    ///
    /// # Returns
    ///
    /// - `Vec<(HotbarItem, u16)>` - List of `(output_item, output_count)` pairs (empty if unsupported).
    pub fn stonecutter_outputs(input: HotbarItem) -> Vec<(HotbarItem, u16)> {
        match input {
            HotbarItem::Block(BlockId::Stone) => vec![
                (HotbarItem::Block(BlockId::TuffBricks), 1),
                (HotbarItem::Block(BlockId::Cobblestone), 1),
                (HotbarItem::Block(BlockId::Deepslate), 1),
                (HotbarItem::Block(BlockId::Lantern), 1),
            ],
            HotbarItem::Block(BlockId::Cobblestone) => vec![
                (HotbarItem::Block(BlockId::TuffBricks), 1),
                (HotbarItem::Block(BlockId::Stone), 1),
                (HotbarItem::Block(BlockId::Deepslate), 1),
            ],
            HotbarItem::Block(BlockId::Deepslate) => vec![
                (HotbarItem::Block(BlockId::TuffBricks), 1),
                (HotbarItem::Block(BlockId::Blackstone), 1),
                (HotbarItem::Block(BlockId::Basalt), 1),
            ],
            HotbarItem::Block(BlockId::Sandstone) => vec![
                (HotbarItem::Block(BlockId::TuffBricks), 1),
                (HotbarItem::Block(BlockId::Sand), 4),
                (HotbarItem::Block(BlockId::Brick), 1),
            ],
            HotbarItem::Block(BlockId::NetherBricks) => vec![
                (HotbarItem::NetherBrickItem, 4),
                (HotbarItem::Block(BlockId::Blackstone), 1),
                (HotbarItem::Block(BlockId::Basalt), 1),
            ],
            HotbarItem::Block(BlockId::Blackstone) => vec![
                (HotbarItem::Block(BlockId::Basalt), 1),
                (HotbarItem::Block(BlockId::NetherBricks), 1),
                (HotbarItem::Block(BlockId::Deepslate), 1),
            ],
            HotbarItem::Block(BlockId::Basalt) => vec![
                (HotbarItem::Block(BlockId::Blackstone), 1),
                (HotbarItem::Block(BlockId::TuffBricks), 1),
                (HotbarItem::Block(BlockId::Stone), 1),
            ],
            HotbarItem::Block(BlockId::Holystone) => vec![
                (HotbarItem::Block(BlockId::HolystoneBricks), 1),
                (HotbarItem::Block(BlockId::AetherMarble), 1),
            ],
            HotbarItem::Block(BlockId::AetherMarble) => vec![
                (HotbarItem::Block(BlockId::HolystoneBricks), 1),
                (HotbarItem::Block(BlockId::Holystone), 1),
                (HotbarItem::Block(BlockId::Sunstone), 1),
            ],
            HotbarItem::Block(BlockId::EndStone) => vec![
                (HotbarItem::Block(BlockId::EndStoneBricks), 1),
                (HotbarItem::Block(BlockId::PurpurBlock), 1),
            ],
            HotbarItem::Block(BlockId::PurpurBlock) => vec![
                (HotbarItem::Block(BlockId::EndStoneBricks), 1),
                (HotbarItem::PoppedChorusFruit, 4),
                (HotbarItem::Block(BlockId::EndRod), 1),
            ],
            _ => Vec::new(),
        }
    }

    /// Returns typed [`StonecutterOffer`] structs carvable from one `input` block.
    ///
    /// # Arguments
    ///
    /// - `HotbarItem` - Raw masonry block placed in the Stonecutter.
    ///
    /// # Returns
    ///
    /// - `Vec<Self>` - Structured stonecutter offers for UI rendering.
    pub fn offers_for(input: HotbarItem) -> Vec<Self> {
        Self::stonecutter_outputs(input)
            .into_iter()
            .map(|(item, count): (HotbarItem, u16)| Self::new(item, count))
            .collect()
    }
}

/// Inherent implementation of [`VillagerTrade`].
impl VillagerTrade {
    /// Returns the complete static catalog of 16 Villager Emerald trades.
    ///
    /// # Returns
    ///
    /// - `&'static [VillagerTrade]` - Villager trade catalog.
    pub const fn all() -> &'static [VillagerTrade] {
        VILLAGER_TRADES
    }
}

/// Inherent implementation of [`BlockEntityStore`].
impl BlockEntityStore {
    /// Returns a mutable reference to the chest at `pos`, inserting an empty chest if absent.
    ///
    /// # Arguments
    ///
    /// - `[i32; 3]` - World integer block coordinates `[x, y, z]`.
    ///
    /// # Returns
    ///
    /// - `&mut ChestState` - Mutable reference to the chest state at `pos`.
    pub fn get_or_create_chest(&mut self, pos: [i32; 3]) -> &mut ChestState {
        if !self.get_chests().contains_key(&pos) && self.get_chests().len() >= MAX_CHESTS {
            let empty_key: Option<[i32; 3]> = self
                .get_chests()
                .iter()
                .find(|entry: &(&[i32; 3], &ChestState)| {
                    entry.1.get_slots().iter().all(Option::is_none)
                })
                .map(|entry: (&[i32; 3], &ChestState)| *entry.0);
            if let Some(evict) = empty_key {
                let _: Option<ChestState> = self.get_mut_chests().remove(&evict);
            }
        }
        self.get_mut_chests().entry(pos).or_default()
    }

    /// Returns a mutable reference to the standard furnace at `pos`, inserting an unlit furnace if absent.
    ///
    /// # Arguments
    ///
    /// - `[i32; 3]` - World integer block coordinates `[x, y, z]`.
    ///
    /// # Returns
    ///
    /// - `&mut FurnaceState` - Mutable reference to the furnace state at `pos`.
    pub fn get_or_create_furnace(&mut self, pos: [i32; 3]) -> &mut FurnaceState {
        if !self.get_furnaces().contains_key(&pos) && self.get_furnaces().len() >= MAX_FURNACES {
            let idle_key: Option<[i32; 3]> = self
                .get_furnaces()
                .iter()
                .find(|entry: &(&[i32; 3], &FurnaceState)| {
                    !entry.1.is_lit()
                        && entry.1.get_input().is_none()
                        && entry.1.get_fuel().is_none()
                        && entry.1.get_output().is_none()
                })
                .map(|entry: (&[i32; 3], &FurnaceState)| *entry.0);
            if let Some(evict) = idle_key {
                let _: Option<FurnaceState> = self.get_mut_furnaces().remove(&evict);
            }
        }
        self.get_mut_furnaces().entry(pos).or_default()
    }

    /// Returns a mutable reference to the furnace at `pos`, configuring its [`FurnaceKind`] specialization.
    ///
    /// # Arguments
    ///
    /// - `[i32; 3]` - World integer block coordinates `[x, y, z]`.
    /// - `FurnaceKind` - Specialization (`Standard`, `BlastFurnace`, or `Smoker`).
    ///
    /// # Returns
    ///
    /// - `&mut FurnaceState` - Mutable reference to the configured furnace state at `pos`.
    pub fn get_or_create_furnace_with_kind(
        &mut self,
        pos: [i32; 3],
        kind: FurnaceKind,
    ) -> &mut FurnaceState {
        let furnace: &mut FurnaceState = self.get_or_create_furnace(pos);
        furnace.set_kind(kind);
        furnace
    }

    /// Returns a mutable reference to the Brewing Stand at `pos`, inserting an empty stand if absent.
    ///
    /// # Arguments
    ///
    /// - `[i32; 3]` - World integer block coordinates `[x, y, z]`.
    ///
    /// # Returns
    ///
    /// - `&mut BrewingStandState` - Mutable reference to the brewing stand state at `pos`.
    pub fn get_or_create_brewing_stand(&mut self, pos: [i32; 3]) -> &mut BrewingStandState {
        if !self.get_brewing_stands().contains_key(&pos)
            && self.get_brewing_stands().len() >= MAX_BREWING_STANDS
        {
            let idle_key: Option<[i32; 3]> = self
                .get_brewing_stands()
                .iter()
                .find(|entry: &(&[i32; 3], &BrewingStandState)| {
                    entry.1.get_reagent().is_none()
                        && entry.1.get_fuel().is_none()
                        && entry.1.get_bottles().iter().all(Option::is_none)
                })
                .map(|entry: (&[i32; 3], &BrewingStandState)| *entry.0);
            if let Some(evict) = idle_key {
                let _: Option<BrewingStandState> = self.get_mut_brewing_stands().remove(&evict);
            }
        }
        self.get_mut_brewing_stands().entry(pos).or_default()
    }

    /// Returns a mutable reference to the Enchanting Table at `pos`, inserting a default table if absent.
    ///
    /// # Arguments
    ///
    /// - `[i32; 3]` - World integer block coordinates `[x, y, z]`.
    ///
    /// # Returns
    ///
    /// - `&mut EnchantingState` - Mutable reference to the enchanting table state at `pos`.
    pub fn get_or_create_enchanting_table(&mut self, pos: [i32; 3]) -> &mut EnchantingState {
        self.get_mut_enchanting_tables().entry(pos).or_default()
    }

    /// Returns a mutable reference to the Anvil at `pos`, inserting an empty anvil if absent.
    ///
    /// # Arguments
    ///
    /// - `[i32; 3]` - World integer block coordinates `[x, y, z]`.
    ///
    /// # Returns
    ///
    /// - `&mut AnvilState` - Mutable reference to the anvil state at `pos`.
    pub fn get_or_create_anvil(&mut self, pos: [i32; 3]) -> &mut AnvilState {
        self.get_mut_anvils().entry(pos).or_default()
    }

    /// Returns a mutable reference to the Smithing Table at `pos`, inserting an empty table if absent.
    ///
    /// # Arguments
    ///
    /// - `[i32; 3]` - World integer block coordinates `[x, y, z]`.
    ///
    /// # Returns
    ///
    /// - `&mut SmithingState` - Mutable reference to the smithing table state at `pos`.
    pub fn get_or_create_smithing_table(&mut self, pos: [i32; 3]) -> &mut SmithingState {
        self.get_mut_smithing_tables().entry(pos).or_default()
    }

    /// Returns a mutable reference to the Stonecutter input slot at `pos`, inserting an empty slot if absent.
    ///
    /// # Arguments
    ///
    /// - `[i32; 3]` - World integer block coordinates `[x, y, z]`.
    ///
    /// # Returns
    ///
    /// - `&mut Option<ItemStack>` - Mutable reference to the stonecutter input slot at `pos`.
    pub fn get_or_create_stonecutter(&mut self, pos: [i32; 3]) -> &mut Option<ItemStack> {
        self.get_mut_stonecutter_inputs().entry(pos).or_insert(None)
    }

    /// Removes any container or workstation stored at `pos` and returns all contained item stacks to drop into the world.
    ///
    /// # Arguments
    ///
    /// - `[i32; 3]` - World integer block coordinates `[x, y, z]`.
    ///
    /// # Returns
    ///
    /// - `Vec<ItemStack>` - All stored item stacks extracted from the broken block entity.
    pub fn remove_at(&mut self, pos: [i32; 3]) -> Vec<ItemStack> {
        let mut drops: Vec<ItemStack> = Vec::new();
        if let Some(chest) = self.get_mut_chests().remove(&pos) {
            for stack in chest.get_slots().iter().flatten() {
                drops.push(*stack);
            }
        }
        if let Some(furnace) = self.get_mut_furnaces().remove(&pos) {
            if let Some(inp) = furnace.get_input() {
                drops.push(inp);
            }
            if let Some(fuel) = furnace.get_fuel() {
                drops.push(fuel);
            }
            if let Some(out) = furnace.get_output() {
                drops.push(out);
            }
        }
        if let Some(stand) = self.get_mut_brewing_stands().remove(&pos) {
            if let Some(reagent) = stand.get_reagent() {
                drops.push(reagent);
            }
            if let Some(fuel) = stand.get_fuel() {
                drops.push(fuel);
            }
            for bottle in stand.get_bottles().iter().flatten() {
                drops.push(*bottle);
            }
        }
        if let Some(table) = self.get_mut_enchanting_tables().remove(&pos) {
            if let Some(target) = table.get_target() {
                drops.push(target);
            }
            if let Some(lapis) = table.get_lapis() {
                drops.push(lapis);
            }
        }
        if let Some(anvil) = self.get_mut_anvils().remove(&pos) {
            if let Some(left) = anvil.get_left() {
                drops.push(left);
            }
            if let Some(right) = anvil.get_right() {
                drops.push(right);
            }
        }
        if let Some(smith) = self.get_mut_smithing_tables().remove(&pos) {
            if let Some(base) = smith.get_base() {
                drops.push(base);
            }
            if let Some(upg) = smith.get_upgrade() {
                drops.push(upg);
            }
        }
        if let Some(Some(stone_in)) = self.get_mut_stonecutter_inputs().remove(&pos) {
            drops.push(stone_in);
        }
        drops
    }

    /// Advances all placed furnaces by `dt` seconds and returns `(pos, is_lit)` for every furnace whose lit state toggled.
    ///
    /// # Arguments
    ///
    /// - `f32` - Elapsed simulation time in seconds.
    ///
    /// # Returns
    ///
    /// - `Vec<([i32; 3], bool)>` - Sorted list of coordinates and new lit status for toggled furnaces.
    pub fn tick_all_furnaces(&mut self, dt: f32) -> Vec<([i32; 3], bool)> {
        let mut toggled: Vec<([i32; 3], bool)> = Vec::new();
        for (pos, furnace) in self.get_mut_furnaces().iter_mut() {
            if furnace.tick(dt) {
                toggled.push((*pos, furnace.is_lit()));
            }
        }
        toggled.sort_by_key(|entry: &([i32; 3], bool)| entry.0);
        toggled
    }

    /// Advances all placed Brewing Stands by `dt` seconds, returning `true` if any brew cycle completed.
    ///
    /// # Arguments
    ///
    /// - `f32` - Elapsed simulation time in seconds.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one Brewing Stand finished a potion brew.
    pub fn tick_all_brewing_stands(&mut self, dt: f32) -> bool {
        let mut any_completed: bool = false;
        for stand in self.get_mut_brewing_stands().values_mut() {
            if stand.tick(dt) {
                any_completed = true;
            }
        }
        any_completed
    }
}
