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
        BlockId::Grass | BlockId::OakLeaves | BlockId::TallGrass => [86, 146, 56],
        BlockId::BirchLeaves => [116, 168, 66],
        BlockId::SpruceLeaves => [52, 98, 64],
        BlockId::Dirt => [124, 88, 56],
        BlockId::Sand | BlockId::Sandstone => [216, 198, 148],
        BlockId::Gravel => [126, 122, 118],
        BlockId::Clay => [156, 164, 174],
        BlockId::Snow => [238, 244, 252],
        BlockId::BirchLog | BlockId::BirchPlanks => [214, 198, 158],
        BlockId::SpruceLog | BlockId::SprucePlanks => [102, 72, 46],
        BlockId::OakLog | BlockId::OakPlanks | BlockId::CraftingTable | BlockId::Chest => {
            [156, 116, 68]
        }
        BlockId::CherryLeaves | BlockId::CherryPlanks => [238, 156, 188],
        BlockId::CopperBlock => [198, 114, 78],
        BlockId::Amethyst => [174, 108, 236],
        BlockId::Brick | BlockId::Tnt | BlockId::Bed | BlockId::Poppy => [186, 68, 54],
        BlockId::Dandelion => [242, 212, 56],
        BlockId::Water | BlockId::Ice => [112, 186, 244],
        BlockId::GoldOre | BlockId::Glowstone | BlockId::Lantern | BlockId::Torch => [246, 206, 84],
        BlockId::DiamondOre => [72, 224, 232],
        BlockId::CoalOre => [54, 54, 60],
        BlockId::IronOre => [184, 148, 118],
        BlockId::RedstoneOre => [214, 48, 42],
        BlockId::LapisOre => [48, 92, 204],
        BlockId::LitFurnace | BlockId::Lava => [248, 138, 42],
        _ => [136, 140, 148],
    }
}
