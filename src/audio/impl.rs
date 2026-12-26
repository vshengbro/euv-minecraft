use super::*;

/// Inherent implementation of [`MixerState`].
impl MixerState {
    /// Creates an unmuted mixer state with empty voice pool.
    ///
    /// # Returns
    /// - `Self` - Newly initialized mixer state.
    pub(crate) fn create() -> Self {
        Self {
            voices: Vec::with_capacity(32),
            muted: false,
            seed: MIXER_INIT_SEED,
        }
    }

    /// Advances the internal LFSR and returns a pseudo-random sample in `[-1.0, 1.0]`.
    ///
    /// # Returns
    /// - `f32` - Pseudo-random noise value.
    pub(crate) fn next_rand(&mut self) -> f32 {
        let mut x: u32 = self.get_seed();
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.set_seed(x);
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// Triggers a procedural sound event by pushing one or more voices into the mixer.
    ///
    /// # Arguments
    /// - `SoundEvent` - Gameplay sound event to synthesize.
    pub(crate) fn trigger(&mut self, event: SoundEvent) {
        if self.get_muted() {
            return;
        }
        if self.get_voices().len() > MIXER_VOICE_LIMIT {
            let _: Voice = self.get_mut_voices().remove(0);
        }
        let jitter: f32 = 1.0 + self.next_rand() * 0.08;
        let rseed: u32 = self.get_seed().wrapping_add(MIXER_SEED_STEP);
        match event {
            SoundEvent::Break(mat) => match mat {
                SoundMaterial::Grass | SoundMaterial::Sand => {
                    self.get_mut_voices().push(Voice::new(
                        VoiceKind::NoiseCrunch {
                            lp: 0.0,
                            cutoff: 0.24,
                        },
                        0.0,
                        0.0,
                        0.14,
                        180.0 * jitter,
                        0.34,
                        rseed,
                    ));
                }
                SoundMaterial::Wood => {
                    self.get_mut_voices().push(Voice::new(
                        VoiceKind::WoodKnock,
                        0.0,
                        0.0,
                        0.13,
                        195.0 * jitter,
                        0.42,
                        rseed,
                    ));
                }
                SoundMaterial::Glass => {
                    for &mult in &GLASS_HARMONICS {
                        self.get_mut_voices().push(Voice::new(
                            VoiceKind::GlassChime,
                            0.0,
                            0.0,
                            0.22,
                            1320.0 * mult * jitter,
                            0.16,
                            rseed,
                        ));
                    }
                }
                SoundMaterial::Amethyst => {
                    for &mult in &AMETHYST_HARMONICS {
                        self.get_mut_voices().push(Voice::new(
                            VoiceKind::AmethystShimmer,
                            0.0,
                            0.0,
                            0.42,
                            880.0 * mult * jitter,
                            0.15,
                            rseed,
                        ));
                    }
                }
                SoundMaterial::Stone | SoundMaterial::Metal => {
                    let base_freq: f32 = if mat == SoundMaterial::Metal {
                        420.0
                    } else {
                        150.0
                    };
                    self.get_mut_voices().push(Voice::new(
                        VoiceKind::StoneCrack,
                        0.0,
                        0.0,
                        0.15,
                        base_freq * jitter,
                        0.38,
                        rseed,
                    ));
                }
                SoundMaterial::Water => {
                    self.get_mut_voices().push(Voice::new(
                        VoiceKind::SplashNoise { lp: 0.0 },
                        0.0,
                        0.0,
                        0.24,
                        260.0 * jitter,
                        0.30,
                        rseed,
                    ));
                }
            },
            SoundEvent::Place(mat) => {
                let (kind, freq): (VoiceKind, f32) = match mat {
                    SoundMaterial::Wood => (VoiceKind::WoodKnock, 240.0 * jitter),
                    SoundMaterial::Glass => (VoiceKind::GlassChime, 1180.0 * jitter),
                    SoundMaterial::Amethyst => (VoiceKind::AmethystShimmer, 988.0 * jitter),
                    SoundMaterial::Grass | SoundMaterial::Sand => (
                        VoiceKind::NoiseCrunch {
                            lp: 0.0,
                            cutoff: 0.18,
                        },
                        140.0 * jitter,
                    ),
                    _ => (VoiceKind::StoneCrack, 210.0 * jitter),
                };
                self.get_mut_voices()
                    .push(Voice::new(kind, 0.0, 0.0, 0.11, freq, 0.32, rseed));
            }
            SoundEvent::Step(mat) => {
                let (kind, freq, gain): (VoiceKind, f32, f32) = match mat {
                    SoundMaterial::Wood => (VoiceKind::WoodKnock, 160.0 * jitter, 0.16),
                    SoundMaterial::Water => {
                        (VoiceKind::SplashNoise { lp: 0.0 }, 220.0 * jitter, 0.14)
                    }
                    SoundMaterial::Stone | SoundMaterial::Metal => {
                        (VoiceKind::StoneCrack, 240.0 * jitter, 0.14)
                    }
                    SoundMaterial::Amethyst => (VoiceKind::AmethystShimmer, 1120.0 * jitter, 0.09),
                    _ => (
                        VoiceKind::NoiseCrunch {
                            lp: 0.0,
                            cutoff: 0.15,
                        },
                        120.0 * jitter,
                        0.15,
                    ),
                };
                self.get_mut_voices()
                    .push(Voice::new(kind, 0.0, 0.0, 0.075, freq, gain, rseed));
            }
            SoundEvent::Splash => {
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::SplashNoise { lp: 0.0 },
                    0.0,
                    0.0,
                    0.32,
                    200.0 * jitter,
                    0.36,
                    rseed,
                ));
            }
            SoundEvent::HotbarClick => {
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::ClickPop,
                    0.0,
                    0.0,
                    0.04,
                    620.0 * jitter,
                    0.13,
                    rseed,
                ));
            }
            SoundEvent::WindCharge => {
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::WindWhoosh { lp: 0.0 },
                    0.0,
                    0.0,
                    0.34,
                    320.0 * jitter,
                    0.45,
                    rseed,
                ));
            }
            SoundEvent::Explosion => {
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::ExplosionBoom { lp: 0.0 },
                    0.0,
                    0.0,
                    0.72,
                    62.0,
                    0.68,
                    rseed,
                ));
            }
            SoundEvent::Hurt => {
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::StoneCrack,
                    0.0,
                    0.0,
                    0.16,
                    110.0 * jitter,
                    0.44,
                    rseed,
                ));
            }
            SoundEvent::AmbientNote => {
                let idx: usize = (rseed as usize) % PENTATONIC_NOTES.len();
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::PianoTone,
                    0.0,
                    0.0,
                    2.8,
                    PENTATONIC_NOTES[idx],
                    0.085,
                    rseed,
                ));
            }
            SoundEvent::PortalWhoosh => {
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::WindWhoosh { lp: 0.0 },
                    0.0,
                    0.0,
                    0.62,
                    210.0 * jitter,
                    0.46,
                    rseed,
                ));
                for &mult in &AMETHYST_HARMONICS {
                    self.get_mut_voices().push(Voice::new(
                        VoiceKind::AmethystShimmer,
                        0.0,
                        0.0,
                        0.55,
                        520.0 * mult * jitter,
                        0.14,
                        rseed,
                    ));
                }
            }
            SoundEvent::BossRoar => {
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::ExplosionBoom { lp: 0.0 },
                    0.0,
                    0.0,
                    0.95,
                    54.0,
                    0.72,
                    rseed,
                ));
            }
            SoundEvent::EnchantChime | SoundEvent::LevelUp => {
                for &mult in &AMETHYST_HARMONICS {
                    self.get_mut_voices().push(Voice::new(
                        VoiceKind::AmethystShimmer,
                        0.0,
                        0.0,
                        0.48,
                        780.0 * mult * jitter,
                        0.18,
                        rseed,
                    ));
                }
            }
            SoundEvent::AnvilClang => {
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::GlassChime,
                    0.0,
                    0.0,
                    0.34,
                    440.0 * jitter,
                    0.42,
                    rseed,
                ));
            }
        }
    }

    /// Mixes all active voices into a mono 16-bit PCM sample slice.
    ///
    /// # Arguments
    /// - `&mut [i16]` - Destination PCM sample slice.
    /// - `f32` - Output sample rate in hertz.
    pub(crate) fn mix_into(&mut self, out: &mut [i16], sample_rate: f32) {
        let dt: f32 = 1.0 / sample_rate;
        for sample in out.iter_mut() {
            let mut acc: f32 = 0.0;
            let mut i: usize = 0;
            while i < self.get_voices().len() {
                let mut v: Voice = self.get_voices()[i];
                v.set_age(v.get_age() + dt);
                if v.get_age() >= v.get_duration() {
                    let _: Voice = self.get_mut_voices().swap_remove(i);
                    continue;
                }
                let t: f32 = v.get_age() / v.get_duration();
                let env: f32 = (1.0 - t).powi(2);
                let mut r: u32 = v.get_rng();
                r ^= r << 13;
                r ^= r >> 17;
                r ^= r << 5;
                v.set_rng(r);
                let noise: f32 = (r as f32 / u32::MAX as f32) * 2.0 - 1.0;
                let mut kind: VoiceKind = v.get_kind();
                let s: f32 = match &mut kind {
                    VoiceKind::NoiseCrunch { lp, cutoff } => {
                        *lp += *cutoff * (noise - *lp);
                        v.set_phase(v.get_phase() + v.get_freq() * dt * TAU);
                        (*lp * 0.78 + v.get_phase().sin() * 0.22) * env
                    }
                    VoiceKind::WoodKnock => {
                        let f: f32 = v.get_freq() * (1.0 - t * 0.25);
                        v.set_phase(v.get_phase() + f * dt * TAU);
                        let body: f32 = v.get_phase().sin() + (v.get_phase() * 2.4).sin() * 0.35;
                        (body * 0.75 + noise * 0.25 * (1.0 - t).powi(4)) * env
                    }
                    VoiceKind::StoneCrack => {
                        let f: f32 = v.get_freq() * (1.0 - t * 0.45);
                        v.set_phase(v.get_phase() + f * dt * TAU);
                        (v.get_phase().sin() * 0.45 + noise * 0.55) * env
                    }
                    VoiceKind::GlassChime => {
                        v.set_phase(v.get_phase() + v.get_freq() * dt * TAU);
                        (v.get_phase().sin() * 0.7 + noise * 0.3 * (1.0 - t).powi(3)) * env
                    }
                    VoiceKind::AmethystShimmer => {
                        v.set_phase(v.get_phase() + v.get_freq() * dt * TAU);
                        let attack: f32 = (t * 14.0).min(1.0);
                        (v.get_phase().sin() + (v.get_phase() * 2.01).sin() * 0.3) * attack * env
                    }
                    VoiceKind::SplashNoise { lp } => {
                        *lp += 0.14 * (noise - *lp);
                        let bubble: f32 = (v.get_age() * v.get_freq() * TAU).sin() * 0.2;
                        (*lp * 0.85 + bubble) * env
                    }
                    VoiceKind::WindWhoosh { lp } => {
                        let sweep: f32 = 0.06 + (1.0 - t) * 0.28;
                        *lp += sweep * (noise - *lp);
                        v.set_phase(v.get_phase() + (v.get_freq() * (1.3 - t * 0.8)) * dt * TAU);
                        (*lp * 0.75 + v.get_phase().sin() * 0.35) * (t * 10.0).min(1.0) * env
                    }
                    VoiceKind::ExplosionBoom { lp } => {
                        *lp += 0.09 * (noise - *lp);
                        v.set_phase(v.get_phase() + (v.get_freq() * (1.0 - t * 0.6)) * dt * TAU);
                        (*lp * 0.75 + v.get_phase().sin() * 0.55) * (1.0 - t).powf(1.4)
                    }
                    VoiceKind::PianoTone => {
                        v.set_phase(v.get_phase() + v.get_freq() * dt * TAU);
                        let attack: f32 = (v.get_age() / 0.035).min(1.0);
                        let decay: f32 = (-v.get_age() * 1.45).exp();
                        let tone: f32 = v.get_phase().sin() * 0.72
                            + (v.get_phase() * 2.0).sin() * 0.20
                            + (v.get_phase() * 3.0).sin() * 0.08;
                        tone * attack * decay
                    }
                    VoiceKind::ClickPop => {
                        v.set_phase(v.get_phase() + v.get_freq() * dt * TAU);
                        v.get_phase().sin() * env
                    }
                };
                v.set_kind(kind);
                self.get_mut_voices()[i] = v;
                acc += s * v.get_gain();
                i += 1;
            }
            let clamped: f32 = acc.clamp(-0.95, 0.95);
            *sample = (clamped * 32767.0) as i16;
        }
    }
}

