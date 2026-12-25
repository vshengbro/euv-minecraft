use super::*;

/// Inherent implementation of [`BiomeId`].
impl BiomeId {
    /// Returns the localized Chinese display name for this biome.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized biome label.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Plains => BIOME_PLAINS_ZH,
            Self::CherryGrove => BIOME_CHERRY_ZH,
            Self::OakForest => BIOME_OAK_ZH,
            Self::Desert => BIOME_DESERT_ZH,
            Self::SnowyPeaks => BIOME_SNOW_ZH,
            Self::Ocean => BIOME_OCEAN_ZH,
            Self::LushHills => BIOME_HILLS_ZH,
            Self::BirchForest => BIOME_BIRCH_ZH,
            Self::Taiga => BIOME_TAIGA_ZH,
            Self::Mountains => BIOME_MOUNTAINS_ZH,
            Self::River => BIOME_RIVER_ZH,
            Self::Swamp => BIOME_SWAMP_ZH,
        }
    }

    /// Returns whether precipitation in this biome falls as snow instead of rain.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for cold snow biomes (`SnowyPeaks` and `Taiga`).
    pub const fn is_cold(self) -> bool {
        matches!(self, Self::SnowyPeaks | Self::Taiga)
    }

    /// Returns a subtle natural linear RGB grass tint multiplier in `[0.82, 1.08]`.
    ///
    /// # Returns
    ///
    /// - `[f32; 3]` - Per-channel linear grass color multiplier.
    pub const fn grass_tint(self) -> [f32; 3] {
        match self {
            Self::Plains => [1.01, 1.04, 0.91],
            Self::CherryGrove => [1.02, 1.05, 0.94],
            Self::OakForest => [0.90, 1.01, 0.87],
            Self::Desert => [1.07, 1.01, 0.84],
            Self::SnowyPeaks => [0.86, 0.96, 0.95],
            Self::Ocean => [0.93, 1.00, 0.92],
            Self::LushHills => [1.04, 1.06, 0.86],
            Self::BirchForest => [0.96, 1.05, 0.89],
            Self::Taiga => [0.85, 0.95, 0.88],
            Self::Mountains => [0.89, 0.96, 0.88],
            Self::River => [0.92, 1.02, 0.90],
            Self::Swamp => [0.84, 0.91, 0.82],
        }
    }

    /// Returns a subtle natural linear RGB leaf foliage tint multiplier in `[0.82, 1.08]`.
    ///
    /// # Returns
    ///
    /// - `[f32; 3]` - Per-channel linear foliage color multiplier.
    pub const fn foliage_tint(self) -> [f32; 3] {
        match self {
            Self::Plains => [0.98, 1.03, 0.90],
            Self::CherryGrove => [1.02, 1.04, 0.96],
            Self::OakForest => [0.88, 1.00, 0.86],
            Self::Desert => [1.05, 0.99, 0.83],
            Self::SnowyPeaks => [0.84, 0.94, 0.94],
            Self::Ocean => [0.92, 0.99, 0.91],
            Self::LushHills => [1.03, 1.05, 0.86],
            Self::BirchForest => [0.97, 1.05, 0.90],
            Self::Taiga => [0.83, 0.93, 0.87],
            Self::Mountains => [0.87, 0.95, 0.87],
            Self::River => [0.91, 1.01, 0.89],
            Self::Swamp => [0.83, 0.89, 0.82],
        }
    }
}

/// Inherent implementation of [`WorldGenType`].
impl WorldGenType {
    /// Returns the localized Chinese display name for this world generation preset.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized preset label.
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Normal => GEN_NORMAL_ZH,
            Self::Flat => GEN_FLAT_ZH,
            Self::Amplified => GEN_AMPLIFIED_ZH,
        }
    }

    /// Cycles to the next world generation preset in UI order.
    ///
    /// # Returns
    ///
    /// - `Self` - Next generation preset variant.
    pub const fn next(self) -> Self {
        match self {
            Self::Normal => Self::Flat,
            Self::Flat => Self::Amplified,
            Self::Amplified => Self::Normal,
        }
    }

    /// Encodes this generation preset as a compact persistence byte.
    ///
    /// # Returns
    ///
    /// - `u8` - Stable preset code (`0` Normal, `1` Flat, `2` Amplified).
    pub const fn encode_u8(self) -> u8 {
        self as u8
    }

    /// Decodes a persistence byte back into a [`WorldGenType`], defaulting to `Normal`.
    ///
    /// # Arguments
    ///
    /// - `u8` - Encoded generation preset byte.
    ///
    /// # Returns
    ///
    /// - `Self` - Decoded world generation preset.
    pub const fn decode_u8(raw: u8) -> Self {
        match raw {
            1 => Self::Flat,
            2 => Self::Amplified,
            _ => Self::Normal,
        }
    }
}

/// Inherent implementation of [`ChunkCoord`].
impl ChunkCoord {
    /// Converts a world block `(wx, wz)` coordinate into its enclosing chunk coordinate.
    ///
    /// # Arguments
    ///
    /// - `i32` - World block X coordinate.
    /// - `i32` - World block Z coordinate.
    ///
    /// # Returns
    ///
    /// - `Self` - Enclosing chunk grid coordinate.
    pub fn from_world_block(wx: i32, wz: i32) -> Self {
        Self::new(
            wx.div_euclid(CHUNK_SIZE as i32),
            wz.div_euclid(CHUNK_SIZE as i32),
        )
    }

    /// Converts a floating-point world `(x, z)` position into its enclosing chunk coordinate.
    ///
    /// # Arguments
    ///
    /// - `f32` - World X position.
    /// - `f32` - World Z position.
    ///
    /// # Returns
    ///
    /// - `Self` - Enclosing chunk grid coordinate.
    pub fn from_world_pos(x: f32, z: f32) -> Self {
        Self::from_world_block(x.floor() as i32, z.floor() as i32)
    }

    /// Returns the world-space `(ox, oz)` block origin of this chunk's `(0, 0)` corner.
    ///
    /// # Returns
    ///
    /// - `(i32, i32)` - World block origin coordinates.
    pub fn world_origin(self) -> (i32, i32) {
        (
            self.get_cx() * CHUNK_SIZE as i32,
            self.get_cz() * CHUNK_SIZE as i32,
        )
    }

    /// Computes the Chebyshev grid distance between two chunk coordinates.
    ///
    /// # Arguments
    ///
    /// - `Self` - Target chunk coordinate.
    ///
    /// # Returns
    ///
    /// - `i32` - Maximum axial chunk distance.
    pub fn chebyshev_dist(self, other: Self) -> i32 {
        let dx: i32 = (self.get_cx() - other.get_cx()).abs();
        let dz: i32 = (self.get_cz() - other.get_cz()).abs();
        if dx > dz { dx } else { dz }
    }
}

/// Inherent implementation of [`Chunk`].
impl Chunk {
    /// Allocates an empty air-filled chunk at `coord`.
    ///
    /// # Arguments
    ///
    /// - `ChunkCoord` - Grid coordinate of the new chunk.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty initialized chunk.
    pub(crate) fn new_empty(coord: ChunkCoord) -> Self {
        Self {
            coord,
            blocks: vec![BlockId::Air; CHUNK_VOLUME],
            fluid_levels: vec![0_u8; CHUNK_VOLUME],
            light_levels: vec![0_u8; CHUNK_VOLUME],
            biomes: [BiomeId::Plains; CHUNK_SIZE * CHUNK_SIZE],
            terrain_heights: [SEA_LEVEL as u8; CHUNK_SIZE * CHUNK_SIZE],
            column_top: [0; CHUNK_SIZE * CHUNK_SIZE],
            emissives: Vec::new(),
            revision: 1,
        }
    }

