use super::*;

/// Computes the camera eye and forward vector with wall-collision spring-arm in third-person modes.
///
/// # Arguments
/// - `[f32; 3]` - Player eye position in world space.
/// - `[f32; 3]` - Normalized player look direction.
/// - `CameraPerspective` - Active camera perspective mode.
/// - `f32` - Vertical walk bob offset in blocks.
/// - `f32` - Landing impact dip offset in blocks.
/// - `&InfiniteWorld` - Active infinite voxel world for spring-arm collision checks.
///
/// # Returns
/// - `CameraRig` - Resolved camera rig transform.
pub(crate) fn compute_camera_rig(
    player_eye: [f32; 3],
    look_dir: [f32; 3],
    perspective: CameraPerspective,
    bob_offset: f32,
    landing_dip: f32,
    world: &InfiniteWorld,
) -> CameraRig {
    let base_eye: [f32; 3] = [
        player_eye[0],
        player_eye[1] + bob_offset - landing_dip,
        player_eye[2],
    ];
    match perspective {
        CameraPerspective::FirstPerson => CameraRig::new(base_eye, look_dir, perspective),
        CameraPerspective::ThirdPersonBack | CameraPerspective::ThirdPersonFront => {
            let sign: f32 = if perspective == CameraPerspective::ThirdPersonBack {
                -1.0
            } else {
                1.0
            };
            let arm_dir: [f32; 3] = [look_dir[0] * sign, look_dir[1] * sign, look_dir[2] * sign];
            let max_dist: f32 = 3.8;
            let step: f32 = 0.08;
            let mut safe_dist: f32 = 0.0;
            let mut d: f32 = step;
            while d <= max_dist {
                let px: f32 = base_eye[0] + arm_dir[0] * d;
                let py: f32 = base_eye[1] + arm_dir[1] * d;
                let pz: f32 = base_eye[2] + arm_dir[2] * d;
                if world.is_solid(px.floor() as i32, py.floor() as i32, pz.floor() as i32) {
                    safe_dist = (d - 0.24).max(0.25);
                    break;
                }
                safe_dist = d;
                d += step;
            }
            let cam_eye: [f32; 3] = [
                base_eye[0] + arm_dir[0] * safe_dist,
                base_eye[1] + arm_dir[1] * safe_dist,
                base_eye[2] + arm_dir[2] * safe_dist,
            ];
            let forward: [f32; 3] = if perspective == CameraPerspective::ThirdPersonBack {
                look_dir
            } else {
                [-look_dir[0], -look_dir[1], -look_dir[2]]
            };
            CameraRig::new(cam_eye, forward, perspective)
        }
    }
}

