/// Playable sandbox dimension identifier across the four realms.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(u8)]
pub enum DimensionId {
    /// Classic sunlit Overworld with 14 biomes, caves, villages, and Strongholds.
    #[default]
    Overworld = 0,
    /// Volcanic cavernous Nether underworld with lava seas, fungal forests, and Fortresses.
    Nether = 1,
    /// Celestial floating Heaven Aether archipelago above volumetric sky clouds.
    Heaven = 2,
    /// Cosmic void End dimension with Obsidian Pillars, End Cities, and the Ender Dragon.
    End = 3,
}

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
    /// Ancient subterranean sculk ruins guarded by the Warden.
    DeepDark = 12,
    /// Mossy luminous emerald subterranean cave ecosystem.
    LushCaves = 13,
    /// Classic volcanic Netherrack caverns above lava seas.
    NetherWastes = 14,
    /// Giant scarlet fungal Nether woodland.
    CrimsonForest = 15,
    /// Eerie cyan-teal warped fungal Nether woodland.
    WarpedForest = 16,
    /// Haunted blue-flamed Soul Sand and basalt valley.
    SoulSandValley = 17,
    /// Jagged volcanic basalt columns and blackstone magma deltas.
    BasaltDeltas = 18,
    /// Floating turquoise-grass Aether sky islands and golden clouds.
    AetherHighlands = 19,
    /// Luminous Golden Oak groves and Ambrosium ridges in Heaven.
    GoldenMeadow = 20,
    /// Marble and Sunstone celestial sanctuary terraces in Heaven.
    CelestialSanctuary = 21,
    /// Central End Stone arena with Obsidian Pillars and Exit Fountain.
    EndMainIsland = 22,
    /// Outer End highlands sprouting Chorus forests and Purpur End Cities.
    EndHighlands = 23,
    /// Sparse outer End Stone floating archipelago rim.
    EndBarrens = 24,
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
