use super::*;

impl<'a> DynamicPbrFrame<'a> {
    /// Creates a new per-frame instanced PBR collector with a fresh material cache.
    ///
    /// # Arguments
    ///
    /// - `&'a mut Vec<GpuPbrInstance3D>` - Destination instance buffer.
    /// - `&'a mut Vec<GpuPbrDrawBatch>` - Destination draw batch buffer.
    /// - `&'a mut Vec<GpuMaterialData3D>` - Destination material buffer.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized per-frame collector.
    pub(crate) fn new(
        instances: &'a mut Vec<GpuPbrInstance3D>,
        batches: &'a mut Vec<GpuPbrDrawBatch>,
        materials: &'a mut Vec<GpuMaterialData3D>,
    ) -> Self {
        Self {
            instances,
            batches,
            materials,
            color_mat_cache: HashMap::with_capacity(48),
        }
    }

    /// Resolves or creates a deduplicated opaque solid-color PBR material for dynamic entities and tools.
    ///
    /// # Arguments
    ///
    /// - `[u8; 3]` - Linear-ish sRGB color `[r, g, b]`.
    /// - `[u8; 3]` - PBR finish `[metallic_u8, roughness_u8, emissive_u8]`.
    ///
    /// # Returns
    ///
    /// - `u32` - Assigned material index in the frame material buffer.
    pub(crate) fn resolve_solid_material(&mut self, rgb: [u8; 3], pbr_finish: [u8; 3]) -> u32 {
        self.resolve_color_material([rgb[0], rgb[1], rgb[2], 255], pbr_finish)
    }

    /// Resolves or creates a deduplicated opaque or alpha-blended color PBR material for dynamic visuals.
    ///
    /// # Arguments
    ///
    /// - `[u8; 4]` - sRGB color and opacity `[r, g, b, a]`.
    /// - `[u8; 3]` - PBR finish `[metallic_u8, roughness_u8, emissive_u8]`.
    ///
    /// # Returns
    ///
    /// - `u32` - Assigned material index in the frame material buffer.
    pub(crate) fn resolve_color_material(&mut self, rgba: [u8; 4], pbr_finish: [u8; 3]) -> u32 {
        let key: ColorMatKey = (
            rgba[0],
            rgba[1],
            rgba[2],
            rgba[3],
            pbr_finish[0],
            pbr_finish[1],
            pbr_finish[2],
        );
        if let Some(&idx) = self.get_color_mat_cache().get(&key) {
            return idx;
        }
        let r: f32 = (rgba[0] as f32 / 255.0).powf(2.2);
        let g: f32 = (rgba[1] as f32 / 255.0).powf(2.2);
        let b: f32 = (rgba[2] as f32 / 255.0).powf(2.2);
        let a: f32 = rgba[3] as f32 / 255.0;
        let metallic: f32 = pbr_finish[0] as f32 / 255.0;
        let roughness: f32 = (pbr_finish[1] as f32 / 255.0).clamp(0.06, 1.0);
        let emissive_s: f32 = (pbr_finish[2] as f32 / 255.0) * 3.2;
        let mut mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
        mat.set_base_color_factor([r, g, b, a]);
        mat.set_metallic_factor(metallic);
        mat.set_roughness_factor(roughness);
        if emissive_s > 0.01 {
            mat.set_emissive_factor([r * emissive_s, g * emissive_s, b * emissive_s]);
        }
        if rgba[3] < 255 {
            mat.set_alpha_mode(AlphaMode3D::Blend);
            mat.set_double_sided(true);
        } else {
            mat.set_alpha_mode(AlphaMode3D::Opaque);
        }
        let idx: u32 = self.get_materials().len() as u32;
        self.get_mut_materials().push(mat.to_gpu_data());
        let _: Option<u32> = self.get_mut_color_mat_cache().insert(key, idx);
        idx
    }

    /// Appends pulsating segmented magenta-white healing beams linking End Crystals to the Ender Dragon.
    ///
    /// # Arguments
    ///
    /// - `&[([f32; 3], [f32; 3])]` - World-space `(crystal_pos, dragon_pos)` beam endpoint pairs.
    /// - `f32` - Continuous animation clock in seconds.
    pub fn append_crystal_healing_beams(&mut self, beams: &[([f32; 3], [f32; 3])], anim_time: f32) {
        append_crystal_healing_beams(beams, anim_time, self);
    }

    /// Appends translucent vertical sky beams above nearby loaded Beacon and Sunstone shrines.
    ///
    /// # Arguments
    ///
    /// - `&InfiniteWorld` - Active voxel world to scan for emissive shrine blocks.
    /// - `[f32; 3]` - Current camera world position.
    /// - `f32` - Continuous animation clock in seconds.
    pub fn append_beacon_sky_beams(
        &mut self,
        world: &InfiniteWorld,
        cam_pos: [f32; 3],
        anim_time: f32,
    ) {
        append_beacon_sky_beams(world, cam_pos, anim_time, self);
    }

