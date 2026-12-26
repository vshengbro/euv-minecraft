use super::*;

/// Inherent implementation of [`MaterialId`].
impl MaterialId {
    /// Returns the numeric material slot index in `0..MATERIAL_COUNT`.
    ///
    /// # Returns
    ///
    /// - `usize` - Material table index.
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Returns whether this material requires alpha-blended translucent rendering.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for water, glass, ice, dimensional portals, and Aerclouds.
    pub const fn is_translucent(self) -> bool {
        matches!(
            self,
            Self::Water
                | Self::Glass
                | Self::Ice
                | Self::NetherPortal
                | Self::HeavenPortal
                | Self::EndPortal
                | Self::BlueAercloud
                | Self::GoldAercloud
        )
    }

    /// Returns whether this material uses alpha-tested cutout masking (enabling foliage backlighting).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for leaves, flora, torches, and rails.
    pub const fn is_alpha_mask(self) -> bool {
        matches!(
            self,
            Self::OakLeaves
                | Self::CherryLeaves
                | Self::BirchLeaves
                | Self::SpruceLeaves
                | Self::GoldenOakLeaves
                | Self::SkyrootLeaves
                | Self::TallGrass
                | Self::Poppy
                | Self::Dandelion
                | Self::Torch
                | Self::SoulTorch
                | Self::Rail
        )
    }

    /// Returns whether this material emits self-illumination radiance.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for glowing light sources, portals, shrines, and active workstations.
    pub const fn is_emissive(self) -> bool {
        matches!(
            self,
            Self::Lantern
                | Self::Glowstone
                | Self::Lava
                | Self::Amethyst
                | Self::Torch
                | Self::FurnaceLitFront
                | Self::RedstoneOre
                | Self::NetherPortal
                | Self::HeavenPortal
                | Self::EndPortal
                | Self::MagmaBlock
                | Self::SoulTorch
                | Self::AmbrosiumOre
                | Self::Sunstone
                | Self::ChorusFlower
                | Self::EndRod
                | Self::EndPortalFrameLit
                | Self::EndCrystal
                | Self::Sculk
                | Self::EnchantingTable
                | Self::BlastFurnace
                | Self::Smoker
                | Self::Beacon
                | Self::EnderChest
                | Self::Campfire
                | Self::RedstoneBlock
        )
    }

