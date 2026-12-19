use super::*;

/// Inherent implementation of [`AtmosphereParams`].
impl AtmosphereParams {
    /// Computes photorealistic sky, sun/moon light, fog, exposure, and SH9 IBL for the given time of day.
    ///
    /// # Arguments
    /// - `f32` - Normalized time of day in `[0.0, 1.0]`.
    /// - `bool` - Whether rain weather is active.
    /// - `bool` - Whether the camera eye is submerged underwater.
    ///
    /// # Returns
    /// - `Self` - Computed atmospheric lighting parameters.
    pub fn compute(time_of_day: f32, raining: bool, underwater: bool) -> Self {
        compute_atmosphere(time_of_day, raining, underwater)
    }
}
