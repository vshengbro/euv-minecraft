use super::*;

/// Discrete sound events triggered by gameplay actions.
#[derive(Clone, Copy, Debug)]
pub(crate) enum SoundEvent {
    /// Block destruction sound keyed by acoustic material.
    Break(SoundMaterial),
    /// Block placement sound keyed by acoustic material.
    Place(SoundMaterial),
    /// Footstep sound keyed by surface acoustic material.
    Step(SoundMaterial),
    /// Water entry or exit splash.
    Splash,
    /// Hotbar slot selection click.
    HotbarClick,
    /// Pneumatic Wind Charge launch whoosh.
    WindCharge,
    /// TNT detonation boom.
    Explosion,
    /// Player damage impact thud.
    Hurt,
    /// Gentle pentatonic ambient piano note.
    AmbientNote,
    /// Swirling dimensional portal activation or travel whoosh.
    PortalWhoosh,
    /// Resonant boss roar for Ender Dragon, Wither, Sun Spirit, or Warden.
    BossRoar,
    /// Sparkling crystalline arcane enchanting chime.
    EnchantChime,
    /// Metallic blacksmith anvil forge clang.
    AnvilClang,
    /// Ascending harmonic level-up or achievement fanfare.
    LevelUp,
}

/// Active synthesizer oscillator and filter family for a voice.
#[derive(Clone, Copy, Debug)]
pub(crate) enum VoiceKind {
    /// Filtered noise crunch for grass, dirt, and sand.
    NoiseCrunch { lp: f32, cutoff: f32 },
    /// Resonant timber knock.
    WoodKnock,
    /// Crisp stone and metallic crack.
    StoneCrack,
    /// High-frequency glass chime.
    GlassChime,
    /// Shimmering amethyst harmonic bell.
    AmethystShimmer,
    /// Bubbling water splash noise.
    SplashNoise { lp: f32 },
    /// Sweeping aerodynamic wind burst.
    WindWhoosh { lp: f32 },
    /// Deep low-passed explosion boom.
    ExplosionBoom { lp: f32 },
    /// Soft pentatonic piano tone.
    PianoTone,
    /// Short UI click pop.
    ClickPop,
}
