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
    /// - `bool` - `true` for water, glass, and ice.
    pub const fn is_translucent(self) -> bool {
        matches!(self, Self::Water | Self::Glass | Self::Ice)
    }

    /// Returns whether this material uses alpha-tested cutout masking (enabling foliage backlighting).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for leaves, flora, and torches.
    pub const fn is_alpha_mask(self) -> bool {
        matches!(
            self,
            Self::OakLeaves
                | Self::CherryLeaves
                | Self::BirchLeaves
                | Self::SpruceLeaves
                | Self::TallGrass
                | Self::Poppy
                | Self::Dandelion
                | Self::Torch
        )
    }

    /// Returns whether this material emits self-illumination radiance.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for glowing light sources and active furnaces.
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
            BlockId::Grass => match face {
                BlockFace::Top => Self::GrassTop,
                BlockFace::Bottom => Self::Dirt,
                _ => Self::GrassSide,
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
                _ => Self::OakBark,
            },
            BlockId::OakPlanks => Self::OakPlanks,
            BlockId::OakLeaves => Self::OakLeaves,
            BlockId::CherryLog => match face {
                BlockFace::Top | BlockFace::Bottom => Self::CherryPlanks,
                _ => Self::CherryBark,
            },
            BlockId::CherryPlanks => Self::CherryPlanks,
            BlockId::CherryLeaves => Self::CherryLeaves,
            BlockId::BirchLog => match face {
                BlockFace::Top | BlockFace::Bottom => Self::BirchPlanks,
                _ => Self::BirchBark,
            },
            BlockId::BirchPlanks => Self::BirchPlanks,
            BlockId::BirchLeaves => Self::BirchLeaves,
            BlockId::SpruceLog => match face {
                BlockFace::Top | BlockFace::Bottom => Self::SprucePlanks,
                _ => Self::SpruceBark,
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
                _ => Self::CraftingSide,
            },
            BlockId::Furnace => match face {
                BlockFace::Top | BlockFace::Bottom => Self::FurnaceSide,
                _ => Self::FurnaceFront,
            },
            BlockId::LitFurnace => match face {
                BlockFace::Top | BlockFace::Bottom => Self::FurnaceSide,
                _ => Self::FurnaceLitFront,
            },
            BlockId::Chest => match face {
                BlockFace::Top | BlockFace::Bottom => Self::ChestSide,
                _ => Self::ChestFront,
            },
            BlockId::Bed => match face {
                BlockFace::Top => Self::BedTop,
                BlockFace::Bottom => Self::OakPlanks,
                _ => Self::BedSide,
            },
            BlockId::TallGrass => Self::TallGrass,
            BlockId::Poppy => Self::Poppy,
            BlockId::Dandelion => Self::Dandelion,
            BlockId::Air => Self::Stone,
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
