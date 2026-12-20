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
/// Maximum display scale factor applied to mobile phone 3D render targets.
pub(crate) const MOBILE_MAX_RENDER_SCALE: f32 = 1.0;
/// Maximum total pixel budget (960x540) for mobile phone 3D render targets.
pub(crate) const MOBILE_MAX_RENDER_PIXELS: f32 = 960.0 * 540.0;
/// Initial chunk meshing budget per frame on mobile OS / phone viewports.
pub(crate) const MOBILE_FIRST_MESH_BUDGET: usize = 16;
/// Streaming chunk meshing budget per frame on mobile OS / phone viewports.
pub(crate) const MOBILE_STREAM_MESH_BUDGET: usize = 2;
/// Maximum display scale factor applied to WebAssembly 3D render targets.
#[cfg(target_arch = "wasm32")]
pub(crate) const WASM_MAX_RENDER_SCALE: f32 = 1.5;
/// Maximum total pixel budget (2560x1600) for WebAssembly 3D render targets.
#[cfg(target_arch = "wasm32")]
pub(crate) const WASM_MAX_RENDER_PIXELS: f32 = 2560.0 * 1600.0;
/// Maximum display scale factor applied to native desktop 3D render targets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const NATIVE_MAX_RENDER_SCALE: f32 = 2.0;
/// Initial chunk meshing budget per frame on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) const WASM_FIRST_MESH_BUDGET: usize = 64;
/// Streaming chunk meshing budget per frame on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) const WASM_STREAM_MESH_BUDGET: usize = 6;
/// Initial chunk meshing budget per frame on native desktop.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const NATIVE_FIRST_MESH_BUDGET: usize = 128;
/// Streaming chunk meshing budget per frame on native desktop.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const NATIVE_STREAM_MESH_BUDGET: usize = 16;
/// Near-field radius retained at full block-by-block mesh detail.
pub(crate) const CHUNK_LOD_MEDIUM_RADIUS: f32 = 6.0;
/// Distance at which the coarsest terrain proxy is selected.
pub(crate) const CHUNK_LOD_FAR_RADIUS: f32 = 11.0;
/// Forward-vector bias in chunks used to prioritize visible chunk meshing.
pub(crate) const CHUNK_STREAM_FORWARD_BIAS: f32 = 0.75;
