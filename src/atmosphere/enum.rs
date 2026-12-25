/// Active atmospheric weather state.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum WeatherKind {
    /// Crisp clear sky with drifting clouds.
    #[default]
    Clear = 0,
    /// Overcast steady rainfall (or snowfall in cold biomes).
    Rain = 1,
    /// Dramatic dark storm clouds with lightning flashes and thunder.
    Thunder = 2,
}

/// Selectable color-science and tone-mapping shader preset.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum ShaderPreset {
    /// Balanced cinematic AgX tone mapping with natural Rayleigh sky and warm-cool contrast.
    #[default]
    NaturalAgx = 0,
    /// Rich photographic ACES filmic tone mapping with crisp golden-hour highlights.
    FilmicAces = 1,
    /// Crisp high-clarity daylight calibration with gentle atmospheric haze.
    CrispDaylight = 2,
}
