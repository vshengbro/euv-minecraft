use super::*;

/// Returns a deterministic well-mixed 32-bit hash for RNG-free enchantment and Fortune rolls.
///
/// # Arguments
///
/// - `u32` - Input seed integer.
///
/// # Returns
///
/// - `u32` - Deterministic mixed hash output.
pub(crate) const fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    x
}

/// Returns whether `item` is any wooden plank block variant usable interchangeably in wood recipes.
///
/// # Arguments
///
/// - `HotbarItem` - Candidate item to test.
///
/// # Returns
///
/// - `bool` - `true` for oak, birch, spruce, cherry, or golden oak planks.
pub(crate) const fn is_plank_item(item: HotbarItem) -> bool {
    matches!(
        item,
        HotbarItem::Block(
            BlockId::OakPlanks
                | BlockId::BirchPlanks
                | BlockId::SprucePlanks
                | BlockId::CherryPlanks
                | BlockId::GoldenOakPlanks
        )
    )
}

/// Normalizes interchangeable wood plank variants to `OakPlanks` for crafting grid matching.
///
/// # Arguments
///
/// - `HotbarItem` - Item placed in a crafting cell.
///
/// # Returns
///
/// - `HotbarItem` - Canonicalized item for recipe matching.
pub(crate) const fn normalize_craft_item(item: HotbarItem) -> HotbarItem {
    if is_plank_item(item) {
        HotbarItem::Block(BlockId::OakPlanks)
    } else {
        item
    }
}

/// Returns whether `candidate` satisfies a recipe requirement for `required`.
///
/// # Arguments
///
/// - `HotbarItem` - Ingredient required by the recipe.
/// - `HotbarItem` - Candidate item held in inventory.
///
/// # Returns
///
/// - `bool` - `true` when `candidate` matches `required` (treating any plank as oak planks).
pub(crate) fn ingredient_matches(required: HotbarItem, candidate: HotbarItem) -> bool {
    if required == candidate {
        return true;
    }
    required == HotbarItem::Block(BlockId::OakPlanks) && is_plank_item(candidate)
}

/// Converts a wearable [`ArmorSlot`] into its `0..4` equipment array index.
///
/// # Arguments
///
/// - `ArmorSlot` - Target wearable armor slot.
///
/// # Returns
///
/// - `usize` - Equipment slot index in `0..4`.
pub(crate) const fn armor_slot_index(slot: ArmorSlot) -> usize {
    slot as usize
}

/// Returns whether `item` is a valid bottle or potion allowed inside a Brewing Stand bottle slot.
///
/// # Arguments
///
/// - `HotbarItem` - Candidate item to test.
///
/// # Returns
///
/// - `bool` - `true` for water bottles, awkward potions, and brewed potions.
pub(crate) const fn is_brew_bottle_item(item: HotbarItem) -> bool {
    matches!(item, HotbarItem::WaterBottle | HotbarItem::AwkwardPotion) || item.is_potion()
}

/// Returns the static enchantment pool applicable to `item` at an Enchanting Table.
///
/// # Arguments
///
/// - `HotbarItem` - Candidate enchantable item.
///
/// # Returns
///
/// - `&'static [EnchantmentKind]` - Valid enchantments for `item` (empty when non-enchantable).
pub(crate) const fn applicable_enchantments(item: HotbarItem) -> &'static [EnchantmentKind] {
    if matches!(item, HotbarItem::Book) {
        return ENCH_POOL_BOOK;
    }
    if let Some(slot) = item.armor_slot() {
        return match slot {
            ArmorSlot::Boots => ENCH_POOL_BOOTS,
            ArmorSlot::Helmet | ArmorSlot::Chestplate | ArmorSlot::Leggings => ENCH_POOL_ARMOR,
        };
    }
    match item.tool_kind() {
        ToolKind::Sword => ENCH_POOL_SWORD,
        ToolKind::Pickaxe | ToolKind::Shovel => ENCH_POOL_DIGGER,
        ToolKind::Axe => ENCH_POOL_AXE,
        ToolKind::Bow | ToolKind::Crossbow => ENCH_POOL_BOW,
        ToolKind::Trident => ENCH_POOL_TRIDENT,
        _ => &[],
    }
}

