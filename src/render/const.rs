pub(crate) const RENDER_NEAR_PLANE: f32 = 0.04;
pub(crate) const RENDER_FAR_PLANE: f32 = 960.0;
pub(crate) const ENTITY_MAT_NAME: &str = "PbrEntityVertexColor";
pub(crate) const UNIT_CUBE_INDEX_COUNT: u32 = 36;
pub(crate) const UNIT_CUBE_FACE_INDEX_COUNT: u32 = 6;
pub(crate) const WIREFRAME_CUBE_EDGES: [(usize, usize); 12] = [
    (0, 1),
    (1, 2),
    (2, 3),
    (3, 0),
    (4, 5),
    (5, 6),
    (6, 7),
    (7, 4),
    (0, 4),
    (1, 5),
    (2, 6),
    (3, 7),
];

/// Frame interval between periodic missing-chunk scans when chunk count is unchanged.
pub(crate) const CHUNK_SCAN_INTERVAL: u8 = 12;
/// Frame cooldown between streaming static chunk buffer repacks.
pub(crate) const REPACK_STREAMING_COOLDOWN: u8 = 12;
/// Number of chunks merged per axis into one `4x4` GPU super-region instance (`64m x 64m`).
pub(crate) const REGION_CHUNKS: i32 = 4;
/// Squared camera travel distance threshold that triggers a dynamic light refresh.
pub(crate) const LIGHT_REFRESH_DIST_SQ: f32 = 1.5 * 1.5;
/// Elapsed seconds threshold (10Hz) that triggers a dynamic light refresh.
pub(crate) const LIGHT_REFRESH_INTERVAL: f32 = 0.10;
/// Maximum display scale factor applied to native mobile OS 3D render targets.
#[cfg(any(target_os = "ios", target_os = "android"))]
pub(crate) const MOBILE_MAX_RENDER_SCALE: f32 = 2.0;
/// Maximum total pixel budget for native mobile OS 3D render targets.
#[cfg(any(target_os = "ios", target_os = "android"))]
pub(crate) const MOBILE_MAX_RENDER_PIXELS: f32 = 2048.0 * 1152.0;
/// Initial chunk meshing budget per frame on native mobile OS targets.
#[cfg(any(target_os = "ios", target_os = "android"))]
pub(crate) const MOBILE_FIRST_MESH_BUDGET: usize = 64;
/// Streaming chunk meshing budget per frame on native mobile OS targets.
#[cfg(any(target_os = "ios", target_os = "android"))]
pub(crate) const MOBILE_STREAM_MESH_BUDGET: usize = 8;
/// Maximum display scale factor applied to WebAssembly 3D render targets (desktop and mobile web).
#[cfg(target_arch = "wasm32")]
pub(crate) const WASM_MAX_RENDER_SCALE: f32 = 2.5;
/// Maximum total pixel budget (2560x1600) for WebAssembly 3D render targets.
#[cfg(target_arch = "wasm32")]
pub(crate) const WASM_MAX_RENDER_PIXELS: f32 = 2560.0 * 1600.0;
/// Maximum display scale factor applied to native desktop 3D render targets.
#[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
pub(crate) const NATIVE_MAX_RENDER_SCALE: f32 = 2.0;
/// Initial chunk meshing budget per frame on WebAssembly (covers full `preload_r = 5` grid on Frame 1).
#[cfg(target_arch = "wasm32")]
pub(crate) const WASM_FIRST_MESH_BUDGET: usize = 128;
/// Streaming chunk meshing budget per frame on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) const WASM_STREAM_MESH_BUDGET: usize = 12;
/// Initial chunk meshing budget per frame on native desktop.
#[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
pub(crate) const NATIVE_FIRST_MESH_BUDGET: usize = 128;
/// Streaming chunk meshing budget per frame on native desktop.
#[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
pub(crate) const NATIVE_STREAM_MESH_BUDGET: usize = 16;
/// Reference aspect ratio below which Hor+ vertical FOV expansion preserves wide horizontal framing.
pub(crate) const HOR_PLUS_REF_ASPECT: f32 = 1.45;
/// Maximum vertical FOV in degrees applied under portrait Hor+ compensation.
pub(crate) const HOR_PLUS_MAX_FOV_Y_DEG: f32 = 128.0;
/// Maximum PBR texture mip uploads submitted per frame on WebAssembly to avoid single-frame GPU stalls across 120 materials.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_MIP_BATCH_LIMIT: usize = 360;
/// Frame index at which the WebAssembly PBR mip confirmation wave begins to guard against `KHR_parallel_shader_compile`.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_MIP_WAVE2_START_FRAME: u32 = 24;
/// Near-field radius retained at full block-by-block mesh detail.
pub(crate) const CHUNK_LOD_MEDIUM_RADIUS: f32 = 6.0;
/// Distance at which the coarsest terrain proxy is selected.
pub(crate) const CHUNK_LOD_FAR_RADIUS: f32 = 11.0;
/// Forward-vector bias in chunks used to prioritize visible chunk meshing.
pub(crate) const CHUNK_STREAM_FORWARD_BIAS: f32 = 0.75;
/// Search radius in blocks around the camera for Beacon and Sunstone sky beams.
pub(crate) const BEACON_BEAM_SEARCH_RADIUS: f32 = 96.0;
/// Maximum simultaneous Beacon or Sunstone vertical sky beams rendered per frame.
pub(crate) const MAX_BEACON_BEAMS: usize = 12;
/// Vertical sky-beam column height in blocks emitted above active Beacons and Sunstone shrines.
pub(crate) const BEACON_BEAM_HEIGHT: f32 = 120.0;
/// Maximum distance in blocks between an End Crystal and the Ender Dragon for healing beams.
pub(crate) const END_CRYSTAL_BEAM_RANGE: f32 = 48.0;
