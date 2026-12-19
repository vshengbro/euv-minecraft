use super::*;

/// Maps a block type to its representative RGB particle color.
///
/// # Arguments
///
/// - `BlockId` - Block whose particle color is requested.
///
/// # Returns
///
/// - `[u8; 3]` - RGB color triplet.
pub(crate) fn block_particle_rgb(b: BlockId) -> [u8; 3] {
    match b {
        BlockId::Grass | BlockId::OakLeaves => [86, 154, 58],
        BlockId::Dirt => [124, 88, 56],
        BlockId::Sand => [220, 204, 152],
        BlockId::Snow => [238, 244, 252],
        BlockId::CherryLeaves | BlockId::CherryPlanks => [244, 158, 192],
        BlockId::CopperBlock => [198, 114, 78],
        BlockId::Amethyst => [174, 108, 236],
        BlockId::Brick | BlockId::Tnt => [186, 68, 54],
        BlockId::Water | BlockId::Ice => [112, 186, 244],
        BlockId::GoldOre | BlockId::Glowstone | BlockId::Lantern => [246, 206, 84],
        BlockId::DiamondOre => [72, 232, 240],
        _ => [136, 140, 148],
    }
}
