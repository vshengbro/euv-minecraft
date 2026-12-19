use super::*;

/// CoreAudio AudioQueue output callback signature.
#[cfg(target_os = "macos")]
pub(crate) type AudioQueueOutputCallback =
    extern "C" fn(in_user_data: *mut c_void, in_aq: *mut c_void, in_buffer: *mut AudioQueueBuffer);
