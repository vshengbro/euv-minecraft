use super::*;

/// Inherent implementation of [`WeatherKind`].
impl WeatherKind {
    /// Returns whether precipitation (rain or snow) is currently active.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `Rain` or `Thunder`.
    pub const fn is_precipitating(self) -> bool {
        matches!(self, Self::Rain | Self::Thunder)
    }

    /// Returns whether lightning and thunder storm lighting is active.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only for `Thunder`.
    pub const fn is_thunder(self) -> bool {
        matches!(self, Self::Thunder)
    }

    /// Cycles weather through `Clear -> Rain -> Thunder -> Clear`.
    ///
    /// # Returns
    ///
    /// - `Self` - Next weather preset.
    pub const fn next(self) -> Self {
        match self {
            Self::Clear => Self::Rain,
            Self::Rain => Self::Thunder,
            Self::Thunder => Self::Clear,
        }
    }

    /// Returns the localized Chinese label for this weather condition.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized weather caption.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Clear => WEATHER_CLEAR_ZH,
            Self::Rain => WEATHER_RAIN_ZH,
            Self::Thunder => WEATHER_THUNDER_ZH,
        }
    }

    /// Encodes weather state into a compact `u8` tag for persistence.
    ///
    /// # Returns
    ///
    /// - `u8` - Numeric weather tag.
    pub const fn encode_u8(self) -> u8 {
        self as u8
    }

    /// Decodes a persisted `u8` tag into a [`WeatherKind`].
    ///
    /// # Arguments
    ///
    /// - `u8` - Stored weather tag.
    ///
    /// # Returns
    ///
    /// - `Self` - Decoded weather condition.
    pub const fn decode_u8(raw: u8) -> Self {
        match raw {
            1 => Self::Rain,
            2 => Self::Thunder,
            _ => Self::Clear,
        }
    }
}

/// Inherent implementation of [`ShaderPreset`].
impl ShaderPreset {
    /// Returns whether this preset enables AgX tone mapping (`false` selects ACES filmic).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `NaturalAgx`.
    pub const fn uses_agx(self) -> bool {
        matches!(self, Self::NaturalAgx)
    }

    /// Cycles through shader quality and color grading presets.
    ///
    /// # Returns
    ///
    /// - `Self` - Next shader preset.
    pub const fn next(self) -> Self {
        match self {
            Self::NaturalAgx => Self::FilmicAces,
            Self::FilmicAces => Self::CrispDaylight,
            Self::CrispDaylight => Self::NaturalAgx,
        }
    }

    /// Returns the localized Chinese label for this shader preset.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized shader preset caption.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::NaturalAgx => SHADER_NATURAL_AGX_ZH,
            Self::FilmicAces => SHADER_FILMIC_ACES_ZH,
            Self::CrispDaylight => SHADER_CRISP_DAY_ZH,
        }
    }

    /// Encodes this shader preset into a compact `u8` tag for persistence.
    ///
    /// # Returns
    ///
    /// - `u8` - Numeric preset tag.
    pub const fn encode_u8(self) -> u8 {
        self as u8
    }

    /// Decodes a persisted `u8` tag into a [`ShaderPreset`].
    ///
    /// # Arguments
    ///
    /// - `u8` - Stored preset tag.
    ///
    /// # Returns
    ///
    /// - `Self` - Decoded shader preset.
    pub const fn decode_u8(raw: u8) -> Self {
        match raw {
            1 => Self::FilmicAces,
            2 => Self::CrispDaylight,
            _ => Self::NaturalAgx,
        }
    }
}

/// Inherent implementation of [`AtmosphereParams`].
impl AtmosphereParams {
    /// Computes natural sky, sun/moon light, fog, exposure, and SH9 IBL using the default shader preset.
    ///
    /// # Arguments
    ///
    /// - `f32` - Normalized time of day in `[0.0, 1.0]`.
    /// - `bool` - Whether precipitation weather is active.
    /// - `bool` - Whether the camera eye is submerged underwater.
    ///
    /// # Returns
    ///
    /// - `Self` - Computed atmospheric lighting parameters.
    pub fn compute(time_of_day: f32, raining: bool, underwater: bool) -> Self {
        let weather: WeatherKind = if raining {
            WeatherKind::Rain
        } else {
            WeatherKind::Clear
        };
        compute_atmosphere_for_preset(
            time_of_day,
            weather,
            underwater,
            ShaderPreset::NaturalAgx,
            0.0,
        )
    }

    /// Computes physically calibrated atmosphere parameters for a specific weather, shader preset, and lightning pulse.
    ///
    /// # Arguments
    ///
    /// - `f32` - Normalized time of day in `[0.0, 1.0]`.
    /// - `WeatherKind` - Active weather condition.
    /// - `bool` - Whether the camera eye is submerged underwater.
    /// - `ShaderPreset` - Active tone-mapping and color-science preset.
    /// - `f32` - Transient thunderstorm lightning flash intensity in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Computed atmospheric lighting parameters.
    pub fn compute_with_preset(
        time_of_day: f32,
        weather: WeatherKind,
        underwater: bool,
        preset: ShaderPreset,
        lightning_flash: f32,
    ) -> Self {
        compute_atmosphere_for_preset(time_of_day, weather, underwater, preset, lightning_flash)
    }

    /// Computes dimension-calibrated atmosphere parameters for Overworld, Nether, Heaven, or The End.
    ///
    /// # Arguments
    ///
    /// - `DimensionId` - Active dimension realm.
    /// - `f32` - Normalized time of day in `[0.0, 1.0]`.
    /// - `WeatherKind` - Active weather condition.
    /// - `bool` - Whether the camera eye is submerged underwater.
    /// - `ShaderPreset` - Active tone-mapping and color-science preset.
    /// - `f32` - Transient thunderstorm lightning flash intensity in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Computed atmospheric lighting parameters.
    pub fn compute_for_dimension(
        dim: DimensionId,
        time_of_day: f32,
        weather: WeatherKind,
        underwater: bool,
        preset: ShaderPreset,
        lightning_flash: f32,
    ) -> Self {
        compute_atmosphere_for_dimension_underwater(
            dim,
            time_of_day,
            weather,
            underwater,
            preset,
            lightning_flash,
        )
    }
}
