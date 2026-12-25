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
            Self::Hardcore => MODE_HARDCORE_ZH,
            Self::Spectator => MODE_SPECTATOR_ZH,
        }
    }

    /// Returns whether survival vitals, combat, and resource consumption apply.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for Survival and Hardcore modes.
    pub const fn is_survival_like(self) -> bool {
        matches!(self, Self::Survival | Self::Hardcore)
    }

    /// Returns whether death permanently locks the world into spectator view.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only for Hardcore mode.
    pub const fn is_hardcore(self) -> bool {
        matches!(self, Self::Hardcore)
    }

    /// Returns whether the player is in no-clip spectator observation mode.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only for Spectator mode.
    pub const fn is_spectator(self) -> bool {
        matches!(self, Self::Spectator)
    }

    /// Returns whether unrestricted flight is permitted.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for Creative and Spectator modes.
    pub const fn can_fly_free(self) -> bool {
        matches!(self, Self::Creative | Self::Spectator)
    }

    /// Returns whether the player is allowed to break or place blocks.
    ///
    /// # Returns
    ///
    /// - `bool` - `false` only in Spectator mode.
    pub const fn can_edit_blocks(self) -> bool {
        !matches!(self, Self::Spectator)
    }

    /// Cycles through the four Minecraft game modes.
    ///
    /// # Returns
    ///
    /// - `Self` - Next game mode in sequence.
    pub const fn next(self) -> Self {
        match self {
            Self::Survival => Self::Creative,
            Self::Creative => Self::Hardcore,
            Self::Hardcore => Self::Spectator,
            Self::Spectator => Self::Survival,
        }
    }

    /// Encodes the game mode as a stable `u8` tag for persistence.
    ///
    /// # Returns
    ///
    /// - `u8` - Numeric mode tag.
    pub const fn encode_u8(self) -> u8 {
        self as u8
    }

    /// Decodes a persisted `u8` tag into a [`GameMode`].
    ///
    /// # Arguments
    ///
    /// - `u8` - Stored mode tag.
    ///
    /// # Returns
    ///
    /// - `Self` - Decoded game mode, defaulting to `Survival`.
    pub const fn decode_u8(raw: u8) -> Self {
        match raw {
            0 => Self::Creative,
            1 => Self::Survival,
            2 => Self::Hardcore,
            3 => Self::Spectator,
            _ => Self::Survival,
        }
    }
}