/// Returns the Anvil repair material item matching durable gear `item`, if repairable by material.
///
/// # Arguments
///
/// - `HotbarItem` - Durable tool, weapon, or armor piece.
///
/// # Returns
///
/// - `Option<HotbarItem>` - Matching repair material item.
pub(crate) const fn repair_material_for(item: HotbarItem) -> Option<HotbarItem> {
    match item {
        HotbarItem::WoodSword
        | HotbarItem::WoodPickaxe
        | HotbarItem::WoodAxe
        | HotbarItem::WoodShovel => Some(HotbarItem::Block(BlockId::OakPlanks)),
        HotbarItem::StoneSword
        | HotbarItem::StonePickaxe
        | HotbarItem::StoneAxe
        | HotbarItem::StoneShovel => Some(HotbarItem::Block(BlockId::Cobblestone)),
        HotbarItem::IronSword
        | HotbarItem::IronPickaxe
        | HotbarItem::IronAxe
        | HotbarItem::IronShovel
        | HotbarItem::IronHelmet
        | HotbarItem::IronChestplate
        | HotbarItem::IronLeggings
        | HotbarItem::IronBoots
        | HotbarItem::Shield => Some(HotbarItem::IronIngot),
        HotbarItem::GoldSword
        | HotbarItem::GoldPickaxe
        | HotbarItem::GoldAxe
        | HotbarItem::GoldShovel
        | HotbarItem::GoldHelmet
        | HotbarItem::GoldChestplate
        | HotbarItem::GoldLeggings
        | HotbarItem::GoldBoots => Some(HotbarItem::GoldIngot),
        HotbarItem::DiamondSword
        | HotbarItem::DiamondPickaxe
        | HotbarItem::DiamondAxe
        | HotbarItem::DiamondShovel
        | HotbarItem::DiamondHelmet
        | HotbarItem::DiamondChestplate
        | HotbarItem::DiamondLeggings
        | HotbarItem::DiamondBoots => Some(HotbarItem::Diamond),
        HotbarItem::NetheriteSword
        | HotbarItem::NetheritePickaxe
        | HotbarItem::NetheriteAxe
        | HotbarItem::NetheriteShovel
        | HotbarItem::NetheriteHelmet
        | HotbarItem::NetheriteChestplate
        | HotbarItem::NetheriteLeggings
        | HotbarItem::NetheriteBoots => Some(HotbarItem::NetheriteIngot),
        HotbarItem::ZaniteSword
        | HotbarItem::ZanitePickaxe
        | HotbarItem::ZaniteAxe
        | HotbarItem::ZaniteShovel
        | HotbarItem::ZaniteHelmet
        | HotbarItem::ZaniteChestplate
        | HotbarItem::ZaniteLeggings
        | HotbarItem::ZaniteBoots => Some(HotbarItem::ZaniteGem),
        HotbarItem::GravititeSword
        | HotbarItem::GravititePickaxe
        | HotbarItem::GravititeAxe
        | HotbarItem::GravititeShovel
        | HotbarItem::GravititeHelmet
        | HotbarItem::GravititeChestplate
        | HotbarItem::GravititeLeggings
        | HotbarItem::GravititeBoots => Some(HotbarItem::GravititeIngot),
        HotbarItem::LeatherHelmet
        | HotbarItem::LeatherChestplate
        | HotbarItem::LeatherLeggings
        | HotbarItem::LeatherBoots => Some(HotbarItem::Leather),
        HotbarItem::Elytra => Some(HotbarItem::PhantomMembrane),
        HotbarItem::Bow | HotbarItem::Crossbow => Some(HotbarItem::StringItem),
        HotbarItem::Trident => Some(HotbarItem::PrismarineShard),
        _ => None,
    }
}

