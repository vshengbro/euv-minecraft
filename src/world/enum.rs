/// World biome classification used for terrain generation and flora distribution.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum BiomeId {
    /// Lush sunlit plains.
    Plains = 0,
    /// Cherry blossom mirror lake grove.
    CherryGrove = 1,
    /// Dense emerald oak forest.
    OakForest = 2,
    /// Warm golden sand desert.
    Desert = 3,
    /// High-altitude snowy alpine peaks.
    SnowyPeaks = 4,
    /// Open reflective coastal ocean.
    Ocean = 5,
    /// Rolling lush green hills.
    LushHills = 6,
}
