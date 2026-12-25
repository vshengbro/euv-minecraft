/// World biome classification used for terrain generation, climate, and flora distribution.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum BiomeId {
    /// Lush sunlit plains meadow.
    #[default]
    Plains = 0,
    /// Cherry blossom mirror lake grove.
    CherryGrove = 1,
    /// Dense emerald oak forest.
    OakForest = 2,
    /// Warm golden sand desert with sandstone mesas.
    Desert = 3,
    /// High-altitude snowy alpine peaks.
    SnowyPeaks = 4,
    /// Open reflective coastal ocean.
    Ocean = 5,
    /// Rolling lush green hills.
    LushHills = 6,
    /// Sunlit white-bark birch woodland.
    BirchForest = 7,
    /// Cool evergreen conifer taiga with snow dusting.
    Taiga = 8,
    /// Dramatic craggy mountain ranges rich in exposed stone and coal.
    Mountains = 9,
    /// Winding freshwater river channel with clay bed.
    River = 10,
    /// Lush misty lowland swamp with dark oak canopy and shallow pools.
    Swamp = 11,
}

/// Procedural terrain generation preset selectable when creating a world.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum WorldGenType {
    /// Classic multi-biome infinite overworld with oceans, rivers, caves, ravines, and villages.
    #[default]
    Normal = 0,
    /// Superflat builder terrain with layered bedrock, stone, dirt, and grass.
    Flat = 1,
    /// Dramatic amplified mountain spires, soaring overhangs, and deep valleys.
    Amplified = 2,
}
