pub(crate) const PLAYER_HALF_W: f32 = 0.30;
pub(crate) const PLAYER_HEIGHT: f32 = 1.80;
pub(crate) const PLAYER_EYE_STAND: f32 = 1.62;
pub(crate) const PLAYER_EYE_SNEAK: f32 = 1.32;

pub(crate) const WATER_TICK_INTERVAL: f32 = 0.14;
pub(crate) const LAVA_TICK_INTERVAL: f32 = 0.30;
pub(crate) const MAX_FLUID_CELLS_PER_TICK: usize = 128;

pub(crate) const FLUID_CARDINAL_OFFSETS: [[i32; 3]; 7] = [
    [0, 0, 0],
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];

pub(crate) const FLUID_HORIZ_OFFSETS: [[i32; 2]; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];