    /// Maps a `(BlockId, BlockFace)` pair to its dedicated PBR `MaterialId`.
    ///
    /// # Arguments
    ///
    /// - `BlockId` - Voxel block type.
    /// - `BlockFace` - Orientation of the block face.
    ///
    /// # Returns
    ///
    /// - `Self` - Dedicated PBR material identifier.
    pub(crate) const fn from_block_face(block: BlockId, face: BlockFace) -> Self {
        match block {
            BlockId::Air => Self::Stone,
            BlockId::Grass => match face {
                BlockFace::Top => Self::GrassTop,
                BlockFace::Bottom => Self::Dirt,
                BlockFace::North => Self::GrassSide,
            },
            BlockId::Dirt => Self::Dirt,
            BlockId::Sand => Self::Sand,
            BlockId::Snow => Self::Snow,
            BlockId::Bedrock => Self::Bedrock,
            BlockId::Stone => Self::Stone,
            BlockId::Cobblestone => Self::Cobblestone,
            BlockId::Deepslate => Self::Deepslate,
            BlockId::GoldOre => Self::GoldOre,
            BlockId::DiamondOre => Self::DiamondOre,
            BlockId::CoalOre => Self::CoalOre,
            BlockId::IronOre => Self::IronOre,
            BlockId::RedstoneOre => Self::RedstoneOre,
            BlockId::LapisOre => Self::LapisOre,
            BlockId::Obsidian => Self::Obsidian,
            BlockId::Amethyst => Self::Amethyst,
            BlockId::OakLog => match face {
                BlockFace::Top | BlockFace::Bottom => Self::OakPlanks,
                BlockFace::North => Self::OakBark,
            },
            BlockId::OakPlanks => Self::OakPlanks,
            BlockId::OakLeaves => Self::OakLeaves,
            BlockId::CherryLog => match face {
                BlockFace::Top | BlockFace::Bottom => Self::CherryPlanks,
                BlockFace::North => Self::CherryBark,
            },
            BlockId::CherryPlanks => Self::CherryPlanks,
            BlockId::CherryLeaves => Self::CherryLeaves,
            BlockId::BirchLog => match face {
                BlockFace::Top | BlockFace::Bottom => Self::BirchPlanks,
                BlockFace::North => Self::BirchBark,
            },
            BlockId::BirchPlanks => Self::BirchPlanks,
            BlockId::BirchLeaves => Self::BirchLeaves,
            BlockId::SpruceLog => match face {
                BlockFace::Top | BlockFace::Bottom => Self::SprucePlanks,
                BlockFace::North => Self::SpruceBark,
            },
            BlockId::SprucePlanks => Self::SprucePlanks,
            BlockId::SpruceLeaves => Self::SpruceLeaves,
            BlockId::Gravel => Self::Gravel,
            BlockId::Sandstone => Self::Sandstone,
            BlockId::Clay => Self::Clay,
            BlockId::Brick => Self::Brick,
            BlockId::TuffBricks => Self::TuffBricks,
            BlockId::CopperBlock => Self::Copper,
            BlockId::Lantern => Self::Lantern,
            BlockId::Torch => Self::Torch,
            BlockId::Glowstone => Self::Glowstone,
            BlockId::Lava => Self::Lava,
            BlockId::Water => Self::Water,
            BlockId::Glass => Self::Glass,
            BlockId::Ice => Self::Ice,
            BlockId::Tnt => Self::Tnt,
            BlockId::CraftingTable => match face {
                BlockFace::Top => Self::CraftingTop,
                BlockFace::Bottom => Self::OakPlanks,
                BlockFace::North => Self::CraftingSide,
            },
            BlockId::Furnace => match face {
                BlockFace::Top | BlockFace::Bottom => Self::FurnaceSide,
                BlockFace::North => Self::FurnaceFront,
            },
            BlockId::LitFurnace => match face {
                BlockFace::Top | BlockFace::Bottom => Self::FurnaceSide,
                BlockFace::North => Self::FurnaceLitFront,
            },
            BlockId::Chest => match face {
                BlockFace::Top | BlockFace::Bottom => Self::ChestSide,
                BlockFace::North => Self::ChestFront,
            },
            BlockId::Bed => match face {
                BlockFace::Top => Self::BedTop,
                BlockFace::Bottom => Self::OakPlanks,
                BlockFace::North => Self::BedSide,
            },
            BlockId::TallGrass => Self::TallGrass,
            BlockId::Poppy => Self::Poppy,
            BlockId::Dandelion => Self::Dandelion,
            BlockId::NetherPortal => Self::NetherPortal,
            BlockId::HeavenPortal => Self::HeavenPortal,
            BlockId::EndPortal => Self::EndPortal,
            BlockId::Netherrack => Self::Netherrack,
            BlockId::SoulSand => Self::SoulSand,
            BlockId::SoulSoil => Self::SoulSoil,
            BlockId::Basalt => Self::Basalt,
            BlockId::Blackstone => Self::Blackstone,
            BlockId::NetherBricks => Self::NetherBricks,
            BlockId::MagmaBlock => Self::MagmaBlock,
            BlockId::NetherQuartzOre => Self::NetherQuartzOre,
            BlockId::NetherGoldOre => Self::NetherGoldOre,
            BlockId::AncientDebris => Self::AncientDebris,
            BlockId::CrimsonNylium => match face {
                BlockFace::Bottom => Self::Netherrack,
                BlockFace::Top | BlockFace::North => Self::CrimsonNylium,
            },
            BlockId::CrimsonStem => Self::CrimsonStem,
            BlockId::NetherWartBlock => Self::NetherWartBlock,
            BlockId::WarpedNylium => match face {
                BlockFace::Bottom => Self::Netherrack,
                BlockFace::Top | BlockFace::North => Self::WarpedNylium,
            },
            BlockId::WarpedStem => Self::WarpedStem,
            BlockId::WarpedWartBlock => Self::WarpedWartBlock,
            BlockId::AetherGrass => match face {
                BlockFace::Top => Self::AetherGrassTop,
                BlockFace::Bottom => Self::AetherDirt,
                BlockFace::North => Self::AetherGrassSide,
            },
            BlockId::AetherDirt => Self::AetherDirt,
            BlockId::Holystone => Self::Holystone,
            BlockId::HolystoneBricks => Self::HolystoneBricks,
            BlockId::GoldenOakLog => match face {
                BlockFace::Top | BlockFace::Bottom => Self::GoldenOakPlanks,
                BlockFace::North => Self::GoldenOakBark,
            },
            BlockId::GoldenOakLeaves => Self::GoldenOakLeaves,
            BlockId::GoldenOakPlanks => Self::GoldenOakPlanks,
            BlockId::SkyrootLog => match face {
                BlockFace::Top | BlockFace::Bottom => Self::BirchPlanks,
                BlockFace::North => Self::SkyrootBark,
            },
            BlockId::SkyrootLeaves => Self::SkyrootLeaves,
            BlockId::BlueAercloud => Self::BlueAercloud,
            BlockId::GoldAercloud => Self::GoldAercloud,
            BlockId::AmbrosiumOre => Self::AmbrosiumOre,
            BlockId::ZaniteOre => Self::ZaniteOre,
            BlockId::GravititeOre => Self::GravititeOre,
            BlockId::AetherMarble => Self::AetherMarble,
            BlockId::Sunstone => Self::Sunstone,
            BlockId::EndStone => Self::EndStone,
            BlockId::EndStoneBricks => Self::EndStoneBricks,
            BlockId::PurpurBlock => Self::PurpurBlock,
            BlockId::ChorusPlant => Self::ChorusPlant,
            BlockId::ChorusFlower => Self::ChorusFlower,
            BlockId::EndRod => Self::EndRod,
            BlockId::EndPortalFrame => Self::EndPortalFrame,
            BlockId::EndPortalFrameLit => Self::EndPortalFrameLit,
            BlockId::EndCrystal => Self::EndCrystal,
            BlockId::DragonEgg => Self::DragonEgg,
            BlockId::Sculk => Self::Sculk,
            BlockId::MossBlock => Self::MossBlock,
            BlockId::Bookshelf => match face {
                BlockFace::Top | BlockFace::Bottom => Self::OakPlanks,
                BlockFace::North => Self::Bookshelf,
            },
            BlockId::EnchantingTable => match face {
                BlockFace::Bottom => Self::Obsidian,
                BlockFace::Top | BlockFace::North => Self::EnchantingTable,
            },
            BlockId::BrewingStand => Self::BrewingStand,
            BlockId::Anvil => Self::Anvil,
            BlockId::SmithingTable => match face {
                BlockFace::Bottom => Self::SprucePlanks,
                BlockFace::Top | BlockFace::North => Self::SmithingTable,
            },
            BlockId::Stonecutter => match face {
                BlockFace::Bottom => Self::Stone,
                BlockFace::Top | BlockFace::North => Self::Stonecutter,
            },
            BlockId::BlastFurnace => match face {
                BlockFace::Top | BlockFace::Bottom => Self::FurnaceSide,
                BlockFace::North => Self::BlastFurnace,
            },
            BlockId::Smoker => match face {
                BlockFace::Top | BlockFace::Bottom => Self::OakBark,
                BlockFace::North => Self::Smoker,
            },
            BlockId::Beacon => Self::Beacon,
            BlockId::EnderChest => Self::EnderChest,
            BlockId::ShulkerBox => Self::ShulkerBox,
            BlockId::SoulTorch => Self::SoulTorch,
            BlockId::Campfire => Self::Campfire,
            BlockId::RedstoneBlock => Self::RedstoneBlock,
            BlockId::Piston => match face {
                BlockFace::Top => Self::OakPlanks,
                BlockFace::Bottom => Self::FurnaceSide,
                BlockFace::North => Self::Piston,
            },
            BlockId::Rail => Self::Rail,
            BlockId::EmeraldOre => Self::EmeraldOre,
        }
    }
}

