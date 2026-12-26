use super::*;

/// Computes the chunk mesh detail tier from camera-to-chunk horizontal distance.
///
/// # Arguments
/// - `ChunkCoord` - Target world chunk.
/// - `[f32; 3]` - Camera eye position in world coordinates.
///
/// # Returns
/// - `u8` - Detail level (`0` full, `1` medium, `2` far).
pub(crate) fn chunk_mesh_lod_for_distance(coord: ChunkCoord, eye: [f32; 3]) -> u8 {
    let chunk_size: f32 = CHUNK_SIZE as f32;
    let center_x: f32 = (coord.get_cx() as f32 + 0.5) * chunk_size;
    let center_z: f32 = (coord.get_cz() as f32 + 0.5) * chunk_size;
    let dx: f32 = center_x - eye[0];
    let dz: f32 = center_z - eye[2];
    let distance_sq: f32 = dx * dx + dz * dz;
    let medium_sq: f32 = (CHUNK_LOD_MEDIUM_RADIUS * chunk_size).powi(2);
    let far_sq: f32 = (CHUNK_LOD_FAR_RADIUS * chunk_size).powi(2);
    if distance_sq >= far_sq {
        2
    } else if distance_sq >= medium_sq {
        1
    } else {
        0
    }
}

/// Scores a chunk for view-prioritized meshing; lower values are processed sooner.
///
/// # Arguments
/// - `ChunkCoord` - Candidate chunk.
/// - `ChunkCoord` - Camera's current chunk.
/// - `[f32; 2]` - Horizontal forward direction `(x, z)`.
///
/// # Returns
/// - `f32` - Squared-distance score with a small forward-view bias.
pub(crate) fn chunk_stream_priority_score(
    coord: ChunkCoord,
    camera: ChunkCoord,
    forward_xz: [f32; 2],
) -> f32 {
    let dx: f32 = (coord.get_cx() - camera.get_cx()) as f32;
    let dz: f32 = (coord.get_cz() - camera.get_cz()) as f32;
    let distance_sq: f32 = dx * dx + dz * dz;
    let forward_len: f32 = forward_xz[0].hypot(forward_xz[1]);
    if forward_len <= 1e-6 {
        return distance_sq;
    }
    let forward_dot: f32 = dx * (forward_xz[0] / forward_len) + dz * (forward_xz[1] / forward_len);
    distance_sq - forward_dot * CHUNK_STREAM_FORWARD_BIAS
}

