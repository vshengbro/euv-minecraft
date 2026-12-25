use super::*;

/// Computed atmosphere, sun/moon directional light, fog, exposure, tone-mapping, and SH9 IBL parameters.
#[derive(Clone, Copy, CustomDebug, Getter)]
pub struct AtmosphereParams {
    /// Active directional light direction (sun during day, moon during night).
    #[get(type(copy))]
    pub(crate) sun_dir: [f32; 3],
    /// Linear HDR directional light color.
    #[get(type(copy))]
    pub(crate) sun_color: [f32; 3],
    /// Minimum ambient illumination floor.
    #[get(type(copy))]
    pub(crate) ambient_strength: f32,
    /// Linear HDR zenith sky color.
    #[get(type(copy))]
    pub(crate) sky_zenith: [f32; 3],
    /// Linear HDR horizon sky and fog color.
    #[get(type(copy))]
    pub(crate) sky_horizon: [f32; 3],
    /// Exponential distance fog density.
    #[get(type(copy))]
    pub(crate) fog_density: f32,
    /// Camera tone-mapping exposure multiplier.
    #[get(type(copy))]
    pub(crate) exposure: f32,
    /// Whether AgX tone mapping is enabled (`false` selects ACES filmic).
    #[get(type(copy))]
    pub(crate) use_agx: bool,
    /// Nine-band L2 spherical harmonic irradiance coefficients.
    #[get(type(copy))]
    pub(crate) ibl_sh: [[f32; 4]; 9],
}
