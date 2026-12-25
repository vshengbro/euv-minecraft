use super::*;

/// Inherent implementation of [`RecipeCategory`].
impl RecipeCategory {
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
            Self::CraftOutput | Self::FurnaceOutput => false,
            Self::Armor(idx) => {
                if let Some(slot) = stack.get_item().armor_slot() {
                    armor_slot_index(slot) == idx
                } else {
                    false
                }
            }
            Self::FurnaceFuel => stack.get_item().fuel_seconds() > 0.0,
            Self::Inventory(idx) => idx < INVENTORY_SLOTS,
            Self::CraftGrid(idx) => idx < CRAFT_GRID_SLOTS,
            Self::ChestSlot(idx) => idx < CHEST_SLOTS,
            Self::Offhand | Self::FurnaceInput => true,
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
        }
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

    /// Returns whether this stack can merge with `other` inside a single inventory slot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Candidate stack to test compatibility against.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when both stacks share item identity, durability, and support stacking (`max_stack > 1`).
    pub fn can_stack_with(&self, other: &Self) -> bool {
        self.get_item() == other.get_item()
            && self.get_item().max_stack() > 1
            && self.get_durability() == other.get_durability()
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

    /// Inserts `stack` preserving its durability, merging compatible stacks first, then empty hotbar and backpack slots.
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

    /// Computes the incoming damage multiplier granted by equipped armor (`0.20..=1.0`, up to `80%` reduction at 20 points).
    ///
    /// # Returns
    ///
    /// - `f32` - Damage multiplier applied to incoming attacks.
    pub fn armor_damage_multiplier(&self) -> f32 {
        let reduction: f32 =
            (self.total_armor_points() * ARMOR_POINT_REDUCTION).min(MAX_ARMOR_REDUCTION);
        (1.0 - reduction).clamp(MIN_ARMOR_DAMAGE_MULT, 1.0)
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
                self.set_cursor(Some(ItemStack::new_with_durability(
                    out_stack.get_item(),
                    take,
                    out_stack.get_durability(),
                )));
                if rem == 0 {
                    f.set_output(None);
                } else {
                    f.set_output(Some(ItemStack::new_with_durability(
                        out_stack.get_item(),
                        rem,
                        out_stack.get_durability(),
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
                self.set_cursor(Some(ItemStack::new_with_durability(
                    s.get_item(),
                    take,
                    s.get_durability(),
                )));
                let next_slot: Option<ItemStack> = if rem == 0 {
                    None
                } else {
                    Some(ItemStack::new_with_durability(
                        s.get_item(),
                        rem,
                        s.get_durability(),
                    ))
                };
                self.write_slot(slot, next_slot, chest, furnace);
            }
            (None, Some(mut c)) => {
                if !slot.can_accept(c) {
                    return;
                }
                let one: ItemStack =
                    ItemStack::new_with_durability(c.get_item(), 1, c.get_durability());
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
                    Some(ItemStack::new_with_durability(
                        stack.get_item(),
                        left,
                        stack.get_durability(),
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
                    let is_smeltable: bool = item.smelt_output().is_some();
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
            ContainerSlotRef::CraftOutput => {}
        }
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
        (self.get_smelt_progress() / FURNACE_SMELT_SECS).clamp(0.0, 1.0)
    }

    /// Resolves the output item when `input` is smeltable and `output` has capacity to accept it.
    ///
    /// # Returns
    ///
    /// - `Option<HotbarItem>` - Produced output item if smelting can progress.
    fn smeltable_output(&self) -> Option<HotbarItem> {
        let inp: ItemStack = self.try_get_input()?;
        if inp.get_count() == 0 {
            return None;
        }
        let out_item: HotbarItem = inp.get_item().smelt_output()?;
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
                let smelt_needed: f32 = (FURNACE_SMELT_SECS - self.get_smelt_progress()).max(0.0);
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
                if next_smelt + FURNACE_EPSILON >= FURNACE_SMELT_SECS {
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

    /// Returns a mutable reference to the furnace at `pos`, inserting an unlit furnace if absent.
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

    /// Removes any chest or furnace stored at `pos` and returns all contained item stacks to drop into the world.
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
}
