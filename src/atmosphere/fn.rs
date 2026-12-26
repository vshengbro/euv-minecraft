use super::*;

/// Computes physically grounded natural sky, golden-hour sunset, serene moonlight, fog, exposure, and L2 SH9 IBL.
///
/// # Arguments
///
/// - `f32` - Normalized time of day in `[0.0, 1.0]`.
/// - `bool` - Whether rain weather is active.
/// - `bool` - Whether the camera eye is submerged underwater.
///
/// # Returns
///
/// - `AtmosphereParams` - Computed atmospheric lighting and SH9 IBL parameters.
pub(crate) fn compute_atmosphere(
    time_of_day: f32,
    raining: bool,
    underwater: bool,
) -> AtmosphereParams {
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

/// Computes calibrated Rayleigh/Mie sky radiance, directional light, distance haze, and L2 SH9 irradiance.
///
/// # Arguments
///
/// - `f32` - Normalized time of day in `[0.0, 1.0]`.
/// - `WeatherKind` - Active weather condition (`Clear`, `Rain`, or `Thunder`).
/// - `bool` - Whether the camera eye is submerged underwater.
/// - `ShaderPreset` - Active color-grading and tone-mapping preset.
/// - `f32` - Instantaneous thunderstorm lightning flash pulse in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `AtmosphereParams` - Calibrated atmospheric parameters for `GpuPbrScenePass`.
pub(crate) fn compute_atmosphere_for_preset(
    time_of_day: f32,
    weather: WeatherKind,
    underwater: bool,
    preset: ShaderPreset,
    lightning_flash: f32,
) -> AtmosphereParams {
    let sun_angle: f32 = time_of_day * TAU;
    let raw_sun: [f32; 3] = [sun_angle.cos() * 0.72, sun_angle.sin(), 0.42];
    let len: f32 =
        (raw_sun[0] * raw_sun[0] + raw_sun[1] * raw_sun[1] + raw_sun[2] * raw_sun[2]).sqrt();
    let true_sun: [f32; 3] = [raw_sun[0] / len, raw_sun[1] / len, raw_sun[2] / len];
    let moon_dir: [f32; 3] = [-true_sun[0], -true_sun[1], -true_sun[2]];
    let sun_elev: f32 = true_sun[1];
    let day_factor: f32 = ((sun_elev + 0.12) * 2.65).clamp(0.0, 1.0);
    let night_factor: f32 = 1.0 - day_factor;
    let golden_raw: f32 = (-((sun_elev - 0.05) / 0.16).powi(2)).exp();
    let sunset: f32 = (golden_raw * ((sun_elev + 0.22) * 3.2).clamp(0.0, 1.0)).clamp(0.0, 1.0);
    let blue_hour: f32 = (-((sun_elev + 0.09) / 0.12).powi(2)).exp().clamp(0.0, 1.0);
    let flash: f32 = lightning_flash.clamp(0.0, 1.0);
    let (weather_sun_mul, weather_sky_mul, weather_desat): (f32, f32, f32) = match weather {
        WeatherKind::Clear => (1.0, 1.0, 0.0),
        WeatherKind::Rain => (0.56, 0.72, 0.48),
        WeatherKind::Thunder => (0.34 + flash * 0.85, 0.48 + flash * 0.52, 0.68),
    };
    let light_dir: [f32; 3] = if sun_elev >= -0.02 {
        true_sun
    } else {
        moon_dir
    };
    let noon_sun: [f32; 3] = match preset {
        ShaderPreset::NaturalAgx => [3.15, 2.94, 2.58],
        ShaderPreset::FilmicAces => [2.92, 2.74, 2.40],
        ShaderPreset::CrispDaylight => [3.28, 3.16, 2.92],
    };
    let golden_sun: [f32; 3] = [3.42, 1.96, 0.90];
    let day_sun_col: [f32; 3] = [
        (noon_sun[0] * (1.0 - sunset * 0.72) + golden_sun[0] * (sunset * 0.72)) * weather_sun_mul,
        (noon_sun[1] * (1.0 - sunset * 0.72) + golden_sun[1] * (sunset * 0.72)) * weather_sun_mul,
        (noon_sun[2] * (1.0 - sunset * 0.72) + golden_sun[2] * (sunset * 0.72)) * weather_sun_mul,
    ];
    let night_moon_col: [f32; 3] = [
        (0.50 + blue_hour * 0.18 + flash * 0.90) * weather_sky_mul,
        (0.60 + blue_hour * 0.16 + flash * 0.94) * weather_sky_mul,
        (0.86 + blue_hour * 0.14 + flash * 1.05) * weather_sky_mul,
    ];
    let sun_color: [f32; 3] = [
        night_moon_col[0] * night_factor + day_sun_col[0] * day_factor,
        night_moon_col[1] * night_factor + day_sun_col[1] * day_factor,
        night_moon_col[2] * night_factor + day_sun_col[2] * day_factor,
    ];
    let raw_zenith: [f32; 3] = [
        (0.024 + day_factor * 0.145 + sunset * 0.140 + blue_hour * 0.032 + flash * 0.18)
            * weather_sky_mul,
        (0.048 + day_factor * 0.405 + sunset * 0.088 + blue_hour * 0.068 + flash * 0.22)
            * weather_sky_mul,
        (0.135 + day_factor * 0.755 + sunset * 0.055 + blue_hour * 0.155 + flash * 0.28)
            * weather_sky_mul,
    ];
    let raw_horizon: [f32; 3] = [
        (0.062 + day_factor * 0.610 + sunset * 0.560 + blue_hour * 0.145 + flash * 0.24)
            * weather_sky_mul,
        (0.090 + day_factor * 0.745 + sunset * 0.265 + blue_hour * 0.115 + flash * 0.28)
            * weather_sky_mul,
        (0.195 + day_factor * 0.785 - sunset * 0.085 + blue_hour * 0.170 + flash * 0.34)
            * weather_sky_mul,
    ];
    let mut sky_zenith: [f32; 3] = desaturate_rgb(raw_zenith, weather_desat);
    let mut sky_horizon: [f32; 3] = desaturate_rgb(raw_horizon, weather_desat * 0.85);
    let ambient_base: f32 = match preset {
        ShaderPreset::NaturalAgx => 0.43 + day_factor * 0.10 + blue_hour * 0.02,
        ShaderPreset::FilmicAces => 0.40 + day_factor * 0.08 + blue_hour * 0.02,
        ShaderPreset::CrispDaylight => 0.45 + day_factor * 0.12 + blue_hour * 0.02,
    };
    let ambient_strength: f32 = if underwater {
        0.38
    } else {
        (ambient_base
            * if weather.is_precipitating() {
                0.94
            } else {
                1.0
            })
        .max(0.34)
    };
    let mut fog_density: f32 = match weather {
        WeatherKind::Clear => match preset {
            ShaderPreset::CrispDaylight => 0.0008,
            _ => 0.00105,
        },
        WeatherKind::Rain => 0.0036,
        WeatherKind::Thunder => 0.0050,
    };
    let preset_exp: f32 = match preset {
        ShaderPreset::NaturalAgx => 1.18,
        ShaderPreset::FilmicAces => 1.05,
        ShaderPreset::CrispDaylight => 1.15,
    };
    let exposure: f32 = if underwater {
        0.92
    } else {
        (preset_exp + sunset * 0.06 + night_factor * 0.14 + flash * 0.16)
            * if weather.is_precipitating() {
                1.04
            } else {
                1.0
            }
    };
    if underwater {
        sky_zenith = [0.025, 0.175, 0.310];
        sky_horizon = [0.065, 0.310, 0.455];
        fog_density = 0.032;
    }
    let ground_bounce: [f32; 3] = [
        (0.18 + day_factor * 0.24 + sunset * 0.10) * weather_sky_mul,
        (0.20 + day_factor * 0.25 + sunset * 0.06) * weather_sky_mul,
        (0.19 + day_factor * 0.18 + blue_hour * 0.04) * weather_sky_mul,
    ];
    let l0: [f32; 4] = [
        sky_zenith[0] * 0.28
            + sky_horizon[0] * 0.42
            + ground_bounce[0] * 0.30
            + sun_color[0] * 0.04,
        sky_zenith[1] * 0.28
            + sky_horizon[1] * 0.42
            + ground_bounce[1] * 0.30
            + sun_color[1] * 0.04,
        sky_zenith[2] * 0.28
            + sky_horizon[2] * 0.42
            + ground_bounce[2] * 0.30
            + sun_color[2] * 0.04,
        0.0,
    ];
    let l1_y: [f32; 4] = [
        (sky_zenith[0] - ground_bounce[0]) * 0.48,
        (sky_zenith[1] - ground_bounce[1]) * 0.48,
        (sky_zenith[2] - ground_bounce[2]) * 0.48,
        0.0,
    ];
    let l1_x: [f32; 4] = [
        light_dir[0] * sun_color[0] * 0.15,
        light_dir[0] * sun_color[1] * 0.15,
        light_dir[0] * sun_color[2] * 0.15,
        0.0,
    ];
    let l1_z: [f32; 4] = [
        light_dir[2] * sun_color[0] * 0.15,
        light_dir[2] * sun_color[1] * 0.15,
        light_dir[2] * sun_color[2] * 0.15,
        0.0,
    ];
    let l2_z2: [f32; 4] = [
        (sky_zenith[0] - sky_horizon[0]) * 0.10,
        (sky_zenith[1] - sky_horizon[1]) * 0.10,
        (sky_zenith[2] - sky_horizon[2]) * 0.10,
        0.0,
    ];
    let ibl_sh: [[f32; 4]; 9] = [
        l0, l1_y, l1_z, l1_x, [0.0; 4], [0.0; 4], l2_z2, [0.0; 4], [0.0; 4],
    ];
    AtmosphereParams {
        sun_dir: light_dir,
        sun_color,
        ambient_strength,
        sky_zenith,
        sky_horizon,
        fog_density,
        exposure,
        use_agx: preset.uses_agx(),
        ibl_sh,
    }
}

/// Computes dimension-specific sky, lighting, fog, exposure, and L2 SH9 IBL across all four realms.
///
/// # Arguments
///
/// - `DimensionId` - Active sandbox dimension (`Overworld`, `Nether`, `Heaven`, or `End`).
/// - `f32` - Normalized time of day in `[0.0, 1.0]`.
/// - `WeatherKind` - Active Overworld weather condition.
/// - `ShaderPreset` - Active color-grading and tone-mapping preset.
/// - `f32` - Instantaneous thunderstorm lightning flash pulse in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `AtmosphereParams` - Calibrated atmospheric parameters for the active dimension.
pub(crate) fn compute_atmosphere_for_dimension(
    dim: DimensionId,
    time_of_day: f32,
    weather: WeatherKind,
    preset: ShaderPreset,
    lightning_flash: f32,
) -> AtmosphereParams {
    match dim {
        DimensionId::Overworld => {
            compute_atmosphere_for_preset(time_of_day, weather, false, preset, lightning_flash)
        }
        DimensionId::Nether => {
            let sky_zenith: [f32; 3] = [0.22, 0.03, 0.02];
            let sky_horizon: [f32; 3] = [0.54, 0.12, 0.04];
            let raw_dir: [f32; 3] = [0.38, 0.72, 0.58];
            let dir_len: f32 =
                (raw_dir[0] * raw_dir[0] + raw_dir[1] * raw_dir[1] + raw_dir[2] * raw_dir[2])
                    .sqrt();
            let sun_dir: [f32; 3] = [
                raw_dir[0] / dir_len,
                raw_dir[1] / dir_len,
                raw_dir[2] / dir_len,
            ];
            let preset_mul: f32 = match preset {
                ShaderPreset::NaturalAgx => 1.0,
                ShaderPreset::FilmicAces => 0.94,
                ShaderPreset::CrispDaylight => 1.06,
            };
            let sun_color: [f32; 3] = [1.68 * preset_mul, 0.68 * preset_mul, 0.30 * preset_mul];
            let exposure: f32 = match preset {
                ShaderPreset::NaturalAgx => 1.16,
                ShaderPreset::FilmicAces => 1.06,
                ShaderPreset::CrispDaylight => 1.14,
            };
            let ground_bounce: [f32; 3] = [0.76, 0.24, 0.07];
            let ibl_sh: [[f32; 4]; 9] =
                build_dimension_ibl_sh(sky_zenith, sky_horizon, ground_bounce, sun_dir, sun_color);
            AtmosphereParams {
                sun_dir,
                sun_color,
                ambient_strength: 0.36,
                sky_zenith,
                sky_horizon,
                fog_density: 0.0042,
                exposure,
                use_agx: preset.uses_agx(),
                ibl_sh,
            }
        }
        DimensionId::Heaven => {
            let sky_zenith: [f32; 3] = [0.14, 0.48, 0.98];
            let sky_horizon: [f32; 3] = [0.78, 0.92, 1.00];
            let sun_angle: f32 = time_of_day * TAU;
            let raw_dir: [f32; 3] = [sun_angle.cos() * 0.42, 0.76 + sun_angle.sin() * 0.14, 0.36];
            let dir_len: f32 =
                (raw_dir[0] * raw_dir[0] + raw_dir[1] * raw_dir[1] + raw_dir[2] * raw_dir[2])
                    .sqrt();
            let sun_dir: [f32; 3] = [
                raw_dir[0] / dir_len,
                raw_dir[1] / dir_len,
                raw_dir[2] / dir_len,
            ];
            let sun_gain: f32 = match preset {
                ShaderPreset::NaturalAgx => 2.85,
                ShaderPreset::FilmicAces => 2.68,
                ShaderPreset::CrispDaylight => 2.96,
            };
            let sun_color: [f32; 3] = [1.0 * sun_gain, 0.94 * sun_gain, 0.78 * sun_gain];
            let exposure: f32 = match preset {
                ShaderPreset::NaturalAgx => 1.20,
                ShaderPreset::FilmicAces => 1.08,
                ShaderPreset::CrispDaylight => 1.18,
            };
            let ground_bounce: [f32; 3] = [0.68, 0.78, 0.88];
            let ibl_sh: [[f32; 4]; 9] =
                build_dimension_ibl_sh(sky_zenith, sky_horizon, ground_bounce, sun_dir, sun_color);
            AtmosphereParams {
                sun_dir,
                sun_color,
                ambient_strength: 0.54,
                sky_zenith,
                sky_horizon,
                fog_density: 0.0012,
                exposure,
                use_agx: preset.uses_agx(),
                ibl_sh,
            }
        }
        DimensionId::End => {
            let sky_zenith: [f32; 3] = [0.04, 0.02, 0.11];
            let sky_horizon: [f32; 3] = [0.20, 0.08, 0.32];
            let raw_dir: [f32; 3] = [-0.48, 0.68, -0.55];
            let dir_len: f32 =
                (raw_dir[0] * raw_dir[0] + raw_dir[1] * raw_dir[1] + raw_dir[2] * raw_dir[2])
                    .sqrt();
            let sun_dir: [f32; 3] = [
                raw_dir[0] / dir_len,
                raw_dir[1] / dir_len,
                raw_dir[2] / dir_len,
            ];
            let preset_mul: f32 = match preset {
                ShaderPreset::NaturalAgx => 1.0,
                ShaderPreset::FilmicAces => 0.94,
                ShaderPreset::CrispDaylight => 1.08,
            };
            let sun_color: [f32; 3] = [1.42 * preset_mul, 0.96 * preset_mul, 1.85 * preset_mul];
            let exposure: f32 = match preset {
                ShaderPreset::NaturalAgx => 1.18,
                ShaderPreset::FilmicAces => 1.08,
                ShaderPreset::CrispDaylight => 1.15,
            };
            let ground_bounce: [f32; 3] = [0.22, 0.19, 0.26];
            let ibl_sh: [[f32; 4]; 9] =
                build_dimension_ibl_sh(sky_zenith, sky_horizon, ground_bounce, sun_dir, sun_color);
            AtmosphereParams {
                sun_dir,
                sun_color,
                ambient_strength: 0.28,
                sky_zenith,
                sky_horizon,
                fog_density: 0.0016,
                exposure,
                use_agx: preset.uses_agx(),
                ibl_sh,
            }
        }
    }
}

/// Computes dimension-specific atmosphere parameters with optional Overworld underwater attenuation.
///
/// # Arguments
///
/// - `DimensionId` - Active sandbox dimension (`Overworld`, `Nether`, `Heaven`, or `End`).
/// - `f32` - Normalized time of day in `[0.0, 1.0]`.
/// - `WeatherKind` - Active Overworld weather condition.
/// - `bool` - Whether the camera eye is submerged underwater.
/// - `ShaderPreset` - Active color-grading and tone-mapping preset.
/// - `f32` - Instantaneous thunderstorm lightning flash pulse in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `AtmosphereParams` - Calibrated atmospheric parameters for `GpuPbrScenePass`.
pub(crate) fn compute_atmosphere_for_dimension_underwater(
    dim: DimensionId,
    time_of_day: f32,
    weather: WeatherKind,
    underwater: bool,
    preset: ShaderPreset,
    lightning_flash: f32,
) -> AtmosphereParams {
    if underwater && dim == DimensionId::Overworld {
        compute_atmosphere_for_preset(time_of_day, weather, true, preset, lightning_flash)
    } else {
        compute_atmosphere_for_dimension(dim, time_of_day, weather, preset, lightning_flash)
    }
}

/// Constructs nine-band L2 spherical harmonic irradiance coefficients from dimension sky, bounce, and key light.
///
/// # Arguments
///
/// - `[f32; 3]` - Zenith sky color.
/// - `[f32; 3]` - Horizon haze color.
/// - `[f32; 3]` - Ground or lava/cloud bounce radiance.
/// - `[f32; 3]` - Unit directional light vector.
/// - `[f32; 3]` - Directional light HDR radiance.
///
/// # Returns
///
/// - `[[f32; 4]; 9]` - L2 spherical harmonic irradiance table.
fn build_dimension_ibl_sh(
    sky_zenith: [f32; 3],
    sky_horizon: [f32; 3],
    ground_bounce: [f32; 3],
    light_dir: [f32; 3],
    sun_color: [f32; 3],
) -> [[f32; 4]; 9] {
    let l0: [f32; 4] = [
        sky_zenith[0] * 0.28
            + sky_horizon[0] * 0.42
            + ground_bounce[0] * 0.30
            + sun_color[0] * 0.04,
        sky_zenith[1] * 0.28
            + sky_horizon[1] * 0.42
            + ground_bounce[1] * 0.30
            + sun_color[1] * 0.04,
        sky_zenith[2] * 0.28
            + sky_horizon[2] * 0.42
            + ground_bounce[2] * 0.30
            + sun_color[2] * 0.04,
        0.0,
    ];
    let l1_y: [f32; 4] = [
        (sky_zenith[0] - ground_bounce[0]) * 0.48,
        (sky_zenith[1] - ground_bounce[1]) * 0.48,
        (sky_zenith[2] - ground_bounce[2]) * 0.48,
        0.0,
    ];
    let l1_x: [f32; 4] = [
        light_dir[0] * sun_color[0] * 0.15,
        light_dir[0] * sun_color[1] * 0.15,
        light_dir[0] * sun_color[2] * 0.15,
        0.0,
    ];
    let l1_z: [f32; 4] = [
        light_dir[2] * sun_color[0] * 0.15,
        light_dir[2] * sun_color[1] * 0.15,
        light_dir[2] * sun_color[2] * 0.15,
        0.0,
    ];
    let l2_z2: [f32; 4] = [
        (sky_zenith[0] - sky_horizon[0]) * 0.10,
        (sky_zenith[1] - sky_horizon[1]) * 0.10,
        (sky_zenith[2] - sky_horizon[2]) * 0.10,
        0.0,
    ];
    [
        l0, l1_y, l1_z, l1_x, [0.0; 4], [0.0; 4], l2_z2, [0.0; 4], [0.0; 4],
    ]
}

/// Blends an RGB triplet toward its Rec.709 luminance by `amount` for natural overcast skies.
///
/// # Arguments
///
/// - `[f32; 3]` - Linear RGB color.
/// - `f32` - Desaturation factor in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `[f32; 3]` - Desaturated linear RGB color.
fn desaturate_rgb(rgb: [f32; 3], amount: f32) -> [f32; 3] {
    let t: f32 = amount.clamp(0.0, 1.0);
    let luma: f32 = rgb[0] * 0.2126 + rgb[1] * 0.7152 + rgb[2] * 0.0722;
    [
        (rgb[0] * (1.0 - t) + luma * t).max(0.0),
        (rgb[1] * (1.0 - t) + luma * t).max(0.0),
        (rgb[2] * (1.0 - t) + luma * t).max(0.0),
    ]
}

/// Collects up to 32 nearest dynamic point lights around the camera eye for PBR shading and water reflections.
///
/// # Arguments
///
/// - `&InfiniteWorld` - Active infinite world reference.
/// - `[f32; 3]` - Camera eye world position.
/// - `f32` - Continuous animation clock in seconds.
///
/// # Returns
///
/// - `Vec<GpuPackedLocalLight>` - Nearest active local lights sorted by distance.
pub(crate) fn collect_dynamic_lights(
    world: &InfiniteWorld,
    eye: [f32; 3],
    anim_time: f32,
) -> Vec<GpuPackedLocalLight> {
    let mut candidates: Vec<LightCandidate> = Vec::new();
    for ([bx, by, bz], block) in world.collect_nearby_emissives(eye, LOCAL_LIGHT_SEARCH_RADIUS) {
        let cx: f32 = bx as f32 + 0.5;
        let cy: f32 = by as f32 + 0.5;
        let cz: f32 = bz as f32 + 0.5;
        let d2: f32 = (cx - eye[0]).powi(2) + (cy - eye[1]).powi(2) + (cz - eye[2]).powi(2);
        let phase: f32 = (bx * 7 + bz * 13 + by * 3) as f32;
        let flicker: f32 = 1.0
            + (anim_time * 5.2 + phase).sin() * 0.045
            + (anim_time * 11.7 + phase * 1.7).cos() * 0.025;
        let (col, range, intensity): ([f32; 3], f32, f32) = match block {
            BlockId::Lantern => ([1.0, 0.76, 0.36], 24.0, 18.5 * flicker),
            BlockId::Torch => ([1.0, 0.72, 0.30], 20.0, 14.5 * flicker),
            BlockId::SoulTorch => ([0.20, 0.88, 0.98], 20.0, 14.5 * flicker),
            BlockId::Campfire => ([1.0, 0.64, 0.24], 22.0, 16.5 * flicker),
            BlockId::LitFurnace | BlockId::BlastFurnace | BlockId::Smoker => {
                ([1.0, 0.58, 0.20], 17.0, 11.5 * flicker)
            }
            BlockId::Glowstone => ([1.0, 0.90, 0.58], 24.0, 16.0),
            BlockId::Sunstone => ([1.0, 0.88, 0.44], 28.0, 22.0),
            BlockId::Beacon => ([0.62, 0.96, 1.0], 30.0, 24.0),
            BlockId::EndRod => ([0.96, 0.92, 1.0], 20.0, 14.0),
            BlockId::EndCrystal => ([0.96, 0.44, 1.0], 24.0, 18.0 * flicker),
            BlockId::Lava => ([1.0, 0.36, 0.08], 16.0, 9.0 * flicker),
            BlockId::MagmaBlock => ([1.0, 0.38, 0.08], 12.0, 6.8 * flicker),
            BlockId::NetherPortal => ([0.78, 0.26, 1.0], 18.0, 12.5 * flicker),
            BlockId::HeavenPortal => ([0.40, 0.90, 1.0], 20.0, 14.0 * flicker),
            BlockId::EndPortal => ([0.34, 0.20, 0.74], 18.0, 11.0),
            BlockId::EndPortalFrameLit => ([0.24, 0.92, 0.62], 12.0, 7.5),
            BlockId::AmbrosiumOre => ([1.0, 0.82, 0.24], 10.0, 4.8),
            BlockId::ChorusFlower => ([0.78, 0.42, 0.96], 10.0, 4.2),
            BlockId::Amethyst => ([0.62, 0.30, 0.94], 10.0, 3.6),
            BlockId::RedstoneBlock => ([0.96, 0.18, 0.14], 10.0, 4.5),
            BlockId::RedstoneOre => ([0.92, 0.18, 0.16], 7.0, 2.2),
            BlockId::Sculk => ([0.08, 0.78, 0.86], 8.0, 3.0),
            BlockId::EnderChest | BlockId::EnchantingTable => ([0.28, 0.82, 0.76], 11.0, 4.8),
            _ => continue,
        };
        candidates.push((d2, [cx, cy, cz], col, range, intensity));
    }
    for tnt in world.get_primed_tnt() {
        let [bx, by, bz]: [i32; 3] = *tnt.get_pos();
        if world.is_tnt_flashing(bx, by, bz) {
            let cx: f32 = bx as f32 + 0.5;
            let cy: f32 = by as f32 + 0.5;
            let cz: f32 = bz as f32 + 0.5;
            let d2: f32 = (cx - eye[0]).powi(2) + (cy - eye[1]).powi(2) + (cz - eye[2]).powi(2);
            candidates.push((d2, [cx, cy, cz], [1.0, 0.95, 0.85], 14.0, 15.0));
        }
    }
    candidates.sort_by(|a: &LightCandidate, b: &LightCandidate| a.0.total_cmp(&b.0));
    candidates.truncate(MAX_DYNAMIC_LIGHTS);
    candidates
        .into_iter()
        .map(|(_, pos, col, range, intensity): LightCandidate| {
            GpuPackedLocalLight::new(
                [pos[0], pos[1], pos[2], range],
                [col[0], col[1], col[2], intensity],
                [0.0, -1.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 0.0],
            )
        })
        .collect()
}

/// Extracts six normalized Gribb-Hartmann frustum planes from a column-major view-projection matrix.
///
/// # Arguments
///
/// - `&[f32; 16]` - Column-major view-projection matrix.
///
/// # Returns
///
/// - `[[f32; 4]; 6]` - Normalized frustum planes (Left, Right, Bottom, Top, Near, Far).
pub(crate) fn extract_frustum_planes(vp: &[f32; 16]) -> [[f32; 4]; 6] {
    let r0: [f32; 4] = [vp[0], vp[4], vp[8], vp[12]];
    let r1: [f32; 4] = [vp[1], vp[5], vp[9], vp[13]];
    let r2: [f32; 4] = [vp[2], vp[6], vp[10], vp[14]];
    let r3: [f32; 4] = [vp[3], vp[7], vp[11], vp[15]];
    [
        normalize_plane4([r3[0] + r0[0], r3[1] + r0[1], r3[2] + r0[2], r3[3] + r0[3]]),
        normalize_plane4([r3[0] - r0[0], r3[1] - r0[1], r3[2] - r0[2], r3[3] - r0[3]]),
        normalize_plane4([r3[0] + r1[0], r3[1] + r1[1], r3[2] + r1[2], r3[3] + r1[3]]),
        normalize_plane4([r3[0] - r1[0], r3[1] - r1[1], r3[2] - r1[2], r3[3] - r1[3]]),
        normalize_plane4(r2),
        normalize_plane4([r3[0] - r2[0], r3[1] - r2[1], r3[2] - r2[2], r3[3] - r2[3]]),
    ]
}

/// Normalizes a frustum plane equation `ax + by + cz + d = 0`.
///
/// # Arguments
///
/// - `[f32; 4]` - Unnormalized plane coefficients.
///
/// # Returns
///
/// - `[f32; 4]` - Unit-normal plane coefficients.
fn normalize_plane4(p: [f32; 4]) -> [f32; 4] {
    let len: f32 = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
    if len > 1e-6 {
        [p[0] / len, p[1] / len, p[2] / len, p[3] / len]
    } else {
        p
    }
}

/// Tests whether an axis-aligned bounding box intersects or lies inside all six frustum planes.
///
/// # Arguments
///
/// - `[f32; 3]` - Box minimum corner `(min_x, min_y, min_z)`.
/// - `[f32; 3]` - Box maximum corner `(max_x, max_y, max_z)`.
/// - `&[[f32; 4]; 6]` - Six normalized frustum planes.
///
/// # Returns
///
/// - `bool` - `true` if the AABB is potentially visible.
pub(crate) fn aabb_in_frustum(min: [f32; 3], max: [f32; 3], planes: &[[f32; 4]; 6]) -> bool {
    for p in planes {
        let px: f32 = if p[0] >= 0.0 { max[0] } else { min[0] };
        let py: f32 = if p[1] >= 0.0 { max[1] } else { min[1] };
        let pz: f32 = if p[2] >= 0.0 { max[2] } else { min[2] };
        if p[0] * px + p[1] * py + p[2] * pz + p[3] < -0.5 {
            return false;
        }
    }
    true
}

/// Tests whether a super-region of `span_chunks x span_chunks` chunks intersects the camera frustum.
///
/// # Arguments
///
/// - `ChunkCoord` - Origin chunk grid coordinate of the super-region.
/// - `i32` - Number of chunks per horizontal axis in the super-region.
/// - `&[[f32; 4]; 6]` - Six normalized frustum planes.
///
/// # Returns
///
/// - `bool` - `true` if the super-region is potentially visible.
pub(crate) fn region_in_frustum(
    coord: ChunkCoord,
    span_chunks: i32,
    planes: &[[f32; 4]; 6],
) -> bool {
    let (ox, oz): (i32, i32) = coord.world_origin();
    let span: f32 = (CHUNK_SIZE as i32 * span_chunks) as f32;
    aabb_in_frustum(
        [ox as f32, 0.0, oz as f32],
        [ox as f32 + span, CHUNK_HEIGHT as f32, oz as f32 + span],
        planes,
    )
}