/// Renders an articulated six-part third-person avatar projected through the view-projection matrix.
///
/// # Arguments
/// - `&mut GameRenderContext<'_>` - Active 2D overlay render context.
/// - `[f32; 2]` - Viewport width and height in logical pixels.
/// - `&[f32; 16]` - Column-major view-projection matrix.
/// - `[f32; 3]` - Player feet world position.
/// - `[f32; 3]` - Player yaw, walk phase, and arm swing progress.
/// - `bool` - Whether the player is sneaking.
pub(crate) fn draw_third_person_avatar(
    ctx: &mut GameRenderContext<'_>,
    viewport: [f32; 2],
    view_proj: &[f32; 16],
    player_pos: [f32; 3],
    pose: [f32; 3],
    sneaking: bool,
) {
    let vp_w: f32 = viewport[0];
    let vp_h: f32 = viewport[1];
    let yaw: f32 = pose[0];
    let walk_phase: f32 = pose[1];
    let swing_t: f32 = pose[2];
    let rx: f32 = yaw.cos();
    let rz: f32 = yaw.sin();
    let fx: f32 = -yaw.sin();
    let fz: f32 = yaw.cos();
    let crouch: f32 = if sneaking { 0.22 } else { 0.0 };
    let stride: f32 = walk_phase.sin() * 0.28;
    let arm_swing: f32 = (swing_t * PI).sin() * 0.55;
    let hip_y: f32 = 0.72 - crouch * 0.5;
    let shoulder_y: f32 = 1.40 - crouch;
    let head_y: f32 = 1.66 - crouch;
    let basis: [f32; 4] = [rx, rz, fx, fz];
    let segments: [([f32; 3], [f32; 3], f32, Color); 5] = [
        (
            avatar_point(player_pos, basis, -0.13, hip_y, 0.0),
            avatar_point(player_pos, basis, -0.13, 0.05, stride),
            7.5,
            Color::rgba(44, 68, 128, 240),
        ),
        (
            avatar_point(player_pos, basis, 0.13, hip_y, 0.0),
            avatar_point(player_pos, basis, 0.13, 0.05, -stride),
            7.5,
            Color::rgba(44, 68, 128, 240),
        ),
        (
            avatar_point(player_pos, basis, 0.0, hip_y, 0.0),
            avatar_point(
                player_pos,
                basis,
                0.0,
                shoulder_y,
                if sneaking { 0.14 } else { 0.0 },
            ),
            14.0,
            Color::rgba(46, 152, 168, 245),
        ),
        (
            avatar_point(player_pos, basis, -0.28, shoulder_y, 0.0),
            avatar_point(player_pos, basis, -0.28, hip_y + 0.08, -stride),
            6.5,
            Color::rgba(222, 178, 144, 240),
        ),
        (
            avatar_point(player_pos, basis, 0.28, shoulder_y, 0.0),
            avatar_point(
                player_pos,
                basis,
                0.28,
                hip_y + 0.08 + arm_swing * 0.4,
                stride + arm_swing,
            ),
            6.5,
            Color::rgba(222, 178, 144, 240),
        ),
    ];
    for (a, b, width, col) in segments {
        if let (Some(pa), Some(pb)) = (
            project_avatar_point(a, view_proj, vp_w, vp_h),
            project_avatar_point(b, view_proj, vp_w, vp_h),
        ) {
            ctx.draw_line(pa, pb, width, col);
        }
    }
    if let Some(head) = project_avatar_point(
        avatar_point(
            player_pos,
            basis,
            0.0,
            head_y,
            if sneaking { 0.16 } else { 0.0 },
        ),
        view_proj,
        vp_w,
        vp_h,
    ) {
        ctx.fill_circle(head, 12.0, Color::rgba(232, 186, 148, 248));
        ctx.fill_circle(
            Point::new(head.get_x(), head.get_y() - 5.0),
            10.5,
            Color::rgba(74, 48, 30, 245),
        );
    }
}

/// Projects a 3D world point onto 2D viewport coordinates.
///
/// # Arguments
/// - `[f32; 3]` - World-space point coordinates.
/// - `&[f32; 16]` - Column-major view-projection matrix.
/// - `f32` - Viewport width in logical pixels.
/// - `f32` - Viewport height in logical pixels.
///
/// # Returns
/// - `Option<Point>` - Screen-space point when in front of the near plane.
fn project_avatar_point(p: [f32; 3], vp: &[f32; 16], vp_w: f32, vp_h: f32) -> Option<Point> {
    let cx: f32 = vp[0] * p[0] + vp[4] * p[1] + vp[8] * p[2] + vp[12];
    let cy: f32 = vp[1] * p[0] + vp[5] * p[1] + vp[9] * p[2] + vp[13];
    let cz: f32 = vp[2] * p[0] + vp[6] * p[1] + vp[10] * p[2] + vp[14];
    let cw: f32 = vp[3] * p[0] + vp[7] * p[1] + vp[11] * p[2] + vp[15];
    let out_of_clip: bool = cw <= 0.1 || cz < 0.0;
    if out_of_clip || cz > cw {
        return None;
    }
    Some(Point::new(
        (cx / cw * 0.5 + 0.5) * vp_w,
        (0.5 - cy / cw * 0.5) * vp_h,
    ))
}

/// Offsets an avatar joint position along local right, up, and forward axes.
///
/// # Arguments
///
/// - `[f32; 3]` - Player feet world position.
/// - `[f32; 4]` - Local horizontal basis `[rx, rz, fx, fz]`.
/// - `f32` - Right axis offset.
/// - `f32` - Up axis offset.
/// - `f32` - Forward axis offset.
///
/// # Returns
///
/// - `[f32; 3]` - World-space joint position.
fn avatar_point(base: [f32; 3], basis: [f32; 4], right: f32, up: f32, fwd: f32) -> [f32; 3] {
    [
        base[0] + basis[0] * right + basis[2] * fwd,
        base[1] + up,
        base[2] + basis[1] * right + basis[3] * fwd,
    ]
}