/// Inherent implementation of [`AudioEngine`].
impl AudioEngine {
    /// Starts the real-time audio engine or initializes a silent headless instance.
    ///
    /// # Arguments
    /// - `bool` - Whether to skip OS audio device initialization in headless mode.
    ///
    /// # Returns
    /// - `Self` - Running audio engine instance.
    pub(crate) fn create(headless: bool) -> Self {
        let mixer: Arc<Mutex<MixerState>> = Arc::new(Mutex::new(MixerState::create()));
        #[cfg(target_os = "macos")]
        let queue: Option<MacAudioQueue> = if headless {
            None
        } else {
            MacAudioQueue::start(Arc::clone(&mixer))
        };
        #[cfg(not(target_os = "macos"))]
        let _: bool = headless;
        Self {
            mixer,
            #[cfg(target_os = "macos")]
            queue,
        }
    }

    /// Triggers a procedural sound effect immediately without blocking.
    ///
    /// # Arguments
    /// - `SoundEvent` - Gameplay sound event to play.
    pub(crate) fn play(&self, event: SoundEvent) {
        if let Ok(mut guard) = self.get_mixer().lock() {
            guard.trigger(event);
            #[cfg(not(target_os = "macos"))]
            {
                let mut scratch: [i16; 1] = [0];
                guard.mix_into(&mut scratch, 44_100.0);
            }
        }
    }

