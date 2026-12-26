use super::*;

/// Per-frame GPU PBR rendering telemetry counters.
#[derive(Clone, Copy, CustomDebug, Default, Getter, New)]
pub struct RenderStats {
    #[get(type(copy))]
    pub(crate) visible_chunks: usize,
    #[get(type(copy))]
    pub(crate) total_triangles: usize,
    #[get(type(copy))]
    pub(crate) draw_batches: usize,
}

/// Animation parameters for the volumetric 3D first-person held item and forearm.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct HeldItemAnim {
    #[get(type(copy))]
    pub(crate) walk_phase: f32,
    #[get(type(copy))]
    pub(crate) swing_t: f32,
    #[get(type(copy))]
    pub(crate) sprinting: bool,
    #[get(type(copy))]
    pub(crate) anim_time: f32,
    #[get(type(copy))]
    pub(crate) bow_charge: f32,
    #[get(type(copy))]
    pub(crate) equip_t: f32,
}

/// Per-frame parameters for submitting the hardware Metal PBR scene pass.
#[derive(Clone, Copy, CustomDebug, Getter)]
pub struct SceneRenderParams {
    #[get(type(copy))]
    pub(crate) vp_w: f32,
    #[get(type(copy))]
    pub(crate) vp_h: f32,
    #[get(type(copy))]
    pub(crate) rig: CameraRig,
    #[get(type(copy))]
    pub(crate) fov_deg: f32,
    #[get(type(copy))]
    pub(crate) underwater: bool,
    #[get(type(copy))]
    pub(crate) target_hit: Option<RaycastHit>,
    #[get(type(copy))]
    pub(crate) mining_progress: f32,
    #[get(type(copy))]
    pub(crate) time_of_day: f32,
    #[get(type(copy))]
    pub(crate) anim_time: f32,
    #[get(type(copy))]
    pub(crate) weather: WeatherKind,
    #[get(type(copy))]
    pub(crate) shader_preset: ShaderPreset,
    #[get(type(copy))]
    pub(crate) lightning_flash: f32,
    #[get(type(copy))]
    pub(crate) held_item_3d: Option<(HotbarItem, HeldItemAnim)>,
}

/// Mutable handle to per-frame instanced PBR transforms, draw batches, and solid/translucent color materials.
#[derive(Data)]
pub struct DynamicPbrFrame<'a> {
    pub(crate) instances: &'a mut Vec<GpuPbrInstance3D>,
    pub(crate) batches: &'a mut Vec<GpuPbrDrawBatch>,
    pub(crate) materials: &'a mut Vec<GpuMaterialData3D>,
    pub(crate) color_mat_cache: HashMap<ColorMatKey, u32>,
}

#[derive(Clone, Copy, Debug, Getter, New)]
pub(crate) struct PackedSliceRange {
    #[get(type(copy))]
    pub(crate) material_index: u32,
    #[get(type(copy))]
    pub(crate) is_translucent: bool,
    #[get(type(copy))]
    pub(crate) index_start: u32,
    #[get(type(copy))]
    pub(crate) index_count: u32,
    #[get(type(copy))]
    pub(crate) base_vertex: u32,
}

#[derive(Clone, Debug, Getter, New)]
pub(crate) struct PackedChunkEntry {
    #[get(type(copy))]
    pub(crate) coord: ChunkCoord,
    #[get(type(copy))]
    pub(crate) instance_idx: u32,
    #[get(type(copy))]
    pub(crate) triangles: usize,
    #[get(type(copy))]
    pub(crate) chunk_count: usize,
    pub(crate) slices: Vec<PackedSliceRange>,
}

