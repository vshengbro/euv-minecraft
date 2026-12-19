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