    /// Toggles global mute and returns the updated muted state.
    ///
    /// # Returns
    /// - `bool` - `true` when audio is muted after toggling.
    pub(crate) fn toggle_mute(&self) -> bool {
        if let Ok(mut guard) = self.get_mixer().lock() {
            let next_muted: bool = !guard.get_muted();
            guard.set_muted(next_muted);
            if next_muted {
                guard.get_mut_voices().clear();
            }
            next_muted
        } else {
            false
        }
    }
}

/// Inherent implementation of [`SpatialAudio`].
impl SpatialAudio {
    /// Creates a spatial audio controller wrapping `AudioEngine`.
    ///
    /// # Arguments
    /// - `bool` - Whether to disable audio hardware output in headless mode.
    ///
    /// # Returns
    /// - `Self` - Spatial audio controller.
    pub(crate) fn create(headless: bool) -> Self {
        Self {
            inner: AudioEngine::create(headless),
        }
    }

    /// Plays a non-positional sound effect immediately.
    ///
    /// # Arguments
    /// - `SoundEvent` - Sound event to play.
    pub(crate) fn play(&self, event: SoundEvent) {
        self.get_inner().play(event);
    }

    /// Plays a sound event only when its 3D source lies within `max_dist` of the listener.
    ///
    /// # Arguments
    /// - `SoundEvent` - Sound event to trigger.
    /// - `[f32; 3]` - World-space source position.
    /// - `[f32; 3]` - World-space listener position.
    /// - `f32` - Maximum audible distance in blocks.
    pub(crate) fn play_at(
        &self,
        event: SoundEvent,
        source: [f32; 3],
        listener: [f32; 3],
        max_dist: f32,
    ) {
        let d2: f32 = (source[0] - listener[0]).powi(2)
            + (source[1] - listener[1]).powi(2)
            + (source[2] - listener[2]).powi(2);
        if d2 <= max_dist * max_dist {
            self.get_inner().play(event);
        }
    }