    /// Emits an instanced draw of the baked static unit cube using a 4x4 model matrix.
    ///
    /// # Arguments
    ///
    /// - `[f32; 16]` - Column-major world-space 4x4 model transform matrix.
    /// - `u32` - Default material index when `face_mats` is `None`.
    /// - `bool` - Whether alpha-blended translucency sorting is required.
    /// - `Option<[u32; 6]>` - Optional per-face material indices for textured 3D blocks.
    pub(crate) fn emit_unit_cube_instance(
        &mut self,
        model: [f32; 16],
        mat_idx: u32,
        is_translucent: bool,
        face_mats: Option<[u32; 6]>,
    ) {
        let inst_idx: u32 = self.get_instances().len() as u32;
        self.get_mut_instances().push(GpuPbrInstance3D::new(
            model,
            [-0.5, -0.5, -0.5, 0.0],
            [1.0, 1.0, 1.0, 0.0],
            [0, 0, 0, 0],
        ));
        let pso: u8 = if is_translucent {
            PBR_PSO_VARIANT_ALPHA_BLEND
        } else {
            PBR_PSO_VARIANT_OPAQUE
        };
        if let Some(mats) = face_mats {
            for (fi, f_mat) in mats.into_iter().enumerate() {
                let mut b: GpuPbrDrawBatch = GpuPbrDrawBatch::default();
                b.set_index_start((fi as u32) * UNIT_CUBE_FACE_INDEX_COUNT);
                b.set_index_count(UNIT_CUBE_FACE_INDEX_COUNT);
                b.set_base_vertex(0);
                b.set_instance_start(inst_idx);
                b.set_instance_count(1);
                b.set_material_index(f_mat);
                b.set_pso_variant(pso);
                b.set_sort_key(if is_translucent {
                    (1_u64 << 60) | 0xFFFF_FFFF_u64
                } else {
                    f_mat as u64
                });
                b.set_lod_level(0);
                self.get_mut_batches().push(b);
            }
        } else {
            let mut b: GpuPbrDrawBatch = GpuPbrDrawBatch::default();
            b.set_index_start(0);
            b.set_index_count(UNIT_CUBE_INDEX_COUNT);
            b.set_base_vertex(0);
            b.set_instance_start(inst_idx);
            b.set_instance_count(1);
            b.set_material_index(mat_idx);
            b.set_pso_variant(pso);
            b.set_sort_key(if is_translucent {
                (1_u64 << 60) | 0xFFFF_FFFF_u64
            } else {
                mat_idx as u64
            });
            b.set_lod_level(0);
            self.get_mut_batches().push(b);
        }
    }
}

/// Default construction for [`GpuVoxelRenderer`].
impl Default for GpuVoxelRenderer {
    /// Creates an empty placeholder GPU renderer for temporary swaps.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty renderer instance.
    fn default() -> Self {
        Self {
            chunk_meshes: HashMap::new(),
            pending_mesh_queue: Vec::new(),
            pending_mesh_set: HashSet::new(),
            packed_entries: Vec::new(),
            packed_instances: Vec::new(),
            cached_mesh_buffer: Arc::new(GpuPbrMeshBuffer::default()),
            packed_revision: 0,
            buffer_dirty: false,
            force_repack: false,
            repack_cooldown: 0,
            materials: Vec::new(),
            pending_mip_uploads: Vec::new(),
            prev_view_proj: identity_mat4(),
            last_view_proj: identity_mat4(),
            cached_lights: Vec::new(),
            cached_lights_eye: [0.0; 3],
            cached_lights_time: 0.0,
            cached_lights_valid: false,
            cached_lights_dim: DimensionId::Overworld,
            cached_chunk_count: 0,
            chunk_scan_cooldown: 0,
            last_sort_chunk: ChunkCoord::new(0, 0),
            last_sort_forward: [0.0; 2],
            has_sort_chunk: false,
            #[cfg(target_arch = "wasm32")]
            web_submit_frame: 0,
            #[cfg(target_arch = "wasm32")]
            web_upload_cursor: 0,
            #[cfg(target_arch = "wasm32")]
            web_upload_wave: 0,
            #[cfg(target_arch = "wasm32")]
            web_gl_epoch: 0,
        }
    }
}