    /// Computes the flat array index for local voxel coordinates `(lx, y, lz)`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Local X coordinate in `0..16`.
    /// - `usize` - Vertical Y coordinate in `0..128`.
    /// - `usize` - Local Z coordinate in `0..16`.
    ///
    /// # Returns
    ///
    /// - `usize` - Flat voxel index.
    pub(crate) fn idx(lx: usize, y: usize, lz: usize) -> usize {
        (y * CHUNK_SIZE + lz) * CHUNK_SIZE + lx
    }

    /// Reads the block stored at local `(lx, y, lz)` or `BlockId::Air` if out of bounds.
    ///
    /// # Arguments
    ///
    /// - `usize` - Local X coordinate.
    /// - `usize` - Vertical Y coordinate.
    /// - `usize` - Local Z coordinate.
    ///
    /// # Returns
    ///
    /// - `BlockId` - Block variant at the requested voxel.
    pub(crate) fn get_block(&self, lx: usize, y: usize, lz: usize) -> BlockId {
        if lx >= CHUNK_SIZE || y >= CHUNK_HEIGHT || lz >= CHUNK_SIZE {
            return BlockId::Air;
        }
        self.get_blocks()[Self::idx(lx, y, lz)]
    }

    /// Reads the fluid level byte stored at local `(lx, y, lz)`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Local X coordinate.
    /// - `usize` - Vertical Y coordinate.
    /// - `usize` - Local Z coordinate.
    ///
    /// # Returns
    ///
    /// - `u8` - Fluid level and falling-flag byte.
    pub(crate) fn get_fluid_level(&self, lx: usize, y: usize, lz: usize) -> u8 {
        if lx >= CHUNK_SIZE || y >= CHUNK_HEIGHT || lz >= CHUNK_SIZE {
            return 0;
        }
        self.get_fluid_levels()[Self::idx(lx, y, lz)]
    }

    /// Reads the packed `(skylight, block_light)` levels at local `(lx, y, lz)` in `0..=15`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Local X coordinate.
    /// - `usize` - Vertical Y coordinate.
    /// - `usize` - Local Z coordinate.
    ///
    /// # Returns
    ///
    /// - `(u8, u8)` - Skylight and block-light levels in `0..=15`.
    pub(crate) fn get_light_pair(&self, lx: usize, y: usize, lz: usize) -> (u8, u8) {
        if lx >= CHUNK_SIZE || y >= CHUNK_HEIGHT || lz >= CHUNK_SIZE {
            return (0, 0);
        }
        let packed: u8 = self.get_light_levels()[Self::idx(lx, y, lz)];
        (packed >> LIGHT_SKY_SHIFT, packed & LIGHT_LOW_MASK)
    }

    /// Writes a block directly during generation without updating incremental metadata.
    ///
    /// # Arguments
    ///
    /// - `usize` - Local X coordinate.
    /// - `usize` - Vertical Y coordinate.
    /// - `usize` - Local Z coordinate.
    /// - `BlockId` - Block variant to store.
    pub(crate) fn set_block_raw(&mut self, lx: usize, y: usize, lz: usize, block: BlockId) {
        if lx < CHUNK_SIZE && y < CHUNK_HEIGHT && lz < CHUNK_SIZE {
            let i: usize = Self::idx(lx, y, lz);
            self.get_mut_blocks()[i] = block;
            self.get_mut_fluid_levels()[i] = 0;
        }
    }

    /// Writes a block and fluid byte directly during batch delta application without per-block BFS.
    ///
    /// # Arguments
    ///
    /// - `usize` - Local X coordinate.
    /// - `usize` - Vertical Y coordinate.
    /// - `usize` - Local Z coordinate.
    /// - `BlockId` - Block variant to store.
    /// - `u8` - Fluid level byte.
    pub(crate) fn set_block_and_fluid_raw(
        &mut self,
        lx: usize,
        y: usize,
        lz: usize,
        block: BlockId,
        fluid_level: u8,
    ) {
        if lx < CHUNK_SIZE && y < CHUNK_HEIGHT && lz < CHUNK_SIZE {
            let i: usize = Self::idx(lx, y, lz);
            let clamped_lvl: u8 = if block.is_liquid() { fluid_level } else { 0 };
            self.get_mut_blocks()[i] = block;
            self.get_mut_fluid_levels()[i] = clamped_lvl;
        }
    }

    /// Writes a block and fluid metadata byte, updating column height, emissive cache, and BFS lighting.
    ///
    /// # Arguments
    ///
    /// - `usize` - Local X coordinate.
    /// - `usize` - Vertical Y coordinate.
    /// - `usize` - Local Z coordinate.
    /// - `BlockId` - Block variant to store.
    /// - `u8` - Fluid level metadata byte.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if either the block or fluid metadata changed.
    pub(crate) fn set_block_with_fluid(
        &mut self,
        lx: usize,
        y: usize,
        lz: usize,
        block: BlockId,
        fluid_level: u8,
    ) -> bool {
        if lx >= CHUNK_SIZE || y >= CHUNK_HEIGHT || lz >= CHUNK_SIZE {
            return false;
        }
        let i: usize = Self::idx(lx, y, lz);
        let old: BlockId = self.get_blocks()[i];
        let old_lvl: u8 = self.get_fluid_levels()[i];
        let new_lvl: u8 = if block.is_liquid() { fluid_level } else { 0 };
        if old == block && old_lvl == new_lvl {
            return false;
        }
        self.get_mut_blocks()[i] = block;
        self.get_mut_fluid_levels()[i] = new_lvl;
        self.set_revision(self.get_revision().wrapping_add(1));
        let col: usize = lz * CHUNK_SIZE + lx;
        let top: usize = self.get_column_top()[col] as usize;
        if block.is_opaque() && y > top {
            self.get_mut_column_top()[col] = y as u8;
        } else if !block.is_opaque() && y == top {
            let mut ny: usize = y;
            while ny > 0 && !self.get_blocks()[Self::idx(lx, ny, lz)].is_opaque() {
                ny -= 1;
            }
            self.get_mut_column_top()[col] = ny as u8;
        }
        let key: [u8; 3] = [lx as u8, y as u8, lz as u8];
        if old.is_emissive() && !block.is_emissive() {
            self.get_mut_emissives().retain(|p: &[u8; 3]| *p != key);
        } else if !old.is_emissive() && block.is_emissive() && !self.get_emissives().contains(&key)
        {
            self.get_mut_emissives().push(key);
        }
        if old.light_opacity() != block.light_opacity()
            || old.light_emission() != block.light_emission()
        {
            self.recompute_local_light();
        }
        true
    }

    /// Recomputes true 3D BFS skylight and block-light propagation inside this chunk.
    pub(crate) fn recompute_local_light(&mut self) {
        let mut light: Vec<u8> = take(self.get_mut_light_levels());
        if light.len() != CHUNK_VOLUME {
            light.resize(CHUNK_VOLUME, 0);
        }
        compute_chunk_light(self.get_blocks(), self.get_emissives(), &mut light);
        self.set_light_levels(light);
    }