/// Computes clamped 3D render target dimensions respecting per-platform pixel budgets.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
/// - `f32` - Display backing scale factor.
///
/// # Returns
///
/// - `(u32, u32)` - Clamped `(width, height)` in physical pixels.
pub(crate) fn resolve_render_target_dims(vp_w: f32, vp_h: f32, scale: f32) -> (u32, u32) {
    let (w, h): (f32, f32) = {
        #[cfg(any(target_os = "ios", target_os = "android"))]
        {
            let eff_scale: f32 = scale.min(MOBILE_MAX_RENDER_SCALE);
            let raw_w: f32 = (vp_w * eff_scale).max(64.0);
            let raw_h: f32 = (vp_h * eff_scale).max(64.0);
            let pixels: f32 = raw_w * raw_h;
            if pixels > MOBILE_MAX_RENDER_PIXELS {
                let ratio: f32 = (MOBILE_MAX_RENDER_PIXELS / pixels).sqrt();
                (raw_w * ratio, raw_h * ratio)
            } else {
                (raw_w, raw_h)
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let eff_scale: f32 = scale.min(WASM_MAX_RENDER_SCALE);
            let raw_w: f32 = (vp_w * eff_scale).max(64.0);
            let raw_h: f32 = (vp_h * eff_scale).max(64.0);
            let pixels: f32 = raw_w * raw_h;
            if pixels > WASM_MAX_RENDER_PIXELS {
                let ratio: f32 = (WASM_MAX_RENDER_PIXELS / pixels).sqrt();
                (raw_w * ratio, raw_h * ratio)
            } else {
                (raw_w, raw_h)
            }
        }
        #[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
        {
            let eff_scale: f32 = scale.min(NATIVE_MAX_RENDER_SCALE);
            ((vp_w * eff_scale).max(64.0), (vp_h * eff_scale).max(64.0))
        }
    };
    let target_w: u32 = (w.round() as u32).clamp(64, 16384);
    let target_h: u32 = (h.round() as u32).clamp(64, 16384);
    (target_w, target_h)
}

/// Computes effective vertical FOV in radians with Hor+ expansion on narrow/portrait aspect ratios.
///
/// # Arguments
///
/// - `f32` - Configured base vertical FOV in degrees.
/// - `f32` - Viewport aspect ratio (`width / height`).
///
/// # Returns
///
/// - `f32` - Effective vertical FOV in radians preserving wide horizontal framing on portrait viewports.
pub(crate) fn compute_effective_fov_y_rad(base_fov_deg: f32, aspect: f32) -> f32 {
    let base_rad: f32 = base_fov_deg.clamp(50.0, 100.0).to_radians();
    let safe_aspect: f32 = aspect.max(0.25);
    if safe_aspect >= HOR_PLUS_REF_ASPECT {
        return base_rad;
    }
    let tan_half_y: f32 = (base_rad * 0.5).tan() * (HOR_PLUS_REF_ASPECT / safe_aspect);
    let max_rad: f32 = HOR_PLUS_MAX_FOV_Y_DEG.to_radians();
    (2.0 * tan_half_y.atan()).clamp(base_rad, max_rad)
}

/// Computes the camera-space base anchor for the first-person held item and forearm so it stays
/// visible inside the right frustum across widescreen desktop, portrait phone, and landscape phone viewports.
///
/// # Arguments
///
/// - `f32` - Viewport aspect ratio (`width / height`).
/// - `f32` - Effective vertical FOV in radians.
///
/// # Returns
///
/// - `[f32; 3]` - Camera-space base anchor `[right, up, forward]` in meters.
pub(crate) fn compute_first_person_anchor_base(aspect: f32, eff_fov_y_rad: f32) -> [f32; 3] {
    let z: f32 = 0.65;
    let half_h: f32 = (z * (eff_fov_y_rad * 0.5).tan()).max(0.12);
    let half_w: f32 = (half_h * aspect.max(0.25)).max(0.12);
    let x: f32 = if aspect < 1.2 {
        (half_w * 0.46).clamp(0.08, 0.38)
    } else {
        0.38
    };
    let y: f32 = if aspect < 1.0 {
        (-half_h * 0.22).clamp(-0.34, -0.16)
    } else {
        -0.23
    };
    [x, y, z]
}

/// Appends a canonical 24-vertex, 36-index unit cube quantized to `[0..65535]` for GPU instancing.
///
/// Face index ranges in order: Top (`0..6`), Bottom (`6..12`), +X (`12..18`), -X (`18..24`),
/// +Z (`24..30`), -Z (`30..36`).
///
/// # Arguments
///
/// - `&mut Vec<QuantizedVertex3D>` - Destination quantized vertex buffer.
/// - `&mut Vec<u32>` - Destination triangle index buffer.
pub(crate) fn append_unit_cube_mesh(verts: &mut Vec<QuantizedVertex3D>, inds: &mut Vec<u32>) {
    let q0: u16 = 0;
    let q1: u16 = 65535;
    let faces: [UnitCubeFace; 6] = [
        (
            [[q0, q1, q0], [q0, q1, q1], [q1, q1, q1], [q1, q1, q0]],
            [0.0, 1.0, 0.0],
            [1.0, 0.0, 0.0],
        ),
        (
            [[q0, q0, q1], [q0, q0, q0], [q1, q0, q0], [q1, q0, q1]],
            [0.0, -1.0, 0.0],
            [1.0, 0.0, 0.0],
        ),
        (
            [[q1, q1, q1], [q1, q0, q1], [q1, q0, q0], [q1, q1, q0]],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, -1.0],
        ),
        (
            [[q0, q1, q0], [q0, q0, q0], [q0, q0, q1], [q0, q1, q1]],
            [-1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
        ),
        (
            [[q0, q1, q1], [q0, q0, q1], [q1, q0, q1], [q1, q1, q1]],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
        ),
        (
            [[q1, q1, q0], [q1, q0, q0], [q0, q0, q0], [q0, q1, q0]],
            [0.0, 0.0, -1.0],
            [-1.0, 0.0, 0.0],
        ),
    ];
    let uvs: [[u16; 2]; 4] = [
        [f32_to_f16(0.0), f32_to_f16(0.0)],
        [f32_to_f16(0.0), f32_to_f16(1.0)],
        [f32_to_f16(1.0), f32_to_f16(1.0)],
        [f32_to_f16(1.0), f32_to_f16(0.0)],
    ];
    for (corners, n, t) in faces {
        let base: u32 = verts.len() as u32;
        let norm_oct: [i16; 2] = encode_octahedral_i16(n);
        let tan_oct: [i16; 2] = encode_octahedral_i16(t);
        for (ci, q) in corners.iter().enumerate() {
            verts.push(QuantizedVertex3D::new(
                *q,
                0,
                norm_oct,
                tan_oct,
                uvs[ci],
                [255, 255, 255, 255],
            ));
        }
        inds.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// Emits sculpted, multi-part 3D first-person held item and forearm instances without vertex copies.
///
/// # Arguments
///
/// - `CameraRig` - Active camera eye and forward orientation.
/// - `HotbarItem` - Selected item held in the main hand.
/// - `HeldItemAnim` - Walk bob, swing, sprint, and continuous animation state.
/// - `f32` - Active viewport aspect ratio (`width / height`).
/// - `f32` - Active effective vertical FOV in radians.
/// - `&mut DynamicPbrFrame<'_>` - Mutable per-frame instanced PBR collector.
pub(crate) fn append_first_person_3d_item(
    rig: CameraRig,
    item: HotbarItem,
    anim: HeldItemAnim,
    aspect: f32,
    eff_fov_y_rad: f32,
    frame: &mut DynamicPbrFrame<'_>,
) {
    let f: [f32; 3] = render_normalize3(rig.get_forward());
    let r: [f32; 3] = render_normalize3(render_cross3(f, [0.0, 1.0, 0.0]));
    let u: [f32; 3] = render_normalize3(render_cross3(r, f));
    let eye: [f32; 3] = rig.get_eye();
    let bob_x: f32 = anim.get_walk_phase().cos() * 0.014;
    let bob_y: f32 = anim.get_walk_phase().sin().abs() * -0.016;
    let idle_breath: f32 = (anim.get_anim_time() * 2.1).sin() * 0.004;
    let raw_swing: f32 = anim.get_swing_t().clamp(0.0, 1.0);
    let swing_arc: f32 = (raw_swing * PI).sin().powf(0.85);
    let equip_drop: f32 = anim.get_equip_t().clamp(0.0, 1.0).powi(2) * 0.24;
    let sprint_tilt: f32 = if anim.get_sprinting() { 0.22 } else { 0.0 };
    let base_anchor: [f32; 3] = compute_first_person_anchor_base(aspect, eff_fov_y_rad);
    let anchor: [f32; 3] = [
        base_anchor[0] + bob_x - swing_arc * 0.14,
        base_anchor[1] + bob_y + idle_breath - equip_drop - swing_arc * 0.11 - sprint_tilt * 0.11,
        base_anchor[2] - swing_arc * 0.07,
    ];
    let basis: [[f32; 3]; 4] = [eye, r, u, f];
    let skin_pbr: [u8; 3] = [8, 178, 0];
    let cloth_pbr: [u8; 3] = [4, 212, 0];
    let wood_pbr: [u8; 3] = [6, 188, 0];
    let leather_pbr: [u8; 3] = [8, 198, 0];
    let diamond_pbr: [u8; 3] = [108, 38, 18];
    let metal_pbr: [u8; 3] = [218, 66, 0];
    let food_pbr: [u8; 3] = [6, 148, 0];
    let glow_pbr: [u8; 3] = [40, 48, 165];
    let arm_rot: [f32; 3] = [
        -0.48 - swing_arc * 0.65,
        -0.38 + swing_arc * 0.25,
        -0.20 - sprint_tilt,
    ];
    let fist_pos: [f32; 3] = [anchor[0] - 0.015, anchor[1] - 0.048, anchor[2] + 0.016];
    let arm_pos: [f32; 3] = [
        fist_pos[0] + 0.062,
        fist_pos[1] - 0.068,
        fist_pos[2] - 0.115,
    ];
    emit_instanced_cam_box(
        frame,
        basis,
        CamBoxSpec::new(
            arm_pos,
            [0.092, 0.092, 0.28],
            arm_rot,
            [224, 176, 142, 255],
            skin_pbr,
            false,
            None,
        ),
    );
    emit_instanced_cam_box(
        frame,
        basis,
        CamBoxSpec::new(
            fist_pos,
            [0.098, 0.094, 0.092],
            arm_rot,
            [230, 184, 150, 255],
            skin_pbr,
            false,
            None,
        ),
    );
    emit_instanced_cam_box(
        frame,
        basis,
        CamBoxSpec::new(
            [arm_pos[0] + 0.025, arm_pos[1] - 0.032, arm_pos[2] - 0.045],
            [0.102, 0.102, 0.034],
            arm_rot,
            [72, 54, 42, 255],
            leather_pbr,
            false,
            None,
        ),
    );
    emit_instanced_cam_box(
        frame,
        basis,
        CamBoxSpec::new(
            [arm_pos[0] + 0.062, arm_pos[1] - 0.078, arm_pos[2] - 0.135],
            [0.112, 0.112, 0.14],
            arm_rot,
            [36, 142, 168, 255],
            cloth_pbr,
            false,
            None,
        ),
    );
    emit_instanced_cam_box(
        frame,
        basis,
        CamBoxSpec::new(
            [arm_pos[0] + 0.038, arm_pos[1] - 0.048, arm_pos[2] - 0.072],
            [0.118, 0.118, 0.028],
            arm_rot,
            [52, 168, 194, 255],
            cloth_pbr,
            false,
            None,
        ),
    );
    match item {
        HotbarItem::Block(BlockId::SoulTorch) => {
            let rot: [f32; 3] = [
                -0.18 - swing_arc * 0.85,
                0.22 + swing_arc * 0.25,
                -0.12 - sprint_tilt * 0.4,
            ];
            let flicker: f32 = 1.0 + (anim.get_anim_time() * 14.0).sin() * 0.08;
            let parts: [HeldVoxelPart; 3] = [
                (
                    [0.0, -0.02, 0.0],
                    [0.044, 0.28, 0.044],
                    [78, 56, 42, 255],
                    wood_pbr,
                ),
                (
                    [0.0, 0.14, 0.0],
                    [0.058 * flicker, 0.072 * flicker, 0.058 * flicker],
                    [42, 224, 252, 255],
                    glow_pbr,
                ),
                (
                    [0.0, 0.168, 0.0],
                    [0.036, 0.044, 0.036],
                    [218, 255, 255, 255],
                    glow_pbr,
                ),
            ];
            emit_held_local_parts(frame, basis, anchor, rot, &parts);
        }
        HotbarItem::Block(BlockId::EndRod) => {
            let rot: [f32; 3] = [
                -0.22 - swing_arc * 0.85,
                0.18 + swing_arc * 0.25,
                -0.12 - sprint_tilt * 0.4,
            ];
            let parts: [HeldVoxelPart; 3] = [
                (
                    [0.0, -0.10, 0.0],
                    [0.064, 0.044, 0.064],
                    [136, 82, 152, 255],
                    metal_pbr,
                ),
                (
                    [0.0, 0.06, 0.0],
                    [0.036, 0.30, 0.036],
                    [246, 240, 255, 255],
                    glow_pbr,
                ),
                (
                    [0.0, 0.22, 0.0],
                    [0.048, 0.038, 0.048],
                    [255, 252, 255, 255],
                    glow_pbr,
                ),
            ];
            emit_held_local_parts(frame, basis, anchor, rot, &parts);
        }
        HotbarItem::Block(BlockId::Torch) => {
            let rot: [f32; 3] = [
                -0.18 - swing_arc * 0.85,
                0.22 + swing_arc * 0.25,
                -0.12 - sprint_tilt * 0.4,
            ];
            let flicker: f32 = 1.0 + (anim.get_anim_time() * 14.0).sin() * 0.08;
            let parts: [HeldVoxelPart; 3] = [
                (
                    [0.0, -0.02, 0.0],
                    [0.044, 0.28, 0.044],
                    [136, 92, 48, 255],
                    wood_pbr,
                ),
                (
                    [0.0, 0.14, 0.0],
                    [0.056 * flicker, 0.068 * flicker, 0.056 * flicker],
                    [255, 174, 48, 255],
                    glow_pbr,
                ),
                (
                    [0.0, 0.165, 0.0],
                    [0.036, 0.042, 0.036],
                    [255, 244, 172, 255],
                    glow_pbr,
                ),
            ];
            emit_held_local_parts(frame, basis, anchor, rot, &parts);
        }
        HotbarItem::Block(block) => {
            let m_top: MaterialId = MaterialId::from_block_face(block, BlockFace::Top);
            let m_bot: MaterialId = MaterialId::from_block_face(block, BlockFace::Bottom);
            let m_side: MaterialId = MaterialId::from_block_face(block, BlockFace::North);
            let face_mats: [u32; 6] = [
                m_top.index() as u32,
                m_bot.index() as u32,
                m_side.index() as u32,
                m_side.index() as u32,
                m_side.index() as u32,
                m_side.index() as u32,
            ];
            let block_rot: [f32; 3] = [
                0.24 - swing_arc * 0.85,
                0.68 + swing_arc * 0.42 + sprint_tilt * 0.4,
                -0.12 - sprint_tilt * 0.5,
            ];
            emit_instanced_cam_box(
                frame,
                basis,
                CamBoxSpec::new(
                    anchor,
                    [0.21, 0.21, 0.21],
                    block_rot,
                    [255, 255, 255, 255],
                    wood_pbr,
                    m_side.is_translucent(),
                    Some(face_mats),
                ),
            );
        }
        HotbarItem::DiamondSword => {
            let rot: [f32; 3] = [
                -0.34 - swing_arc * 1.25,
                -0.24 + swing_arc * 0.32,
                -0.30 - sprint_tilt * 0.6,
            ];
            let parts: [HeldVoxelPart; 10] = [
                (
                    [0.0, -0.105, 0.0],
                    [0.052, 0.036, 0.052],
                    [42, 168, 184, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, -0.04, 0.0],
                    [0.034, 0.11, 0.034],
                    [126, 82, 46, 255],
                    wood_pbr,
                ),
                (
                    [0.0, -0.04, 0.0],
                    [0.038, 0.064, 0.038],
                    [78, 52, 36, 255],
                    leather_pbr,
                ),
                (
                    [0.0, 0.025, 0.0],
                    [0.145, 0.032, 0.048],
                    [34, 152, 168, 255],
                    diamond_pbr,
                ),
                (
                    [-0.082, 0.038, 0.0],
                    [0.032, 0.034, 0.042],
                    [68, 224, 236, 255],
                    diamond_pbr,
                ),
                (
                    [0.082, 0.038, 0.0],
                    [0.032, 0.034, 0.042],
                    [68, 224, 236, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.17, 0.0],
                    [0.034, 0.27, 0.028],
                    [44, 198, 212, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.18, 0.0],
                    [0.062, 0.28, 0.014],
                    [102, 246, 252, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.34, 0.0],
                    [0.044, 0.052, 0.014],
                    [138, 252, 255, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.382, 0.0],
                    [0.024, 0.038, 0.012],
                    [188, 255, 255, 255],
                    diamond_pbr,
                ),
            ];
            emit_held_local_parts(frame, basis, anchor, rot, &parts);
        }
        HotbarItem::DiamondPickaxe => {
            let rot: [f32; 3] = [
                -0.42 - swing_arc * 1.18,
                -0.28 + swing_arc * 0.25,
                -0.34 - sprint_tilt * 0.6,
            ];
            let parts: [HeldVoxelPart; 10] = [
                (
                    [0.0, -0.155, 0.0],
                    [0.044, 0.032, 0.044],
                    [92, 62, 36, 255],
                    wood_pbr,
                ),
                (
                    [0.0, 0.01, 0.0],
                    [0.032, 0.33, 0.032],
                    [144, 98, 56, 255],
                    wood_pbr,
                ),
                (
                    [0.0, -0.05, 0.0],
                    [0.038, 0.085, 0.038],
                    [82, 54, 36, 255],
                    leather_pbr,
                ),
                (
                    [0.0, 0.165, 0.0],
                    [0.054, 0.056, 0.068],
                    [36, 166, 182, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.172, 0.065],
                    [0.044, 0.048, 0.082],
                    [68, 228, 238, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.148, 0.132],
                    [0.036, 0.042, 0.068],
                    [96, 244, 250, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.106, 0.184],
                    [0.024, 0.034, 0.054],
                    [148, 252, 255, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.172, -0.065],
                    [0.044, 0.048, 0.082],
                    [58, 214, 226, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.148, -0.132],
                    [0.036, 0.042, 0.068],
                    [86, 238, 246, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.108, -0.180],
                    [0.024, 0.032, 0.050],
                    [128, 248, 252, 255],
                    diamond_pbr,
                ),
            ];
            emit_held_local_parts(frame, basis, anchor, rot, &parts);
        }
        HotbarItem::DiamondAxe => {
            let rot: [f32; 3] = [
                -0.42 - swing_arc * 1.18,
                -0.28 + swing_arc * 0.25,
                -0.34 - sprint_tilt * 0.6,
            ];
            let parts: [HeldVoxelPart; 9] = [
                (
                    [0.0, -0.155, 0.0],
                    [0.044, 0.032, 0.044],
                    [96, 64, 38, 255],
                    wood_pbr,
                ),
                (
                    [0.0, 0.01, 0.0],
                    [0.034, 0.34, 0.034],
                    [144, 98, 56, 255],
                    wood_pbr,
                ),
                (
                    [0.0, -0.05, 0.0],
                    [0.040, 0.08, 0.040],
                    [82, 54, 36, 255],
                    leather_pbr,
                ),
                (
                    [0.0, 0.155, 0.0],
                    [0.054, 0.072, 0.062],
                    [36, 166, 182, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.155, -0.044],
                    [0.042, 0.054, 0.036],
                    [44, 184, 198, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.150, 0.062],
                    [0.042, 0.125, 0.078],
                    [66, 224, 236, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.135, 0.112],
                    [0.024, 0.165, 0.048],
                    [104, 246, 252, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.132, 0.142],
                    [0.014, 0.152, 0.024],
                    [168, 254, 255, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.062, 0.082],
                    [0.026, 0.042, 0.052],
                    [82, 234, 244, 255],
                    diamond_pbr,
                ),
            ];
            emit_held_local_parts(frame, basis, anchor, rot, &parts);
        }
        HotbarItem::DiamondShovel => {
            let rot: [f32; 3] = [
                -0.40 - swing_arc * 1.05,
                -0.24 + swing_arc * 0.22,
                -0.30 - sprint_tilt * 0.5,
            ];
            let parts: [HeldVoxelPart; 8] = [
                (
                    [0.0, -0.165, 0.0],
                    [0.056, 0.030, 0.042],
                    [102, 68, 40, 255],
                    wood_pbr,
                ),
                (
                    [0.0, 0.00, 0.0],
                    [0.030, 0.32, 0.030],
                    [144, 98, 56, 255],
                    wood_pbr,
                ),
                (
                    [0.0, -0.05, 0.0],
                    [0.036, 0.075, 0.036],
                    [82, 54, 36, 255],
                    leather_pbr,
                ),
                (
                    [0.0, 0.155, 0.0],
                    [0.044, 0.046, 0.044],
                    [40, 174, 190, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.215, 0.0],
                    [0.106, 0.095, 0.026],
                    [68, 226, 238, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.278, 0.0],
                    [0.086, 0.044, 0.020],
                    [102, 244, 250, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.312, 0.0],
                    [0.052, 0.030, 0.014],
                    [156, 252, 255, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.220, 0.015],
                    [0.032, 0.075, 0.014],
                    [44, 192, 208, 255],
                    diamond_pbr,
                ),
            ];
            emit_held_local_parts(frame, basis, anchor, rot, &parts);
        }
        HotbarItem::Bow => {
            let draw: f32 = anim.get_bow_charge().clamp(0.0, 1.0);
            let tremor: f32 = if draw >= 0.85 {
                (anim.get_anim_time() * 42.0).sin() * 0.004
            } else {
                0.0
            };
            let bow_anchor: [f32; 3] = [
                anchor[0] - draw * 0.13 + tremor,
                anchor[1] + draw * 0.045,
                anchor[2] - draw * 0.08,
            ];
            let rot: [f32; 3] = [
                -0.24 + draw * 0.14 - swing_arc * 0.42,
                -0.18 + draw * 0.10,
                -0.20 + draw * 0.08,
            ];
            let pull_z: f32 = draw * 0.14;
            let flex_z: f32 = draw * 0.028;
            let tip_col: [u8; 4] = if draw >= 0.85 {
                [255, 240, 138, 255]
            } else {
                [96, 240, 248, 255]
            };
            let tip_pbr: [u8; 3] = if draw >= 0.85 { glow_pbr } else { diamond_pbr };
            let parts: [HeldVoxelPart; 10] = [
                (
                    [0.0, 0.02, 0.068],
                    [0.036, 0.088, 0.040],
                    [92, 60, 38, 255],
                    leather_pbr,
                ),
                (
                    [0.0, 0.105, 0.056 - flex_z * 0.4],
                    [0.030, 0.095, 0.032],
                    [156, 108, 60, 255],
                    wood_pbr,
                ),
                (
                    [0.0, 0.175, 0.018 - flex_z * 0.8],
                    [0.026, 0.082, 0.028],
                    [144, 98, 54, 255],
                    wood_pbr,
                ),
                (
                    [0.0, 0.215, -0.028 - flex_z],
                    [0.022, 0.036, 0.044],
                    [184, 140, 88, 255],
                    wood_pbr,
                ),
                (
                    [0.0, -0.065, 0.056 - flex_z * 0.4],
                    [0.030, 0.095, 0.032],
                    [156, 108, 60, 255],
                    wood_pbr,
                ),
                (
                    [0.0, -0.135, 0.018 - flex_z * 0.8],
                    [0.026, 0.082, 0.028],
                    [144, 98, 54, 255],
                    wood_pbr,
                ),
                (
                    [0.0, -0.175, -0.028 - flex_z],
                    [0.022, 0.036, 0.044],
                    [184, 140, 88, 255],
                    wood_pbr,
                ),
                (
                    [0.0, 0.02, -0.040 - pull_z * 0.72],
                    [0.008, 0.39 - draw * 0.03, 0.008],
                    [238, 234, 224, 255],
                    cloth_pbr,
                ),
                (
                    [0.016, 0.025, 0.060 - pull_z],
                    [0.014, 0.014, 0.26],
                    [172, 126, 74, 255],
                    wood_pbr,
                ),
                (
                    [0.016, 0.025, 0.205 - pull_z],
                    [0.032, 0.032, 0.052],
                    tip_col,
                    tip_pbr,
                ),
            ];
            emit_held_local_parts(frame, basis, bow_anchor, rot, &parts);
        }
        HotbarItem::Apple => {
            let rot: [f32; 3] = [0.20 - swing_arc * 0.7, 0.52, 0.10];
            let parts: [HeldVoxelPart; 6] = [
                (
                    [0.0, 0.0, 0.0],
                    [0.132, 0.118, 0.132],
                    [216, 36, 40, 255],
                    food_pbr,
                ),
                (
                    [0.0, 0.0, 0.0],
                    [0.114, 0.136, 0.114],
                    [226, 44, 46, 255],
                    food_pbr,
                ),
                (
                    [0.034, 0.026, -0.034],
                    [0.042, 0.046, 0.042],
                    [246, 98, 92, 255],
                    food_pbr,
                ),
                (
                    [0.0, -0.068, 0.0],
                    [0.078, 0.022, 0.078],
                    [176, 26, 32, 255],
                    food_pbr,
                ),
                (
                    [0.0, 0.088, 0.0],
                    [0.018, 0.048, 0.018],
                    [108, 68, 38, 255],
                    wood_pbr,
                ),
                (
                    [0.032, 0.096, 0.012],
                    [0.052, 0.016, 0.032],
                    [86, 174, 52, 255],
                    food_pbr,
                ),
            ];
            emit_held_local_parts(frame, basis, anchor, rot, &parts);
        }
        HotbarItem::CookedSteak => {
            let rot: [f32; 3] = [0.32 - swing_arc * 0.65, 0.55, 0.18];
            let parts: [HeldVoxelPart; 6] = [
                (
                    [0.0, 0.0, 0.0],
                    [0.182, 0.052, 0.134],
                    [124, 58, 36, 255],
                    food_pbr,
                ),
                (
                    [0.012, 0.008, -0.008],
                    [0.146, 0.058, 0.104],
                    [156, 78, 48, 255],
                    food_pbr,
                ),
                (
                    [-0.036, 0.032, 0.0],
                    [0.020, 0.008, 0.106],
                    [78, 34, 22, 255],
                    food_pbr,
                ),
                (
                    [0.018, 0.032, 0.0],
                    [0.020, 0.008, 0.106],
                    [78, 34, 22, 255],
                    food_pbr,
                ),
                (
                    [0.068, 0.032, 0.0],
                    [0.018, 0.008, 0.088],
                    [78, 34, 22, 255],
                    food_pbr,
                ),
                (
                    [-0.064, 0.012, 0.038],
                    [0.036, 0.054, 0.032],
                    [236, 224, 198, 255],
                    food_pbr,
                ),
            ];
            emit_held_local_parts(frame, basis, anchor, rot, &parts);
        }
        HotbarItem::EmptyBucket | HotbarItem::WaterBucket | HotbarItem::LavaBucket => {
            let rot: [f32; 3] = [0.18 - swing_arc * 0.6, 0.48, -0.08];
            let rim: [u8; 4] = [202, 210, 220, 255];
            let body: [u8; 4] = [168, 176, 188, 255];
            let parts: [HeldVoxelPart; 9] = [
                ([0.0, -0.072, 0.0], [0.132, 0.028, 0.132], body, metal_pbr),
                ([0.0, 0.0, 0.070], [0.156, 0.156, 0.022], body, metal_pbr),
                ([0.0, 0.0, -0.070], [0.156, 0.156, 0.022], body, metal_pbr),
                ([0.070, 0.0, 0.0], [0.022, 0.156, 0.156], body, metal_pbr),
                ([-0.070, 0.0, 0.0], [0.022, 0.156, 0.156], body, metal_pbr),
                ([0.0, 0.082, 0.076], [0.172, 0.022, 0.022], rim, metal_pbr),
                ([0.0, 0.082, -0.076], [0.172, 0.022, 0.022], rim, metal_pbr),
                ([0.076, 0.082, 0.0], [0.022, 0.022, 0.172], rim, metal_pbr),
                ([-0.076, 0.082, 0.0], [0.022, 0.022, 0.172], rim, metal_pbr),
            ];
            emit_held_local_parts(frame, basis, anchor, rot, &parts);
            let handle: [HeldVoxelPart; 1] = [(
                [0.0, 0.145, 0.0],
                [0.168, 0.016, 0.016],
                [146, 154, 166, 255],
                metal_pbr,
            )];
            emit_held_local_parts(frame, basis, anchor, rot, &handle);
            if item != HotbarItem::EmptyBucket {
                let (fill_col, fill_pbr): ([u8; 4], [u8; 3]) = if item == HotbarItem::WaterBucket {
                    ([42, 152, 238, 255], [16, 28, 12])
                } else {
                    ([255, 114, 24, 255], [10, 48, 220])
                };
                let fill: [HeldVoxelPart; 1] =
                    [([0.0, 0.056, 0.0], [0.128, 0.036, 0.128], fill_col, fill_pbr)];
                emit_held_local_parts(frame, basis, anchor, rot, &fill);
            }
        }
        HotbarItem::Crossbow => {
            let draw: f32 = anim.get_bow_charge().clamp(0.0, 1.0);
            let cb_anchor: [f32; 3] = [
                anchor[0] - draw * 0.09,
                anchor[1] + draw * 0.03,
                anchor[2] - draw * 0.05,
            ];
            let rot: [f32; 3] = [
                -0.14 + draw * 0.08 - swing_arc * 0.45,
                -0.14 + draw * 0.08,
                -0.08,
            ];
            let pull_z: f32 = draw * 0.11;
            let parts: [HeldVoxelPart; 9] = [
                (
                    [0.0, 0.0, 0.02],
                    [0.048, 0.044, 0.34],
                    [128, 82, 46, 255],
                    wood_pbr,
                ),
                (
                    [0.0, 0.026, 0.06],
                    [0.030, 0.018, 0.28],
                    [172, 178, 190, 255],
                    metal_pbr,
                ),
                (
                    [-0.105, 0.01, 0.145 - draw * 0.02],
                    [0.18, 0.028, 0.032],
                    [154, 102, 56, 255],
                    wood_pbr,
                ),
                (
                    [0.105, 0.01, 0.145 - draw * 0.02],
                    [0.18, 0.028, 0.032],
                    [154, 102, 56, 255],
                    wood_pbr,
                ),
                (
                    [-0.195, 0.01, 0.115 - draw * 0.03],
                    [0.038, 0.034, 0.056],
                    [184, 190, 202, 255],
                    metal_pbr,
                ),
                (
                    [0.195, 0.01, 0.115 - draw * 0.03],
                    [0.038, 0.034, 0.056],
                    [184, 190, 202, 255],
                    metal_pbr,
                ),
                (
                    [0.0, 0.018, 0.075 - pull_z],
                    [0.37, 0.008, 0.008],
                    [236, 232, 224, 255],
                    cloth_pbr,
                ),
                (
                    [0.0, 0.034, 0.12 - pull_z * 0.6],
                    [0.014, 0.014, 0.24],
                    [176, 130, 74, 255],
                    wood_pbr,
                ),
                (
                    [0.0, 0.034, 0.24 - pull_z * 0.6],
                    [0.032, 0.024, 0.054],
                    [102, 242, 250, 255],
                    if draw >= 0.75 { glow_pbr } else { diamond_pbr },
                ),
            ];
            emit_held_local_parts(frame, basis, cb_anchor, rot, &parts);
        }
        HotbarItem::Trident => {
            let rot: [f32; 3] = [
                -0.38 - swing_arc * 1.15,
                -0.22 + swing_arc * 0.28,
                -0.26 - sprint_tilt * 0.5,
            ];
            let prism_pbr: [u8; 3] = [148, 44, 34];
            let parts: [HeldVoxelPart; 9] = [
                (
                    [0.0, -0.02, 0.0],
                    [0.028, 0.42, 0.028],
                    [44, 146, 142, 255],
                    prism_pbr,
                ),
                (
                    [0.0, -0.22, 0.0],
                    [0.044, 0.036, 0.044],
                    [62, 188, 182, 255],
                    prism_pbr,
                ),
                (
                    [0.0, 0.18, 0.0],
                    [0.145, 0.032, 0.036],
                    [56, 174, 170, 255],
                    prism_pbr,
                ),
                (
                    [0.0, 0.27, 0.0],
                    [0.024, 0.16, 0.020],
                    [92, 232, 224, 255],
                    prism_pbr,
                ),
                (
                    [0.0, 0.365, 0.0],
                    [0.016, 0.042, 0.014],
                    [174, 255, 250, 255],
                    glow_pbr,
                ),
                (
                    [-0.068, 0.255, 0.0],
                    [0.020, 0.135, 0.018],
                    [78, 214, 208, 255],
                    prism_pbr,
                ),
                (
                    [-0.068, 0.332, 0.0],
                    [0.014, 0.034, 0.014],
                    [156, 250, 246, 255],
                    glow_pbr,
                ),
                (
                    [0.068, 0.255, 0.0],
                    [0.020, 0.135, 0.018],
                    [78, 214, 208, 255],
                    prism_pbr,
                ),
                (
                    [0.068, 0.332, 0.0],
                    [0.014, 0.034, 0.014],
                    [156, 250, 246, 255],
                    glow_pbr,
                ),
            ];
            emit_held_local_parts(frame, basis, anchor, rot, &parts);
        }
        HotbarItem::Shield => {
            let guard_anchor: [f32; 3] = [anchor[0] - 0.08, anchor[1] + 0.02, anchor[2] - 0.06];
            let rot: [f32; 3] = [0.06 - swing_arc * 0.25, 0.38, -0.06];
            let parts: [HeldVoxelPart; 7] = [
                (
                    [0.0, 0.0, 0.0],
                    [0.24, 0.34, 0.032],
                    [138, 96, 52, 255],
                    wood_pbr,
                ),
                (
                    [0.0, 0.165, 0.008],
                    [0.262, 0.032, 0.040],
                    [184, 192, 204, 255],
                    metal_pbr,
                ),
                (
                    [0.0, -0.165, 0.008],
                    [0.262, 0.032, 0.040],
                    [184, 192, 204, 255],
                    metal_pbr,
                ),
                (
                    [-0.122, 0.0, 0.008],
                    [0.028, 0.34, 0.040],
                    [184, 192, 204, 255],
                    metal_pbr,
                ),
                (
                    [0.122, 0.0, 0.008],
                    [0.028, 0.34, 0.040],
                    [184, 192, 204, 255],
                    metal_pbr,
                ),
                (
                    [0.0, 0.0, 0.022],
                    [0.088, 0.088, 0.026],
                    [208, 214, 224, 255],
                    metal_pbr,
                ),
                (
                    [0.0, 0.0, 0.034],
                    [0.042, 0.042, 0.016],
                    [244, 198, 72, 255],
                    metal_pbr,
                ),
            ];
            emit_held_local_parts(frame, basis, guard_anchor, rot, &parts);
        }
        HotbarItem::FlintAndSteel => {
            let rot: [f32; 3] = [0.12 - swing_arc * 0.9, 0.44, -0.10];
            let spark: f32 = 0.8 + (anim.get_anim_time() * 18.0).sin().abs() * 0.4;
            let parts: [HeldVoxelPart; 6] = [
                (
                    [-0.042, 0.0, 0.0],
                    [0.028, 0.14, 0.028],
                    [198, 206, 218, 255],
                    metal_pbr,
                ),
                (
                    [0.008, 0.062, 0.0],
                    [0.095, 0.028, 0.028],
                    [198, 206, 218, 255],
                    metal_pbr,
                ),
                (
                    [0.008, -0.062, 0.0],
                    [0.095, 0.028, 0.028],
                    [198, 206, 218, 255],
                    metal_pbr,
                ),
                (
                    [0.056, -0.016, 0.014],
                    [0.062, 0.084, 0.048],
                    [44, 46, 54, 255],
                    [24, 92, 0],
                ),
                (
                    [0.072, 0.026, 0.014],
                    [0.036, 0.046, 0.034],
                    [72, 76, 86, 255],
                    [24, 92, 0],
                ),
                (
                    [0.024, 0.042, 0.020],
                    [0.026 * spark, 0.026 * spark, 0.026 * spark],
                    [255, 198, 68, 255],
                    glow_pbr,
                ),
            ];
            emit_held_local_parts(frame, basis, anchor, rot, &parts);
        }
        HotbarItem::EyeOfEnder => {
            let t: f32 = anim.get_anim_time();
            let hover_y: f32 = (t * 3.2).sin() * 0.012;
            let orb_anchor: [f32; 3] = [anchor[0], anchor[1] + 0.02 + hover_y, anchor[2]];
            let rot: [f32; 3] = [0.16 - swing_arc * 0.7, 0.42 + (t * 1.4).sin() * 0.25, 0.0];
            let parts: [HeldVoxelPart; 4] = [
                (
                    [0.0, 0.0, 0.0],
                    [0.132, 0.132, 0.132],
                    [22, 134, 112, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.0, -0.052],
                    [0.086, 0.086, 0.044],
                    [72, 224, 152, 255],
                    glow_pbr,
                ),
                (
                    [0.0, 0.0, -0.072],
                    [0.024, 0.074, 0.020],
                    [218, 255, 128, 255],
                    glow_pbr,
                ),
                (
                    [0.0, 0.0, 0.0],
                    [0.178, 0.018, 0.178],
                    [116, 255, 192, 255],
                    glow_pbr,
                ),
            ];
            emit_held_local_parts(frame, basis, orb_anchor, rot, &parts);
        }
        HotbarItem::EnderPearl => {
            let t: f32 = anim.get_anim_time();
            let rot: [f32; 3] = [0.14 - swing_arc * 0.75, t * 1.2, 0.12];
            let parts: [HeldVoxelPart; 3] = [
                (
                    [0.0, 0.0, 0.0],
                    [0.128, 0.128, 0.128],
                    [16, 78, 76, 255],
                    diamond_pbr,
                ),
                (
                    [0.0, 0.0, 0.0],
                    [0.140, 0.098, 0.098],
                    [26, 128, 120, 255],
                    diamond_pbr,
                ),
                (
                    [-0.026, 0.028, -0.048],
                    [0.048, 0.048, 0.048],
                    [92, 232, 214, 255],
                    glow_pbr,
                ),
            ];
            emit_held_local_parts(frame, basis, anchor, rot, &parts);
        }
        HotbarItem::FireCharge => {
            let t: f32 = anim.get_anim_time();
            let pulse: f32 = 1.0 + (t * 9.0).sin() * 0.07;
            let rot: [f32; 3] = [t * 1.6, t * 2.1, 0.25];
            let parts: [HeldVoxelPart; 3] = [
                (
                    [0.0, 0.0, 0.0],
                    [0.128, 0.128, 0.128],
                    [56, 30, 26, 255],
                    [12, 180, 0],
                ),
                (
                    [0.0, 0.0, 0.0],
                    [0.140 * pulse, 0.088 * pulse, 0.140 * pulse],
                    [255, 118, 22, 255],
                    glow_pbr,
                ),
                (
                    [0.0, 0.0, 0.0],
                    [0.086 * pulse, 0.144 * pulse, 0.086 * pulse],
                    [255, 226, 84, 255],
                    glow_pbr,
                ),
            ];
            emit_held_local_parts(frame, basis, anchor, rot, &parts);
        }
        HotbarItem::NetherStar => {
            let spin: f32 = anim.get_anim_time() * 2.4;
            let star_anchor: [f32; 3] = [
                anchor[0],
                anchor[1] + 0.03 + (spin * 1.3).sin() * 0.010,
                anchor[2],
            ];
            let star_glow: [u8; 3] = [28, 24, 240];
            emit_instanced_cam_box(
                frame,
                basis,
                CamBoxSpec::new(
                    star_anchor,
                    [0.18, 0.044, 0.044],
                    [0.2, spin, 0.0],
                    [255, 252, 232, 255],
                    star_glow,
                    false,
                    None,
                ),
            );
            emit_instanced_cam_box(
                frame,
                basis,
                CamBoxSpec::new(
                    star_anchor,
                    [0.044, 0.18, 0.044],
                    [0.2, spin, 0.0],
                    [255, 252, 232, 255],
                    star_glow,
                    false,
                    None,
                ),
            );
            emit_instanced_cam_box(
                frame,
                basis,
                CamBoxSpec::new(
                    star_anchor,
                    [0.135, 0.135, 0.048],
                    [0.2, spin, 0.785],
                    [224, 246, 255, 255],
                    star_glow,
                    false,
                    None,
                ),
            );
            emit_instanced_cam_box(
                frame,
                basis,
                CamBoxSpec::new(
                    star_anchor,
                    [0.21, 0.020, 0.21],
                    [0.55, -spin * 1.4, 0.35],
                    [184, 238, 255, 168],
                    star_glow,
                    true,
                    None,
                ),
            );
        }
        HotbarItem::SunRelic => {
            let spin: f32 = anim.get_anim_time() * 2.1;
            let relic_anchor: [f32; 3] = [
                anchor[0],
                anchor[1] + 0.03 + (spin * 1.4).sin() * 0.012,
                anchor[2],
            ];
            let solar_glow: [u8; 3] = [120, 28, 248];
            emit_instanced_cam_box(
                frame,
                basis,
                CamBoxSpec::new(
                    relic_anchor,
                    [0.125, 0.125, 0.048],
                    [0.15, spin * 0.8, spin * 0.5],
                    [255, 248, 198, 255],
                    solar_glow,
                    false,
                    None,
                ),
            );
            emit_instanced_cam_box(
                frame,
                basis,
                CamBoxSpec::new(
                    relic_anchor,
                    [0.21, 0.038, 0.028],
                    [0.15, spin * 0.8, spin],
                    [255, 202, 54, 255],
                    solar_glow,
                    false,
                    None,
                ),
            );
            emit_instanced_cam_box(
                frame,
                basis,
                CamBoxSpec::new(
                    relic_anchor,
                    [0.038, 0.21, 0.028],
                    [0.15, spin * 0.8, spin],
                    [255, 182, 42, 255],
                    solar_glow,
                    false,
                    None,
                ),
            );
            emit_instanced_cam_box(
                frame,
                basis,
                CamBoxSpec::new(
                    relic_anchor,
                    [0.22, 0.022, 0.22],
                    [0.72, -spin * 1.2, 0.25],
                    [255, 224, 108, 160],
                    solar_glow,
                    true,
                    None,
                ),
            );
        }
        HotbarItem::TotemOfUndying => {
            let rot: [f32; 3] = [0.14 - swing_arc * 0.6, 0.42, 0.04];
            let gold_pbr: [u8; 3] = [236, 40, 26];
            let parts: [HeldVoxelPart; 6] = [
                (
                    [0.0, 0.0, 0.0],
                    [0.092, 0.145, 0.046],
                    [248, 202, 56, 255],
                    gold_pbr,
                ),
                (
                    [0.0, 0.105, 0.0],
                    [0.086, 0.076, 0.056],
                    [255, 218, 86, 255],
                    gold_pbr,
                ),
                (
                    [-0.088, 0.036, 0.0],
                    [0.088, 0.044, 0.028],
                    [232, 182, 44, 255],
                    gold_pbr,
                ),
                (
                    [0.088, 0.036, 0.0],
                    [0.088, 0.044, 0.028],
                    [232, 182, 44, 255],
                    gold_pbr,
                ),
                (
                    [-0.020, 0.112, -0.028],
                    [0.018, 0.018, 0.014],
                    [36, 232, 118, 255],
                    glow_pbr,
                ),
                (
                    [0.020, 0.112, -0.028],
                    [0.018, 0.018, 0.014],
                    [36, 232, 118, 255],
                    glow_pbr,
                ),
            ];
            emit_held_local_parts(frame, basis, anchor, rot, &parts);
        }
        HotbarItem::Elytra => {
            let rot: [f32; 3] = [0.22 - swing_arc * 0.6, 0.48, -0.10];
            let wing_pbr: [u8; 3] = [96, 98, 10];
            let parts: [HeldVoxelPart; 4] = [
                (
                    [-0.052, 0.0, 0.0],
                    [0.086, 0.24, 0.024],
                    [132, 134, 152, 255],
                    wing_pbr,
                ),
                (
                    [0.052, 0.0, 0.0],
                    [0.086, 0.24, 0.024],
                    [132, 134, 152, 255],
                    wing_pbr,
                ),
                (
                    [-0.064, -0.08, 0.008],
                    [0.068, 0.09, 0.018],
                    [184, 188, 206, 255],
                    wing_pbr,
                ),
                (
                    [0.064, -0.08, 0.008],
                    [0.068, 0.09, 0.018],
                    [184, 188, 206, 255],
                    wing_pbr,
                ),
            ];
            emit_held_local_parts(frame, basis, anchor, rot, &parts);
        }
        flask if potion_elixir_style(flask).is_some() => {
            let rot: [f32; 3] = [0.16 - swing_arc * 0.72, 0.42, -0.08];
            let glass_pbr: [u8; 3] = [18, 24, 0];
            let (elixir_col, elixir_pbr): ([u8; 4], [u8; 3]) =
                potion_elixir_style(flask).unwrap_or(([148, 214, 248, 255], glow_pbr));
            let parts: [HeldVoxelPart; 5] = [
                (
                    [0.0, -0.036, 0.0],
                    [0.118, 0.112, 0.118],
                    [198, 228, 244, 255],
                    glass_pbr,
                ),
                (
                    [0.0, -0.044, 0.0],
                    [0.098, 0.086, 0.098],
                    elixir_col,
                    elixir_pbr,
                ),
                (
                    [0.0, 0.048, 0.0],
                    [0.052, 0.064, 0.052],
                    [204, 232, 248, 255],
                    glass_pbr,
                ),
                (
                    [0.0, 0.086, 0.0],
                    [0.068, 0.022, 0.068],
                    [216, 240, 252, 255],
                    glass_pbr,
                ),
                (
                    [0.0, 0.106, 0.0],
                    [0.044, 0.030, 0.044],
                    [156, 108, 62, 255],
                    wood_pbr,
                ),
            ];
            emit_held_local_parts(frame, basis, anchor, rot, &parts);
        }
        HotbarItem::WindCharge => {
            let spin: f32 = anim.get_anim_time() * 3.4;
            emit_instanced_cam_box(
                frame,
                basis,
                CamBoxSpec::new(
                    anchor,
                    [0.125, 0.125, 0.125],
                    [spin * 0.7, spin, 0.3],
                    [224, 248, 255, 255],
                    glow_pbr,
                    false,
                    None,
                ),
            );
            emit_instanced_cam_box(
                frame,
                basis,
                CamBoxSpec::new(
                    anchor,
                    [0.215, 0.032, 0.215],
                    [0.45 + spin * 0.4, -spin * 1.3, 0.2],
                    [146, 226, 255, 255],
                    glow_pbr,
                    false,
                    None,
                ),
            );
            emit_instanced_cam_box(
                frame,
                basis,
                CamBoxSpec::new(
                    anchor,
                    [0.195, 0.028, 0.195],
                    [-0.55 - spin * 0.5, spin * 1.1, 0.8],
                    [198, 242, 255, 255],
                    glow_pbr,
                    false,
                    None,
                ),
            );
            emit_instanced_cam_box(
                frame,
                basis,
                CamBoxSpec::new(
                    anchor,
                    [0.032, 0.205, 0.032],
                    [spin * 0.9, spin * 0.6, -spin * 1.1],
                    [124, 214, 252, 255],
                    glow_pbr,
                    false,
                    None,
                ),
            );
        }
        other => {
            let (col, finish): ([u8; 4], [u8; 3]) = held_item_material_style(other);
            let dark_col: [u8; 4] = [
                (f32::from(col[0]) * 0.72) as u8,
                (f32::from(col[1]) * 0.72) as u8,
                (f32::from(col[2]) * 0.72) as u8,
                255,
            ];
            let hi_col: [u8; 4] = [
                (f32::from(col[0]) * 1.16).min(255.0) as u8,
                (f32::from(col[1]) * 1.16).min(255.0) as u8,
                (f32::from(col[2]) * 1.16).min(255.0) as u8,
                255,
            ];
            let tip_col: [u8; 4] = [
                (f32::from(col[0]) * 1.28).min(255.0) as u8,
                (f32::from(col[1]) * 1.28).min(255.0) as u8,
                (f32::from(col[2]) * 1.28).min(255.0) as u8,
                255,
            ];
            let (accent_col, accent_finish): ([u8; 4], [u8; 3]) =
                held_tier_accent(other.tool_tier(), dark_col, finish);
            let rot: [f32; 3] = [
                -0.42 - swing_arc * 1.18,
                -0.28 + swing_arc * 0.25,
                -0.34 - sprint_tilt * 0.6,
            ];
            match other.tool_kind() {
                ToolKind::Sword => {
                    let parts: [HeldVoxelPart; 9] = [
                        (
                            [0.0, -0.105, 0.0],
                            [0.052, 0.036, 0.052],
                            accent_col,
                            accent_finish,
                        ),
                        (
                            [0.0, -0.04, 0.0],
                            [0.034, 0.11, 0.034],
                            [134, 90, 50, 255],
                            wood_pbr,
                        ),
                        (
                            [0.0, -0.04, 0.0],
                            [0.038, 0.064, 0.038],
                            [78, 52, 36, 255],
                            leather_pbr,
                        ),
                        (
                            [0.0, 0.025, 0.0],
                            [0.148, 0.032, 0.048],
                            accent_col,
                            accent_finish,
                        ),
                        ([-0.082, 0.038, 0.0], [0.032, 0.034, 0.042], col, finish),
                        ([0.082, 0.038, 0.0], [0.032, 0.034, 0.042], col, finish),
                        ([0.0, 0.175, 0.0], [0.034, 0.27, 0.028], dark_col, finish),
                        ([0.0, 0.185, 0.0], [0.062, 0.28, 0.014], col, finish),
                        ([0.0, 0.355, 0.0], [0.038, 0.058, 0.014], tip_col, finish),
                    ];
                    emit_held_local_parts(frame, basis, anchor, rot, &parts);
                }
                ToolKind::Pickaxe => {
                    let parts: [HeldVoxelPart; 10] = [
                        (
                            [0.0, -0.155, 0.0],
                            [0.044, 0.032, 0.044],
                            [92, 62, 36, 255],
                            wood_pbr,
                        ),
                        (
                            [0.0, 0.01, 0.0],
                            [0.032, 0.33, 0.032],
                            [144, 98, 56, 255],
                            wood_pbr,
                        ),
                        (
                            [0.0, -0.05, 0.0],
                            [0.038, 0.085, 0.038],
                            [82, 54, 36, 255],
                            leather_pbr,
                        ),
                        (
                            [0.0, 0.165, 0.0],
                            [0.054, 0.056, 0.068],
                            accent_col,
                            accent_finish,
                        ),
                        ([0.0, 0.172, 0.065], [0.044, 0.048, 0.082], col, finish),
                        ([0.0, 0.148, 0.132], [0.036, 0.042, 0.068], hi_col, finish),
                        ([0.0, 0.106, 0.184], [0.024, 0.034, 0.054], tip_col, finish),
                        ([0.0, 0.172, -0.065], [0.044, 0.048, 0.082], col, finish),
                        ([0.0, 0.148, -0.132], [0.036, 0.042, 0.068], hi_col, finish),
                        ([0.0, 0.108, -0.180], [0.024, 0.032, 0.050], tip_col, finish),
                    ];
                    emit_held_local_parts(frame, basis, anchor, rot, &parts);
                }
                ToolKind::Axe => {
                    let parts: [HeldVoxelPart; 7] = [
                        (
                            [0.0, -0.155, 0.0],
                            [0.044, 0.032, 0.044],
                            [96, 64, 38, 255],
                            wood_pbr,
                        ),
                        (
                            [0.0, 0.01, 0.0],
                            [0.032, 0.33, 0.032],
                            [144, 98, 56, 255],
                            wood_pbr,
                        ),
                        (
                            [0.0, -0.05, 0.0],
                            [0.038, 0.082, 0.038],
                            [82, 54, 36, 255],
                            leather_pbr,
                        ),
                        (
                            [0.0, 0.155, 0.0],
                            [0.052, 0.072, 0.064],
                            accent_col,
                            accent_finish,
                        ),
                        ([0.0, 0.155, 0.072], [0.036, 0.135, 0.085], col, finish),
                        ([0.0, 0.152, 0.128], [0.018, 0.165, 0.042], tip_col, finish),
                        ([0.0, 0.072, 0.080], [0.024, 0.042, 0.050], hi_col, finish),
                    ];
                    emit_held_local_parts(frame, basis, anchor, rot, &parts);
                }
                ToolKind::Shovel => {
                    let parts: [HeldVoxelPart; 6] = [
                        (
                            [0.0, -0.145, 0.0],
                            [0.042, 0.030, 0.042],
                            [96, 64, 38, 255],
                            wood_pbr,
                        ),
                        (
                            [0.0, 0.01, 0.0],
                            [0.030, 0.31, 0.030],
                            [144, 98, 56, 255],
                            wood_pbr,
                        ),
                        (
                            [0.0, 0.155, 0.0],
                            [0.044, 0.042, 0.044],
                            accent_col,
                            accent_finish,
                        ),
                        ([0.0, 0.215, 0.0], [0.096, 0.095, 0.022], col, finish),
                        ([0.0, 0.275, 0.0], [0.070, 0.038, 0.018], hi_col, finish),
                        ([0.0, 0.308, 0.0], [0.044, 0.028, 0.014], tip_col, finish),
                    ];
                    emit_held_local_parts(frame, basis, anchor, rot, &parts);
                }
                _ => {
                    let parts: [HeldVoxelPart; 1] =
                        [([0.0, 0.0, 0.0], [0.14, 0.14, 0.06], col, finish)];
                    emit_held_local_parts(
                        frame,
                        basis,
                        anchor,
                        [0.22 - swing_arc * 0.6, 0.50, 0.10],
                        &parts,
                    );
                }
            }
        }
    }
}

/// Resolves the glowing liquid color and PBR finish for bottled alchemy potions and flasks.
///
/// # Arguments
///
/// - `HotbarItem` - Candidate potion or bottle item.
///
/// # Returns
///
/// - `Option<([u8; 4], [u8; 3])>` - Glowing elixir RGBA and PBR finish, or `None` for non-flask items.
fn potion_elixir_style(item: HotbarItem) -> Option<([u8; 4], [u8; 3])> {
    let elixir_glow: [u8; 3] = [24, 36, 175];
    match item {
        HotbarItem::GlassBottle => Some(([210, 232, 246, 255], [16, 28, 0])),
        HotbarItem::WaterBottle => Some(([56, 152, 244, 255], [16, 28, 22])),
        HotbarItem::AwkwardPotion => Some(([88, 124, 238, 255], [18, 32, 64])),
        HotbarItem::PotionHealing => Some(([248, 42, 68, 255], elixir_glow)),
        HotbarItem::PotionSwiftness => Some(([116, 214, 255, 255], elixir_glow)),
        HotbarItem::PotionStrength => Some(([212, 46, 36, 255], elixir_glow)),
        HotbarItem::PotionFireResistance => Some(([255, 156, 36, 255], elixir_glow)),
        HotbarItem::PotionNightVision => Some(([62, 74, 242, 255], elixir_glow)),
        HotbarItem::PotionRegeneration => Some(([246, 108, 198, 255], elixir_glow)),
        HotbarItem::PotionSlowFalling => Some(([244, 236, 214, 255], elixir_glow)),
        HotbarItem::PotionWaterBreathing => Some(([42, 118, 228, 255], elixir_glow)),
        HotbarItem::PotionInvisibility => Some(([184, 196, 214, 255], [20, 32, 112])),
        HotbarItem::SplashPotionHarming => Some(([136, 18, 48, 255], elixir_glow)),
        HotbarItem::DragonBreath => Some(([224, 78, 255, 255], [32, 28, 220])),
        _ => None,
    }
}

/// Resolves distinctive crossguard and pommel accent styling for elite tool tiers.
///
/// # Arguments
///
/// - `ToolTier` - Tool material tier.
/// - `[u8; 4]` - Default darker base accent color.
/// - `[u8; 3]` - Default PBR finish.
///
/// # Returns
///
/// - `([u8; 4], [u8; 3])` - Accent RGBA color and PBR finish.
fn held_tier_accent(tier: ToolTier, fallback: [u8; 4], finish: [u8; 3]) -> ([u8; 4], [u8; 3]) {
    match tier {
        ToolTier::Gold => ([255, 230, 112, 255], [244, 34, 22]),
        ToolTier::Netherite => ([188, 128, 72, 255], [230, 44, 26]),
        ToolTier::Zanite => ([218, 142, 255, 255], [128, 28, 74]),
        ToolTier::Gravitite => ([255, 194, 232, 255], [204, 24, 118]),
        _ => (fallback, finish),
    }
}

/// Resolves representative albedo RGBA and PBR finish for tiered tools, armor, food, and crafting resources.
///
/// # Arguments
///
/// - `HotbarItem` - Item whose visual surface style is requested.
///
/// # Returns
///
/// - `([u8; 4], [u8; 3])` - Albedo RGBA8 color and `[metallic, roughness, emissive]` finish.
fn held_item_material_style(item: HotbarItem) -> ([u8; 4], [u8; 3]) {
    let wood_pbr: [u8; 3] = [6, 188, 0];
    let stone_pbr: [u8; 3] = [8, 210, 0];
    let metal_pbr: [u8; 3] = [212, 68, 0];
    let gold_pbr: [u8; 3] = [238, 40, 16];
    let diamond_pbr: [u8; 3] = [108, 38, 18];
    let netherite_pbr: [u8; 3] = [224, 54, 18];
    let zanite_pbr: [u8; 3] = [118, 34, 52];
    let gravitite_pbr: [u8; 3] = [188, 28, 88];
    let food_pbr: [u8; 3] = [6, 152, 0];
    let glow_pbr: [u8; 3] = [42, 44, 175];
    match item {
        HotbarItem::WoodSword
        | HotbarItem::WoodPickaxe
        | HotbarItem::WoodAxe
        | HotbarItem::WoodShovel
        | HotbarItem::Stick => ([158, 118, 66, 255], wood_pbr),
        HotbarItem::StoneSword
        | HotbarItem::StonePickaxe
        | HotbarItem::StoneAxe
        | HotbarItem::StoneShovel
        | HotbarItem::Flint => ([136, 140, 148, 255], stone_pbr),
        HotbarItem::IronSword
        | HotbarItem::IronPickaxe
        | HotbarItem::IronAxe
        | HotbarItem::IronShovel
        | HotbarItem::IronHelmet
        | HotbarItem::IronChestplate
        | HotbarItem::IronLeggings
        | HotbarItem::IronBoots
        | HotbarItem::IronIngot
        | HotbarItem::Compass => ([214, 218, 224, 255], metal_pbr),
        HotbarItem::GoldSword
        | HotbarItem::GoldPickaxe
        | HotbarItem::GoldAxe
        | HotbarItem::GoldShovel
        | HotbarItem::GoldHelmet
        | HotbarItem::GoldChestplate
        | HotbarItem::GoldLeggings
        | HotbarItem::GoldBoots
        | HotbarItem::GoldIngot
        | HotbarItem::GoldenApple
        | HotbarItem::GoldenCarrot
        | HotbarItem::Clock
        | HotbarItem::Honeycomb => ([248, 202, 58, 255], gold_pbr),
        HotbarItem::EnchantedGoldenApple => ([255, 198, 92, 255], [220, 32, 138]),
        HotbarItem::DiamondHelmet
        | HotbarItem::DiamondChestplate
        | HotbarItem::DiamondLeggings
        | HotbarItem::DiamondBoots
        | HotbarItem::Diamond => ([72, 232, 238, 255], diamond_pbr),
        HotbarItem::NetheriteSword
        | HotbarItem::NetheritePickaxe
        | HotbarItem::NetheriteAxe
        | HotbarItem::NetheriteShovel
        | HotbarItem::NetheriteHelmet
        | HotbarItem::NetheriteChestplate
        | HotbarItem::NetheriteLeggings
        | HotbarItem::NetheriteBoots
        | HotbarItem::NetheriteIngot
        | HotbarItem::NetheriteScrap => ([68, 58, 66, 255], netherite_pbr),
        HotbarItem::ZaniteSword
        | HotbarItem::ZanitePickaxe
        | HotbarItem::ZaniteAxe
        | HotbarItem::ZaniteShovel
        | HotbarItem::ZaniteHelmet
        | HotbarItem::ZaniteChestplate
        | HotbarItem::ZaniteLeggings
        | HotbarItem::ZaniteBoots
        | HotbarItem::ZaniteGem => ([164, 72, 238, 255], zanite_pbr),
        HotbarItem::GravititeSword
        | HotbarItem::GravititePickaxe
        | HotbarItem::GravititeAxe
        | HotbarItem::GravititeShovel
        | HotbarItem::GravititeHelmet
        | HotbarItem::GravititeChestplate
        | HotbarItem::GravititeLeggings
        | HotbarItem::GravititeBoots
        | HotbarItem::GravititeIngot => ([244, 118, 188, 255], gravitite_pbr),
        HotbarItem::Emerald | HotbarItem::Slimeball => ([34, 218, 108, 255], diamond_pbr),
        HotbarItem::LeatherHelmet
        | HotbarItem::LeatherChestplate
        | HotbarItem::LeatherLeggings
        | HotbarItem::LeatherBoots
        | HotbarItem::Leather
        | HotbarItem::Book => ([152, 92, 54, 255], wood_pbr),
        HotbarItem::EnchantedBook => ([154, 86, 224, 255], [40, 72, 118]),
        HotbarItem::Coal | HotbarItem::Charcoal | HotbarItem::WitherSkull => {
            ([44, 44, 50, 255], stone_pbr)
        }
        HotbarItem::RawIron => ([188, 152, 120, 255], stone_pbr),
        HotbarItem::Redstone | HotbarItem::NetherWart => ([226, 44, 38, 255], [20, 80, 96]),
        HotbarItem::LapisLazuli => ([46, 92, 214, 255], diamond_pbr),
        HotbarItem::BlazeRod
        | HotbarItem::BlazePowder
        | HotbarItem::GlowstoneDust
        | HotbarItem::AmbrosiumShard
        | HotbarItem::MagmaCream => ([255, 198, 56, 255], glow_pbr),
        HotbarItem::NetherQuartz
        | HotbarItem::GhastTear
        | HotbarItem::Sugar
        | HotbarItem::Paper
        | HotbarItem::Feather
        | HotbarItem::PhantomMembrane => ([236, 236, 242, 255], [20, 88, 16]),
        HotbarItem::PrismarineShard => ([68, 196, 188, 255], diamond_pbr),
        HotbarItem::ShulkerShell | HotbarItem::ChorusFruit | HotbarItem::PoppedChorusFruit => {
            ([154, 88, 182, 255], stone_pbr)
        }
        HotbarItem::NetherBrickItem => ([92, 34, 42, 255], stone_pbr),
        HotbarItem::Bread | HotbarItem::Wheat | HotbarItem::Cake => ([212, 156, 76, 255], food_pbr),
        HotbarItem::Carrot => ([242, 134, 38, 255], food_pbr),
        HotbarItem::MelonSlice | HotbarItem::GlisteringMelon => ([226, 62, 68, 255], food_pbr),
        HotbarItem::RawBeef | HotbarItem::RawPorkchop | HotbarItem::RawMutton => {
            ([198, 64, 62, 255], food_pbr)
        }
        HotbarItem::CookedPorkchop
        | HotbarItem::CookedChicken
        | HotbarItem::CookedMutton
        | HotbarItem::CookedFish
        | HotbarItem::MushroomStew => ([208, 134, 96, 255], food_pbr),
        HotbarItem::RawChicken | HotbarItem::RawFish => ([226, 178, 158, 255], food_pbr),
        HotbarItem::SpiderEye | HotbarItem::FermentedSpiderEye => ([142, 26, 48, 255], food_pbr),
        HotbarItem::Wool | HotbarItem::Bone | HotbarItem::StringItem => {
            ([234, 232, 226, 255], food_pbr)
        }
        HotbarItem::Gunpowder => ([98, 102, 108, 255], stone_pbr),
        _ => ([196, 174, 134, 255], wood_pbr),
    }
}

/// Emits a list of rigidly-attached local sub-boxes transformed by a shared held-item anchor and rotation.
///
/// # Arguments
///
/// - `&mut DynamicPbrFrame<'_>` - Mutable per-frame instanced PBR collector.
/// - `[[f32; 3]; 4]` - Camera basis `[eye, right, up, forward]`.
/// - `[f32; 3]` - Camera-space item anchor position.
/// - `[f32; 3]` - Shared XYZ Euler rotation of the held item.
/// - `&[HeldVoxelPart]` - Sub-part `(local_offset, size, rgba, pbr_finish)` entries.
fn emit_held_local_parts(
    frame: &mut DynamicPbrFrame<'_>,
    basis: [[f32; 3]; 4],
    anchor: [f32; 3],
    rot_euler: [f32; 3],
    parts: &[HeldVoxelPart],
) {
    let (sx, cx): (f32, f32) = rot_euler[0].sin_cos();
    let (sy, cy): (f32, f32) = rot_euler[1].sin_cos();
    let (sz, cz): (f32, f32) = rot_euler[2].sin_cos();
    let sv: [f32; 3] = [sx, sy, sz];
    let cv: [f32; 3] = [cx, cy, cz];
    for &(offset, size, color, pbr_finish) in parts {
        let ro: [f32; 3] = rotate_euler_vec3(offset, sv, cv);
        let center_c: [f32; 3] = [anchor[0] + ro[0], anchor[1] + ro[1], anchor[2] + ro[2]];
        emit_instanced_cam_box(
            frame,
            basis,
            CamBoxSpec::new(center_c, size, rot_euler, color, pbr_finish, false, None),
        );
    }
}

/// Emits volumetric 3D spinning/bobbing dropped items, arrows, and flying wind charges as zero-vertex instances.
///
/// # Arguments
///
/// - `&BallisticsSystem` - Active dropped item, arrow, and wind charge entities.
/// - `[f32; 3]` - Current camera eye position for distance culling.
/// - `&mut DynamicPbrFrame<'_>` - Mutable per-frame instanced PBR collector.
pub(crate) fn append_ballistics_3d_meshes(
    ballistics: &BallisticsSystem,
    cam_pos: [f32; 3],
    frame: &mut DynamicPbrFrame<'_>,
) {
    let world_basis: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let wood_pbr: [u8; 3] = [6, 188, 0];
    let diamond_pbr: [u8; 3] = [108, 38, 18];
    let metal_pbr: [u8; 3] = [214, 68, 0];
    let food_pbr: [u8; 3] = [6, 148, 0];
    let glow_pbr: [u8; 3] = [40, 48, 165];
    for dropped in ballistics.get_dropped_items() {
        let p: [f32; 3] = dropped.get_pos();
        let d2: f32 = (p[0] - cam_pos[0]).powi(2) + (p[2] - cam_pos[2]).powi(2);
        if d2 > 56.0 * 56.0 {
            continue;
        }
        let age: f32 = dropped.get_age();
        let bob_y: f32 = (age * 2.4).sin() * 0.045 + 0.20;
        let center: [f32; 3] = [p[0], p[1] + bob_y, p[2]];
        let basis: [[f32; 3]; 4] = [center, world_basis[0], world_basis[1], world_basis[2]];
        let spin: f32 = age * 2.2;
        match dropped.get_item() {
            HotbarItem::Block(BlockId::SoulTorch) => {
                let rot: [f32; 3] = [0.0, spin, 0.0];
                let flicker: f32 = 1.0 + (age * 14.0).sin() * 0.08;
                let parts: [HeldVoxelPart; 2] = [
                    (
                        [0.0, -0.02, 0.0],
                        [0.055, 0.24, 0.055],
                        [78, 56, 42, 255],
                        wood_pbr,
                    ),
                    (
                        [0.0, 0.12, 0.0],
                        [0.072 * flicker, 0.08 * flicker, 0.072 * flicker],
                        [62, 232, 255, 255],
                        glow_pbr,
                    ),
                ];
                emit_held_local_parts(frame, basis, [0.0; 3], rot, &parts);
            }
            HotbarItem::NetherStar => {
                let star_glow: [u8; 3] = [28, 24, 240];
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.02, 0.0],
                        [0.24, 0.07, 0.07],
                        [0.3, spin * 1.4, 0.0],
                        [255, 252, 234, 255],
                        star_glow,
                        false,
                        None,
                    ),
                );
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.02, 0.0],
                        [0.07, 0.24, 0.07],
                        [0.3, spin * 1.4, 0.0],
                        [224, 246, 255, 255],
                        star_glow,
                        false,
                        None,
                    ),
                );
            }
            HotbarItem::SunRelic => {
                let solar_glow: [u8; 3] = [120, 28, 248];
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.02, 0.0],
                        [0.22, 0.22, 0.07],
                        [0.2, spin * 1.3, spin * 0.5],
                        [255, 224, 86, 255],
                        solar_glow,
                        false,
                        None,
                    ),
                );
            }
            flask if potion_elixir_style(flask).is_some() => {
                let (col, finish): ([u8; 4], [u8; 3]) =
                    potion_elixir_style(flask).unwrap_or(([116, 214, 255, 255], glow_pbr));
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.0, 0.0],
                        [0.16, 0.20, 0.16],
                        [0.0, spin, 0.0],
                        col,
                        finish,
                        false,
                        None,
                    ),
                );
            }
            HotbarItem::Block(BlockId::Torch) => {
                let rot: [f32; 3] = [0.0, spin, 0.0];
                let flicker: f32 = 1.0 + (age * 14.0).sin() * 0.08;
                let parts: [HeldVoxelPart; 2] = [
                    (
                        [0.0, -0.02, 0.0],
                        [0.055, 0.24, 0.055],
                        [136, 92, 48, 255],
                        wood_pbr,
                    ),
                    (
                        [0.0, 0.12, 0.0],
                        [0.072 * flicker, 0.08 * flicker, 0.072 * flicker],
                        [255, 198, 72, 255],
                        glow_pbr,
                    ),
                ];
                emit_held_local_parts(frame, basis, [0.0; 3], rot, &parts);
            }
            HotbarItem::Block(block) => {
                let m_top: MaterialId = MaterialId::from_block_face(block, BlockFace::Top);
                let m_bot: MaterialId = MaterialId::from_block_face(block, BlockFace::Bottom);
                let m_side: MaterialId = MaterialId::from_block_face(block, BlockFace::North);
                let face_mats: [u32; 6] = [
                    m_top.index() as u32,
                    m_bot.index() as u32,
                    m_side.index() as u32,
                    m_side.index() as u32,
                    m_side.index() as u32,
                    m_side.index() as u32,
                ];
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.0, 0.0],
                        [0.28, 0.28, 0.28],
                        [0.0, spin, 0.0],
                        [255, 255, 255, 255],
                        wood_pbr,
                        m_side.is_translucent(),
                        Some(face_mats),
                    ),
                );
            }
            HotbarItem::DiamondPickaxe => {
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.0, 0.0],
                        [0.05, 0.34, 0.05],
                        [0.0, spin, 0.35],
                        [142, 98, 56, 255],
                        wood_pbr,
                        false,
                        None,
                    ),
                );
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.14, 0.0],
                        [0.24, 0.06, 0.06],
                        [0.0, spin, 0.35],
                        [66, 228, 234, 255],
                        diamond_pbr,
                        false,
                        None,
                    ),
                );
            }
            HotbarItem::DiamondSword | HotbarItem::DiamondAxe | HotbarItem::DiamondShovel => {
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.0, 0.0],
                        [0.07, 0.34, 0.05],
                        [0.0, spin, 0.25],
                        [76, 234, 242, 255],
                        diamond_pbr,
                        false,
                        None,
                    ),
                );
            }
            HotbarItem::Bow => {
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.0, 0.0],
                        [0.06, 0.34, 0.10],
                        [0.0, spin, 0.2],
                        [154, 108, 62, 255],
                        wood_pbr,
                        false,
                        None,
                    ),
                );
            }
            HotbarItem::Apple => {
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.0, 0.0],
                        [0.20, 0.20, 0.20],
                        [0.0, spin, 0.0],
                        [218, 38, 42, 255],
                        food_pbr,
                        false,
                        None,
                    ),
                );
            }
            HotbarItem::CookedSteak => {
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.0, 0.0],
                        [0.24, 0.09, 0.18],
                        [0.0, spin, 0.12],
                        [138, 68, 42, 255],
                        food_pbr,
                        false,
                        None,
                    ),
                );
            }
            HotbarItem::EmptyBucket | HotbarItem::WaterBucket | HotbarItem::LavaBucket => {
                let col: [u8; 4] = match dropped.get_item() {
                    HotbarItem::WaterBucket => [56, 152, 232, 255],
                    HotbarItem::LavaBucket => [246, 112, 28, 255],
                    _ => [186, 194, 204, 255],
                };
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.0, 0.0],
                        [0.22, 0.24, 0.22],
                        [0.0, spin, 0.0],
                        col,
                        metal_pbr,
                        false,
                        None,
                    ),
                );
            }
            HotbarItem::Crossbow => {
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.0, 0.0],
                        [0.24, 0.07, 0.24],
                        [0.0, spin, 0.15],
                        [142, 92, 52, 255],
                        wood_pbr,
                        false,
                        None,
                    ),
                );
            }
            HotbarItem::Trident => {
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.0, 0.0],
                        [0.05, 0.36, 0.05],
                        [0.0, spin, 0.28],
                        [62, 198, 192, 255],
                        diamond_pbr,
                        false,
                        None,
                    ),
                );
            }
            HotbarItem::Shield => {
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.0, 0.0],
                        [0.20, 0.28, 0.05],
                        [0.0, spin, 0.08],
                        [152, 108, 60, 255],
                        wood_pbr,
                        false,
                        None,
                    ),
                );
            }
            HotbarItem::EyeOfEnder | HotbarItem::EnderPearl | HotbarItem::FireCharge => {
                let (col, finish): ([u8; 4], [u8; 3]) = match dropped.get_item() {
                    HotbarItem::EyeOfEnder => ([56, 224, 152, 255], glow_pbr),
                    HotbarItem::EnderPearl => ([28, 134, 126, 255], diamond_pbr),
                    _ => ([255, 138, 32, 255], glow_pbr),
                };
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.0, 0.0],
                        [0.18, 0.18, 0.18],
                        [spin * 0.5, spin, 0.2],
                        col,
                        finish,
                        false,
                        None,
                    ),
                );
            }
            HotbarItem::WindCharge => {
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.0, 0.0],
                        [0.20, 0.20, 0.20],
                        [spin * 0.7, spin, 0.2],
                        [214, 246, 255, 255],
                        glow_pbr,
                        false,
                        None,
                    ),
                );
            }
            other => {
                let (col, finish): ([u8; 4], [u8; 3]) = held_item_material_style(other);
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.0, 0.0],
                        [0.20, 0.20, 0.10],
                        [0.0, spin, 0.15],
                        col,
                        finish,
                        false,
                        None,
                    ),
                );
            }
        }
    }
    for wc in ballistics.get_wind_charges() {
        let p: [f32; 3] = wc.get_pos();
        let basis: [[f32; 3]; 4] = [p, world_basis[0], world_basis[1], world_basis[2]];
        let spin: f32 = wc.get_age() * 14.0;
        emit_instanced_cam_box(
            frame,
            basis,
            CamBoxSpec::new(
                [0.0, 0.0, 0.0],
                [0.24, 0.24, 0.24],
                [spin, spin * 1.3, 0.4],
                [214, 246, 255, 255],
                glow_pbr,
                false,
                None,
            ),
        );
        emit_instanced_cam_box(
            frame,
            basis,
            CamBoxSpec::new(
                [0.0, 0.0, 0.0],
                [0.36, 0.06, 0.36],
                [0.5, -spin * 1.6, 0.3],
                [146, 224, 252, 255],
                glow_pbr,
                false,
                None,
            ),
        );
    }
    for arrow in ballistics.get_arrows() {
        let p: [f32; 3] = arrow.get_pos();
        let vel: [f32; 3] = arrow.get_vel();
        let basis: [[f32; 3]; 4] = [p, world_basis[0], world_basis[1], world_basis[2]];
        let yaw: f32 = vel[0].atan2(vel[2]);
        let horiz: f32 = vel[0].hypot(vel[2]).max(1e-4);
        let pitch: f32 = -vel[1].atan2(horiz);
        let rot: [f32; 3] = [pitch, yaw, 0.0];
        emit_instanced_cam_box(
            frame,
            basis,
            CamBoxSpec::new(
                [0.0, 0.0, 0.0],
                [0.04, 0.04, 0.56],
                rot,
                [164, 120, 70, 255],
                wood_pbr,
                false,
                None,
            ),
        );
        let tip_col: [u8; 4] = if arrow.get_from_player() {
            [90, 232, 240, 255]
        } else {
            [220, 224, 232, 255]
        };
        emit_instanced_cam_box(
            frame,
            basis,
            CamBoxSpec::new(
                [0.0, 0.0, 0.0],
                [0.075, 0.075, 0.14],
                rot,
                tip_col,
                diamond_pbr,
                false,
                None,
            ),
        );
    }
}