/// Inherent implementation of [`GpuVoxelRenderer`].
impl GpuVoxelRenderer {
    /// Synthesizes all 120 dedicated seamless procedural PBR materials plus the vertex-colored entity material.
    ///
    /// # Arguments
    ///
    /// - `bool` - When `true`, skips expensive CPU texture synthesis for fast headless unit tests.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized hardware GPU voxel renderer.
    pub fn new(headless: bool) -> Self {
        let (mut materials, pending_mip_uploads): (
            Vec<GpuMaterialData3D>,
            Vec<GpuTextureMipUpload>,
        ) = build_all_pbr_assets(headless);
        let mut entity_mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
        entity_mat.set_name(ENTITY_MAT_NAME.to_string());
        entity_mat.set_base_color_factor([1.0, 1.0, 1.0, 1.0]);
        entity_mat.set_metallic_factor(0.05);
        entity_mat.set_roughness_factor(0.58);
        entity_mat.set_alpha_mode(AlphaMode3D::Opaque);
        materials.push(entity_mat.to_gpu_data());
        Self {
            chunk_meshes: HashMap::new(),
            pending_mesh_queue: Vec::new(),
            pending_mesh_set: HashSet::new(),
            packed_entries: Vec::new(),
            packed_instances: Vec::new(),
            cached_mesh_buffer: Arc::new(GpuPbrMeshBuffer::default()),
            packed_revision: 0,
            buffer_dirty: true,
            force_repack: true,
            repack_cooldown: 0,
            materials,
            pending_mip_uploads,
            prev_view_proj: identity_mat4(),
            last_view_proj: identity_mat4(),
            cached_lights: Vec::new(),
            cached_lights_eye: [0.0; 3],
            cached_lights_time: 0.0,
            cached_lights_valid: false,
            cached_lights_dim: DimensionId::Overworld,
            cached_chunk_count: 0,
            chunk_scan_cooldown: 0,
            last_sort_chunk: ChunkCoord::new(0, 0),
            last_sort_forward: [0.0; 2],
            has_sort_chunk: false,
            #[cfg(target_arch = "wasm32")]
            web_submit_frame: 0,
            #[cfg(target_arch = "wasm32")]
            web_upload_cursor: 0,
            #[cfg(target_arch = "wasm32")]
            web_upload_wave: 0,
            #[cfg(target_arch = "wasm32")]
            web_gl_epoch: web_gl_context_restored_epoch(),
        }
    }

    /// Emits segmented pulsating magenta-white 3D healing beams connecting End Crystals to the Ender Dragon.
    ///
    /// # Arguments
    ///
    /// - `&[([f32; 3], [f32; 3])]` - World-space `(crystal_pos, dragon_pos)` endpoint pairs.
    /// - `f32` - Continuous animation clock in seconds.
    /// - `&mut DynamicPbrFrame<'_>` - Mutable per-frame instanced PBR collector.
    pub fn append_crystal_healing_beams(
        beams: &[([f32; 3], [f32; 3])],
        anim_time: f32,
        frame: &mut DynamicPbrFrame<'_>,
    ) {
        append_crystal_healing_beams(beams, anim_time, frame);
    }

    /// Scans nearby loaded emissive blocks for Beacons or Sunstone shrines and emits vertical sky beams.
    ///
    /// # Arguments
    ///
    /// - `&InfiniteWorld` - Active voxel world reference.
    /// - `[f32; 3]` - Current camera eye world position.
    /// - `f32` - Continuous animation clock in seconds.
    /// - `&mut DynamicPbrFrame<'_>` - Mutable per-frame instanced PBR collector.
    pub fn append_beacon_sky_beams(
        world: &InfiniteWorld,
        cam_pos: [f32; 3],
        anim_time: f32,
        frame: &mut DynamicPbrFrame<'_>,
    ) {
        append_beacon_sky_beams(world, cam_pos, anim_time, frame);
    }

    /// Returns the most recently submitted camera view-projection matrix.
    ///
    /// # Returns
    ///
    /// - `[f32; 16]` - Column-major 4x4 view-projection matrix.
    pub fn last_view_proj(&self) -> [f32; 16] {
        self.get_last_view_proj()
    }

    /// Clears cached chunk meshes and packed super-regions when switching or reloading a world.
    pub(crate) fn clear_world_meshes(&mut self) {
        self.get_mut_chunk_meshes().clear();
        self.get_mut_pending_mesh_queue().clear();
        self.get_mut_pending_mesh_set().clear();
        self.get_mut_packed_entries().clear();
        self.get_mut_packed_instances().clear();
        self.set_buffer_dirty(true);
        self.set_force_repack(true);
        self.set_repack_cooldown(0);
        self.set_cached_lights_valid(false);
        self.set_cached_chunk_count(0);
        self.set_chunk_scan_cooldown(0);
        self.set_has_sort_chunk(false);
    }

    /// Enqueues newly streamed or modified chunks for parallel greedy meshing.
    ///
    /// # Arguments
    ///
    /// - `&[ChunkCoord]` - Chunk coordinates requiring remeshing.
    pub fn mark_chunks_dirty(&mut self, coords: &[ChunkCoord]) {
        if coords.len() <= 5 {
            self.set_force_repack(true);
        }
        for &c in coords {
            if self.get_mut_pending_mesh_set().insert(c) {
                self.get_mut_pending_mesh_queue().push(c);
                self.set_has_sort_chunk(false);
            }
        }
    }

