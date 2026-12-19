use super::*;

/// Computed camera eye position, forward direction, and active perspective.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct CameraRig {
    #[get(type(copy))]
    pub(crate) eye: [f32; 3],
    #[get(type(copy))]
    pub(crate) forward: [f32; 3],
    #[get(type(copy))]
    pub(crate) perspective: CameraPerspective,
}
