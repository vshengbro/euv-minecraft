use super::*;

/// Returns whether `item` is any wooden plank block variant usable interchangeably in wood recipes.
///
/// # Arguments
///
/// - `HotbarItem` - Candidate item to test.
///
/// # Returns
///
/// - `bool` - `true` for oak, birch, spruce, or cherry planks.
pub(crate) const fn is_plank_item(item: HotbarItem) -> bool {
    matches!(
        item,
        HotbarItem::Block(
            BlockId::OakPlanks
                | BlockId::BirchPlanks
                | BlockId::SprucePlanks
                | BlockId::CherryPlanks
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

/// Inserts `stack` into `slots` by merging compatible stacks first, then filling empty slots.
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
            *slot = Some(ItemStack::new_with_durability(item, placed, durability));
            remaining -= placed;
        }
    }
    if remaining == 0 {
        None
    } else {
        Some(ItemStack::new_with_durability(item, remaining, durability))
    }
}

/// Evaluates shaped 3x3 tool patterns that share identical ingredient totals (pickaxe vs axe).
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
            HotbarItem::Diamond => Some((HotbarItem::DiamondPickaxe, 1)),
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
            HotbarItem::Diamond => Some((HotbarItem::DiamondAxe, 1)),
            _ => None,
        };
    }
    None
}