    /// Parallel greedy-meshes dirty chunks across CPU cores and repacks the cached GPU buffer.
    ///
    /// # Arguments
    ///
    /// - `&InfiniteWorld` - World containing loaded chunks.
    /// - `[f32; 3]` - Current camera eye position for nearest-first meshing priority.
    /// - `[f32; 2]` - Current horizontal camera look direction for forward-first tie breaking.
    pub(crate) fn sync_chunk_meshes(
        &mut self,
        world: &InfiniteWorld,
        eye: [f32; 3],
        forward_xz: [f32; 2],
    ) {
        let world_chunk_count: usize = world.get_chunks().len();
        let scan_cd: u8 = self.get_chunk_scan_cooldown().saturating_sub(1);
        self.set_chunk_scan_cooldown(scan_cd);
        let mut enqueued_any: bool = false;
        if world_chunk_count != self.get_cached_chunk_count() || scan_cd == 0 {
            self.set_cached_chunk_count(world_chunk_count);
            self.set_chunk_scan_cooldown(CHUNK_SCAN_INTERVAL);
            let before: usize = self.get_chunk_meshes().len();
            self.get_mut_chunk_meshes()
                .retain(|c: &ChunkCoord, _: &mut ChunkMesh| world.get_chunks().contains_key(c));
            if self.get_chunk_meshes().len() != before {
                self.set_buffer_dirty(true);
            }
            let missing: Vec<ChunkCoord> = world
                .get_chunks()
                .keys()
                .copied()
                .filter(|coord: &ChunkCoord| {
                    let desired_lod: u8 = chunk_mesh_lod_for_distance(*coord, eye);
                    self.get_chunk_meshes()
                        .get(coord)
                        .is_none_or(|mesh: &ChunkMesh| mesh.get_lod_level() != desired_lod)
                })
                .collect();
            for coord in missing {
                if self.get_mut_pending_mesh_set().insert(coord) {
                    self.get_mut_pending_mesh_queue().push(coord);
                    enqueued_any = true;
                }
            }
        }
        let cam_chunk: ChunkCoord = ChunkCoord::from_world_pos(eye[0], eye[2]);
        let forward_len: f32 = forward_xz[0].hypot(forward_xz[1]);
        let sort_forward: [f32; 2] = if forward_len <= 1e-6 {
            [0.0; 2]
        } else {
            [forward_xz[0] / forward_len, forward_xz[1] / forward_len]
        };
        if !self.get_pending_mesh_queue().is_empty() {
            let last_forward: [f32; 2] = self.get_last_sort_forward();
            let forward_changed: bool = (sort_forward[0] - last_forward[0]).abs() > 0.12
                || (sort_forward[1] - last_forward[1]).abs() > 0.12;
            let need_sort: bool = enqueued_any
                || !self.get_has_sort_chunk()
                || cam_chunk != self.get_last_sort_chunk()
                || forward_changed;
            if need_sort {
                self.get_mut_pending_mesh_queue()
                    .sort_by(|a: &ChunkCoord, b: &ChunkCoord| {
                        chunk_stream_priority_score(*b, cam_chunk, sort_forward)
                            .total_cmp(&chunk_stream_priority_score(*a, cam_chunk, sort_forward))
                    });
                self.set_last_sort_chunk(cam_chunk);
                self.set_last_sort_forward(sort_forward);
                self.set_has_sort_chunk(true);
            }
            let budget: usize = {
                #[cfg(any(target_os = "ios", target_os = "android"))]
                {
                    if self.get_packed_entries().is_empty() {
                        MOBILE_FIRST_MESH_BUDGET
                    } else {
                        MOBILE_STREAM_MESH_BUDGET
                    }
                }
                #[cfg(target_arch = "wasm32")]
                {
                    if self.get_packed_entries().is_empty() {
                        WASM_FIRST_MESH_BUDGET
                    } else {
                        WASM_STREAM_MESH_BUDGET
                    }
                }
                #[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
                {
                    if self.get_packed_entries().is_empty() {
                        NATIVE_FIRST_MESH_BUDGET
                    } else {
                        NATIVE_STREAM_MESH_BUDGET
                    }
                }
            };
            let mut batch_jobs: Vec<(ChunkCoord, LightSnapshot, u8)> = Vec::with_capacity(budget);
            while batch_jobs.len() < budget {
                let Some(coord) = self.get_mut_pending_mesh_queue().pop() else {
                    break;
                };
                self.get_mut_pending_mesh_set().remove(&coord);
                if let Some(snap) = world.light_snapshot(coord) {
                    batch_jobs.push((coord, snap, chunk_mesh_lod_for_distance(coord, eye)));
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                for (coord, snap, lod_level) in batch_jobs {
                    let mesh: ChunkMesh = build_chunk_mesh_for_lod(coord, &snap, lod_level);
                    self.get_mut_chunk_meshes().insert(coord, mesh);
                    self.set_buffer_dirty(true);
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            if batch_jobs.len() >= 4 {
                let workers: usize = available_parallelism()
                    .map(|n: NonZeroUsize| n.get().clamp(2, 8))
                    .unwrap_or(4);
                let group_len: usize = batch_jobs.len().div_ceil(workers);
                let built: Vec<(ChunkCoord, ChunkMesh)> = scope(|s: &Scope<'_, '_>| {
                    let mut handles: Vec<ScopedJoinHandle<'_, Vec<(ChunkCoord, ChunkMesh)>>> =
                        Vec::new();
                    for group in batch_jobs.chunks(group_len) {
                        handles.push(s.spawn(move || {
                            group
                                .iter()
                                .map(
                                    |(coord, snap, lod_level): &(ChunkCoord, LightSnapshot, u8)| {
                                        (*coord, build_chunk_mesh_for_lod(*coord, snap, *lod_level))
                                    },
                                )
                                .collect::<Vec<(ChunkCoord, ChunkMesh)>>()
                        }));
                    }
                    let mut out: Vec<(ChunkCoord, ChunkMesh)> =
                        Vec::with_capacity(batch_jobs.len());
                    for h in handles {
                        if let Ok(mut part) = h.join() {
                            out.append(&mut part);
                        }
                    }
                    out
                });
                for (coord, mesh) in built {
                    self.get_mut_chunk_meshes().insert(coord, mesh);
                    self.set_buffer_dirty(true);
                }
            } else {
                for (coord, snap, lod_level) in batch_jobs {
                    let mesh: ChunkMesh = build_chunk_mesh_for_lod(coord, &snap, lod_level);
                    self.get_mut_chunk_meshes().insert(coord, mesh);
                    self.set_buffer_dirty(true);
                }
            }
        }
        let cd: u8 = self.get_repack_cooldown().saturating_sub(1);
        self.set_repack_cooldown(cd);
        let queue_empty: bool = self.get_pending_mesh_queue().is_empty();
        let first_pack: bool = self.get_packed_entries().is_empty();
        let urgent: bool = first_pack || self.get_force_repack();
        let ready: bool = queue_empty || cd == 0;
        let should_repack: bool = self.get_buffer_dirty() && (urgent || ready);
        if should_repack {
            self.repack_static_chunk_buffer();
            self.set_buffer_dirty(false);
            self.set_force_repack(false);
            self.set_repack_cooldown(REPACK_STREAMING_COOLDOWN);
        }
    }

    /// Repacks the baked unit cube plus all cached chunk meshes merged into `4x4` GPU super-regions.
    fn repack_static_chunk_buffer(&mut self) {
        let count: usize = self.get_chunk_meshes().len();
        let mut vertices: Vec<QuantizedVertex3D> = Vec::with_capacity(24 + count * 1400);
        let mut indices: Vec<u32> = Vec::with_capacity(36 + count * 2100);
        append_unit_cube_mesh(&mut vertices, &mut indices);
        let mut regions: HashMap<ChunkCoord, Vec<ChunkCoord>> = HashMap::new();
        for &coord in self.get_chunk_meshes().keys() {
            let rx: i32 = coord.get_cx().div_euclid(REGION_CHUNKS) * REGION_CHUNKS;
            let rz: i32 = coord.get_cz().div_euclid(REGION_CHUNKS) * REGION_CHUNKS;
            regions
                .entry(ChunkCoord::new(rx, rz))
                .or_default()
                .push(coord);
        }
        let mut region_keys: Vec<ChunkCoord> = regions.keys().copied().collect();
        region_keys.sort();
        let region_span_blocks: f32 = (CHUNK_SIZE as i32 * REGION_CHUNKS) as f32;
        let mut instances: Vec<GpuPbrInstance3D> = Vec::with_capacity(region_keys.len());
        let mut entries: Vec<PackedChunkEntry> = Vec::with_capacity(region_keys.len());
        for region_coord in region_keys {
            let Some(mut members) = regions.remove(&region_coord) else {
                continue;
            };
            members.sort();
            let mut mat_buckets: HashMap<(u32, bool), (Vec<QuantizedVertex3D>, Vec<u32>)> =
                HashMap::new();
            let mut region_tris: usize = 0;
            let mut region_chunks: usize = 0;
            for coord in members {
                let Some(mesh) = self.get_chunk_meshes().get(&coord) else {
                    continue;
                };
                if mesh.get_slices().is_empty() {
                    continue;
                }
                region_tris += mesh.get_total_triangles();
                region_chunks += 1;
                let lcx: u32 = coord.get_cx().rem_euclid(REGION_CHUNKS) as u32;
                let lcz: u32 = coord.get_cz().rem_euclid(REGION_CHUNKS) as u32;
                for slice in mesh.get_slices() {
                    let key: (u32, bool) = (
                        slice.get_material_id().index() as u32,
                        slice.get_is_translucent(),
                    );
                    let (b_verts, b_inds): &mut (Vec<QuantizedVertex3D>, Vec<u32>) =
                        mat_buckets.entry(key).or_default();
                    let v_ofs: u32 = b_verts.len() as u32;
                    for v in slice.get_vertices() {
                        let q: [u16; 3] = v.get_pos_q16();
                        let nx: u16 =
                            ((lcx * 65535 + q[0] as u32) / REGION_CHUNKS as u32).min(65535) as u16;
                        let nz: u16 =
                            ((lcz * 65535 + q[2] as u32) / REGION_CHUNKS as u32).min(65535) as u16;
                        b_verts.push(QuantizedVertex3D::new(
                            [nx, q[1], nz],
                            v.get_pad_flags(),
                            v.get_normal_oct(),
                            v.get_tangent_oct_sign(),
                            v.get_uv0_f16(),
                            v.get_color0_rgba8(),
                        ));
                    }
                    for &idx in slice.get_indices() {
                        b_inds.push(v_ofs + idx);
                    }
                }
            }
            if mat_buckets.is_empty() {
                continue;
            }
            let instance_idx: u32 = instances.len() as u32;
            let (ox, oz): (i32, i32) = region_coord.world_origin();
            instances.push(GpuPbrInstance3D::new(
                identity_mat4(),
                [ox as f32, 0.0, oz as f32, 0.0],
                [
                    region_span_blocks,
                    CHUNK_HEIGHT as f32,
                    region_span_blocks,
                    0.0,
                ],
                [0, 0, 0, 0],
            ));
            let mut bucket_keys: Vec<(u32, bool)> = mat_buckets.keys().copied().collect();
            bucket_keys.sort();
            let mut packed_slices: Vec<PackedSliceRange> = Vec::with_capacity(bucket_keys.len());
            for key in bucket_keys {
                let Some((b_verts, b_inds)) = mat_buckets.remove(&key) else {
                    continue;
                };
                if b_inds.is_empty() {
                    continue;
                }
                let base_vertex: u32 = vertices.len() as u32;
                let index_start: u32 = indices.len() as u32;
                vertices.extend_from_slice(&b_verts);
                indices.extend(b_inds.iter().map(|&idx: &u32| base_vertex + idx));
                packed_slices.push(PackedSliceRange::new(
                    key.0,
                    key.1,
                    index_start,
                    b_inds.len() as u32,
                    0,
                ));
            }
            entries.push(PackedChunkEntry::new(
                region_coord,
                instance_idx,
                region_tris,
                region_chunks,
                packed_slices,
            ));
        }
        let next_rev: u64 = self.get_packed_revision().wrapping_add(1).max(1);
        self.set_packed_revision(next_rev);
        let mut buf: GpuPbrMeshBuffer = GpuPbrMeshBuffer::default();
        buf.set_revision(next_rev);
        buf.set_vertices(vertices);
        buf.set_indices(indices);
        buf.set_mesh_bounds_min(vec![[0.0, 0.0, 0.0, 0.0]]);
        buf.set_mesh_bounds_extent(vec![[
            region_span_blocks,
            CHUNK_HEIGHT as f32,
            region_span_blocks,
            0.0,
        ]]);
        self.set_cached_mesh_buffer(Arc::new(buf));
        self.set_packed_instances(instances);
        self.set_packed_entries(entries);
    }

    /// Submits a zero-copy 1:1 native Retina hardware Metal PBR scene pass with frustum culling,
    /// opaque-first / back-to-front translucent sorting, instanced mobs, dropped items, and sculpted 3D held item.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active frame render context.
    /// - `&InfiniteWorld` - World containing chunks and light emitters.
    /// - `&MobSystem` - Active living 3D mob ecosystem.
    /// - `&BallisticsSystem` - Active 3D dropped items, arrows, and wind charge projectiles.
    /// - `SceneRenderParams` - Viewport, camera, atmosphere, and held-item parameters.
    ///
    /// # Returns
    ///
    /// - `RenderStats` - Visible chunk, triangle, and draw-batch counts for this frame.
    pub fn submit(
        &mut self,
        ctx: &mut GameRenderContext<'_>,
        world: &InfiniteWorld,
        mobs: &MobSystem,
        ballistics: &BallisticsSystem,
        params: SceneRenderParams,
    ) -> RenderStats {
        let rig: CameraRig = params.get_rig();
        let eye: [f32; 3] = rig.get_eye();
        let lights_forced: bool = self.get_force_repack();
        let vp_w: f32 = params.get_vp_w();
        let vp_h: f32 = params.get_vp_h();
        let forward: [f32; 3] = params.get_rig().get_forward();
        self.sync_chunk_meshes(world, eye, [forward[0], forward[2]]);
        let scale: f32 = ctx.scale_factor();
        let (target_w, target_h): (u32, u32) = resolve_render_target_dims(vp_w, vp_h, scale);
        let aspect: f32 = (target_w as f32 / target_h.max(1) as f32).max(0.1);
        let eff_fov_y_rad: f32 = compute_effective_fov_y_rad(params.get_fov_deg(), aspect);
        let view_proj: [f32; 16] = build_view_proj(
            eye,
            rig.get_forward(),
            aspect,
            eff_fov_y_rad,
            RENDER_NEAR_PLANE,
            RENDER_FAR_PLANE,
        );
        let prev_vp: [f32; 16] = self.get_prev_view_proj();
        self.set_prev_view_proj(view_proj);
        self.set_last_view_proj(view_proj);
        let dim: DimensionId = world.active_dimension();
        let atmo: AtmosphereParams = compute_atmosphere_for_dimension_underwater(
            dim,
            params.get_time_of_day(),
            params.get_weather(),
            params.get_underwater(),
            params.get_shader_preset(),
            params.get_lightning_flash(),
        );
        let light_eye: [f32; 3] = self.get_cached_lights_eye();
        let ldx: f32 = eye[0] - light_eye[0];
        let ldy: f32 = eye[1] - light_eye[1];
        let ldz: f32 = eye[2] - light_eye[2];
        let light_dist_sq: f32 = ldx * ldx + ldy * ldy + ldz * ldz;
        let light_dt: f32 = (params.get_anim_time() - self.get_cached_lights_time()).abs();
        let refresh_lights: bool = !self.get_cached_lights_valid()
            || dim != self.get_cached_lights_dim()
            || lights_forced
            || light_dist_sq > LIGHT_REFRESH_DIST_SQ
            || light_dt >= LIGHT_REFRESH_INTERVAL;
        if refresh_lights {
            let fresh_lights: Vec<GpuPackedLocalLight> =
                collect_dynamic_lights(world, eye, params.get_anim_time());
            self.set_cached_lights(fresh_lights);
            self.set_cached_lights_eye(eye);
            self.set_cached_lights_time(params.get_anim_time());
            self.set_cached_lights_dim(dim);
            self.set_cached_lights_valid(true);
        }
        let mut pbr: Box<GpuPbrScenePass> = GameRenderContext::take_recycled_pbr_scene_pass();
        pbr.set_target_width(target_w);
        pbr.set_target_height(target_h);
        pbr.set_view_proj(view_proj);
        pbr.set_prev_view_proj(prev_vp);
        pbr.set_camera_pos_exposure([eye[0], eye[1], eye[2], atmo.get_exposure()]);
        let sun_dir: [f32; 3] = atmo.get_sun_dir();
        pbr.set_sun_dir_fog([sun_dir[0], sun_dir[1], sun_dir[2], atmo.get_fog_density()]);
        let sun_color: [f32; 3] = atmo.get_sun_color();
        pbr.set_sun_color_ambient([
            sun_color[0],
            sun_color[1],
            sun_color[2],
            atmo.get_ambient_strength(),
        ]);
        let sky_h: [f32; 3] = atmo.get_sky_horizon();
        pbr.set_sky_horizon_tod([sky_h[0], sky_h[1], sky_h[2], params.get_time_of_day()]);
        let sky_z: [f32; 3] = atmo.get_sky_zenith();
        let agx_flag: f32 = if atmo.get_use_agx() { 1.0 } else { 0.0 };
        pbr.set_sky_zenith_agx([sky_z[0], sky_z[1], sky_z[2], agx_flag]);
        pbr.set_ibl_sh(atmo.get_ibl_sh());
        pbr.get_mut_local_lights().clear();
        pbr.get_mut_local_lights()
            .extend_from_slice(self.get_cached_lights());
        pbr.set_debug_view_mode(0);
        #[cfg(target_arch = "wasm32")]
        {
            let gl_epoch: u32 = web_gl_context_restored_epoch();
            if gl_epoch != self.get_web_gl_epoch() {
                let (_, rebuilt_uploads): (Vec<GpuMaterialData3D>, Vec<GpuTextureMipUpload>) =
                    build_all_pbr_assets(false);
                self.set_pending_mip_uploads(rebuilt_uploads);
                self.set_web_gl_epoch(gl_epoch);
                self.set_web_submit_frame(0);
                self.set_web_upload_cursor(0);
                self.set_web_upload_wave(0);
            }
            let frame_idx: u32 = self.get_web_submit_frame().saturating_add(1);
            self.set_web_submit_frame(frame_idx);
            let total_uploads: usize = self.get_pending_mip_uploads().len();
            let wave: u8 = self.get_web_upload_wave();
            let should_stream: bool = total_uploads > 0
                && ((wave == 0 && frame_idx >= 2)
                    || (wave == 1 && frame_idx >= WEB_MIP_WAVE2_START_FRAME));
            if should_stream {
                let start_idx: usize = self.get_web_upload_cursor().min(total_uploads);
                let end_idx: usize = start_idx
                    .saturating_add(WEB_MIP_BATCH_LIMIT)
                    .min(total_uploads);
                let batch: Vec<GpuTextureMipUpload> =
                    self.get_pending_mip_uploads()[start_idx..end_idx].to_vec();
                pbr.set_texture_uploads(batch);
                if end_idx >= total_uploads {
                    if wave == 0 {
                        self.set_web_upload_wave(1);
                        self.set_web_upload_cursor(0);
                    } else {
                        self.set_web_upload_wave(2);
                        self.set_web_upload_cursor(0);
                        self.set_pending_mip_uploads(Vec::new());
                    }
                } else {
                    self.set_web_upload_cursor(end_idx);
                }
            } else {
                pbr.get_mut_texture_uploads().clear();
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if !self.get_pending_mip_uploads().is_empty() {
            let uploads: Vec<GpuTextureMipUpload> = take(self.get_mut_pending_mip_uploads());
            pbr.set_texture_uploads(uploads);
        } else {
            pbr.get_mut_texture_uploads().clear();
        }
        let mut frame_materials: Vec<GpuMaterialData3D> = take(pbr.get_mut_materials());
        frame_materials.clear();
        frame_materials.extend_from_slice(self.get_materials());
        let mut frame_instances: Vec<GpuPbrInstance3D> = take(pbr.get_mut_instances());
        frame_instances.clear();
        frame_instances.extend_from_slice(self.get_packed_instances());
        let mut frame_batches: Vec<GpuPbrDrawBatch> = take(pbr.get_mut_draw_batches());
        frame_batches.clear();
        let planes: [[f32; 4]; 6] = extract_frustum_planes(&view_proj);
        let mut visible_chunks: usize = 0;
        let mut total_triangles: usize = 0;
        for entry in self.get_packed_entries() {
            if !region_in_frustum(entry.get_coord(), REGION_CHUNKS, &planes) {
                continue;
            }
            visible_chunks += entry.get_chunk_count();
            total_triangles += entry.get_triangles();
            let (ox, oz): (i32, i32) = entry.get_coord().world_origin();
            let half_span: f32 = (CHUNK_SIZE as i32 * REGION_CHUNKS) as f32 * 0.5;
            let cx: f32 = ox as f32 + half_span;
            let cz: f32 = oz as f32 + half_span;
            let dist_sq: f32 = (cx - eye[0]).powi(2) + (cz - eye[2]).powi(2);
            for slice in entry.get_slices() {
                let mut b: GpuPbrDrawBatch = GpuPbrDrawBatch::default();
                b.set_index_start(slice.get_index_start());
                b.set_index_count(slice.get_index_count());
                b.set_base_vertex(slice.get_base_vertex());
                b.set_instance_start(entry.get_instance_idx());
                b.set_instance_count(1);
                b.set_material_index(slice.get_material_index());
                if slice.get_is_translucent() {
                    b.set_pso_variant(PBR_PSO_VARIANT_ALPHA_BLEND);
                    let inv_dist: u64 = 0x0FFF_FFFF_u64.saturating_sub((dist_sq * 4.0) as u64);
                    b.set_sort_key(
                        (1_u64 << 60) | (inv_dist << 8) | slice.get_material_index() as u64,
                    );
                } else {
                    b.set_pso_variant(PBR_PSO_VARIANT_OPAQUE);
                    b.set_sort_key(slice.get_material_index() as u64);
                }
                b.set_lod_level(0);
                frame_batches.push(b);
            }
        }
        let mut dyn_frame: DynamicPbrFrame<'_> = DynamicPbrFrame::new(
            &mut frame_instances,
            &mut frame_batches,
            &mut frame_materials,
        );
        mobs.append_pbr_meshes(eye, &mut dyn_frame);
        append_ballistics_3d_meshes(ballistics, eye, &mut dyn_frame);
        append_dimension_celestial_cues(dim, eye, sun_dir, params.get_anim_time(), &mut dyn_frame);
        append_beacon_sky_beams(world, eye, params.get_anim_time(), &mut dyn_frame);
        if dim == DimensionId::End {
            let mut crystal_beams: Vec<([f32; 3], [f32; 3])> = Vec::new();
            for mob in mobs.get_mobs() {
                if mob.get_kind() == MobKind::EnderDragon && mob.get_health() > 0.0 {
                    let dragon_pos: [f32; 3] = mob.get_pos();
                    for ([cx, cy, cz], blk) in
                        world.collect_nearby_emissives(dragon_pos, END_CRYSTAL_BEAM_RANGE)
                    {
                        if blk == BlockId::EndCrystal {
                            crystal_beams.push((
                                [cx as f32 + 0.5, cy as f32 + 0.65, cz as f32 + 0.5],
                                [dragon_pos[0], dragon_pos[1] + 1.2, dragon_pos[2]],
                            ));
                        }
                    }
                }
            }
            if !crystal_beams.is_empty() {
                append_crystal_healing_beams(
                    &crystal_beams,
                    params.get_anim_time(),
                    &mut dyn_frame,
                );
            }
        }
        if let Some((item, anim)) = params.get_held_item_3d() {
            append_first_person_3d_item(rig, item, anim, aspect, eff_fov_y_rad, &mut dyn_frame);
        }
        frame_batches.sort_unstable_by_key(|b: &GpuPbrDrawBatch| b.get_sort_key());
        let draw_batches: usize = frame_batches.len();
        pbr.set_materials(frame_materials);
        pbr.set_instances(frame_instances);
        pbr.set_draw_batches(frame_batches);
        pbr.set_mesh_buffer(Arc::clone(self.get_cached_mesh_buffer()));
        ctx.submit_gpu_scene_pass(
            Rect::new(0.0, 0.0, vp_w, vp_h),
            DirectGpuScenePass::PbrScene(pbr),
        );
        if let Some(hit) = params.get_target_hit() {
            draw_target_block_wireframe(
                ctx,
                vp_w,
                vp_h,
                &view_proj,
                hit,
                params.get_mining_progress(),
            );
        }
        RenderStats::new(visible_chunks, total_triangles, draw_batches)
    }
}
