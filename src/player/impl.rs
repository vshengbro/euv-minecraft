use super::*;

/// Inherent implementation of [`GameMode`].
impl GameMode {
    /// Returns the localized Chinese display name for the game mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Mode label in Simplified Chinese.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Creative => MODE_CREATIVE_ZH,
            Self::Survival => MODE_SURVIVAL_ZH,
        }
    }
}