/// Emits segmented pulsating magenta-white 3D healing beams connecting End Crystals to the Ender Dragon.
///
/// # Arguments
///
/// - `&[([f32; 3], [f32; 3])]` - World-space `(crystal_pos, dragon_pos)` beam endpoint pairs.
/// - `f32` - Continuous animation clock in seconds.
/// - `&mut DynamicPbrFrame<'_>` - Mutable per-frame instanced PBR collector.
pub(crate) fn append_crystal_healing_beams(
    beams: &[([f32; 3], [f32; 3])],
    anim_time: f32,
    frame: &mut DynamicPbrFrame<'_>,
) {
    let core_pbr: [u8; 3] = [16, 28, 255];
    let sheath_pbr: [u8; 3] = [10, 40, 236];
    for &(start, end) in beams {
        let delta: [f32; 3] = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
        let dist: f32 = render_dot3(delta, delta).sqrt();
        if dist < 0.25 {
            continue;
        }
        let fwd: [f32; 3] = [delta[0] / dist, delta[1] / dist, delta[2] / dist];
        let ref_up: [f32; 3] = if fwd[1].abs() > 0.92 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let right: [f32; 3] = render_normalize3(render_cross3(fwd, ref_up));
        let up: [f32; 3] = render_normalize3(render_cross3(right, fwd));
        let segments: usize = ((dist / 1.45).ceil() as usize).clamp(4, 28);
        let seg_len: f32 = dist / segments as f32;
        for seg_idx in 0..segments {
            let t: f32 = (seg_idx as f32 + 0.5) / segments as f32;
            let wave: f32 = ((t * 5.0 - anim_time * 4.2) * TAU).sin() * 0.5 + 0.5;
            let center: [f32; 3] = [
                start[0] + delta[0] * t,
                start[1] + delta[1] * t,
                start[2] + delta[2] * t,
            ];
            let basis: [[f32; 3]; 4] = [center, right, up, fwd];
            let core_w: f32 = 0.14 + wave * 0.09;
            let core_col: [u8; 4] = [255, (172.0 + wave * 74.0) as u8, 255, 255];
            emit_instanced_cam_box(
                frame,
                basis,
                CamBoxSpec::new(
                    [0.0, 0.0, 0.0],
                    [core_w, core_w, seg_len * 0.94],
                    [0.0, 0.0, anim_time * 2.2 + seg_idx as f32 * 0.45],
                    core_col,
                    core_pbr,
                    false,
                    None,
                ),
            );
            if seg_idx % 2 == 0 {
                let ring_w: f32 = 0.34 + wave * 0.14;
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.0, 0.0],
                        [ring_w, ring_w, seg_len * 0.36],
                        [0.0, 0.0, -anim_time * 3.4 + seg_idx as f32 * 0.65],
                        [226, 72, 255, 138],
                        sheath_pbr,
                        true,
                        None,
                    ),
                );
            }
        }
    }
}

