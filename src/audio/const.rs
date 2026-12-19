pub(crate) const MIXER_VOICE_LIMIT: usize = 28;
pub(crate) const MIXER_INIT_SEED: u32 = 0x1234_5678;
pub(crate) const MIXER_SEED_STEP: u32 = 0x9E37_79B9;
pub(crate) const PENTATONIC_NOTES: [f32; 7] =
    [261.63, 293.66, 329.63, 392.00, 440.00, 523.25, 659.25];
pub(crate) const GLASS_HARMONICS: [f32; 3] = [1.0, 1.48, 2.13];
pub(crate) const AMETHYST_HARMONICS: [f32; 3] = [1.0, 1.5, 2.0];
#[cfg(target_os = "macos")]
pub(crate) const SAMPLE_RATE: f64 = 44_100.0;
#[cfg(target_os = "macos")]
pub(crate) const BUFFER_FRAMES: u32 = 1024;
#[cfg(target_os = "macos")]
pub(crate) const NUM_BUFFERS: usize = 3;
#[cfg(target_os = "macos")]
pub(crate) const LPCM_FORMAT_ID: u32 = 0x6C70_636D;
#[cfg(target_os = "macos")]
pub(crate) const LPCM_FORMAT_FLAGS: u32 = 12;
