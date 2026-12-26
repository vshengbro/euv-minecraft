use super::*;

/// Top-level UI screen state for title, world selection, creation, gameplay, pause, and settings panels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UiScreen {
    MainMenu,
    WorldSelect,
    CreateWorld,
    Playing,
    PauseMenu,
    Settings,
    Controls,
}

/// Active in-world container or crafting station modal screen.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ContainerScreen {
    #[default]
    None,
    Inventory2x2,
    CraftingTable3x3,
    Furnace([i32; 3]),
    Chest([i32; 3]),
    BrewingStand([i32; 3]),
    EnchantingTable([i32; 3]),
    Anvil([i32; 3]),
    SmithingTable([i32; 3]),
    Stonecutter([i32; 3]),
    VillagerTrade,
}

/// Mobile touch HUD activation mode configurable in the settings panel.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TouchControlMode {
    Auto,
    Enabled,
    Disabled,
}

/// Pointer phase for multi-touch contact tracking across web and mobile surfaces.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TouchPointerPhase {
    Down,
    Move,
    Up,
    Cancel,
    CancelAll,
}

/// Active pointer capture zone used by the mobile virtual joystick and action pad.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TouchZone {
    #[default]
    None,
    Stick,
    Look,
    Jump,
    Sneak,
    Attack,
    Use,
}

/// Interactive button action emitted by title, world select, create world, pause, settings, or controls menus.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuAction {
    OpenWorldSelect,
    OpenCreateWorld,
    SelectWorldRow(usize),
    PlaySelectedWorld,
    RenameSelectedWorld,
    DeleteSelectedWorld,
    CreateWorldCycleMode,
    CreateWorldCycleGen,
    CreateWorldRandomSeed,
    CreateWorldConfirm,
    StartSurvival,
    StartCreative,
    ResumeGame,
    SaveWorldNow,
    ToggleGameMode,
    SwitchDimension(DimensionId),
    OpenSettings,
    OpenControls,
    BackFromSubmenu,
    ReturnToMainMenu,
    RadiusDown,
    RadiusUp,
    FovDown,
    FovUp,
    CycleShaderPreset,
    SensDown,
    SensUp,
    ToggleMute,
    ToggleWeather,
    CycleTime,
    ToggleMinimap,
    CycleTouchMode,
    QuitGame,
}

/// Action triggered by clicking inside the inventory, crafting table, furnace, chest, or workstation screen.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InventoryAction {
    Equip(HotbarItem),
    Craft(usize),
    SlotLeft(ContainerSlotRef),
    SlotRight(ContainerSlotRef),
    SlotShift(ContainerSlotRef),
    SelectCategory(Option<RecipeCategory>),
    ApplyEnchantOffer(usize),
    SelectStonecutter(usize),
    ExecuteVillagerTrade(usize),
    ToggleSidePanel,
    Close,
}

/// Parsed Minecraft slash command result.
#[derive(Clone, Debug, PartialEq)]
pub enum SlashCommand {
    GamemodeCreative,
    GamemodeSurvival,
    GamemodeHardcore,
    GamemodeSpectator,
    TimeSet(f32),
    WeatherClear,
    WeatherRain,
    WeatherThunder,
    Teleport(f32, f32, f32),
    TeleportDimension(DimensionId),
    ToggleFly,
    ShowSeed,
    SetRadius(i32),
    Give(HotbarItem, u8),
    Heal,
    SetSpawn,
    Summon(MobKind),
    SaveWorld,
    ClearInventory,
    KillSelf,
    Message(String),
}