/// Scans nearby loaded emissive blocks for Beacons or Sunstone shrines and emits vertical translucent sky beams.
///
/// # Arguments
///
/// - `&InfiniteWorld` - Active infinite voxel world.
/// - `[f32; 3]` - Current camera eye world position.
/// - `f32` - Continuous animation clock in seconds.
/// - `&mut DynamicPbrFrame<'_>` - Mutable per-frame instanced PBR collector.
pub(crate) fn append_beacon_sky_beams(
    world: &InfiniteWorld,
    cam_pos: [f32; 3],
    anim_time: f32,
    frame: &mut DynamicPbrFrame<'_>,
) {
    let world_basis: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let mut beams: Vec<(f32, [i32; 3], BlockId)> = Vec::new();
    for (pos, block) in world.collect_nearby_emissives(cam_pos, BEACON_BEAM_SEARCH_RADIUS) {
        if !matches!(block, BlockId::Beacon | BlockId::Sunstone) {
            continue;
        }
        if world.get_block(pos[0], pos[1] + 1, pos[2]).is_opaque() {
            continue;
        }
        let d2: f32 =
            (pos[0] as f32 + 0.5 - cam_pos[0]).powi(2) + (pos[2] as f32 + 0.5 - cam_pos[2]).powi(2);
        beams.push((d2, pos, block));
    }
    beams.sort_by(|a: &(f32, [i32; 3], BlockId), b: &(f32, [i32; 3], BlockId)| a.0.total_cmp(&b.0));
    beams.truncate(MAX_BEACON_BEAMS);
    for (_, pos, block) in beams {
        let is_sunstone: bool = block == BlockId::Sunstone;
        let pulse: f32 = 1.0 + (anim_time * 3.2 + pos[0] as f32 * 0.5).sin() * 0.08;
        let core_w: f32 = if is_sunstone { 0.28 } else { 0.24 } * pulse;
        let halo_w: f32 = if is_sunstone { 0.60 } else { 0.52 } * pulse;
        let (core_col, halo_col): ([u8; 4], [u8; 4]) = if is_sunstone {
            ([255, 244, 186, 210], [255, 198, 72, 94])
        } else {
            ([218, 252, 255, 218], [96, 232, 255, 108])
        };
        let origin: [f32; 3] = [
            pos[0] as f32 + 0.5,
            pos[1] as f32 + 1.0 + BEACON_BEAM_HEIGHT * 0.5,
            pos[2] as f32 + 0.5,
        ];
        let basis: [[f32; 3]; 4] = [origin, world_basis[0], world_basis[1], world_basis[2]];
        let spin: f32 = if is_sunstone {
            -anim_time * 0.85
        } else {
            anim_time * 1.15
        };
        emit_instanced_cam_box(
            frame,
            basis,
            CamBoxSpec::new(
                [0.0, 0.0, 0.0],
                [core_w, BEACON_BEAM_HEIGHT, core_w],
                [0.0, spin, 0.0],
                core_col,
                [12, 24, 255],
                true,
                None,
            ),
        );
        emit_instanced_cam_box(
            frame,
            basis,
            CamBoxSpec::new(
                [0.0, 0.0, 0.0],
                [halo_w, BEACON_BEAM_HEIGHT, halo_w],
                [0.0, -spin * 0.7, 0.0],
                halo_col,
                [8, 36, 218],
                true,
                None,
            ),
        );
    }
}