/// Hardware Metal GPU PBR infinite-world renderer with zero-copy cached mesh buffers.
#[derive(CustomDebug, Data)]
pub struct GpuVoxelRenderer {
    pub(crate) chunk_meshes: HashMap<ChunkCoord, ChunkMesh>,
    pub(crate) pending_mesh_queue: Vec<ChunkCoord>,
    pub(crate) pending_mesh_set: HashSet<ChunkCoord>,
    pub(crate) packed_entries: Vec<PackedChunkEntry>,
    pub(crate) packed_instances: Vec<GpuPbrInstance3D>,
    pub(crate) cached_mesh_buffer: Arc<GpuPbrMeshBuffer>,
    #[get(type(copy))]
    pub(crate) packed_revision: u64,
    #[get(type(copy))]
    pub(crate) buffer_dirty: bool,
    #[get(type(copy))]
    pub(crate) force_repack: bool,
    #[get(type(copy))]
    pub(crate) repack_cooldown: u8,
    pub(crate) materials: Vec<GpuMaterialData3D>,
    pub(crate) pending_mip_uploads: Vec<GpuTextureMipUpload>,
    #[get(type(copy))]
    pub(crate) prev_view_proj: [f32; 16],
    #[get(type(copy))]
    pub(crate) last_view_proj: [f32; 16],
    /// Cached nearest dynamic point lights reused across frames.
    pub(crate) cached_lights: Vec<GpuPackedLocalLight>,
    /// Camera eye position at the last dynamic light refresh.
    #[get(type(copy))]
    pub(crate) cached_lights_eye: [f32; 3],
    /// Animation clock timestamp at the last dynamic light refresh.
    #[get(type(copy))]
    pub(crate) cached_lights_time: f32,
    /// Whether the cached dynamic light buffer is valid for reuse.
    #[get(type(copy))]
    pub(crate) cached_lights_valid: bool,
    /// Active dimension captured at the last dynamic light refresh.
    #[get(type(copy))]
    pub(crate) cached_lights_dim: DimensionId,
    /// Last observed loaded world chunk count for scan throttling.
    #[get(type(copy))]
    pub(crate) cached_chunk_count: usize,
    /// Remaining frames until the next periodic missing-chunk scan.
    #[get(type(copy))]
    pub(crate) chunk_scan_cooldown: u8,
    /// Camera chunk coordinate used for the last pending-mesh queue sort.
    #[get(type(copy))]
    pub(crate) last_sort_chunk: ChunkCoord,
    /// Camera look direction used for the last pending-mesh priority sort.
    #[get(type(copy))]
    pub(crate) last_sort_forward: [f32; 2],
    /// Whether `last_sort_chunk` has been initialized.
    #[get(type(copy))]
    pub(crate) has_sort_chunk: bool,
    /// Submitted WebGL2 frame counter used to schedule staggered PBR mip uploads after async shader compile.
    #[cfg(target_arch = "wasm32")]
    #[get(type(copy))]
    pub(crate) web_submit_frame: u32,
    /// Current slice index into `pending_mip_uploads` during WebAssembly staggered texture streaming.
    #[cfg(target_arch = "wasm32")]
    #[get(type(copy))]
    pub(crate) web_upload_cursor: usize,
    /// Active WebAssembly texture upload wave (`0` initial stream, `1` post-compile confirmation, `2` complete).
    #[cfg(target_arch = "wasm32")]
    #[get(type(copy))]
    pub(crate) web_upload_wave: u8,
    /// Last observed WebGL context-restoration epoch triggering automatic PBR texture re-upload.
    #[cfg(target_arch = "wasm32")]
    #[get(type(copy))]
    pub(crate) web_gl_epoch: u32,
}

/// Camera-space or local-space box transform and PBR finish for instanced 3D items.
#[derive(Clone, Copy, Getter, New)]
pub(crate) struct CamBoxSpec {
    #[get(type(copy))]
    pub(crate) center_c: [f32; 3],
    #[get(type(copy))]
    pub(crate) size: [f32; 3],
    #[get(type(copy))]
    pub(crate) rot_euler: [f32; 3],
    #[get(type(copy))]
    pub(crate) color: [u8; 4],
    #[get(type(copy))]
    pub(crate) pbr_finish: [u8; 3],
    #[get(type(copy))]
    pub(crate) is_translucent: bool,
    #[get(type(copy))]
    pub(crate) face_mats: Option<[u32; 6]>,
}