/// Inherent implementation of [`RawPbrSet`].
impl RawPbrSet {
    /// Derives tangent normals and micro-cavity AO from a heightfield and packs a 5-map PBR set.
    ///
    /// # Arguments
    ///
    /// - `Vec<u8>` - sRGB albedo RGBA8 buffer.
    /// - `Vec<u8>` - Metallic-roughness RGBA8 buffer.
    /// - `&[f32]` - Scalar heightfield of length `PBR_TEX_SIZE * PBR_TEX_SIZE`.
    /// - `f32` - Sobel normal-map slope amplification factor.
    /// - `Vec<u8>` - Emissive RGBA8 buffer.
    ///
    /// # Returns
    ///
    /// - `Self` - Complete five-map PBR texture bundle.
    pub(crate) fn from_fields(
        albedo: Vec<u8>,
        mr: Vec<u8>,
        height: &[f32],
        normal_strength: f32,
        emissive: Vec<u8>,
    ) -> Self {
        let (normal, ao): (Vec<u8>, Vec<u8>) = build_maps_from_height(height, normal_strength);
        Self::new(albedo, mr, normal, ao, emissive)
    }
}

/// Inherent implementation of [`PbrMaterialLibrary`].
impl PbrMaterialLibrary {
    /// Synthesizes all dedicated seamless PBR materials and mip chains in parallel.
    ///
    /// # Arguments
    ///
    /// - `bool` - When `true`, skips CPU texture generation for fast headless unit tests.
    ///
    /// # Returns
    ///
    /// - `(Vec<GpuMaterialData3D>, Vec<GpuTextureMipUpload>)` - GPU materials and mipmap uploads.
    pub fn build_all(skip_textures: bool) -> (Vec<GpuMaterialData3D>, Vec<GpuTextureMipUpload>) {
        build_all_pbr_assets(skip_textures)
    }
}