/// Emits dimension-specific 3D celestial backdrop cues (End cosmic starfield & Heaven golden sunbeam aura).
///
/// # Arguments
///
/// - `DimensionId` - Active sandbox dimension.
/// - `[f32; 3]` - Current camera eye position.
/// - `[f32; 3]` - Normalized directional light vector.
/// - `f32` - Continuous animation clock in seconds.
/// - `&mut DynamicPbrFrame<'_>` - Mutable per-frame instanced PBR collector.
pub(crate) fn append_dimension_celestial_cues(
    dim: DimensionId,
    eye: [f32; 3],
    sun_dir: [f32; 3],
    anim_time: f32,
    frame: &mut DynamicPbrFrame<'_>,
) {
    let world_basis: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    match dim {
        DimensionId::End => {
            let star_pbr: [u8; 3] = [8, 24, 255];
            let nebula_pbr: [u8; 3] = [4, 48, 196];
            for idx in 0..44_u32 {
                let h0: f32 = ((idx.wrapping_mul(2_654_435_761) >> 8) & 0xFFFF) as f32 / 65535.0;
                let h1: f32 = ((idx.wrapping_mul(1_597_334_677) >> 8) & 0xFFFF) as f32 / 65535.0;
                let h2: f32 = ((idx.wrapping_mul(3_266_489_917) >> 8) & 0xFFFF) as f32 / 65535.0;
                let az: f32 = h0 * TAU + anim_time * 0.008;
                let elev: f32 = 0.14 + h1 * 1.28;
                let radius: f32 = 250.0 + h2 * 55.0;
                let ce: f32 = elev.cos();
                let pos: [f32; 3] = [
                    eye[0] + az.cos() * ce * radius,
                    eye[1] + elev.sin() * radius,
                    eye[2] + az.sin() * ce * radius,
                ];
                let twinkle: f32 = 0.62 + 0.38 * (anim_time * (1.8 + h2 * 2.6) + h0 * TAU).sin();
                let sz: f32 = (1.1 + h2 * 1.6) * twinkle;
                let col: [u8; 4] = if idx % 3 == 0 {
                    [236, 224, 255, 255]
                } else if idx % 3 == 1 {
                    [188, 232, 255, 255]
                } else {
                    [246, 178, 255, 255]
                };
                let basis: [[f32; 3]; 4] = [pos, world_basis[0], world_basis[1], world_basis[2]];
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.0, 0.0],
                        [sz, sz, sz],
                        [h1 * PI, az, h2 * PI],
                        col,
                        star_pbr,
                        false,
                        None,
                    ),
                );
            }
            for band in 0..6_u32 {
                let ang: f32 = (band as f32 / 6.0) * PI - 0.5 * PI + anim_time * 0.012;
                let pos: [f32; 3] = [
                    eye[0] + ang.cos() * 190.0,
                    eye[1] + 150.0 + (band as f32 * 1.1).sin() * 22.0,
                    eye[2] + ang.sin() * 190.0,
                ];
                let basis: [[f32; 3]; 4] = [pos, world_basis[0], world_basis[1], world_basis[2]];
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.0, 0.0],
                        [46.0, 2.8, 16.0],
                        [0.12, -ang, 0.25],
                        [142, 64, 228, 56],
                        nebula_pbr,
                        true,
                        None,
                    ),
                );
            }
        }
        DimensionId::Heaven => {
            let sun_pos: [f32; 3] = [
                eye[0] + sun_dir[0] * 240.0,
                eye[1] + sun_dir[1] * 240.0,
                eye[2] + sun_dir[2] * 240.0,
            ];
            let fwd: [f32; 3] = render_normalize3(sun_dir);
            let ref_up: [f32; 3] = if fwd[1].abs() > 0.92 {
                [1.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 0.0]
            };
            let right: [f32; 3] = render_normalize3(render_cross3(fwd, ref_up));
            let up: [f32; 3] = render_normalize3(render_cross3(right, fwd));
            let basis: [[f32; 3]; 4] = [sun_pos, right, up, fwd];
            let pulse: f32 = 1.0 + (anim_time * 1.4).sin() * 0.06;
            emit_instanced_cam_box(
                frame,
                basis,
                CamBoxSpec::new(
                    [0.0, 0.0, 0.0],
                    [20.0 * pulse, 20.0 * pulse, 3.0],
                    [0.0, 0.0, anim_time * 0.18],
                    [255, 248, 204, 255],
                    [16, 20, 255],
                    false,
                    None,
                ),
            );
            emit_instanced_cam_box(
                frame,
                basis,
                CamBoxSpec::new(
                    [0.0, 0.0, -2.0],
                    [44.0 * pulse, 44.0 * pulse, 2.0],
                    [0.0, 0.0, -anim_time * 0.14],
                    [255, 226, 128, 86],
                    [8, 32, 232],
                    true,
                    None,
                ),
            );
            for ray in 0..4_u32 {
                let angle: f32 = (ray as f32 / 4.0) * PI + anim_time * 0.10;
                emit_instanced_cam_box(
                    frame,
                    basis,
                    CamBoxSpec::new(
                        [0.0, 0.0, -4.0],
                        [74.0 * pulse, 5.5, 1.5],
                        [0.0, 0.0, angle],
                        [255, 238, 164, 62],
                        [8, 36, 220],
                        true,
                        None,
                    ),
                );
            }
        }
        DimensionId::Overworld | DimensionId::Nether => {}
    }
}