/// Resolves the upgraded output item for a Smithing Table `(base, upgrade)` pair.
///
/// # Arguments
///
/// - `HotbarItem` - Base equipment item placed in the left slot.
/// - `HotbarItem` - Upgrade ingot placed in the right slot.
///
/// # Returns
///
/// - `Option<HotbarItem>` - Resulting Netherite or Gravitite equipment variant.
pub(crate) const fn smithing_upgrade_item(
    base: HotbarItem,
    upgrade: HotbarItem,
) -> Option<HotbarItem> {
    match (base, upgrade) {
        (HotbarItem::DiamondSword, HotbarItem::NetheriteIngot) => Some(HotbarItem::NetheriteSword),
        (HotbarItem::DiamondPickaxe, HotbarItem::NetheriteIngot) => {
            Some(HotbarItem::NetheritePickaxe)
        }
        (HotbarItem::DiamondAxe, HotbarItem::NetheriteIngot) => Some(HotbarItem::NetheriteAxe),
        (HotbarItem::DiamondShovel, HotbarItem::NetheriteIngot) => {
            Some(HotbarItem::NetheriteShovel)
        }
        (HotbarItem::DiamondHelmet, HotbarItem::NetheriteIngot) => {
            Some(HotbarItem::NetheriteHelmet)
        }
        (HotbarItem::DiamondChestplate, HotbarItem::NetheriteIngot) => {
            Some(HotbarItem::NetheriteChestplate)
        }
        (HotbarItem::DiamondLeggings, HotbarItem::NetheriteIngot) => {
            Some(HotbarItem::NetheriteLeggings)
        }
        (HotbarItem::DiamondBoots, HotbarItem::NetheriteIngot) => Some(HotbarItem::NetheriteBoots),
        (HotbarItem::DiamondSword | HotbarItem::ZaniteSword, HotbarItem::GravititeIngot) => {
            Some(HotbarItem::GravititeSword)
        }
        (HotbarItem::DiamondPickaxe | HotbarItem::ZanitePickaxe, HotbarItem::GravititeIngot) => {
            Some(HotbarItem::GravititePickaxe)
        }
        (HotbarItem::DiamondAxe | HotbarItem::ZaniteAxe, HotbarItem::GravititeIngot) => {
            Some(HotbarItem::GravititeAxe)
        }
        (HotbarItem::DiamondShovel | HotbarItem::ZaniteShovel, HotbarItem::GravititeIngot) => {
            Some(HotbarItem::GravititeShovel)
        }
        (HotbarItem::DiamondHelmet | HotbarItem::ZaniteHelmet, HotbarItem::GravititeIngot) => {
            Some(HotbarItem::GravititeHelmet)
        }
        (
            HotbarItem::DiamondChestplate | HotbarItem::ZaniteChestplate,
            HotbarItem::GravititeIngot,
        ) => Some(HotbarItem::GravititeChestplate),
        (HotbarItem::DiamondLeggings | HotbarItem::ZaniteLeggings, HotbarItem::GravititeIngot) => {
            Some(HotbarItem::GravititeLeggings)
        }
        (HotbarItem::DiamondBoots | HotbarItem::ZaniteBoots, HotbarItem::GravititeIngot) => {
            Some(HotbarItem::GravititeBoots)
        }
        _ => None,
    }
}

/// Checks whether `slots` can accept `count` units of `item` without overflow.
///
/// # Arguments
///
/// - `&[Option<ItemStack>]` - Target slot slice to inspect.
/// - `HotbarItem` - Item kind to insert.
/// - `u16` - Quantity required to fit.
///
/// # Returns
///
/// - `bool` - `true` when all `count` items fit into existing stacks or empty slots.
pub(crate) fn can_fit_in_slice(slots: &[Option<ItemStack>], item: HotbarItem, count: u16) -> bool {
    if count == 0 {
        return true;
    }
    let max_stack: u16 = item.max_stack();
    let probe: ItemStack = ItemStack::new_full(item, 1);
    let mut capacity: u32 = 0;
    for slot in slots {
        match slot {
            Some(existing) if existing.can_stack_with(&probe) => {
                capacity =
                    capacity.saturating_add(max_stack.saturating_sub(existing.get_count()) as u32);
            }
            None => {
                capacity = capacity.saturating_add(max_stack as u32);
            }
            _ => {}
        }
        if capacity >= count as u32 {
            return true;
        }
    }
    false
}

/// Checks whether `slots` can accept `stack` (respecting enchantments and durability) without overflow.
///
/// # Arguments
///
/// - `&[Option<ItemStack>]` - Target slot slice to inspect.
/// - `ItemStack` - Stack required to fit.
///
/// # Returns
///
/// - `bool` - `true` when the entire stack fits into compatible or empty slots.
pub(crate) fn can_fit_stack_in_slice(slots: &[Option<ItemStack>], stack: ItemStack) -> bool {
    let count: u16 = stack.get_count();
    if count == 0 {
        return true;
    }
    let max_stack: u16 = stack.get_item().max_stack();
    let mut capacity: u32 = 0;
    for slot in slots {
        match slot {
            Some(existing) if existing.can_stack_with(&stack) => {
                capacity =
                    capacity.saturating_add(max_stack.saturating_sub(existing.get_count()) as u32);
            }
            None => {
                capacity = capacity.saturating_add(max_stack as u32);
            }
            _ => {}
        }
        if capacity >= count as u32 {
            return true;
        }
    }
    false
}

