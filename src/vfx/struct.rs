use super::*;

#[derive(Clone, Copy, CustomDebug, Data, New)]
pub(crate) struct Particle {
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) vel: [f32; 3],
    #[get(type(copy))]
    pub(crate) color: [u8; 3],
    #[get(type(copy))]
    pub(crate) size: f32,
    #[get(type(copy))]
    pub(crate) age: f32,
    #[get(type(copy))]
    pub(crate) life: f32,
    #[get(type(copy))]
    pub(crate) gravity: f32,
}

/// Real-time 3D particle system for debris, explosions, wind rings, rain, and cherry petals.
#[derive(Clone, CustomDebug, Data)]
pub struct VfxSystem {
    pub(crate) particles: Vec<Particle>,
    #[get(type(copy))]
    pub(crate) rng_state: u32,
}
