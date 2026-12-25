/// Active sandbox game mode.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum GameMode {
    /// Unlimited blocks and free flight.
    Creative = 0,
    /// Full survival gathering, crafting, hunger, and combat.
    #[default]
    Survival = 1,
    /// High-stakes single-life survival mode with permanent death lock.
    Hardcore = 2,
    /// Free no-clip camera flight with no block editing or mob aggro.
    Spectator = 3,
}
