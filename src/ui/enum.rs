use super::*;

/// Top-level UI screen state for the open-world title, gameplay, pause, and settings panels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UiScreen {
    MainMenu,
    Playing,
    PauseMenu,
    Settings,
    Controls,
}

/// Mobile touch HUD activation mode configurable in the settings panel.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TouchControlMode {
    Auto,
    Enabled,
    Disabled,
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

/// Interactive button action emitted by the title, pause, settings, or controls menu.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuAction {
    StartSurvival,
    StartCreative,
    ResumeGame,
    ToggleGameMode,
    OpenSettings,
    OpenControls,
    BackFromSubmenu,
    ReturnToMainMenu,
    RadiusDown,
    RadiusUp,
    SensDown,
    SensUp,
    ToggleMute,
    ToggleWeather,
    CycleTime,
    CycleTouchMode,
    QuitGame,
}

/// Action triggered by clicking inside the inventory or crafting strip.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InventoryAction {
    Equip(HotbarItem),
    Craft(usize),
    Close,
}

/// Parsed Minecraft slash command result.
#[derive(Clone, Debug, PartialEq)]
pub enum SlashCommand {
    GamemodeCreative,
    GamemodeSurvival,
    TimeSet(f32),
    WeatherClear,
    WeatherRain,
    Teleport(f32, f32, f32),
    ToggleFly,
    ShowSeed,
    SetRadius(i32),
    Give(HotbarItem, u8),
    Heal,
    SetSpawn,
    Summon(MobKind),
    ClearInventory,
    KillSelf,
    Message(String),
}