/// Rotates a local vector by XYZ Euler angles.
///
/// # Arguments
/// - `[f32; 3]` - Local vector.
/// - `[f32; 3]` - Sine of `(rx, ry, rz)`.
/// - `[f32; 3]` - Cosine of `(rx, ry, rz)`.
///
/// # Returns
/// - `[f32; 3]` - Rotated vector.
fn rotate_euler_vec3(v: [f32; 3], s: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let x1: f32 = v[0] * c[1] + v[2] * s[1];
    let y1: f32 = v[1];
    let z1: f32 = -v[0] * s[1] + v[2] * c[1];
    let x2: f32 = x1;
    let y2: f32 = y1 * c[0] - z1 * s[0];
    let z2: f32 = y1 * s[0] + z1 * c[0];
    [x2 * c[2] - y2 * s[2], x2 * s[2] + y2 * c[2], z2]
}

/// Emits one oriented 3D box as a pure GPU instance referencing the static unit cube.
///
/// # Arguments
/// - `&mut DynamicPbrFrame<'_>` - Mutable per-frame instanced PBR collector.
/// - `[[f32; 3]; 4]` - Basis `[origin, right, up, forward]`.
/// - `CamBoxSpec` - Local-space box transform, material finish, and color parameters.
fn emit_instanced_cam_box(frame: &mut DynamicPbrFrame<'_>, basis: [[f32; 3]; 4], spec: CamBoxSpec) {
    let center_c: [f32; 3] = spec.get_center_c();
    let size: [f32; 3] = spec.get_size();
    let rot_euler: [f32; 3] = spec.get_rot_euler();
    let color: [u8; 4] = spec.get_color();
    let pbr_finish: [u8; 3] = spec.get_pbr_finish();
    let is_translucent: bool = spec.get_is_translucent();
    let face_mats: Option<[u32; 6]> = spec.get_face_mats();
    let eye: [f32; 3] = basis[0];
    let r: [f32; 3] = basis[1];
    let u: [f32; 3] = basis[2];
    let f: [f32; 3] = basis[3];
    let (sx, cx): (f32, f32) = rot_euler[0].sin_cos();
    let (sy, cy): (f32, f32) = rot_euler[1].sin_cos();
    let (sz, cz): (f32, f32) = rot_euler[2].sin_cos();
    let sv: [f32; 3] = [sx, sy, sz];
    let cv: [f32; 3] = [cx, cy, cz];
    let ax: [f32; 3] = rotate_euler_vec3([size[0], 0.0, 0.0], sv, cv);
    let ay: [f32; 3] = rotate_euler_vec3([0.0, size[1], 0.0], sv, cv);
    let az: [f32; 3] = rotate_euler_vec3([0.0, 0.0, size[2]], sv, cv);
    let c0: [f32; 3] = [
        r[0] * ax[0] + u[0] * ax[1] + f[0] * ax[2],
        r[1] * ax[0] + u[1] * ax[1] + f[1] * ax[2],
        r[2] * ax[0] + u[2] * ax[1] + f[2] * ax[2],
    ];
    let c1: [f32; 3] = [
        r[0] * ay[0] + u[0] * ay[1] + f[0] * ay[2],
        r[1] * ay[0] + u[1] * ay[1] + f[1] * ay[2],
        r[2] * ay[0] + u[2] * ay[1] + f[2] * ay[2],
    ];
    let c2: [f32; 3] = [
        r[0] * az[0] + u[0] * az[1] + f[0] * az[2],
        r[1] * az[0] + u[1] * az[1] + f[1] * az[2],
        r[2] * az[0] + u[2] * az[1] + f[2] * az[2],
    ];
    let c3: [f32; 3] = [
        eye[0] + r[0] * center_c[0] + u[0] * center_c[1] + f[0] * center_c[2],
        eye[1] + r[1] * center_c[0] + u[1] * center_c[1] + f[1] * center_c[2],
        eye[2] + r[2] * center_c[0] + u[2] * center_c[1] + f[2] * center_c[2],
    ];
    let model: [f32; 16] = [
        c0[0], c0[1], c0[2], 0.0, c1[0], c1[1], c1[2], 0.0, c2[0], c2[1], c2[2], 0.0, c3[0], c3[1],
        c3[2], 1.0,
    ];
    let mat_idx: u32 = if face_mats.is_some() {
        0
    } else if is_translucent || color[3] < 255 {
        frame.resolve_color_material(color, pbr_finish)
    } else {
        frame.resolve_solid_material([color[0], color[1], color[2]], pbr_finish)
    };
    frame.emit_unit_cube_instance(model, mat_idx, is_translucent, face_mats);
}

