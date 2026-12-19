use super::*;

#[cfg(target_os = "macos")]
#[link(name = "AudioToolbox", kind = "framework")]
unsafe extern "C" {
    /// Body of the `AudioQueueNewOutput` free function.
    ///
    /// # Arguments
    ///
    /// - `*const AudioStreamBasicDescription` - A `*const AudioStreamBasicDescription` parameter.
    /// - `AudioQueueOutputCallback` - A `AudioQueueOutputCallback` parameter.
    /// - `*mut c_void` - A `*mut c_void` parameter.
    /// - `*mut c_void` - A `*mut c_void` parameter.
    /// - `*mut c_void` - A `*mut c_void` parameter.
    /// - `u32` - A 32-bit unsigned integer (`u32`).
    /// - `*mut *mut c_void` - A `*mut *mut c_void` parameter.
    ///
    /// # Returns
    ///
    /// - `i32` - A 32-bit signed integer.
    pub(crate) fn AudioQueueNewOutput(
        in_format: *const AudioStreamBasicDescription,
        in_callback_proc: AudioQueueOutputCallback,
        in_user_data: *mut c_void,
        in_callback_run_loop: *mut c_void,
        in_callback_run_loop_mode: *mut c_void,
        in_flags: u32,
        out_aq: *mut *mut c_void,
    ) -> i32;
    /// Body of the `AudioQueueAllocateBuffer` free function.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - A `*mut c_void` parameter.
    /// - `u32` - A 32-bit unsigned integer (`u32`).
    /// - `*mut *mut AudioQueueBuffer` - A `*mut *mut AudioQueueBuffer` parameter.
    ///
    /// # Returns
    ///
    /// - `i32` - A 32-bit signed integer.
    pub(crate) fn AudioQueueAllocateBuffer(
        in_aq: *mut c_void,
        in_buffer_byte_size: u32,
        out_buffer: *mut *mut AudioQueueBuffer,
    ) -> i32;
    /// Body of the `AudioQueueEnqueueBuffer` free function.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - A `*mut c_void` parameter.
    /// - `*mut AudioQueueBuffer` - A `*mut AudioQueueBuffer` parameter.
    /// - `u32` - A 32-bit unsigned integer (`u32`).
    /// - `*const c_void` - A `*const c_void` parameter.
    ///
    /// # Returns
    ///
    /// - `i32` - A 32-bit signed integer.
    pub(crate) fn AudioQueueEnqueueBuffer(
        in_aq: *mut c_void,
        in_buffer: *mut AudioQueueBuffer,
        in_num_packet_descs: u32,
        in_packet_descs: *const c_void,
    ) -> i32;
    /// Body of the `AudioQueueStart` free function.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - A `*mut c_void` parameter.
    /// - `*const c_void` - A `*const c_void` parameter.
    ///
    /// # Returns
    ///
    /// - `i32` - A 32-bit signed integer.
    pub(crate) fn AudioQueueStart(in_aq: *mut c_void, in_start_time: *const c_void) -> i32;
    /// Body of the `AudioQueueStop` free function.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - A `*mut c_void` parameter.
    /// - `u8` - A `u8` parameter.
    ///
    /// # Returns
    ///
    /// - `i32` - A 32-bit signed integer.
    pub(crate) fn AudioQueueStop(in_aq: *mut c_void, in_immediate: u8) -> i32;
    /// Body of the `AudioQueueDispose` free function.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - A `*mut c_void` parameter.
    /// - `u8` - A `u8` parameter.
    ///
    /// # Returns
    ///
    /// - `i32` - A 32-bit signed integer.
    pub(crate) fn AudioQueueDispose(in_aq: *mut c_void, in_immediate: u8) -> i32;
}

/// CoreAudio callback that mixes active voices into the next PCM output buffer.
///
/// # Arguments
/// - `*mut c_void` - Pointer to the boxed `Arc<Mutex<MixerState>>`.
/// - `*mut c_void` - Active CoreAudio AudioQueue handle.
/// - `*mut AudioQueueBuffer` - Output buffer to fill and re-enqueue.
#[cfg(target_os = "macos")]
pub(crate) extern "C" fn audio_queue_callback(
    in_user_data: *mut c_void,
    in_aq: *mut c_void,
    in_buffer: *mut AudioQueueBuffer,
) {
    if in_user_data.is_null() || in_buffer.is_null() {
        return;
    }
    unsafe {
        let mixer: &Arc<Mutex<MixerState>> = &*(in_user_data as *const Arc<Mutex<MixerState>>);
        let buf: &mut AudioQueueBuffer = &mut *in_buffer;
        let sample_count: usize = (buf.m_audio_data_bytes_capacity / 2) as usize;
        let samples: &mut [i16] = from_raw_parts_mut(buf.m_audio_data as *mut i16, sample_count);
        if let Ok(mut guard) = mixer.lock() {
            guard.mix_into(samples, SAMPLE_RATE as f32);
        } else {
            samples.fill(0);
        }
        buf.m_audio_data_byte_size = (sample_count * 2) as u32;
        let _: i32 = AudioQueueEnqueueBuffer(in_aq, in_buffer, 0, null());
    }
}