    /// Toggles global audio mute state.
    ///
    /// # Returns
    /// - `bool` - Updated mute flag.
    pub(crate) fn toggle_mute(&self) -> bool {
        self.get_inner().toggle_mute()
    }
}

#[cfg(target_os = "macos")]
/// Implements [`Drop`] for [`MacAudioQueue`].
impl Drop for MacAudioQueue {
    /// Stops and disposes the CoreAudio queue and frees its callback state.
    fn drop(&mut self) {
        unsafe {
            let _: i32 = AudioQueueStop(self.get_queue(), 1);
            let _: i32 = AudioQueueDispose(self.get_queue(), 1);
            if !self.get_user_data().is_null() {
                drop(Box::from_raw(self.get_user_data()));
            }
        }
    }
}

#[cfg(target_os = "macos")]
/// Inherent implementation of [`MacAudioQueue`].
impl MacAudioQueue {
    /// Allocates and starts a macOS CoreAudio linear PCM output queue.
    ///
    /// # Arguments
    /// - `Arc<Mutex<MixerState>>` - Shared mixer handle read by the audio thread.
    ///
    /// # Returns
    /// - `Option<Self>` - Active CoreAudio queue handle on success.
    pub(crate) fn start(mixer: Arc<Mutex<MixerState>>) -> Option<Self> {
        let format: AudioStreamBasicDescription = AudioStreamBasicDescription {
            m_sample_rate: SAMPLE_RATE,
            m_format_id: LPCM_FORMAT_ID,
            m_format_flags: LPCM_FORMAT_FLAGS,
            m_bytes_per_packet: 2,
            m_frames_per_packet: 1,
            m_bytes_per_frame: 2,
            m_channels_per_frame: 1,
            m_bits_per_channel: 16,
            m_reserved: 0,
        };
        let user_data: *mut Arc<Mutex<MixerState>> = Box::into_raw(Box::new(mixer));
        let mut queue: *mut c_void = null_mut();
        let status: i32 = unsafe {
            AudioQueueNewOutput(
                &format,
                audio_queue_callback,
                user_data as *mut c_void,
                null_mut(),
                null_mut(),
                0,
                &mut queue,
            )
        };
        if status != 0 || queue.is_null() {
            unsafe {
                drop(Box::from_raw(user_data));
            }
            return None;
        }
        let byte_size: u32 = BUFFER_FRAMES * 2;
        for _ in 0..NUM_BUFFERS {
            let mut buf: *mut AudioQueueBuffer = null_mut();
            let alloc_st: i32 = unsafe { AudioQueueAllocateBuffer(queue, byte_size, &mut buf) };
            if alloc_st == 0 && !buf.is_null() {
                audio_queue_callback(user_data as *mut c_void, queue, buf);
            }
        }
        let start_st: i32 = unsafe { AudioQueueStart(queue, null()) };
        if start_st != 0 {
            unsafe {
                let _: i32 = AudioQueueDispose(queue, 1);
                drop(Box::from_raw(user_data));
            }
            return None;
        }
        Some(Self { queue, user_data })
    }
}