/// Renders a lightweight scenic sky-and-lake preview for headless software mode.
///
/// # Arguments
///
/// - `&mut [u8]` - Destination RGBA8 framebuffer slice.
/// - `u32` - Framebuffer width in pixels.
/// - `u32` - Framebuffer height in pixels.
/// - `f32` - Normalized time of day in `[0.0, 1.0)`.
/// - `bool` - Whether rainy overcast sky tint is active.
pub(crate) fn render_headless_sky_preview(
    pixels: &mut [u8],
    width: u32,
    height: u32,
    time_of_day: f32,
    raining: bool,
) {
    let atmo: AtmosphereParams = compute_atmosphere(time_of_day, raining, false);
    let zen: [f32; 3] = atmo.get_sky_zenith();
    let hor: [f32; 3] = atmo.get_sky_horizon();
    let w: usize = width.max(1) as usize;
    let h: usize = height.max(1) as usize;
    for y in 0..h {
        let v: f32 = y as f32 / h as f32;
        let is_water: bool = v > 0.54;
        let t: f32 = if is_water {
            ((v - 0.54) / 0.46).clamp(0.0, 1.0)
        } else {
            (1.0 - v / 0.54).clamp(0.0, 1.0).powf(0.65)
        };
        let r: u8 = (((hor[0] * (1.0 - t) + zen[0] * t) * if is_water { 0.82 } else { 1.0 })
            .clamp(0.0, 1.0)
            * 255.0) as u8;
        let g: u8 = (((hor[1] * (1.0 - t) + zen[1] * t) * if is_water { 0.86 } else { 1.0 })
            .clamp(0.0, 1.0)
            * 255.0) as u8;
        let b: u8 = (((hor[2] * (1.0 - t) + zen[2] * t) * if is_water { 0.94 } else { 1.0 })
            .clamp(0.0, 1.0)
            * 255.0) as u8;
        let row_start: usize = y * w * 4;
        for x in 0..w {
            let idx: usize = row_start + x * 4;
            if idx + 3 < pixels.len() {
                pixels[idx] = r;
                pixels[idx + 1] = g;
                pixels[idx + 2] = b;
                pixels[idx + 3] = 255;
            }
        }
    }
}

