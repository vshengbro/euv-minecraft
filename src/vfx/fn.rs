use super::*;

/// Maps a block type to its representative RGB particle color across all four dimensions.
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
        BlockId::Grass | BlockId::OakLeaves | BlockId::TallGrass | BlockId::MossBlock => {
            [86, 146, 56]
        }
        BlockId::BirchLeaves => [116, 168, 66],
        BlockId::SpruceLeaves => [52, 98, 64],
        BlockId::Dirt => [124, 88, 56],
        BlockId::Sand | BlockId::Sandstone => [216, 198, 148],
        BlockId::Gravel => [126, 122, 118],
        BlockId::Clay => [156, 164, 174],
        BlockId::Snow | BlockId::AetherMarble => [238, 244, 252],
        BlockId::BirchLog | BlockId::BirchPlanks | BlockId::SkyrootLog => [214, 198, 158],
        BlockId::SpruceLog | BlockId::SprucePlanks | BlockId::Smoker => [102, 72, 46],
        BlockId::OakLog
        | BlockId::OakPlanks
        | BlockId::CraftingTable
        | BlockId::Chest
        | BlockId::Bookshelf
        | BlockId::Campfire => [156, 116, 68],
        BlockId::CherryLeaves | BlockId::CherryPlanks => [238, 156, 188],
        BlockId::CopperBlock | BlockId::AncientDebris => [198, 114, 78],
        BlockId::Amethyst
        | BlockId::ZaniteOre
        | BlockId::PurpurBlock
        | BlockId::ShulkerBox
        | BlockId::ChorusFlower => [174, 108, 236],
        BlockId::Brick | BlockId::Tnt | BlockId::Bed | BlockId::Poppy => [186, 68, 54],
        BlockId::Dandelion
        | BlockId::GoldenOakLeaves
        | BlockId::GoldenOakPlanks
        | BlockId::GoldAercloud => [242, 212, 56],
        BlockId::Water | BlockId::Ice | BlockId::BlueAercloud | BlockId::HeavenPortal => {
            [112, 186, 244]
        }
        BlockId::GoldOre
        | BlockId::NetherGoldOre
        | BlockId::Glowstone
        | BlockId::Lantern
        | BlockId::Torch
        | BlockId::Sunstone
        | BlockId::AmbrosiumOre
        | BlockId::GoldenOakLog => [246, 206, 84],
        BlockId::DiamondOre | BlockId::Beacon | BlockId::SoulTorch => [72, 224, 232],
        BlockId::EmeraldOre | BlockId::EndPortalFrameLit => [42, 218, 112],
        BlockId::CoalOre
        | BlockId::Blackstone
        | BlockId::Obsidian
        | BlockId::DragonEgg
        | BlockId::Anvil => [54, 54, 60],
        BlockId::IronOre | BlockId::Rail | BlockId::BrewingStand => [184, 148, 118],
        BlockId::RedstoneOre | BlockId::RedstoneBlock => [214, 48, 42],
        BlockId::LapisOre => [48, 92, 204],
        BlockId::LitFurnace | BlockId::BlastFurnace | BlockId::Lava | BlockId::MagmaBlock => {
            [248, 138, 42]
        }
        BlockId::Netherrack
        | BlockId::NetherBricks
        | BlockId::CrimsonNylium
        | BlockId::CrimsonStem
        | BlockId::NetherWartBlock
        | BlockId::NetherQuartzOre => [156, 42, 48],
        BlockId::SoulSand | BlockId::SoulSoil => [78, 60, 48],
        BlockId::Basalt | BlockId::SmithingTable => [74, 78, 86],
        BlockId::WarpedNylium
        | BlockId::WarpedStem
        | BlockId::WarpedWartBlock
        | BlockId::Sculk
        | BlockId::EndPortalFrame
        | BlockId::EnderChest => [36, 168, 164],
        BlockId::AetherGrass | BlockId::SkyrootLeaves => [82, 214, 196],
        BlockId::AetherDirt | BlockId::Holystone | BlockId::HolystoneBricks => [206, 214, 228],
        BlockId::GravititeOre => [242, 118, 184],
        BlockId::EndStone | BlockId::EndStoneBricks => [216, 220, 166],
        BlockId::ChorusPlant | BlockId::EndPortal | BlockId::EnchantingTable => [92, 46, 132],
        BlockId::NetherPortal | BlockId::EndCrystal => [212, 86, 252],
        BlockId::EndRod => [244, 236, 255],
        _ => [136, 140, 148],
    }
}
