use super::*;

/// Active polyphonic synthesizer voice.
#[derive(Clone, Copy, CustomDebug, Data, New)]
pub(crate) struct Voice {
    /// Synthesizer voice algorithm and filter state.
    #[get(type(copy))]
    pub(crate) kind: VoiceKind,
    /// Current oscillator phase in radians.
    #[get(type(copy))]
    pub(crate) phase: f32,
    /// Elapsed voice lifetime in seconds.
    #[get(type(copy))]
    pub(crate) age: f32,
    /// Total voice duration in seconds.
    #[get(type(copy))]
    pub(crate) duration: f32,
    /// Fundamental frequency in hertz.
    #[get(type(copy))]
    pub(crate) freq: f32,
    /// Linear output amplitude gain.
    #[get(type(copy))]
    pub(crate) gain: f32,
    /// Per-voice LFSR noise state.
    #[get(type(copy))]
    pub(crate) rng: u32,
}

/// Thread-safe procedural audio mixer state.
#[derive(CustomDebug, Data)]
pub(crate) struct MixerState {
    /// Active polyphonic voices.
    pub(crate) voices: Vec<Voice>,
    /// Global mute state.
    #[get(type(copy))]
    pub(crate) muted: bool,
    /// Shared LFSR seed for voice pitch jitter.
    #[get(type(copy))]
    pub(crate) seed: u32,
}

/// Real-time procedural sound engine backed by macOS AudioToolbox.
#[derive(CustomDebug, Getter)]
pub(crate) struct AudioEngine {
    /// Shared thread-safe mixer state.
    pub(crate) mixer: Arc<Mutex<MixerState>>,
    /// Active macOS AudioQueue handle when not headless.
    #[cfg(target_os = "macos")]
    #[get(skip)]
    pub(crate) queue: Option<MacAudioQueue>,
}

/// Spatial audio wrapper providing distance-gated procedural SFX.
#[derive(CustomDebug, Getter)]
pub(crate) struct SpatialAudio {
    /// Underlying real-time procedural audio engine.
    pub(crate) inner: AudioEngine,
}

/// Owned macOS CoreAudio AudioQueue handle with RAII cleanup.
#[cfg(target_os = "macos")]
#[derive(CustomDebug, Data)]
pub(crate) struct MacAudioQueue {
    /// Opaque CoreAudio AudioQueue pointer.
    #[get(type(copy))]
    pub(crate) queue: *mut c_void,
    /// Heap-boxed shared mixer pointer owned by the callback.
    #[get(type(copy))]
    pub(crate) user_data: *mut Arc<Mutex<MixerState>>,
}

/// CoreAudio linear PCM stream format descriptor.
#[cfg(target_os = "macos")]
#[repr(C)]
pub(crate) struct AudioStreamBasicDescription {
    /// Sample rate in frames per second.
    pub(crate) m_sample_rate: f64,
    /// FourCC format identifier.
    pub(crate) m_format_id: u32,
    /// Linear PCM format flags.
    pub(crate) m_format_flags: u32,
    /// Bytes per packet.
    pub(crate) m_bytes_per_packet: u32,
    /// Frames per packet.
    pub(crate) m_frames_per_packet: u32,
    /// Bytes per frame.
    pub(crate) m_bytes_per_frame: u32,
    /// Audio channel count per frame.
    pub(crate) m_channels_per_frame: u32,
    /// Bits per channel.
    pub(crate) m_bits_per_channel: u32,
    /// Reserved alignment padding.
    pub(crate) m_reserved: u32,
}

/// CoreAudio AudioQueue output buffer layout.
#[cfg(target_os = "macos")]
#[repr(C)]
pub(crate) struct AudioQueueBuffer {
    /// Buffer byte capacity.
    pub(crate) m_audio_data_bytes_capacity: u32,
    /// Pointer to PCM sample memory.
    pub(crate) m_audio_data: *mut c_void,
    /// Populated byte size for playback.
    pub(crate) m_audio_data_byte_size: u32,
    /// Optional user context pointer.
    pub(crate) m_user_data: *mut c_void,
    /// Packet description capacity.
    pub(crate) m_packet_description_capacity: u32,
    /// Packet description array pointer.
    pub(crate) m_packet_descriptions: *mut c_void,
    /// Active packet description count.
    pub(crate) m_packet_description_count: u32,
}