/// Inserts `stack` into `slots` preserving durability and enchantments, merging compatible stacks first.
///
/// # Arguments
///
/// - `&mut [Option<ItemStack>]` - Mutable target slot slice.
/// - `ItemStack` - Stack to insert.
///
/// # Returns
///
/// - `Option<ItemStack>` - Overflow remainder if not all items fit, or `None` when fully inserted.
pub(crate) fn insert_stack_into_slice(
    slots: &mut [Option<ItemStack>],
    stack: ItemStack,
) -> Option<ItemStack> {
    if stack.get_count() == 0 {
        return None;
    }
    let item: HotbarItem = stack.get_item();
    let max_stack: u16 = item.max_stack();
    let durability: u16 = stack.get_durability();
    let enchants: ItemEnchantments = stack.get_enchants();
    let mut remaining: u16 = stack.get_count();
    if max_stack > 1 {
        for slot in slots.iter_mut() {
            if remaining == 0 {
                return None;
            }
            if let Some(existing) = slot
                && existing.can_stack_with(&stack)
                && existing.get_count() < max_stack
            {
                let space: u16 = max_stack - existing.get_count();
                let moved: u16 = space.min(remaining);
                let next_count: u16 = existing.get_count() + moved;
                existing.set_count(next_count);
                remaining -= moved;
            }
        }
    }
    for slot in slots.iter_mut() {
        if remaining == 0 {
            return None;
        }
        if slot.is_none() {
            let placed: u16 = remaining.min(max_stack);
            *slot = Some(ItemStack::new_enchanted(item, placed, durability, enchants));
            remaining -= placed;
        }
    }
    if remaining == 0 {
        None
    } else {
        Some(ItemStack::new_enchanted(
            item, remaining, durability, enchants,
        ))
    }
}

/// Evaluates shaped 3x3 tool patterns across all tiers that share identical ingredient totals (pickaxe vs axe).
///
/// # Arguments
///
/// - `&[Option<HotbarItem>; CRAFT_GRID_SLOTS]` - Normalized 3x3 crafting grid items.
///
/// # Returns
///
/// - `Option<(HotbarItem, u16)>` - Matched shaped tool output, or `None` to fall back to recipe multiset matching.
pub(crate) fn match_shaped_tool_3x3(
    cells: &[Option<HotbarItem>; CRAFT_GRID_SLOTS],
) -> Option<(HotbarItem, u16)> {
    let pickaxe_head: Option<HotbarItem> = if cells[0].is_some()
        && cells[0] == cells[1]
        && cells[0] == cells[2]
        && cells[3].is_none()
        && cells[4] == Some(HotbarItem::Stick)
        && cells[5].is_none()
        && cells[6].is_none()
        && cells[7] == Some(HotbarItem::Stick)
        && cells[8].is_none()
    {
        cells[0]
    } else {
        None
    };
    if let Some(mat) = pickaxe_head {
        return match mat {
            HotbarItem::Block(BlockId::OakPlanks) => Some((HotbarItem::WoodPickaxe, 1)),
            HotbarItem::Block(BlockId::Cobblestone) => Some((HotbarItem::StonePickaxe, 1)),
            HotbarItem::IronIngot => Some((HotbarItem::IronPickaxe, 1)),
            HotbarItem::GoldIngot => Some((HotbarItem::GoldPickaxe, 1)),
            HotbarItem::Diamond => Some((HotbarItem::DiamondPickaxe, 1)),
            HotbarItem::ZaniteGem => Some((HotbarItem::ZanitePickaxe, 1)),
            HotbarItem::GravititeIngot => Some((HotbarItem::GravititePickaxe, 1)),
            _ => None,
        };
    }
    let left_axe: bool = cells[0].is_some()
        && cells[0] == cells[1]
        && cells[0] == cells[3]
        && cells[2].is_none()
        && cells[4] == Some(HotbarItem::Stick)
        && cells[5].is_none()
        && cells[6].is_none()
        && cells[7] == Some(HotbarItem::Stick)
        && cells[8].is_none();
    let right_axe: bool = cells[1].is_some()
        && cells[1] == cells[2]
        && cells[1] == cells[5]
        && cells[0].is_none()
        && cells[3].is_none()
        && cells[4] == Some(HotbarItem::Stick)
        && cells[6].is_none()
        && cells[7] == Some(HotbarItem::Stick)
        && cells[8].is_none();
    let axe_head: Option<HotbarItem> = if left_axe {
        cells[0]
    } else if right_axe {
        cells[1]
    } else {
        None
    };
    if let Some(mat) = axe_head {
        return match mat {
            HotbarItem::Block(BlockId::OakPlanks) => Some((HotbarItem::WoodAxe, 1)),
            HotbarItem::Block(BlockId::Cobblestone) => Some((HotbarItem::StoneAxe, 1)),
            HotbarItem::IronIngot => Some((HotbarItem::IronAxe, 1)),
            HotbarItem::GoldIngot => Some((HotbarItem::GoldAxe, 1)),
            HotbarItem::Diamond => Some((HotbarItem::DiamondAxe, 1)),
            HotbarItem::ZaniteGem => Some((HotbarItem::ZaniteAxe, 1)),
            HotbarItem::GravititeIngot => Some((HotbarItem::GravititeAxe, 1)),
            _ => None,
        };
    }
    None
}