    /// Stores the biome identifier for local column `(lx, lz)`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Local X coordinate.
    /// - `usize` - Local Z coordinate.
    /// - `BiomeId` - Biome classification for this column.
    pub(crate) fn set_biome(&mut self, lx: usize, lz: usize, biome: BiomeId) {
        if lx < CHUNK_SIZE && lz < CHUNK_SIZE {
            self.get_mut_biomes()[lz * CHUNK_SIZE + lx] = biome;
        }
    }

    /// Reads the biome identifier for local column `(lx, lz)`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Local X coordinate.
    /// - `usize` - Local Z coordinate.
    ///
    /// # Returns
    ///
    /// - `BiomeId` - Column biome identifier.
    pub(crate) fn biome_at(&self, lx: usize, lz: usize) -> BiomeId {
        if lx < CHUNK_SIZE && lz < CHUNK_SIZE {
            self.get_biomes()[lz * CHUNK_SIZE + lx]
        } else {
            BiomeId::Plains
        }
    }

    /// Caches the generated base terrain height for local column `(lx, lz)`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Local X coordinate.
    /// - `usize` - Local Z coordinate.
    /// - `u8` - Base surface elevation.
    pub(crate) fn set_terrain_height(&mut self, lx: usize, lz: usize, h: u8) {
        if lx < CHUNK_SIZE && lz < CHUNK_SIZE {
            self.get_mut_terrain_heights()[lz * CHUNK_SIZE + lx] = h;
        }
    }

    /// Reads the highest opaque block Y coordinate for local column `(lx, lz)`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Local X coordinate.
    /// - `usize` - Local Z coordinate.
    ///
    /// # Returns
    ///
    /// - `i32` - Highest opaque Y level.
    pub(crate) fn column_max_y(&self, lx: usize, lz: usize) -> i32 {
        if lx < CHUNK_SIZE && lz < CHUNK_SIZE {
            self.get_column_top()[lz * CHUNK_SIZE + lx] as i32
        } else {
            SEA_LEVEL
        }
    }

    /// Scans downward from the column top to find the highest solid standing surface.
    ///
    /// # Arguments
    ///
    /// - `usize` - Local X coordinate.
    /// - `usize` - Local Z coordinate.
    ///
    /// # Returns
    ///
    /// - `i32` - Highest solid surface Y coordinate.
    pub(crate) fn surface_y(&self, lx: usize, lz: usize) -> i32 {
        let mut y: i32 = (self.column_max_y(lx, lz) + 1).min(CHUNK_HEIGHT as i32 - 1);
        while y > 1 {
            let b: BlockId = self.get_block(lx, y as usize, lz);
            if b.is_solid() {
                return y;
            }
            y -= 1;
        }
        SEA_LEVEL
    }

    /// Recomputes column height caches, emissive list, and BFS voxel lighting after chunk generation.
    pub(crate) fn rebuild_metadata(&mut self) {
        self.get_mut_emissives().clear();
        for lz in 0..CHUNK_SIZE {
            for lx in 0..CHUNK_SIZE {
                let mut top: u8 = 0;
                for y in 0..CHUNK_HEIGHT {
                    let b: BlockId = self.get_blocks()[Self::idx(lx, y, lz)];
                    if b.is_opaque() {
                        top = y as u8;
                    }
                    if b.is_emissive() {
                        self.get_mut_emissives().push([lx as u8, y as u8, lz as u8]);
                    }
                }
                self.get_mut_column_top()[lz * CHUNK_SIZE + lx] = top;
            }
        }
        self.recompute_local_light();
    }
}

/// Inherent implementation of [`LightSnapshot`].
impl LightSnapshot {
    /// Builds an immutable 3x3 chunk neighborhood snapshot around `center_coord`.
    ///
    /// # Arguments
    ///
    /// - `ChunkCoord` - Center chunk coordinate.
    /// - `[[Option<Arc<Chunk>>; 3]; 3]` - Neighbor chunk grid indexed by `[dx + 1][dz + 1]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed neighborhood snapshot.
    pub(crate) fn build(center_coord: ChunkCoord, neighbors: [[Option<Arc<Chunk>>; 3]; 3]) -> Self {
        let mut rev: u64 = 0;
        for row in &neighbors {
            for c in row.iter().flatten() {
                rev = rev.wrapping_mul(31).wrapping_add(c.get_revision());
            }
        }
        Self {
            center_coord,
            neighbors,
            revision: rev.max(1),
        }
    }

    /// Returns a reference to the center chunk in the 3x3 neighborhood.
    ///
    /// # Returns
    ///
    /// - `Option<&Chunk>` - Reference to the center chunk.
    pub(crate) fn center(&self) -> Option<&Chunk> {
        self.get_neighbors()[1][1].as_deref()
    }

    /// Reads a block at center-chunk-relative `(lx, y, lz)` coordinates across chunk borders.
    ///
    /// # Arguments
    ///
    /// - `i32` - Center-chunk-relative X coordinate in `-16..32`.
    /// - `i32` - World Y coordinate.
    /// - `i32` - Center-chunk-relative Z coordinate in `-16..32`.
    ///
    /// # Returns
    ///
    /// - `BlockId` - Block at the requested coordinate or `BlockId::Air`.
    pub(crate) fn get_local_block(&self, lx: i32, y: i32, lz: i32) -> BlockId {
        if y < 0 || y >= CHUNK_HEIGHT as i32 {
            return BlockId::Air;
        }
        let cx: i32 = lx.div_euclid(CHUNK_SIZE as i32) + 1;
        let cz: i32 = lz.div_euclid(CHUNK_SIZE as i32) + 1;
        if !(0..=2).contains(&cx) || !(0..=2).contains(&cz) {
            return BlockId::Air;
        }
        let Some(chunk) = self.get_neighbors()[cx as usize][cz as usize].as_deref() else {
            return BlockId::Air;
        };
        let bx: usize = lx.rem_euclid(CHUNK_SIZE as i32) as usize;
        let bz: usize = lz.rem_euclid(CHUNK_SIZE as i32) as usize;
        chunk.get_block(bx, y as usize, bz)
    }

    /// Reads a fluid level byte at center-chunk-relative `(lx, y, lz)` coordinates.
    ///
    /// # Arguments
    ///
    /// - `i32` - Center-chunk-relative X coordinate.
    /// - `i32` - World Y coordinate.
    /// - `i32` - Center-chunk-relative Z coordinate.
    ///
    /// # Returns
    ///
    /// - `u8` - Fluid level byte.
    pub(crate) fn get_local_fluid_level(&self, lx: i32, y: i32, lz: i32) -> u8 {
        if y < 0 || y >= CHUNK_HEIGHT as i32 {
            return 0;
        }
        let cx: i32 = lx.div_euclid(CHUNK_SIZE as i32) + 1;
        let cz: i32 = lz.div_euclid(CHUNK_SIZE as i32) + 1;
        if !(0..=2).contains(&cx) || !(0..=2).contains(&cz) {
            return 0;
        }
        let Some(chunk) = self.get_neighbors()[cx as usize][cz as usize].as_deref() else {
            return 0;
        };
        let bx: usize = lx.rem_euclid(CHUNK_SIZE as i32) as usize;
        let bz: usize = lz.rem_euclid(CHUNK_SIZE as i32) as usize;
        chunk.get_fluid_level(bx, y as usize, bz)
    }

