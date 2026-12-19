use super::*;

/// Seamless per-material texture resolution (`512x512` per block face).
pub const PBR_TEX_SIZE: usize = 512;
/// Total number of dedicated PBR block materials.
pub const MATERIAL_COUNT: usize = 29;

/// Ordered list of all 29 dedicated PBR materials.
pub(crate) const ALL_MATERIALS: [MaterialId; MATERIAL_COUNT] = [
    MaterialId::GrassTop,
    MaterialId::GrassSide,
    MaterialId::Dirt,
    MaterialId::Sand,
    MaterialId::Snow,
    MaterialId::Bedrock,
    MaterialId::Stone,
    MaterialId::Cobblestone,
    MaterialId::Deepslate,
    MaterialId::GoldOre,
    MaterialId::DiamondOre,
    MaterialId::Obsidian,
    MaterialId::Amethyst,
    MaterialId::OakBark,
    MaterialId::OakPlanks,
    MaterialId::OakLeaves,
    MaterialId::CherryBark,
    MaterialId::CherryPlanks,
    MaterialId::CherryLeaves,
    MaterialId::Brick,
    MaterialId::TuffBricks,
    MaterialId::Copper,
    MaterialId::Lantern,
    MaterialId::Glowstone,
    MaterialId::Lava,
    MaterialId::Water,
    MaterialId::Glass,
    MaterialId::Ice,
    MaterialId::Tnt,
];