/// Draws a wireframe highlight box around the currently targeted voxel.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
/// - `&[f32; 16]` - Current view-projection matrix.
/// - `RaycastHit` - Targeted block raycast hit.
/// - `f32` - Normalized survival mining progress in `[0.0, 1.0]`.
pub(crate) fn draw_target_block_wireframe(
    ctx: &mut GameRenderContext<'_>,
    vp_w: f32,
    vp_h: f32,
    view_proj: &[f32; 16],
    hit: RaycastHit,
    mining_progress: f32,
) {
    let eps: f32 = 0.004;
    let blk: [i32; 3] = hit.get_block();
    let x0: f32 = blk[0] as f32 - eps;
    let y0: f32 = blk[1] as f32 - eps;
    let z0: f32 = blk[2] as f32 - eps;
    let x1: f32 = blk[0] as f32 + 1.0 + eps;
    let y1: f32 = blk[1] as f32 + 1.0 + eps;
    let z1: f32 = blk[2] as f32 + 1.0 + eps;
    let world_corners: [[f32; 3]; 8] = [
        [x0, y0, z0],
        [x1, y0, z0],
        [x1, y0, z1],
        [x0, y0, z1],
        [x0, y1, z0],
        [x1, y1, z0],
        [x1, y1, z1],
        [x0, y1, z1],
    ];
    let mut screen: [Option<Point>; 8] = [None; 8];
    for (i, p) in world_corners.iter().enumerate() {
        screen[i] = project_to_viewport(*p, view_proj, vp_w, vp_h);
    }
    let outer_color: Color = Color::rgba(14, 18, 22, 198);
    let inner_color: Color = if mining_progress > 0.02 {
        Color::rgba(255, 224, 118, 232)
    } else {
        Color::rgba(236, 244, 248, 128)
    };
    let width: f32 = if mining_progress > 0.02 { 2.0 } else { 1.4 };
    for &(a, b) in &WIREFRAME_CUBE_EDGES {
        if let (Some(pa), Some(pb)) = (screen[a], screen[b]) {
            ctx.draw_line(pa, pb, width + 1.0, outer_color);
            ctx.draw_line(pa, pb, width, inner_color);
        }
    }
    let stage: usize = ((mining_progress.clamp(0.0, 0.999)) * 10.0) as usize;
    if mining_progress > 0.04 {
        draw_mining_crack_stage(ctx, vp_w, vp_h, view_proj, hit, stage);
    }
}

/// Draws progressive 10-stage mining fracture lines across the hit voxel face.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
/// - `&[f32; 16]` - Current view-projection matrix.
/// - `RaycastHit` - Targeted block raycast hit with face normal.
/// - `usize` - Fracture stage in `0..=9`.
fn draw_mining_crack_stage(
    ctx: &mut GameRenderContext<'_>,
    vp_w: f32,
    vp_h: f32,
    view_proj: &[f32; 16],
    hit: RaycastHit,
    stage: usize,
) {
    let blk: [i32; 3] = hit.get_block();
    let nrm: [i32; 3] = hit.get_normal();
    let cx: f32 = blk[0] as f32 + 0.5 + nrm[0] as f32 * 0.506;
    let cy: f32 = blk[1] as f32 + 0.5 + nrm[1] as f32 * 0.506;
    let cz: f32 = blk[2] as f32 + 0.5 + nrm[2] as f32 * 0.506;
    let (tu, tv): ([f32; 3], [f32; 3]) = if nrm[1] != 0 {
        ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0])
    } else if nrm[0] != 0 {
        ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0])
    } else {
        ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0])
    };
    let rays: [([f32; 2], [f32; 2]); 10] = [
        ([0.0, 0.0], [0.18, 0.14]),
        ([0.0, 0.0], [-0.20, -0.12]),
        ([0.18, 0.14], [0.36, 0.06]),
        ([-0.20, -0.12], [-0.34, -0.30]),
        ([0.0, 0.0], [-0.14, 0.24]),
        ([0.0, 0.0], [0.22, -0.26]),
        ([0.36, 0.06], [0.46, 0.34]),
        ([-0.14, 0.24], [-0.42, 0.38]),
        ([0.22, -0.26], [0.44, -0.40]),
        ([-0.34, -0.30], [0.08, -0.44]),
    ];
    let count: usize = (stage + 1).min(rays.len());
    let crack_col: Color = Color::rgba(16, 18, 22, (130 + stage * 12).min(242) as u8);
    let crack_w: f32 = 1.4 + (stage as f32) * 0.16;
    for &(a_uv, b_uv) in &rays[..count] {
        let pa_w: [f32; 3] = [
            cx + tu[0] * a_uv[0] + tv[0] * a_uv[1],
            cy + tu[1] * a_uv[0] + tv[1] * a_uv[1],
            cz + tu[2] * a_uv[0] + tv[2] * a_uv[1],
        ];
        let pb_w: [f32; 3] = [
            cx + tu[0] * b_uv[0] + tv[0] * b_uv[1],
            cy + tu[1] * b_uv[0] + tv[1] * b_uv[1],
            cz + tu[2] * b_uv[0] + tv[2] * b_uv[1],
        ];
        if let (Some(sa), Some(sb)) = (
            project_to_viewport(pa_w, view_proj, vp_w, vp_h),
            project_to_viewport(pb_w, view_proj, vp_w, vp_h),
        ) {
            ctx.draw_line(sa, sb, crack_w, crack_col);
        }
    }
}

/// Projects a 3D world position into 2D logical viewport coordinates.
///
/// # Arguments
///
/// - `[f32; 3]` - World-space point.
/// - `&[f32; 16]` - Column-major view-projection matrix.
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
///
/// # Returns
///
/// - `Option<Point>` - Screen point if in front of the camera and inside clip depth.
pub(crate) fn project_to_viewport(
    p: [f32; 3],
    vp: &[f32; 16],
    vp_w: f32,
    vp_h: f32,
) -> Option<Point> {
    let cx: f32 = vp[0] * p[0] + vp[4] * p[1] + vp[8] * p[2] + vp[12];
    let cy: f32 = vp[1] * p[0] + vp[5] * p[1] + vp[9] * p[2] + vp[13];
    let cz: f32 = vp[2] * p[0] + vp[6] * p[1] + vp[10] * p[2] + vp[14];
    let cw: f32 = vp[3] * p[0] + vp[7] * p[1] + vp[11] * p[2] + vp[15];
    let out_of_clip: bool = cw <= 0.05 || cz < 0.0;
    if out_of_clip || cz > cw {
        return None;
    }
    let sx: f32 = (cx / cw * 0.5 + 0.5) * vp_w;
    let sy: f32 = (0.5 - cy / cw * 0.5) * vp_h;
    Some(Point::new(sx, sy))
}

/// Builds a right-handed perspective view-projection matrix with `[0, 1]` Metal clip depth.
///
/// # Arguments
///
/// - `[f32; 3]` - Camera eye position.
/// - `[f32; 3]` - Camera look direction.
/// - `f32` - Viewport aspect ratio.
/// - `f32` - Vertical field of view in radians.
/// - `f32` - Near clip plane distance.
/// - `f32` - Far clip plane distance.
///
/// # Returns
///
/// - `[f32; 16]` - Column-major 4x4 view-projection matrix.
pub(crate) fn build_view_proj(
    eye: [f32; 3],
    forward: [f32; 3],
    aspect: f32,
    fov_y: f32,
    near: f32,
    far: f32,
) -> [f32; 16] {
    let f: [f32; 3] = render_normalize3(forward);
    let r: [f32; 3] = render_normalize3(render_cross3(f, [0.0, 1.0, 0.0]));
    let u: [f32; 3] = render_cross3(r, f);
    let tx: f32 = -render_dot3(r, eye);
    let ty: f32 = -render_dot3(u, eye);
    let tz: f32 = render_dot3(f, eye);
    let view: [f32; 16] = [
        r[0], u[0], -f[0], 0.0, r[1], u[1], -f[1], 0.0, r[2], u[2], -f[2], 0.0, tx, ty, tz, 1.0,
    ];
    let fy: f32 = 1.0 / (fov_y * 0.5).tan();
    let fx: f32 = fy / aspect;
    let nf: f32 = 1.0 / (near - far);
    let proj: [f32; 16] = [
        fx,
        0.0,
        0.0,
        0.0,
        0.0,
        fy,
        0.0,
        0.0,
        0.0,
        0.0,
        far * nf,
        -1.0,
        0.0,
        0.0,
        near * far * nf,
        0.0,
    ];
    mul_mat4(proj, view)
}

/// Returns the 4x4 identity matrix in column-major order.
///
/// # Returns
///
/// - `[f32; 16]` - Identity matrix.
pub(crate) fn identity_mat4() -> [f32; 16] {
    [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
}

/// Multiplies two column-major 4x4 matrices.
///
/// # Arguments
///
/// - `[f32; 16]` - Left matrix.
/// - `[f32; 16]` - Right matrix.
///
/// # Returns
///
/// - `[f32; 16]` - Product matrix `a * b`.
fn mul_mat4(a: [f32; 16], b: [f32; 16]) -> [f32; 16] {
    let mut out: [f32; 16] = [0.0; 16];
    for col in 0..4 {
        for row in 0..4 {
            out[col * 4 + row] = a[row] * b[col * 4]
                + a[4 + row] * b[col * 4 + 1]
                + a[8 + row] * b[col * 4 + 2]
                + a[12 + row] * b[col * 4 + 3];
        }
    }
    out
}

/// Computes the 3D dot product.
///
/// # Arguments
///
/// - `[f32; 3]` - First vector.
/// - `[f32; 3]` - Second vector.
///
/// # Returns
///
/// - `f32` - Dot product scalar.
fn render_dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Computes the 3D cross product.
///
/// # Arguments
///
/// - `[f32; 3]` - First vector.
/// - `[f32; 3]` - Second vector.
///
/// # Returns
///
/// - `[f32; 3]` - Cross product vector.
fn render_cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Normalizes a 3D vector with an upward fallback for near-zero lengths.
///
/// # Arguments
///
/// - `[f32; 3]` - Vector to normalize.
///
/// # Returns
///
/// - `[f32; 3]` - Unit-length direction vector.
fn render_normalize3(v: [f32; 3]) -> [f32; 3] {
    let len: f32 = render_dot3(v, v).sqrt();
    if len > 1e-6 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        [0.0, 1.0, 0.0]
    }
}