    /// Reads the biome classification at center-chunk-relative `(lx, lz)`.
    ///
    /// # Arguments
    ///
    /// - `i32` - Center-chunk-relative X coordinate.
    /// - `i32` - Center-chunk-relative Z coordinate.
    ///
    /// # Returns
    ///
    /// - `BiomeId` - Column biome identifier or `BiomeId::Plains` when unloaded.
    pub(crate) fn biome_at_local(&self, lx: i32, lz: i32) -> BiomeId {
        let cx: i32 = lx.div_euclid(CHUNK_SIZE as i32) + 1;
        let cz: i32 = lz.div_euclid(CHUNK_SIZE as i32) + 1;
        if !(0..=2).contains(&cx) || !(0..=2).contains(&cz) {
            return BiomeId::Plains;
        }
        let Some(chunk) = self.get_neighbors()[cx as usize][cz as usize].as_deref() else {
            return BiomeId::Plains;
        };
        let bx: usize = lx.rem_euclid(CHUNK_SIZE as i32) as usize;
        let bz: usize = lz.rem_euclid(CHUNK_SIZE as i32) as usize;
        chunk.biome_at(bx, bz)
    }

    /// Samples `(skylight, block_light)` in `0..=15` with seamless cross-chunk border propagation.
    ///
    /// # Arguments
    ///
    /// - `i32` - Center-chunk-relative X coordinate.
    /// - `i32` - World Y coordinate.
    /// - `i32` - Center-chunk-relative Z coordinate.
    ///
    /// # Returns
    ///
    /// - `(u8, u8)` - Cross-chunk continuous skylight and block-light levels.
    pub fn sample_sky_block_light(&self, lx: i32, y: i32, lz: i32) -> (u8, u8) {
        let mut grid: [[Option<&Chunk>; 3]; 3] = [[None; 3]; 3];
        for (ix, row) in grid.iter_mut().enumerate() {
            for (iz, cell) in row.iter_mut().enumerate() {
                *cell = self.get_neighbors()[ix][iz].as_deref();
            }
        }
        sample_cross_chunk_light_refs(&grid, lx, y, lz)
    }

    /// Samples natural cool-daylight skylight combined with warm amber block-light at `(lx, y, lz)`.
    ///
    /// # Arguments
    ///
    /// - `i32` - Center-chunk-relative X coordinate.
    /// - `i32` - World Y coordinate.
    /// - `i32` - Center-chunk-relative Z coordinate.
    ///
    /// # Returns
    ///
    /// - `[f32; 3]` - Linear RGB vertex lighting multiplier.
    pub fn sample_light_rgb(&self, lx: i32, y: i32, lz: i32) -> [f32; 3] {
        let (sky, blk): (u8, u8) = self.sample_sky_block_light(lx, y, lz);
        light_levels_to_rgb(sky as f32, blk as f32)
    }
}

/// Inherent implementation of [`InfiniteWorld`].
impl InfiniteWorld {
    /// Creates a new multi-threaded normal infinite world and preloads chunks around spawn in parallel.
    ///
    /// # Arguments
    ///
    /// - `u32` - Deterministic world generation seed.
    /// - `i32` - Initial preload radius in chunks.
    ///
    /// # Returns
    ///
    /// - `Self` - Active infinite world ready for rendering and physics.
    pub fn new(seed: u32, preload_radius: i32) -> Self {
        Self::new_with_gen(seed, WorldGenType::Normal, preload_radius)
    }

    /// Creates a new multi-threaded infinite world using a specific [`WorldGenType`] preset.
    ///
    /// # Arguments
    ///
    /// - `u32` - Deterministic world generation seed.
    /// - `WorldGenType` - Procedural terrain generation preset (`Normal`, `Flat`, or `Amplified`).
    /// - `i32` - Initial preload radius in chunks.
    ///
    /// # Returns
    ///
    /// - `Self` - Active infinite world ready for rendering and physics.
    pub fn new_with_gen(seed: u32, gen_type: WorldGenType, preload_radius: i32) -> Self {
        let (_res_tx, res_rx): ChunkResultChannel = channel();
        #[cfg(not(target_arch = "wasm32"))]
        let (req_tx, worker_count, workers): (
            Option<Sender<ChunkCoord>>,
            usize,
            Vec<JoinHandle<()>>,
        ) = {
            let (tx_req, req_rx): (Sender<ChunkCoord>, Receiver<ChunkCoord>) = channel();
            let shared_rx: Arc<Mutex<Receiver<ChunkCoord>>> = Arc::new(Mutex::new(req_rx));
            let count: usize = available_parallelism()
                .map(|n: NonZeroUsize| n.get().saturating_sub(1).clamp(4, 8))
                .unwrap_or(4);
            let mut pool: Vec<JoinHandle<()>> = Vec::with_capacity(count);
            for _ in 0..count {
                let rx: Arc<Mutex<Receiver<ChunkCoord>>> = Arc::clone(&shared_rx);
                let tx: Sender<(ChunkCoord, Arc<Chunk>)> = _res_tx.clone();
                pool.push(spawn(move || {
                    loop {
                        let coord: ChunkCoord = {
                            let guard: MutexGuard<'_, Receiver<ChunkCoord>> = match rx.lock() {
                                Ok(g) => g,
                                Err(_) => break,
                            };
                            match guard.recv() {
                                Ok(c) => c,
                                Err(_) => break,
                            }
                        };
                        let chunk: Arc<Chunk> =
                            Arc::new(build_full_chunk_with_gen(coord, seed, gen_type));
                        if tx.send((coord, chunk)).is_err() {
                            break;
                        }
                    }
                }));
            }
            (Some(tx_req), count, pool)
        };
        #[cfg(target_arch = "wasm32")]
        let (req_tx, workers): (Option<Sender<ChunkCoord>>, Vec<JoinHandle<()>>) =
            (None, Vec::new());
        let mut world: Self = Self {
            seed,
            gen_type,
            render_radius: if cfg!(any(target_os = "ios", target_os = "android")) {
                5
            } else if cfg!(target_arch = "wasm32") {
                10
            } else {
                16
            },
            chunks: HashMap::new(),
            modified_blocks: HashMap::new(),
            in_flight: HashSet::new(),
            dirty_chunks: HashSet::new(),
            world_revision: 1,
            primed_tnt: Vec::new(),
            req_tx,
            res_rx,
            workers,
        };
        let max_preload: i32 = if cfg!(target_arch = "wasm32") { 4 } else { 12 };
        let r: i32 = preload_radius.clamp(1, max_preload);
        let mut initial_coords: Vec<ChunkCoord> = Vec::new();
        for dz in -r..=r {
            for dx in -r..=r {
                initial_coords.push(ChunkCoord::new(dx, dz));
            }
        }
        initial_coords
            .sort_by_key(|c: &ChunkCoord| c.get_cx() * c.get_cx() + c.get_cz() * c.get_cz());
        #[cfg(target_arch = "wasm32")]
        let built_chunks: Vec<(ChunkCoord, Arc<Chunk>)> = initial_coords
            .into_iter()
            .map(|coord: ChunkCoord| {
                (
                    coord,
                    Arc::new(build_full_chunk_with_gen(coord, seed, gen_type)),
                )
            })
            .collect();
        #[cfg(not(target_arch = "wasm32"))]
        let built_chunks: Vec<(ChunkCoord, Arc<Chunk>)> = if initial_coords.len() >= 4 {
            let group_size: usize = initial_coords.len().div_ceil(worker_count);
            scope(|s: &Scope<'_, '_>| {
                let mut handles: Vec<ChunkBatchHandle<'_>> = Vec::new();
                for group in initial_coords.chunks(group_size) {
                    handles.push(s.spawn(move || {
                        group
                            .iter()
                            .map(|coord: &ChunkCoord| {
                                (
                                    *coord,
                                    Arc::new(build_full_chunk_with_gen(*coord, seed, gen_type)),
                                )
                            })
                            .collect::<Vec<(ChunkCoord, Arc<Chunk>)>>()
                    }));
                }
                let mut out: Vec<(ChunkCoord, Arc<Chunk>)> =
                    Vec::with_capacity(initial_coords.len());
                for h in handles {
                    if let Ok(mut part) = h.join() {
                        out.append(&mut part);
                    }
                }
                out
            })
        } else {
            initial_coords
                .into_iter()
                .map(|coord: ChunkCoord| {
                    (
                        coord,
                        Arc::new(build_full_chunk_with_gen(coord, seed, gen_type)),
                    )
                })
                .collect()
        };
        for (coord, chunk) in built_chunks {
            let _: Option<Arc<Chunk>> = world.get_mut_chunks().insert(coord, chunk);
            let _: bool = world.get_mut_dirty_chunks().insert(coord);
        }
        world
    }

    /// Streams newly generated chunks around the player and evicts distant chunks.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Current player world position.
    ///
    /// # Returns
    ///
    /// - `Vec<ChunkCoord>` - Chunk coordinates needing mesh rebuilds.
    pub(crate) fn update_streaming(&mut self, player_pos: [f32; 3]) -> Vec<ChunkCoord> {
        self.update_streaming_with_look(player_pos, [0.0, 0.0])
    }

    /// Streams chunks prioritizing the player's forward flight cone and re-applying saved block deltas.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Current player world position.
    /// - `[f32; 2]` - Horizontal look/flight direction `(fx, fz)` used for forward look-ahead priority.
    ///
    /// # Returns
    ///
    /// - `Vec<ChunkCoord>` - Chunk coordinates needing mesh rebuilds.
    pub(crate) fn update_streaming_with_look(
        &mut self,
        player_pos: [f32; 3],
        forward_xz: [f32; 2],
    ) -> Vec<ChunkCoord> {
        let mut updated: Vec<ChunkCoord> = Vec::new();
        let center: ChunkCoord = ChunkCoord::from_world_pos(player_pos[0], player_pos[2]);
        let r: i32 = self.get_render_radius();
        let flen: f32 = forward_xz[0].hypot(forward_xz[1]);
        let (fx, fz): (f32, f32) = if flen > 1e-3 {
            (forward_xz[0] / flen, forward_xz[1] / flen)
        } else {
            (0.0, 0.0)
        };
        #[cfg(target_arch = "wasm32")]
        {
            let seed: u32 = self.get_seed();
            let gen_type: WorldGenType = self.get_gen_type();
            let mut missing: Vec<(f32, ChunkCoord)> = Vec::new();
            for dz in -r..=r {
                for dx in -r..=r {
                    if dx * dx + dz * dz > r * r + r {
                        continue;
                    }
                    let c: ChunkCoord = ChunkCoord::new(center.get_cx() + dx, center.get_cz() + dz);
                    if !self.get_chunks().contains_key(&c) {
                        let dot: f32 = dx as f32 * fx + dz as f32 * fz;
                        let score: f32 = (dx * dx + dz * dz) as f32 - dot * 8.0;
                        missing.push((score, c));
                    }
                }
            }
            missing.sort_by(|a: &(f32, ChunkCoord), b: &(f32, ChunkCoord)| a.0.total_cmp(&b.0));
            for (_, coord) in missing.into_iter().take(WASM_STREAM_CHUNK_BUDGET) {
                let mut raw_chunk: Chunk = build_full_chunk_with_gen(coord, seed, gen_type);
                let _: bool = apply_recorded_deltas_to_chunk(
                    self.get_modified_blocks(),
                    coord,
                    &mut raw_chunk,
                );
                let chunk: Arc<Chunk> = Arc::new(raw_chunk);
                let _: Option<Arc<Chunk>> = self.get_mut_chunks().insert(coord, chunk);
                let _: bool = self.get_mut_dirty_chunks().insert(coord);
                if coord.chebyshev_dist(center) <= 2 {
                    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let nc: ChunkCoord =
                            ChunkCoord::new(coord.get_cx() + dx, coord.get_cz() + dz);
                        if self.get_chunks().contains_key(&nc) {
                            let _: bool = self.get_mut_dirty_chunks().insert(nc);
                        }
                    }
                }
                self.set_world_revision(self.get_world_revision().wrapping_add(1));
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            for _ in 0..128 {
                let recv_item: Option<(ChunkCoord, Arc<Chunk>)> = self.get_res_rx().try_recv().ok();
                let Some((coord, mut chunk)) = recv_item else {
                    break;
                };
                let _: bool = self.get_mut_in_flight().remove(&coord);
                if coord.chebyshev_dist(center) > r + 4 {
                    continue;
                }
                if !self.get_modified_blocks().is_empty() {
                    let _: bool = apply_recorded_deltas_to_chunk(
                        self.get_modified_blocks(),
                        coord,
                        Arc::make_mut(&mut chunk),
                    );
                }
                let _: Option<Arc<Chunk>> = self.get_mut_chunks().insert(coord, chunk);
                let _: bool = self.get_mut_dirty_chunks().insert(coord);
                if coord.chebyshev_dist(center) <= 2 {
                    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let nc: ChunkCoord =
                            ChunkCoord::new(coord.get_cx() + dx, coord.get_cz() + dz);
                        if self.get_chunks().contains_key(&nc) {
                            let _: bool = self.get_mut_dirty_chunks().insert(nc);
                        }
                    }
                }
                self.set_world_revision(self.get_world_revision().wrapping_add(1));
            }
            if self.get_in_flight().len() < WORLD_STREAM_IN_FLIGHT_CAP {
                let mut missing: Vec<(f32, ChunkCoord)> = Vec::new();
                for dz in -r..=r {
                    for dx in -r..=r {
                        if dx * dx + dz * dz > r * r + r {
                            continue;
                        }
                        let c: ChunkCoord =
                            ChunkCoord::new(center.get_cx() + dx, center.get_cz() + dz);
                        if !self.get_chunks().contains_key(&c) && !self.get_in_flight().contains(&c)
                        {
                            let dot: f32 = dx as f32 * fx + dz as f32 * fz;
                            let score: f32 = (dx * dx + dz * dz) as f32 - dot * 8.0;
                            missing.push((score, c));
                        }
                    }
                }
                missing.sort_by(|a: &(f32, ChunkCoord), b: &(f32, ChunkCoord)| a.0.total_cmp(&b.0));
                let cap: usize = WORLD_STREAM_IN_FLIGHT_CAP - self.get_in_flight().len();
                let to_send: Vec<ChunkCoord> = missing
                    .into_iter()
                    .take(cap)
                    .map(|item: (f32, ChunkCoord)| item.1)
                    .collect();
                for c in to_send {
                    let sent: bool = if let Some(tx) = self.try_get_req_tx() {
                        tx.send(c).is_ok()
                    } else {
                        false
                    };
                    if sent {
                        let _: bool = self.get_mut_in_flight().insert(c);
                    }
                }
            }
        }
        let evict_r: i32 = self.get_render_radius() + 4;
        self.get_mut_chunks()
            .retain(|c: &ChunkCoord, _: &mut Arc<Chunk>| c.chebyshev_dist(center) <= evict_r);
        let drained: Vec<ChunkCoord> = self.get_mut_dirty_chunks().drain().collect();
        for c in drained {
            if self.get_chunks().contains_key(&c) {
                updated.push(c);
            }
        }
        updated
    }

    /// Reads the voxel block at world integer coordinates `(x, y, z)`.
    ///
    /// # Arguments
    ///
    /// - `i32` - World X coordinate.
    /// - `i32` - World Y coordinate.
    /// - `i32` - World Z coordinate.
    ///
    /// # Returns
    ///
    /// - `BlockId` - Block variant at `(x, y, z)`.
    pub fn get_block(&self, x: i32, y: i32, z: i32) -> BlockId {
        if y < 0 || y >= CHUNK_HEIGHT as i32 {
            return BlockId::Air;
        }
        let coord: ChunkCoord = ChunkCoord::from_world_block(x, z);
        let Some(chunk) = self.get_chunks().get(&coord) else {
            return BlockId::Air;
        };
        let lx: usize = x.rem_euclid(CHUNK_SIZE as i32) as usize;
        let lz: usize = z.rem_euclid(CHUNK_SIZE as i32) as usize;
        chunk.get_block(lx, y as usize, lz)
    }

    /// Reads the fluid level metadata byte at world integer coordinates `(x, y, z)`.
    ///
    /// # Arguments
    ///
    /// - `i32` - World X coordinate.
    /// - `i32` - World Y coordinate.
    /// - `i32` - World Z coordinate.
    ///
    /// # Returns
    ///
    /// - `u8` - Fluid level byte.
    pub fn get_fluid_level(&self, x: i32, y: i32, z: i32) -> u8 {
        if y < 0 || y >= CHUNK_HEIGHT as i32 {
            return 0;
        }
        let coord: ChunkCoord = ChunkCoord::from_world_block(x, z);
        let Some(chunk) = self.get_chunks().get(&coord) else {
            return 0;
        };
        let lx: usize = x.rem_euclid(CHUNK_SIZE as i32) as usize;
        let lz: usize = z.rem_euclid(CHUNK_SIZE as i32) as usize;
        chunk.get_fluid_level(lx, y as usize, lz)
    }

    /// Queries the `(skylight, block_light)` voxel lighting levels in `0..=15` at `(wx, wy, wz)`.
    ///
    /// # Arguments
    ///
    /// - `i32` - World X coordinate.
    /// - `i32` - World Y coordinate.
    /// - `i32` - World Z coordinate.
    ///
    /// # Returns
    ///
    /// - `(u8, u8)` - Skylight and block-light levels with cross-chunk continuity.
    pub fn light_at(&self, wx: i32, wy: i32, wz: i32) -> (u8, u8) {
        if wy < 0 {
            return (0, 0);
        }
        if wy >= CHUNK_HEIGHT as i32 {
            return (LIGHT_MAX_LEVEL, 0);
        }
        let coord: ChunkCoord = ChunkCoord::from_world_block(wx, wz);
        let lx: i32 = wx.rem_euclid(CHUNK_SIZE as i32);
        let lz: i32 = wz.rem_euclid(CHUNK_SIZE as i32);
        let mut grid: [[Option<&Chunk>; 3]; 3] = [[None; 3]; 3];
        for dx in -1..=1_i32 {
            for dz in -1..=1_i32 {
                let c: ChunkCoord = ChunkCoord::new(coord.get_cx() + dx, coord.get_cz() + dz);
                grid[(dx + 1) as usize][(dz + 1) as usize] = self
                    .get_chunks()
                    .get(&c)
                    .map(|arc: &Arc<Chunk>| arc.as_ref());
            }
        }
        sample_cross_chunk_light_refs(&grid, lx, wy, lz)
    }

    /// Sets the voxel block at `(x, y, z)` with default fluid level `0`.
    ///
    /// # Arguments
    ///
    /// - `i32` - World X coordinate.
    /// - `i32` - World Y coordinate.
    /// - `i32` - World Z coordinate.
    /// - `BlockId` - New block variant.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the voxel changed.
    pub fn set_block(&mut self, x: i32, y: i32, z: i32, block: BlockId) -> bool {
        self.set_fluid_block(x, y, z, block, 0)
    }

    /// Sets a voxel block and fluid level byte, recording persistent deltas and dirtying affected chunks.
    ///
    /// # Arguments
    ///
    /// - `i32` - World X coordinate.
    /// - `i32` - World Y coordinate.
    /// - `i32` - World Z coordinate.
    /// - `BlockId` - New block variant.
    /// - `u8` - Fluid level metadata byte.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the voxel or fluid level changed.
    pub fn set_fluid_block(
        &mut self,
        x: i32,
        y: i32,
        z: i32,
        block: BlockId,
        fluid_level: u8,
    ) -> bool {
        if y < 0 || y >= CHUNK_HEIGHT as i32 {
            return false;
        }
        let coord: ChunkCoord = ChunkCoord::from_world_block(x, z);
        let lx: usize = x.rem_euclid(CHUNK_SIZE as i32) as usize;
        let lz: usize = z.rem_euclid(CHUNK_SIZE as i32) as usize;
        let old_block: BlockId = self.get_block(x, y, z);
        let changed: bool = if let Some(arc_chunk) = self.get_mut_chunks().get_mut(&coord) {
            Arc::make_mut(arc_chunk).set_block_with_fluid(lx, y as usize, lz, block, fluid_level)
        } else {
            false
        };
        if changed {
            let stored_lvl: u8 = if block.is_liquid() { fluid_level } else { 0 };
            let _: Option<(BlockId, u8)> = self
                .get_mut_modified_blocks()
                .insert([x, y, z], (block, stored_lvl));
            let _: bool = self.get_mut_dirty_chunks().insert(coord);
            let light_changed: bool = old_block.light_opacity() != block.light_opacity()
                || old_block.light_emission() != block.light_emission();
            let margin: usize = if light_changed {
                CROSS_CHUNK_LIGHT_DIRTY_MARGIN
            } else {
                0
            };
            if lx <= margin {
                let _: bool = self
                    .get_mut_dirty_chunks()
                    .insert(ChunkCoord::new(coord.get_cx() - 1, coord.get_cz()));
            }
            if lx + margin >= CHUNK_SIZE - 1 {
                let _: bool = self
                    .get_mut_dirty_chunks()
                    .insert(ChunkCoord::new(coord.get_cx() + 1, coord.get_cz()));
            }
            if lz <= margin {
                let _: bool = self
                    .get_mut_dirty_chunks()
                    .insert(ChunkCoord::new(coord.get_cx(), coord.get_cz() - 1));
            }
            if lz + margin >= CHUNK_SIZE - 1 {
                let _: bool = self
                    .get_mut_dirty_chunks()
                    .insert(ChunkCoord::new(coord.get_cx(), coord.get_cz() + 1));
            }
            self.set_world_revision(self.get_world_revision().wrapping_add(1));
        }
        changed
    }

    /// Exports all recorded persistent gameplay block edits in deterministic coordinate order.
    ///
    /// # Returns
    ///
    /// - `Vec<([i32; 3], BlockId, u8)>` - Sorted list of modified coordinates, blocks, and fluid levels.
    pub fn export_deltas(&self) -> Vec<([i32; 3], BlockId, u8)> {
        let mut out: Vec<([i32; 3], BlockId, u8)> = self
            .get_modified_blocks()
            .iter()
            .map(|(pos, &(block, lvl)): (&[i32; 3], &(BlockId, u8))| (*pos, block, lvl))
            .collect();
        out.sort_unstable_by_key(|entry: &([i32; 3], BlockId, u8)| entry.0);
        out
    }

    /// Applies saved block deltas to currently loaded chunks and queues them for future chunk loads.
    ///
    /// # Arguments
    ///
    /// - `&[([i32; 3], BlockId, u8)]` - Saved block and fluid edit records to apply.
    pub fn apply_deltas(&mut self, deltas: &[([i32; 3], BlockId, u8)]) {
        let mut grouped: ChunkDeltaBatch = HashMap::new();
        for &(pos, block, fluid_level) in deltas {
            if pos[1] < 0 || pos[1] >= CHUNK_HEIGHT as i32 {
                continue;
            }
            let stored_lvl: u8 = if block.is_liquid() { fluid_level } else { 0 };
            let _: Option<(BlockId, u8)> = self
                .get_mut_modified_blocks()
                .insert(pos, (block, stored_lvl));
            let coord: ChunkCoord = ChunkCoord::from_world_block(pos[0], pos[2]);
            if self.get_chunks().contains_key(&coord) {
                let lx: usize = pos[0].rem_euclid(CHUNK_SIZE as i32) as usize;
                let lz: usize = pos[2].rem_euclid(CHUNK_SIZE as i32) as usize;
                grouped.entry(coord).or_default().push((
                    lx,
                    pos[1] as usize,
                    lz,
                    block,
                    stored_lvl,
                ));
            }
        }
        for (coord, edits) in grouped {
            if let Some(arc_chunk) = self.get_mut_chunks().get_mut(&coord) {
                let chunk: &mut Chunk = Arc::make_mut(arc_chunk);
                for (lx, y, lz, block, fluid_level) in edits {
                    chunk.set_block_and_fluid_raw(lx, y, lz, block, fluid_level);
                }
                chunk.rebuild_metadata();
                chunk.set_revision(chunk.get_revision().wrapping_add(1));
                let _: bool = self.get_mut_dirty_chunks().insert(coord);
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let nc: ChunkCoord = ChunkCoord::new(coord.get_cx() + dx, coord.get_cz() + dz);
                    if self.get_chunks().contains_key(&nc) {
                        let _: bool = self.get_mut_dirty_chunks().insert(nc);
                    }
                }
                self.set_world_revision(self.get_world_revision().wrapping_add(1));
            }
        }
    }

    /// Returns whether the voxel at `(x, y, z)` is solid for collision purposes.
    ///
    /// # Arguments
    ///
    /// - `i32` - World X coordinate.
    /// - `i32` - World Y coordinate.
    /// - `i32` - World Z coordinate.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if solid.
    pub fn is_solid(&self, x: i32, y: i32, z: i32) -> bool {
        self.get_block(x, y, z).is_solid()
    }

    /// Returns the scenic lakeside spawn position guaranteed clear above sea level.
    ///
    /// # Returns
    ///
    /// - `[f32; 3]` - World-space spawn coordinates.
    pub fn spawn_position(&self) -> [f32; 3] {
        let sx: i32 = 12;
        let sz: i32 = 5;
        let sy: i32 = self.surface_y(sx, sz).max(SEA_LEVEL + 1);
        [sx as f32 + 0.5, sy as f32 + 1.05, sz as f32 + 0.5]
    }

    /// Queries the biome at world column `(x, z)`.
    ///
    /// # Arguments
    ///
    /// - `i32` - World X coordinate.
    /// - `i32` - World Z coordinate.
    ///
    /// # Returns
    ///
    /// - `BiomeId` - Biome classification at `(x, z)`.
    pub(crate) fn biome_at(&self, x: i32, z: i32) -> BiomeId {
        let coord: ChunkCoord = ChunkCoord::from_world_block(x, z);
        if let Some(chunk) = self.get_chunks().get(&coord) {
            chunk.biome_at(
                x.rem_euclid(CHUNK_SIZE as i32) as usize,
                z.rem_euclid(CHUNK_SIZE as i32) as usize,
            )
        } else {
            sample_biome_with_gen(x, z, self.get_seed(), self.get_gen_type())
        }
    }

    /// Queries the highest solid standing surface Y at world column `(x, z)`.
    ///
    /// # Arguments
    ///
    /// - `i32` - World X coordinate.
    /// - `i32` - World Z coordinate.
    ///
    /// # Returns
    ///
    /// - `i32` - Surface Y coordinate.
    pub(crate) fn surface_y(&self, x: i32, z: i32) -> i32 {
        let coord: ChunkCoord = ChunkCoord::from_world_block(x, z);
        if let Some(chunk) = self.get_chunks().get(&coord) {
            chunk.surface_y(
                x.rem_euclid(CHUNK_SIZE as i32) as usize,
                z.rem_euclid(CHUNK_SIZE as i32) as usize,
            )
        } else {
            SEA_LEVEL + 2
        }
    }

    /// Returns the number of currently loaded chunks.
    ///
    /// # Returns
    ///
    /// - `usize` - Loaded chunk count.
    pub(crate) fn loaded_chunk_count(&self) -> usize {
        self.get_chunks().len()
    }

    /// Builds a 3x3 chunk lighting snapshot around `coord` when loaded.
    ///
    /// # Arguments
    ///
    /// - `ChunkCoord` - Center chunk coordinate.
    ///
    /// # Returns
    ///
    /// - `Option<LightSnapshot>` - Snapshot if the center chunk is loaded.
    pub fn light_snapshot(&self, coord: ChunkCoord) -> Option<LightSnapshot> {
        if !self.get_chunks().contains_key(&coord) {
            return None;
        }
        let mut neighbors: [[Option<Arc<Chunk>>; 3]; 3] = Default::default();
        for dx in -1..=1_i32 {
            for dz in -1..=1_i32 {
                let c: ChunkCoord = ChunkCoord::new(coord.get_cx() + dx, coord.get_cz() + dz);
                neighbors[(dx + 1) as usize][(dz + 1) as usize] =
                    self.get_chunks().get(&c).cloned();
            }
        }
        Some(LightSnapshot::build(coord, neighbors))
    }

    /// Collects all emissive blocks within `max_dist` of `center`.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - World-space center point.
    /// - `f32` - Maximum Euclidean search radius in blocks.
    ///
    /// # Returns
    ///
    /// - `Vec<([i32; 3], BlockId)>` - Matching emissive block coordinates and types.
    pub(crate) fn collect_nearby_emissives(
        &self,
        center: [f32; 3],
        max_dist: f32,
    ) -> Vec<([i32; 3], BlockId)> {
        let max_d2: f32 = max_dist * max_dist;
        let cc: ChunkCoord = ChunkCoord::from_world_pos(center[0], center[2]);
        let r: i32 = (max_dist / CHUNK_SIZE as f32).ceil() as i32 + 1;
        let mut out: Vec<([i32; 3], BlockId)> = Vec::new();
        for dz in -r..=r {
            for dx in -r..=r {
                let coord: ChunkCoord = ChunkCoord::new(cc.get_cx() + dx, cc.get_cz() + dz);
                let Some(chunk) = self.get_chunks().get(&coord) else {
                    continue;
                };
                let (ox, oz): (i32, i32) = coord.world_origin();
                for &[lx, y, lz] in chunk.get_emissives() {
                    let wx: i32 = ox + lx as i32;
                    let wy: i32 = y as i32;
                    let wz: i32 = oz + lz as i32;
                    let d2: f32 = (wx as f32 + 0.5 - center[0]).powi(2)
                        + (wy as f32 + 0.5 - center[1]).powi(2)
                        + (wz as f32 + 0.5 - center[2]).powi(2);
                    if d2 <= max_d2 {
                        let b: BlockId = chunk.get_block(lx as usize, y as usize, lz as usize);
                        if b.is_emissive() {
                            out.push(([wx, wy, wz], b));
                        }
                    }
                }
            }
        }
        out
    }

    /// Casts a 3D DDA ray and returns the first non-air, non-liquid block hit.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Ray origin in world coordinates.
    /// - `[f32; 3]` - Ray direction vector.
    /// - `f32` - Maximum ray distance in blocks.
    ///
    /// # Returns
    ///
    /// - `Option<RaycastHit>` - Nearest hit block and surface normal.
    pub fn raycast_target(
        &self,
        origin: [f32; 3],
        dir: [f32; 3],
        max_dist: f32,
    ) -> Option<RaycastHit> {
        let len: f32 = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
        if len < 1e-6 {
            return None;
        }
        let d: [f32; 3] = [dir[0] / len, dir[1] / len, dir[2] / len];
        let mut bx: i32 = origin[0].floor() as i32;
        let mut by: i32 = origin[1].floor() as i32;
        let mut bz: i32 = origin[2].floor() as i32;
        let step_x: i32 = if d[0] >= 0.0 { 1 } else { -1 };
        let step_y: i32 = if d[1] >= 0.0 { 1 } else { -1 };
        let step_z: i32 = if d[2] >= 0.0 { 1 } else { -1 };
        let t_delta_x: f32 = if d[0].abs() > 1e-6 {
            (1.0 / d[0]).abs()
        } else {
            f32::INFINITY
        };
        let t_delta_y: f32 = if d[1].abs() > 1e-6 {
            (1.0 / d[1]).abs()
        } else {
            f32::INFINITY
        };
        let t_delta_z: f32 = if d[2].abs() > 1e-6 {
            (1.0 / d[2]).abs()
        } else {
            f32::INFINITY
        };
        let mut t_max_x: f32 = if d[0] > 1e-6 {
            ((bx + 1) as f32 - origin[0]) / d[0]
        } else if d[0] < -1e-6 {
            (origin[0] - bx as f32) / -d[0]
        } else {
            f32::INFINITY
        };
        let mut t_max_y: f32 = if d[1] > 1e-6 {
            ((by + 1) as f32 - origin[1]) / d[1]
        } else if d[1] < -1e-6 {
            (origin[1] - by as f32) / -d[1]
        } else {
            f32::INFINITY
        };
        let mut t_max_z: f32 = if d[2] > 1e-6 {
            ((bz + 1) as f32 - origin[2]) / d[2]
        } else if d[2] < -1e-6 {
            (origin[2] - bz as f32) / -d[2]
        } else {
            f32::INFINITY
        };
        let mut normal: [i32; 3] = [0; 3];
        let mut dist: f32 = 0.0;
        for _ in 0..160 {
            if dist > max_dist {
                break;
            }
            let block: BlockId = self.get_block(bx, by, bz);
            if !block.is_air() && !block.is_liquid() {
                return Some(RaycastHit::new([bx, by, bz], normal, dist, block));
            }
            if t_max_x < t_max_y && t_max_x < t_max_z {
                dist = t_max_x;
                t_max_x += t_delta_x;
                bx += step_x;
                normal = [-step_x, 0, 0];
            } else if t_max_y < t_max_z {
                dist = t_max_y;
                t_max_y += t_delta_y;
                by += step_y;
                normal = [0, -step_y, 0];
            } else {
                dist = t_max_z;
                t_max_z += t_delta_z;
                bz += step_z;
                normal = [0, 0, -step_z];
            }
        }
        None
    }

    /// Ignites a TNT block at `(x, y, z)` if present and not already primed.
    ///
    /// # Arguments
    ///
    /// - `i32` - World X coordinate.
    /// - `i32` - World Y coordinate.
    /// - `i32` - World Z coordinate.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if TNT was newly ignited.
    pub fn ignite_tnt(&mut self, x: i32, y: i32, z: i32) -> bool {
        if self.get_block(x, y, z) != BlockId::Tnt {
            return false;
        }
        let pos: [i32; 3] = [x, y, z];
        if self
            .get_primed_tnt()
            .iter()
            .any(|t: &PrimedTnt| *t.get_pos() == pos)
        {
            return false;
        }
        self.get_mut_primed_tnt().push(PrimedTnt::new(pos, 2.2));
        true
    }

    /// Returns whether a primed TNT block at `(x, y, z)` is currently on its bright flash phase.
    ///
    /// # Arguments
    ///
    /// - `i32` - World X coordinate.
    /// - `i32` - World Y coordinate.
    /// - `i32` - World Z coordinate.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when flashing.
    pub(crate) fn is_tnt_flashing(&self, x: i32, y: i32, z: i32) -> bool {
        self.get_primed_tnt()
            .iter()
            .find(|t: &&PrimedTnt| *t.get_pos() == [x, y, z])
            .is_some_and(|t: &PrimedTnt| ((t.get_fuse() * 10.0) as i32) % 2 == 0)
    }

    /// Advances all primed TNT fuses by `dt` and returns detonated block positions.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    ///
    /// # Returns
    ///
    /// - `Vec<[i32; 3]>` - World coordinates of TNT blocks that detonated.
    pub fn take_detonated_tnt(&mut self, dt: f32) -> Vec<[i32; 3]> {
        let mut detonated: Vec<[i32; 3]> = Vec::new();
        self.get_mut_primed_tnt().retain_mut(|t: &mut PrimedTnt| {
            t.set_fuse(t.get_fuse() - dt);
            if t.get_fuse() <= 0.0 {
                detonated.push(*t.get_pos());
                false
            } else {
                true
            }
        });
        detonated
    }
}

/// Implements [`Drop`] for [`InfiniteWorld`].
impl Drop for InfiniteWorld {
    /// Signals background chunk worker threads to exit and joins them cleanly.
    fn drop(&mut self) {
        let _: Option<Sender<ChunkCoord>> = self.get_mut_req_tx().take();
        let workers: Vec<JoinHandle<()>> = take(self.get_mut_workers());
        for w in workers {
            let _: Result<(), Box<dyn Any + Send>> = w.join();
        }
    }
}
