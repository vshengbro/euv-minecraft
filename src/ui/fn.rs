use super::*;

/// Returns whether the current viewport or build target should be treated as a mobile form factor.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
///
/// # Returns
///
/// - `bool` - `true` on iOS/Android targets or compact mobile/tablet viewports.
pub(crate) fn is_mobile_viewport(vp_w: f32, vp_h: f32) -> bool {
    cfg!(any(target_os = "ios", target_os = "android")) || vp_w <= 960.0 || vp_h <= 560.0
}

/// Resolves whether the mobile touch HUD and touch look/move controls are currently active.
///
/// # Arguments
///
/// - `TouchControlMode` - User-configured touch mode preference.
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
///
/// # Returns
///
/// - `bool` - `true` when touch controls should be active.
pub(crate) fn resolve_touch_active(mode: TouchControlMode, vp_w: f32, vp_h: f32) -> bool {
    match mode {
        TouchControlMode::Auto => is_mobile_viewport(vp_w, vp_h),
        TouchControlMode::Enabled => true,
        TouchControlMode::Disabled => false,
    }
}

/// Checks whether a 2D point lies inside a rectangle.
///
/// # Arguments
///
/// - `Point` - Pointer position in logical viewport coordinates.
/// - `Rect` - Target bounding rectangle.
///
/// # Returns
///
/// - `bool` - `true` when the point is inside the rectangle.
pub(crate) fn point_in_rect(pt: Point, r: Rect) -> bool {
    let x: f32 = pt.get_x();
    let y: f32 = pt.get_y();
    let rx: f32 = r.get_x();
    let ry: f32 = r.get_y();
    x >= rx && x <= rx + r.get_width() && y >= ry && y <= ry + r.get_height()
}

/// Computes responsive bottom hotbar geometry while respecting the real bottom safe-area inset.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
/// - `f32` - Effective bottom safe-area inset in logical points.
///
/// # Returns
///
/// - `(f32, f32, f32, f32, f32, f32)` - `(bar_x, bar_y, bar_w, bar_h, slot_size, slot_gap)`.
pub(crate) fn compute_hotbar_layout(
    vp_w: f32,
    vp_h: f32,
    safe_bottom: f32,
) -> (f32, f32, f32, f32, f32, f32) {
    let compact: bool = vp_w < 680.0 || vp_h < 480.0;
    let max_bar_w: f32 = (vp_w - 20.0).max(240.0);
    let slot_gap: f32 = if compact { 3.5 } else { 6.0 };
    let pad: f32 = if compact { 10.0 } else { 16.0 };
    let raw_slot: f32 = ((max_bar_w - pad - 8.0 * slot_gap) / 9.0).floor();
    let slot_size: f32 = raw_slot.clamp(28.0, if compact { 38.0 } else { 48.0 });
    let bar_w: f32 = 9.0 * slot_size + 8.0 * slot_gap + pad;
    let bar_h: f32 = slot_size + pad;
    let bar_x: f32 = (vp_w - bar_w) * 0.5;
    let bottom_margin: f32 = if compact { 10.0 } else { 16.0 };
    let clean_bottom: f32 = resolve_safe_bottom_inset(safe_bottom, vp_h);
    let bar_y: f32 = (vp_h - bar_h - bottom_margin - clean_bottom).max(0.0);
    (bar_x, bar_y, bar_w, bar_h, slot_size, slot_gap)
}

/// Hit-tests a pointer coordinate against the 9 bottom hotbar slots with a bottom safe-area inset.
///
/// # Arguments
///
/// - `Point` - Pointer position in logical viewport coordinates.
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
/// - `f32` - Effective bottom safe-area inset in logical points.
///
/// # Returns
///
/// - `Option<usize>` - Matched slot index in `0..9`.
pub(crate) fn hit_test_hotbar_slot(
    ptr: Point,
    vp_w: f32,
    vp_h: f32,
    safe_bottom: f32,
) -> Option<usize> {
    let (bar_x, bar_y, bar_w, bar_h, slot_size, slot_gap): (f32, f32, f32, f32, f32, f32) =
        compute_hotbar_layout(vp_w, vp_h, safe_bottom);
    let pad_half: f32 = (bar_h - slot_size) * 0.5;
    if !point_in_rect(ptr, Rect::new(bar_x, bar_y, bar_w, bar_h)) {
        return None;
    }
    for idx in 0..9_usize {
        let sx: f32 = bar_x + pad_half + idx as f32 * (slot_size + slot_gap);
        let sy: f32 = bar_y + pad_half;
        if point_in_rect(ptr, Rect::new(sx, sy, slot_size, slot_size)) {
            return Some(idx);
        }
    }
    None
}

/// Draws a Minecraft-style 3D beveled voxel panel with crisp stone/wood highlights and corner rivets.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `Rect` - Panel bounding rectangle.
/// - `Color` - Main stone or wood face fill color.
/// - `Color` - Top and left raised highlight bevel color.
/// - `Color` - Bottom and right shadow bevel color.
/// - `Color` - Outer obsidian border color.
pub(crate) fn draw_voxel_panel(
    ctx: &mut GameRenderContext<'_>,
    r: Rect,
    body: Color,
    top_hl: Color,
    bot_sh: Color,
    outline: Color,
) {
    let x: f32 = r.get_x();
    let y: f32 = r.get_y();
    let w: f32 = r.get_width();
    let h: f32 = r.get_height();
    let b: f32 = 2.0;
    ctx.fill_rect(r, body);
    ctx.fill_rect(Rect::new(x + b, y + b, (w - b * 2.0).max(0.0), b), top_hl);
    ctx.fill_rect(Rect::new(x + b, y + b, b, (h - b * 2.0).max(0.0)), top_hl);
    ctx.fill_rect(
        Rect::new(x + b, y + h - b * 2.0, (w - b * 2.0).max(0.0), b),
        bot_sh,
    );
    ctx.fill_rect(
        Rect::new(x + w - b * 2.0, y + b, b, (h - b * 2.0).max(0.0)),
        bot_sh,
    );
    ctx.stroke_rect(r, b, outline);
    if w >= 48.0 && h >= 48.0 {
        let rv: f32 = 3.0;
        let off: f32 = 5.0;
        ctx.fill_rect(Rect::new(x + off, y + off, rv, rv), bot_sh);
        ctx.fill_rect(Rect::new(x + w - off - rv, y + off, rv, rv), bot_sh);
        ctx.fill_rect(Rect::new(x + off, y + h - off - rv, rv, rv), top_hl);
        ctx.fill_rect(
            Rect::new(x + w - off - rv, y + h - off - rv, rv, rv),
            top_hl,
        );
    }
}

/// Draws a recessed Minecraft inventory or hotbar slot well with optional selected highlight frame.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `Rect` - Slot bounding rectangle.
/// - `bool` - Whether this slot is currently selected.
/// - `Color` - Inner recessed background color.
pub(crate) fn draw_voxel_slot(
    ctx: &mut GameRenderContext<'_>,
    r: Rect,
    selected: bool,
    fill_col: Color,
) {
    let x: f32 = r.get_x();
    let y: f32 = r.get_y();
    let w: f32 = r.get_width();
    let h: f32 = r.get_height();
    let b: f32 = 1.5;
    ctx.fill_rect(r, fill_col);
    ctx.fill_rect(Rect::new(x, y, w, b), Color::rgba(14, 16, 20, 232));
    ctx.fill_rect(Rect::new(x, y, b, h), Color::rgba(14, 16, 20, 232));
    ctx.fill_rect(
        Rect::new(x, y + h - b, w, b),
        Color::rgba(128, 134, 144, 148),
    );
    ctx.fill_rect(
        Rect::new(x + w - b, y, b, h),
        Color::rgba(128, 134, 144, 148),
    );
    if selected {
        ctx.stroke_rect(
            Rect::new(x - 1.5, y - 1.5, w + 3.0, h + 3.0),
            2.5,
            Color::rgba(245, 248, 242, 255),
        );
        ctx.stroke_rect(
            Rect::new(x + 1.0, y + 1.0, (w - 2.0).max(2.0), (h - 2.0).max(2.0)),
            1.5,
            Color::rgba(92, 198, 66, 245),
        );
    }
}

/// Draws a redstone-block beveled close button with a crisp geometric X icon (no text).
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `Rect` - Close button bounding rectangle.
pub(crate) fn draw_voxel_close_icon(ctx: &mut GameRenderContext<'_>, r: Rect) {
    draw_voxel_panel(
        ctx,
        r,
        Color::rgba(164, 48, 48, 242),
        Color::rgba(222, 108, 104, 230),
        Color::rgba(98, 24, 24, 245),
        Color::rgba(18, 14, 16, 250),
    );
    let pad: f32 = (r.get_width() * 0.28).max(5.0);
    let x0: f32 = r.get_x() + pad;
    let y0: f32 = r.get_y() + pad;
    let x1: f32 = r.get_x() + r.get_width() - pad;
    let y1: f32 = r.get_y() + r.get_height() - pad;
    let fg: Color = Color::rgba(252, 246, 242, 255);
    ctx.draw_line(Point::new(x0, y0), Point::new(x1, y1), 2.4, fg);
    ctx.draw_line(Point::new(x1, y0), Point::new(x0, y1), 2.4, fg);
}

/// Computes the effective top inset in logical points, avoiding fake browser padding on web targets.
///
/// # Arguments
///
/// - `f32` - Live OS or browser top safe-area inset.
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
/// - `bool` - Whether touch/mobile HUD mode is active.
/// - `bool` - Whether running in a WebAssembly browser host (which already constrains the viewport).
///
/// # Returns
///
/// - `f32` - Sanitized top safe-area inset clamped to 16% of viewport height.
pub(crate) fn resolve_safe_top_inset_for(
    live_top: f32,
    vp_w: f32,
    vp_h: f32,
    touch: bool,
    is_web: bool,
) -> f32 {
    let clean: f32 = if live_top.is_finite() && live_top > 0.0 {
        live_top
    } else {
        0.0
    };
    let floor: f32 = if is_web {
        0.0
    } else if vp_h > vp_w && vp_w < 920.0 {
        48.0
    } else if touch || (vp_w >= vp_h && vp_h < 540.0) {
        28.0
    } else {
        0.0
    };
    clean.max(floor).min((vp_h.max(240.0) * 0.16).max(0.0))
}

/// Computes the effective top inset in logical points to keep HUD elements below status bars and cutouts.
///
/// # Arguments
///
/// - `f32` - Live OS or browser top safe-area inset.
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
/// - `bool` - Whether touch/mobile HUD mode is active.
///
/// # Returns
///
/// - `f32` - Sanitized top safe-area inset clamped to 16% of viewport height.
pub(crate) fn resolve_safe_top_inset(live_top: f32, vp_w: f32, vp_h: f32, touch: bool) -> f32 {
    resolve_safe_top_inset_for(live_top, vp_w, vp_h, touch, cfg!(target_arch = "wasm32"))
}

/// Computes the sanitized bottom safe-area inset in logical points for home indicators and browser bars.
///
/// # Arguments
///
/// - `f32` - Live OS or browser bottom safe-area inset.
/// - `f32` - Viewport height in logical points.
///
/// # Returns
///
/// - `f32` - Sanitized bottom safe-area inset clamped to 14% of viewport height.
pub(crate) fn resolve_safe_bottom_inset(live_bottom: f32, vp_h: f32) -> f32 {
    let clean: f32 = if live_bottom.is_finite() && live_bottom > 0.0 {
        live_bottom
    } else {
        0.0
    };
    clean.min((vp_h.max(240.0) * 0.14).max(0.0))
}

/// Computes ergonomic mobile touch HUD layout respecting both top and bottom safe-area insets.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
/// - `f32` - Effective top safe-area inset in logical points.
/// - `f32` - Effective bottom safe-area inset in logical points.
///
/// # Returns
///
/// - `TouchHudLayout` - Screen-space bounds for virtual stick, action buttons, and top controls.
pub(crate) fn compute_touch_hud_layout(
    vp_w: f32,
    vp_h: f32,
    safe_top: f32,
    safe_bottom: f32,
) -> TouchHudLayout {
    let compact: bool = vp_w < 680.0 || vp_h < 460.0;
    let (_, bar_y, _, _, _, _): (f32, f32, f32, f32, f32, f32) =
        compute_hotbar_layout(vp_w, vp_h, safe_bottom);
    let safe_x: f32 = if vp_w > vp_h && vp_h < 500.0 {
        24.0
    } else {
        14.0
    };
    let stick_radius: f32 = if compact { 48.0 } else { 58.0 };
    let bottom_clear: f32 = if vp_w < 600.0 { 56.0 } else { 14.0 };
    let bottom_anchor: f32 = (bar_y - bottom_clear).min(vp_h - stick_radius - 16.0);
    let stick_cx: f32 = safe_x + stick_radius + 10.0;
    let stick_cy: f32 = (bottom_anchor - stick_radius * 0.68).max(stick_radius + safe_top + 82.0);
    let btn_s: f32 = if compact { 50.0 } else { 58.0 };
    let gap: f32 = if compact { 9.0 } else { 12.0 };
    let right_edge: f32 = vp_w - safe_x;
    let row_bot_y: f32 = (bottom_anchor - btn_s).max(safe_top + 116.0);
    let row_top_y: f32 = (row_bot_y - btn_s - gap).max(safe_top + 60.0);
    let jump_btn: Rect = Rect::new(right_edge - btn_s, row_bot_y, btn_s, btn_s);
    let sneak_btn: Rect = Rect::new(right_edge - btn_s, row_top_y, btn_s, btn_s);
    let use_btn: Rect = Rect::new(jump_btn.get_x() - gap - btn_s, row_bot_y, btn_s, btn_s);
    let attack_btn: Rect = Rect::new(sneak_btn.get_x() - gap - btn_s, row_top_y, btn_s, btn_s);
    let top_s: f32 = if compact { 34.0 } else { 38.0 };
    let top_gap: f32 = 6.0;
    let top_y: f32 = safe_top + 10.0;
    let pause_btn: Rect = Rect::new(right_edge - top_s, top_y, top_s, top_s);
    let inv_btn: Rect = Rect::new(pause_btn.get_x() - top_gap - top_s, top_y, top_s, top_s);
    let camera_btn: Rect = Rect::new(inv_btn.get_x() - top_gap - top_s, top_y, top_s, top_s);
    let page_btn: Rect = Rect::new(camera_btn.get_x() - top_gap - top_s, top_y, top_s, top_s);
    TouchHudLayout {
        stick_center: Point::new(stick_cx, stick_cy),
        stick_radius,
        jump_btn,
        sneak_btn,
        attack_btn,
        use_btn,
        pause_btn,
        inv_btn,
        camera_btn,
        page_btn,
    }
}

/// Computes non-overlapping compass, minimap, quest, aim, and toast bounds for mobile/touch viewports.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
/// - `f32` - Effective top safe-area inset in logical points.
/// - `Rect` - Top-left compact status pill rectangle.
/// - `TouchHudLayout` - Active touch button and joystick geometry.
///
/// # Returns
///
/// - `MobileHudRects` - Non-overlapping bounds for auxiliary HUD elements.
pub(crate) fn compute_mobile_hud_rects(
    vp_w: f32,
    vp_h: f32,
    safe_top: f32,
    status_rect: Rect,
    touch_layout: TouchHudLayout,
) -> MobileHudRects {
    let top_row_bot: f32 = (status_rect.get_y() + status_rect.get_height())
        .max(touch_layout.get_pause_btn().get_y() + touch_layout.get_pause_btn().get_height());
    let right_edge: f32 =
        touch_layout.get_pause_btn().get_x() + touch_layout.get_pause_btn().get_width();
    let row2_y: f32 = top_row_bot + 6.0;
    if vp_w < 640.0 {
        let cells: i32 = 15;
        let map_px: f32 = cells as f32 * 4.2;
        let map_w: f32 = map_px + 8.0;
        let map_h: f32 = map_px + 22.0;
        let map_x: f32 = (right_edge - map_w).max(vp_w * 0.68);
        let minimap_rect: Rect = Rect::new(map_x, row2_y, map_w, map_h);
        let left_avail: f32 = (map_x - 18.0).max(120.0);
        let compass_rect: Rect = Rect::new(10.0, row2_y, left_avail.min(196.0), 20.0);
        let quest_rect: Rect = Rect::new(10.0, row2_y + 25.0, left_avail, 22.0);
        let aim_rect: Rect = Rect::new(10.0, row2_y + 52.0, left_avail.min(180.0), 22.0);
        let toast_y: f32 = (row2_y + map_h + 8.0).min(vp_h * 0.36);
        MobileHudRects::new(
            compass_rect,
            minimap_rect,
            cells,
            quest_rect,
            aim_rect,
            toast_y,
        )
    } else {
        let status_r: f32 = status_rect.get_x() + status_rect.get_width();
        let btns_l: f32 = touch_layout.get_page_btn().get_x();
        let center_gap: f32 = (btns_l - status_r - 16.0).max(0.0);
        let compass_w: f32 = center_gap.min(200.0);
        let compass_x: f32 = if compass_w >= 120.0 {
            let ideal: f32 = (vp_w - compass_w) * 0.5;
            let lo: f32 = status_r + 8.0;
            let hi: f32 = (btns_l - compass_w - 8.0).max(lo);
            ideal.clamp(lo, hi)
        } else {
            10.0
        };
        let compass_rect: Rect = if compass_w >= 120.0 {
            Rect::new(compass_x, safe_top + 10.0, compass_w, 22.0)
        } else {
            Rect::new(10.0, row2_y, 180.0, 20.0)
        };
        let cells: i32 = 15;
        let max_map_h: f32 = (touch_layout.get_sneak_btn().get_y() - row2_y - 8.0).max(60.0);
        let map_px: f32 = (cells as f32 * 4.0).min((max_map_h - 22.0).max(36.0));
        let map_w: f32 = map_px + 8.0;
        let map_h: f32 = map_px + 22.0;
        let minimap_rect: Rect = Rect::new(right_edge - map_w, row2_y, map_w, map_h);
        let quest_y: f32 = if compass_w >= 120.0 {
            status_rect.get_y() + status_rect.get_height() + 6.0
        } else {
            row2_y + 25.0
        };
        let left_max_w: f32 = (minimap_rect.get_x() - 24.0).clamp(120.0, 248.0);
        let quest_rect: Rect = Rect::new(10.0, quest_y, left_max_w, 22.0);
        let aim_rect: Rect = Rect::new(10.0, quest_y + 26.0, left_max_w.min(184.0), 22.0);
        let toast_y: f32 =
            (compass_rect.get_y() + compass_rect.get_height() + 8.0).min(vp_h * 0.25);
        MobileHudRects::new(
            compass_rect,
            minimap_rect,
            cells,
            quest_rect,
            aim_rect,
            toast_y,
        )
    }
}

/// Draws the beveled Minecraft Bedrock-style translucent stone base of an icon-only touch pad.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `Rect` - Touch button bounding rectangle.
/// - `bool` - Whether the button is currently pressed or latched.
/// - `bool` - Whether the button uses warm emerald/oak accent emphasis.
fn draw_touch_pad_base(ctx: &mut GameRenderContext<'_>, r: Rect, active: bool, accent: bool) {
    let body: Color = if active {
        if accent {
            Color::rgba(72, 154, 48, 224)
        } else {
            Color::rgba(92, 102, 114, 218)
        }
    } else if accent {
        Color::rgba(46, 56, 44, 174)
    } else {
        Color::rgba(36, 40, 46, 168)
    };
    let top_hl: Color = if active {
        if accent {
            Color::rgba(146, 232, 112, 235)
        } else {
            Color::rgba(184, 196, 210, 220)
        }
    } else if accent {
        Color::rgba(116, 178, 96, 165)
    } else {
        Color::rgba(156, 164, 174, 132)
    };
    let bot_sh: Color = if active {
        Color::rgba(22, 46, 18, 225)
    } else {
        Color::rgba(16, 18, 22, 198)
    };
    let outline: Color = Color::rgba(12, 14, 18, 228);
    draw_voxel_panel(ctx, r, body, top_hl, bot_sh, outline);
}

/// Draws a crisp upward jump or double-chevron creative ascend icon inside a touch pad.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `Rect` - Touch button bounding rectangle.
/// - `bool` - Whether creative flight double-chevron style is active.
/// - `Color` - Foreground icon color.
fn draw_icon_arrow_up(ctx: &mut GameRenderContext<'_>, r: Rect, double: bool, fg: Color) {
    let cx: f32 = r.get_x() + r.get_width() * 0.5;
    let cy: f32 = r.get_y() + r.get_height() * 0.5;
    let s: f32 = r.get_width().min(r.get_height()) * 0.25;
    if double {
        ctx.fill_triangle(
            Point::new(cx, cy - s * 1.15),
            Point::new(cx - s, cy - s * 0.15),
            Point::new(cx + s, cy - s * 0.15),
            fg,
        );
        ctx.fill_triangle(
            Point::new(cx, cy - s * 0.05),
            Point::new(cx - s, cy + s * 0.95),
            Point::new(cx + s, cy + s * 0.95),
            fg,
        );
    } else {
        ctx.fill_triangle(
            Point::new(cx, cy - s * 1.05),
            Point::new(cx - s * 1.05, cy + s * 0.10),
            Point::new(cx + s * 1.05, cy + s * 0.10),
            fg,
        );
        let sw: f32 = (s * 0.62).max(4.0);
        ctx.fill_rect(Rect::new(cx - sw * 0.5, cy + s * 0.05, sw, s * 0.95), fg);
    }
}

/// Draws a crisp sneak-crouch or double-chevron creative descend icon inside a touch pad.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `Rect` - Touch button bounding rectangle.
/// - `bool` - Whether creative flight double-chevron style is active.
/// - `Color` - Foreground icon color.
fn draw_icon_sneak_down(ctx: &mut GameRenderContext<'_>, r: Rect, double: bool, fg: Color) {
    let cx: f32 = r.get_x() + r.get_width() * 0.5;
    let cy: f32 = r.get_y() + r.get_height() * 0.5;
    let s: f32 = r.get_width().min(r.get_height()) * 0.25;
    if double {
        ctx.fill_triangle(
            Point::new(cx, cy + s * 1.15),
            Point::new(cx - s, cy + s * 0.15),
            Point::new(cx + s, cy + s * 0.15),
            fg,
        );
        ctx.fill_triangle(
            Point::new(cx, cy + s * 0.05),
            Point::new(cx - s, cy - s * 0.95),
            Point::new(cx + s, cy - s * 0.95),
            fg,
        );
    } else {
        ctx.fill_triangle(
            Point::new(cx, cy - s * 0.85),
            Point::new(cx - s * 0.85, cy),
            Point::new(cx + s * 0.85, cy),
            fg,
        );
        ctx.fill_triangle(
            Point::new(cx, cy + s * 0.85),
            Point::new(cx - s * 0.85, cy),
            Point::new(cx + s * 0.85, cy),
            fg,
        );
        ctx.fill_rect(
            Rect::new(cx - s * 0.28, cy - s * 0.28, s * 0.56, s * 0.56),
            Color::rgba(28, 32, 38, 220),
        );
    }
}

/// Draws a crisp pixel-craft pickaxe icon for the mine/attack touch pad.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `Rect` - Touch button bounding rectangle.
/// - `bool` - Whether the button is actively pressed.
fn draw_icon_pickaxe(ctx: &mut GameRenderContext<'_>, r: Rect, active: bool) {
    let cx: f32 = r.get_x() + r.get_width() * 0.5;
    let cy: f32 = r.get_y() + r.get_height() * 0.5;
    let s: f32 = r.get_width().min(r.get_height()) * 0.30;
    let shaft: Color = if active {
        Color::rgba(232, 188, 126, 255)
    } else {
        Color::rgba(196, 146, 86, 245)
    };
    let head: Color = if active {
        Color::rgba(146, 252, 255, 255)
    } else {
        Color::rgba(92, 228, 236, 248)
    };
    ctx.draw_line(
        Point::new(cx - s * 0.85, cy + s * 0.85),
        Point::new(cx + s * 0.55, cy - s * 0.55),
        3.4,
        shaft,
    );
    ctx.draw_line(
        Point::new(cx - s * 0.45, cy - s * 0.85),
        Point::new(cx + s * 0.55, cy - s * 0.55),
        4.2,
        head,
    );
    ctx.draw_line(
        Point::new(cx + s * 0.85, cy + s * 0.45),
        Point::new(cx + s * 0.55, cy - s * 0.55),
        4.2,
        head,
    );
    ctx.fill_rect(
        Rect::new(cx + s * 0.34, cy - s * 0.76, s * 0.42, s * 0.42),
        Color::rgba(218, 255, 255, 255),
    );
}

/// Draws a crisp 3D isometric voxel block icon for the place/use touch pad.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `Rect` - Touch button bounding rectangle.
/// - `bool` - Whether the button is actively pressed.
fn draw_icon_place_cube(ctx: &mut GameRenderContext<'_>, r: Rect, active: bool) {
    let cx: f32 = r.get_x() + r.get_width() * 0.5;
    let cy: f32 = r.get_y() + r.get_height() * 0.52;
    let s: f32 = r.get_width().min(r.get_height()) * 0.28;
    let top_c: Color = if active {
        Color::rgba(156, 242, 114, 255)
    } else {
        Color::rgba(120, 212, 86, 250)
    };
    let left_c: Color = Color::rgba(168, 124, 78, 248);
    let right_c: Color = Color::rgba(122, 88, 54, 248);
    let top_p: Point = Point::new(cx, cy - s * 1.05);
    let mid_p: Point = Point::new(cx, cy - s * 0.08);
    let left_t: Point = Point::new(cx - s * 0.95, cy - s * 0.56);
    let right_t: Point = Point::new(cx + s * 0.95, cy - s * 0.56);
    let left_b: Point = Point::new(cx - s * 0.95, cy + s * 0.52);
    let right_b: Point = Point::new(cx + s * 0.95, cy + s * 0.52);
    let bot_p: Point = Point::new(cx, cy + s * 1.0);
    ctx.fill_triangle(top_p, left_t, mid_p, top_c);
    ctx.fill_triangle(top_p, mid_p, right_t, top_c);
    ctx.fill_triangle(left_t, left_b, mid_p, left_c);
    ctx.fill_triangle(left_b, bot_p, mid_p, left_c);
    ctx.fill_triangle(right_t, mid_p, right_b, right_c);
    ctx.fill_triangle(right_b, mid_p, bot_p, right_c);
    let edge: Color = Color::rgba(20, 24, 20, 210);
    ctx.draw_line(top_p, left_t, 1.3, edge);
    ctx.draw_line(top_p, right_t, 1.3, edge);
    ctx.draw_line(left_t, left_b, 1.3, edge);
    ctx.draw_line(right_t, right_b, 1.3, edge);
    ctx.draw_line(left_b, bot_p, 1.3, edge);
    ctx.draw_line(right_b, bot_p, 1.3, edge);
}

/// Draws a crisp bow-and-arrow vector icon for the touch bow-charge pad.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `Rect` - Touch button bounding rectangle.
/// - `bool` - Whether the bow is currently being drawn.
fn draw_icon_bow(ctx: &mut GameRenderContext<'_>, r: Rect, active: bool) {
    let cx: f32 = r.get_x() + r.get_width() * 0.5;
    let cy: f32 = r.get_y() + r.get_height() * 0.5;
    let s: f32 = r.get_width().min(r.get_height()) * 0.30;
    let wood: Color = Color::rgba(204, 152, 86, 250);
    let string_c: Color = Color::rgba(236, 236, 230, 235);
    let tip_c: Color = if active {
        Color::rgba(255, 224, 96, 255)
    } else {
        Color::rgba(232, 242, 248, 248)
    };
    let top_tip: Point = Point::new(cx - s * 0.25, cy - s * 0.92);
    let mid_limb: Point = Point::new(cx + s * 0.65, cy);
    let bot_tip: Point = Point::new(cx - s * 0.25, cy + s * 0.92);
    let pull_x: f32 = if active { cx - s * 0.85 } else { cx - s * 0.32 };
    ctx.draw_line(top_tip, mid_limb, 3.2, wood);
    ctx.draw_line(mid_limb, bot_tip, 3.2, wood);
    ctx.draw_line(top_tip, Point::new(pull_x, cy), 1.6, string_c);
    ctx.draw_line(Point::new(pull_x, cy), bot_tip, 1.6, string_c);
    ctx.draw_line(
        Point::new(pull_x, cy),
        Point::new(cx + s * 0.95, cy),
        2.2,
        tip_c,
    );
    ctx.fill_triangle(
        Point::new(cx + s * 1.05, cy),
        Point::new(cx + s * 0.55, cy - s * 0.34),
        Point::new(cx + s * 0.55, cy + s * 0.34),
        tip_c,
    );
}

/// Draws a crisp dual-bar pause icon (`||`) inside a top quick button.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `Rect` - Button bounding rectangle.
/// - `Color` - Foreground icon color.
fn draw_icon_pause(ctx: &mut GameRenderContext<'_>, r: Rect, fg: Color) {
    let cx: f32 = r.get_x() + r.get_width() * 0.5;
    let cy: f32 = r.get_y() + r.get_height() * 0.5;
    let bw: f32 = (r.get_width() * 0.14).max(3.5);
    let bh: f32 = r.get_height() * 0.44;
    let gap: f32 = (r.get_width() * 0.14).max(4.0);
    ctx.fill_rect(Rect::new(cx - gap * 0.5 - bw, cy - bh * 0.5, bw, bh), fg);
    ctx.fill_rect(Rect::new(cx + gap * 0.5, cy - bh * 0.5, bw, bh), fg);
}

/// Draws a crisp 3x3 Minecraft inventory/crafting grid icon inside a top quick button.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `Rect` - Button bounding rectangle.
/// - `Color` - Foreground icon color.
fn draw_icon_inventory_grid(ctx: &mut GameRenderContext<'_>, r: Rect, fg: Color) {
    let s: f32 = r.get_width().min(r.get_height()) * 0.50;
    let cell: f32 = (s * 0.26).max(3.0);
    let gap: f32 = (s - cell * 3.0) * 0.5;
    let ox: f32 = r.get_x() + (r.get_width() - s) * 0.5;
    let oy: f32 = r.get_y() + (r.get_height() - s) * 0.5;
    for row in 0..3_usize {
        for col in 0..3_usize {
            let sx: f32 = ox + col as f32 * (cell + gap);
            let sy: f32 = oy + row as f32 * (cell + gap);
            ctx.fill_rect(Rect::new(sx, sy, cell, cell), fg);
        }
    }
}

/// Draws a crisp camera/perspective toggle icon inside a top quick button.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `Rect` - Button bounding rectangle.
/// - `Color` - Foreground icon color.
fn draw_icon_camera(ctx: &mut GameRenderContext<'_>, r: Rect, fg: Color) {
    let cx: f32 = r.get_x() + r.get_width() * 0.5;
    let cy: f32 = r.get_y() + r.get_height() * 0.54;
    let bw: f32 = r.get_width() * 0.54;
    let bh: f32 = r.get_height() * 0.36;
    ctx.fill_rect(
        Rect::new(cx - bw * 0.24, cy - bh * 0.78, bw * 0.48, bh * 0.32),
        fg,
    );
    ctx.fill_rect(Rect::new(cx - bw * 0.5, cy - bh * 0.5, bw, bh), fg);
    ctx.fill_circle(
        Point::new(cx, cy),
        (bh * 0.32).max(3.0),
        Color::rgba(32, 36, 42, 240),
    );
    ctx.fill_circle(Point::new(cx, cy), (bh * 0.14).max(1.5), fg);
}

/// Draws a crisp opposing horizontal swap-arrows icon (`⇄`) for hotbar page switching.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `Rect` - Button bounding rectangle.
/// - `Color` - Foreground icon color.
fn draw_icon_swap_page(ctx: &mut GameRenderContext<'_>, r: Rect, fg: Color) {
    let cx: f32 = r.get_x() + r.get_width() * 0.5;
    let cy: f32 = r.get_y() + r.get_height() * 0.5;
    let hw: f32 = r.get_width() * 0.26;
    let dy: f32 = r.get_height() * 0.13;
    let aw: f32 = (hw * 0.46).max(3.5);
    ctx.draw_line(
        Point::new(cx - hw, cy - dy),
        Point::new(cx + hw - aw * 0.5, cy - dy),
        2.0,
        fg,
    );
    ctx.fill_triangle(
        Point::new(cx + hw, cy - dy),
        Point::new(cx + hw - aw, cy - dy - aw * 0.75),
        Point::new(cx + hw - aw, cy - dy + aw * 0.75),
        fg,
    );
    ctx.draw_line(
        Point::new(cx + hw, cy + dy),
        Point::new(cx - hw + aw * 0.5, cy + dy),
        2.0,
        fg,
    );
    ctx.fill_triangle(
        Point::new(cx - hw, cy + dy),
        Point::new(cx - hw + aw, cy + dy - aw * 0.75),
        Point::new(cx - hw + aw, cy + dy + aw * 0.75),
        fg,
    );
}

/// Draws the refined zero-text Minecraft Bedrock-style virtual joystick, action pad, and top icons.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `[f32; 2]` - Viewport `[width, height]` in logical points.
/// - `[f32; 2]` - Effective `[safe_top, safe_bottom]` insets in logical points.
/// - `&TouchController` - Live touch controller state for press highlights and knob offset.
/// - `bool` - Whether creative flight mode is active.
/// - `bool` - Whether the player currently holds the bow.
pub(crate) fn draw_touch_hud(
    ctx: &mut GameRenderContext<'_>,
    vp: [f32; 2],
    insets: [f32; 2],
    ctrl: &TouchController,
    flying: bool,
    bow_selected: bool,
) {
    let layout: TouchHudLayout = compute_touch_hud_layout(vp[0], vp[1], insets[0], insets[1]);
    let center: Point = layout.get_stick_center();
    let rad: f32 = layout.get_stick_radius();
    let stick_active: bool = ctrl.is_zone_active(TouchZone::Stick);
    let sx: f32 = ctrl.get_stick_x();
    let sy: f32 = ctrl.get_stick_y();
    let sprinting_stick: bool = stick_active && sy <= -0.75 && sx.hypot(sy) >= 0.85;
    ctx.fill_circle(center, rad + 2.0, Color::rgba(14, 16, 20, 205));
    ctx.fill_circle(
        center,
        rad,
        if stick_active {
            Color::rgba(52, 58, 66, 178)
        } else {
            Color::rgba(36, 40, 46, 152)
        },
    );
    ctx.fill_circle(
        center,
        rad - 4.0,
        if sprinting_stick {
            Color::rgba(60, 133, 39, 96)
        } else {
            Color::rgba(22, 25, 30, 156)
        },
    );
    let chev_d: f32 = rad * 0.70;
    let chev_s: f32 = (rad * 0.14).max(5.5);
    let dim_c: Color = Color::rgba(206, 214, 222, 118);
    let lit_c: Color = Color::rgba(136, 238, 104, 245);
    let up_c: Color = if sy < -0.25 { lit_c } else { dim_c };
    let dn_c: Color = if sy > 0.25 { lit_c } else { dim_c };
    let lt_c: Color = if sx < -0.25 { lit_c } else { dim_c };
    let rt_c: Color = if sx > 0.25 { lit_c } else { dim_c };
    let cx: f32 = center.get_x();
    let cy: f32 = center.get_y();
    ctx.fill_triangle(
        Point::new(cx, cy - chev_d - chev_s),
        Point::new(cx - chev_s, cy - chev_d + chev_s * 0.45),
        Point::new(cx + chev_s, cy - chev_d + chev_s * 0.45),
        up_c,
    );
    ctx.fill_triangle(
        Point::new(cx, cy + chev_d + chev_s),
        Point::new(cx - chev_s, cy + chev_d - chev_s * 0.45),
        Point::new(cx + chev_s, cy + chev_d - chev_s * 0.45),
        dn_c,
    );
    ctx.fill_triangle(
        Point::new(cx - chev_d - chev_s, cy),
        Point::new(cx - chev_d + chev_s * 0.45, cy - chev_s),
        Point::new(cx - chev_d + chev_s * 0.45, cy + chev_s),
        lt_c,
    );
    ctx.fill_triangle(
        Point::new(cx + chev_d + chev_s, cy),
        Point::new(cx + chev_d - chev_s * 0.45, cy - chev_s),
        Point::new(cx + chev_d - chev_s * 0.45, cy + chev_s),
        rt_c,
    );
    let knob_x: f32 = cx + sx * (rad * 0.52);
    let knob_y: f32 = cy + sy * (rad * 0.52);
    let knob_r: f32 = rad * 0.34;
    ctx.fill_circle(
        Point::new(knob_x, knob_y),
        knob_r + 1.5,
        Color::rgba(14, 16, 20, 224),
    );
    ctx.fill_circle(
        Point::new(knob_x, knob_y),
        knob_r,
        if sprinting_stick {
            Color::rgba(98, 214, 72, 242)
        } else if stick_active {
            Color::rgba(196, 208, 218, 232)
        } else {
            Color::rgba(154, 164, 174, 198)
        },
    );
    ctx.fill_circle(
        Point::new(knob_x, knob_y),
        knob_r * 0.58,
        if sprinting_stick {
            Color::rgba(182, 252, 148, 245)
        } else {
            Color::rgba(232, 238, 244, 212)
        },
    );
    let fg: Color = Color::rgba(242, 246, 244, 248);
    let jump_active: bool = ctrl.is_zone_active(TouchZone::Jump);
    let sneak_active: bool =
        ctrl.is_zone_active(TouchZone::Sneak) || (!flying && ctrl.get_sneak_latched());
    let attack_active: bool = ctrl.is_zone_active(TouchZone::Attack);
    let use_active: bool = ctrl.is_zone_active(TouchZone::Use);
    draw_touch_pad_base(ctx, layout.get_jump_btn(), jump_active, false);
    draw_icon_arrow_up(ctx, layout.get_jump_btn(), flying, fg);
    draw_touch_pad_base(ctx, layout.get_sneak_btn(), sneak_active, sneak_active);
    draw_icon_sneak_down(ctx, layout.get_sneak_btn(), flying, fg);
    draw_touch_pad_base(ctx, layout.get_attack_btn(), attack_active, false);
    draw_icon_pickaxe(ctx, layout.get_attack_btn(), attack_active);
    draw_touch_pad_base(ctx, layout.get_use_btn(), use_active, true);
    if bow_selected {
        draw_icon_bow(ctx, layout.get_use_btn(), use_active);
    } else {
        draw_icon_place_cube(ctx, layout.get_use_btn(), use_active);
    }
    draw_touch_pad_base(ctx, layout.get_pause_btn(), false, true);
    draw_icon_pause(ctx, layout.get_pause_btn(), fg);
    draw_touch_pad_base(ctx, layout.get_inv_btn(), false, false);
    draw_icon_inventory_grid(ctx, layout.get_inv_btn(), fg);
    draw_touch_pad_base(ctx, layout.get_camera_btn(), false, false);
    draw_icon_camera(ctx, layout.get_camera_btn(), fg);
    draw_touch_pad_base(ctx, layout.get_page_btn(), false, false);
    draw_icon_swap_page(ctx, layout.get_page_btn(), fg);
}

/// Draws text horizontally centered inside a target box.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `Rect` - Container rectangle for horizontal and vertical centering.
/// - `&str` - Text label to draw.
/// - `f32` - Font size in logical points.
/// - `Color` - Foreground text color.
pub(crate) fn draw_centered_in_rect(
    ctx: &mut GameRenderContext<'_>,
    r: Rect,
    text: &str,
    font: f32,
    color: Color,
) {
    let tw: f32 = estimate_ui_width(text, font);
    let x: f32 = r.get_x() + (r.get_width() - tw) * 0.5;
    let y: f32 = r.get_y() + (r.get_height() - font * 1.25) * 0.5;
    ctx.draw_text(
        Point::new(x.max(r.get_x() + 6.0), y),
        text.to_string(),
        font,
        color,
    );
}

/// Draws a Minecraft Bedrock Ore-UI 3D beveled emerald or chiseled stone menu button.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `Rect` - Button bounding rectangle.
/// - `&str` - Button caption text.
/// - `bool` - Whether the pointer currently hovers the button.
/// - `bool` - Whether this button is the primary emerald call-to-action.
fn draw_menu_button(
    ctx: &mut GameRenderContext<'_>,
    r: Rect,
    label: &str,
    hovered: bool,
    primary: bool,
) {
    let (body, top_hl, bot_sh, fg): (Color, Color, Color, Color) = if primary {
        if hovered {
            (
                Color::rgba(76, 162, 51, 248),
                Color::rgba(136, 224, 98, 245),
                Color::rgba(36, 88, 22, 250),
                Color::rgba(255, 255, 250, 255),
            )
        } else {
            (
                Color::rgba(60, 133, 39, 244),
                Color::rgba(107, 195, 73, 238),
                Color::rgba(30, 74, 18, 248),
                Color::rgba(248, 252, 246, 255),
            )
        }
    } else if hovered {
        (
            Color::rgba(94, 102, 114, 246),
            Color::rgba(154, 164, 178, 238),
            Color::rgba(52, 56, 64, 248),
            Color::rgba(255, 248, 214, 255),
        )
    } else {
        (
            Color::rgba(72, 77, 86, 238),
            Color::rgba(118, 125, 136, 228),
            Color::rgba(40, 44, 50, 246),
            Color::rgba(236, 240, 242, 246),
        )
    };
    let font: f32 = if r.get_height() < 36.0 { 12.5 } else { 14.5 };
    draw_voxel_panel(ctx, r, body, top_hl, bot_sh, Color::rgba(16, 18, 22, 248));
    if hovered {
        ctx.stroke_rect(r, 1.5, Color::rgba(245, 248, 242, 220));
    }
    let shadow_r: Rect = Rect::new(
        r.get_x() + 1.0,
        r.get_y() + 1.5,
        r.get_width(),
        r.get_height(),
    );
    draw_centered_in_rect(ctx, shadow_r, label, font, Color::rgba(14, 16, 18, 195));
    draw_centered_in_rect(ctx, r, label, font, fg);
}

/// Computes the five button rectangles and actions for the main title screen.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
///
/// # Returns
///
/// - `[(Rect, &'static str, MenuAction, bool); 5]` - Button layout tuples.
pub(crate) fn main_menu_buttons(
    vp_w: f32,
    vp_h: f32,
) -> [(Rect, &'static str, MenuAction, bool); 5] {
    let narrow: bool = vp_w < 680.0;
    let short: bool = vp_h < 500.0;
    let bw: f32 = if narrow {
        (vp_w - 48.0).clamp(220.0, 320.0)
    } else {
        300.0_f32.min(vp_w - 96.0)
    };
    let bx: f32 = if narrow {
        (vp_w - bw) * 0.5
    } else if short {
        36.0
    } else {
        64.0
    };
    let bh: f32 = if short { 34.0 } else { 46.0 };
    let gap: f32 = if short { 7.0 } else { 12.0 };
    let total_h: f32 = bh * 5.0 + gap * 4.0;
    let start_y: f32 = if short {
        let max_y: f32 = (vp_h - total_h - 12.0).max(0.0);
        let min_y: f32 = 108.0_f32.min(max_y);
        (vp_h - total_h - 32.0).clamp(min_y, max_y)
    } else {
        let upper: f32 = (vp_h - total_h - 48.0).max(120.0);
        let lower: f32 = 180.0_f32.min(upper);
        (vp_h * 0.36).clamp(lower, upper)
    };
    [
        (
            Rect::new(bx, start_y, bw, bh),
            BTN_WORLD_SELECT_ZH,
            MenuAction::OpenWorldSelect,
            true,
        ),
        (
            Rect::new(bx, start_y + (bh + gap), bw, bh),
            BTN_START_SURVIVAL_ZH,
            MenuAction::StartSurvival,
            false,
        ),
        (
            Rect::new(bx, start_y + (bh + gap) * 2.0, bw, bh),
            BTN_SETTINGS_ZH,
            MenuAction::OpenSettings,
            false,
        ),
        (
            Rect::new(bx, start_y + (bh + gap) * 3.0, bw, bh),
            BTN_CONTROLS_ZH,
            MenuAction::OpenControls,
            false,
        ),
        (
            Rect::new(bx, start_y + (bh + gap) * 4.0, bw, bh),
            BTN_QUIT_ZH,
            MenuAction::QuitGame,
            false,
        ),
    ]
}

/// Computes the five button rectangles and actions for the pause menu.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
///
/// # Returns
///
/// - `(Rect, [(Rect, &'static str, MenuAction, bool); 5])` - Card rectangle and button list.
pub(crate) fn pause_menu_layout(
    vp_w: f32,
    vp_h: f32,
) -> (Rect, [(Rect, &'static str, MenuAction, bool); 5]) {
    let short: bool = vp_h < 480.0;
    let cw: f32 = (vp_w - 28.0).clamp(280.0, 384.0);
    let bh: f32 = if short { 32.0 } else { 40.0 };
    let gap: f32 = if short { 6.0 } else { 9.0 };
    let header_h: f32 = if short { 96.0 } else { 132.0 };
    let footer_h: f32 = if short { 20.0 } else { 36.0 };
    let ch: f32 = (header_h + bh * 5.0 + gap * 4.0 + footer_h).min(vp_h - 16.0);
    let cx: f32 = (vp_w - cw) * 0.5;
    let cy: f32 = (vp_h - ch) * 0.5;
    let side_pad: f32 = if cw < 330.0 { 20.0 } else { 36.0 };
    let bx: f32 = cx + side_pad;
    let bw: f32 = cw - side_pad * 2.0;
    let start_y: f32 = cy + header_h;
    let btns: [(Rect, &'static str, MenuAction, bool); 5] = [
        (
            Rect::new(bx, start_y, bw, bh),
            BTN_RESUME_ZH,
            MenuAction::ResumeGame,
            true,
        ),
        (
            Rect::new(bx, start_y + (bh + gap), bw, bh),
            BTN_SAVE_WORLD_ZH,
            MenuAction::SaveWorldNow,
            false,
        ),
        (
            Rect::new(bx, start_y + (bh + gap) * 2.0, bw, bh),
            BTN_TOGGLE_MODE_ZH,
            MenuAction::ToggleGameMode,
            false,
        ),
        (
            Rect::new(bx, start_y + (bh + gap) * 3.0, bw, bh),
            BTN_SETTINGS_ZH,
            MenuAction::OpenSettings,
            false,
        ),
        (
            Rect::new(bx, start_y + (bh + gap) * 4.0, bw, bh),
            BTN_RETURN_MAIN_ZH,
            MenuAction::ReturnToMainMenu,
            false,
        ),
    ];
    (Rect::new(cx, cy, cw, ch), btns)
}

/// Computes the four horizontal quick-dimension portal buttons inside the Pause Menu card.
///
/// # Arguments
///
/// - `Rect` - Pause menu card bounding rectangle.
/// - `f32` - Viewport height in logical points.
///
/// # Returns
///
/// - `[(Rect, &'static str, DimensionId); 4]` - Four clickable dimension travel buttons.
pub(crate) fn pause_dimension_buttons(
    card: Rect,
    vp_h: f32,
) -> [(Rect, &'static str, DimensionId); 4] {
    let short: bool = vp_h < 480.0;
    let pad: f32 = if card.get_width() < 330.0 { 20.0 } else { 36.0 };
    let gap: f32 = 6.0;
    let total_w: f32 = card.get_width() - pad * 2.0;
    let bw: f32 = ((total_w - gap * 3.0) / 4.0).max(48.0);
    let bh: f32 = if short { 24.0 } else { 30.0 };
    let y: f32 = card.get_y() + if short { 64.0 } else { 90.0 };
    let x0: f32 = card.get_x() + pad;
    [
        (
            Rect::new(x0, y, bw, bh),
            UI_DIM_BAR_OVERWORLD,
            DimensionId::Overworld,
        ),
        (
            Rect::new(x0 + (bw + gap), y, bw, bh),
            UI_DIM_BAR_NETHER,
            DimensionId::Nether,
        ),
        (
            Rect::new(x0 + (bw + gap) * 2.0, y, bw, bh),
            UI_DIM_BAR_HEAVEN,
            DimensionId::Heaven,
        ),
        (
            Rect::new(x0 + (bw + gap) * 3.0, y, bw, bh),
            UI_DIM_BAR_END,
            DimensionId::End,
        ),
    ]
}

/// Computes the panel rectangle, 12 control hitboxes, and back button for the settings screen.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
///
/// # Returns
///
/// - `(Rect, [Rect; 12], Rect, f32, f32)` - Card rect, 12 control rects, Back rect, row start Y, and row stride.
pub(crate) fn settings_menu_layout(vp_w: f32, vp_h: f32) -> (Rect, [Rect; 12], Rect, f32, f32) {
    let short: bool = vp_h < 560.0;
    let max_cw: f32 = (vp_w - 16.0).max(240.0);
    let cw: f32 = (vp_w - 24.0).clamp(280.0_f32.min(max_cw), 580.0);
    let header_h: f32 = if short { 46.0 } else { 74.0 };
    let back_h: f32 = if short { 30.0 } else { 38.0 };
    let avail_rows: f32 = (vp_h - header_h - back_h - 38.0).max(210.0);
    let row_gap: f32 = if short { 4.0 } else { 6.0 };
    let row_h: f32 = ((avail_rows - row_gap * 8.0) / 9.0).clamp(22.0, 38.0);
    let stride: f32 = row_h + row_gap;
    let ch: f32 = (header_h + stride * 9.0 + back_h + 22.0).min(vp_h - 14.0);
    let cx: f32 = (vp_w - cw) * 0.5;
    let cy: f32 = (vp_h - ch) * 0.5;
    let row_y0: f32 = cy + header_h;
    let ctrl_w: f32 = if cw < 420.0 { 138.0 } else { 196.0 };
    let step_w: f32 = if cw < 420.0 { 28.0 } else { 34.0 };
    let btn_h: f32 = (row_h - 6.0).max(18.0);
    let btn_dy: f32 = (row_h - btn_h) * 0.5;
    let right_x: f32 = cx + cw - ctrl_w - 20.0;
    let ctrls: [Rect; 12] = [
        Rect::new(right_x, row_y0 + btn_dy, step_w, btn_h),
        Rect::new(right_x + ctrl_w - step_w, row_y0 + btn_dy, step_w, btn_h),
        Rect::new(right_x, row_y0 + stride + btn_dy, step_w, btn_h),
        Rect::new(
            right_x + ctrl_w - step_w,
            row_y0 + stride + btn_dy,
            step_w,
            btn_h,
        ),
        Rect::new(right_x, row_y0 + stride * 2.0 + btn_dy, ctrl_w, btn_h),
        Rect::new(right_x, row_y0 + stride * 3.0 + btn_dy, step_w, btn_h),
        Rect::new(
            right_x + ctrl_w - step_w,
            row_y0 + stride * 3.0 + btn_dy,
            step_w,
            btn_h,
        ),
        Rect::new(right_x, row_y0 + stride * 4.0 + btn_dy, ctrl_w, btn_h),
        Rect::new(right_x, row_y0 + stride * 5.0 + btn_dy, ctrl_w, btn_h),
        Rect::new(right_x, row_y0 + stride * 6.0 + btn_dy, ctrl_w, btn_h),
        Rect::new(right_x, row_y0 + stride * 7.0 + btn_dy, ctrl_w, btn_h),
        Rect::new(right_x, row_y0 + stride * 8.0 + btn_dy, ctrl_w, btn_h),
    ];
    let back_w: f32 = (cw - 64.0).min(200.0);
    let back: Rect = Rect::new(
        cx + (cw - back_w) * 0.5,
        cy + ch - back_h - 10.0,
        back_w,
        back_h,
    );
    (Rect::new(cx, cy, cw, ch), ctrls, back, row_y0, stride)
}

/// Computes card, list row area, and bottom action buttons for the World Selection screen.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
///
/// # Returns
///
/// - `(Rect, Rect, [Rect; 5])` - Card rect, scrollable list area rect, and `[Play, Create, Rename, Delete, Back]`.
pub(crate) fn world_select_layout(vp_w: f32, vp_h: f32) -> (Rect, Rect, [Rect; 5]) {
    let max_cw: f32 = (vp_w - 16.0).max(240.0);
    let max_ch: f32 = (vp_h - 16.0).max(240.0);
    let cw: f32 = (vp_w - 28.0).clamp(300.0_f32.min(max_cw), 680.0);
    let ch: f32 = (vp_h - 28.0).clamp(280.0_f32.min(max_ch), 500.0);
    let cx: f32 = (vp_w - cw) * 0.5;
    let cy: f32 = (vp_h - ch) * 0.5;
    let hdr_h: f32 = if ch < 380.0 { 54.0 } else { 76.0 };
    let foot_h: f32 = if ch < 380.0 { 86.0 } else { 102.0 };
    let list_r: Rect = Rect::new(
        cx + 18.0,
        cy + hdr_h + 6.0,
        cw - 36.0,
        (ch - hdr_h - foot_h - 12.0).max(120.0),
    );
    let btn_gap: f32 = 8.0;
    let bh: f32 = if ch < 380.0 { 32.0 } else { 38.0 };
    let top_row_y: f32 = list_r.get_y() + list_r.get_height() + 10.0;
    let bot_row_y: f32 = top_row_y + bh + 8.0;
    let half_w: f32 = (cw - 36.0 - btn_gap) * 0.5;
    let third_w: f32 = (cw - 36.0 - btn_gap * 2.0) / 3.0;
    let btns: [Rect; 5] = [
        Rect::new(cx + 18.0, top_row_y, half_w, bh),
        Rect::new(cx + 18.0 + half_w + btn_gap, top_row_y, half_w, bh),
        Rect::new(cx + 18.0, bot_row_y, third_w, bh),
        Rect::new(cx + 18.0 + third_w + btn_gap, bot_row_y, third_w, bh),
        Rect::new(
            cx + 18.0 + (third_w + btn_gap) * 2.0,
            bot_row_y,
            third_w,
            bh,
        ),
    ];
    (Rect::new(cx, cy, cw, ch), list_r, btns)
}

/// Computes card and control hitboxes for the Create World screen.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
///
/// # Returns
///
/// - `(Rect, [Rect; 5])` - Card rect and `[RandomSeed, ModeBtn, GenBtn, ConfirmBtn, CancelBtn]`.
pub(crate) fn create_world_layout(vp_w: f32, vp_h: f32) -> (Rect, [Rect; 5]) {
    let max_cw: f32 = (vp_w - 16.0).max(240.0);
    let max_ch: f32 = (vp_h - 16.0).max(240.0);
    let cw: f32 = (vp_w - 28.0).clamp(280.0_f32.min(max_cw), 540.0);
    let ch: f32 = (vp_h - 28.0).clamp(280.0_f32.min(max_ch), 410.0);
    let cx: f32 = (vp_w - cw) * 0.5;
    let cy: f32 = (vp_h - ch) * 0.5;
    let row_y0: f32 = cy + if ch < 340.0 { 66.0 } else { 86.0 };
    let stride: f32 = if ch < 340.0 { 44.0 } else { 54.0 };
    let ctrl_w: f32 = (cw * 0.44).clamp(132.0, 210.0);
    let rx: f32 = cx + cw - ctrl_w - 20.0;
    let bh: f32 = if ch < 340.0 { 32.0 } else { 38.0 };
    let foot_y: f32 = cy + ch - bh - 16.0;
    let half_w: f32 = (cw - 48.0) * 0.5;
    let btns: [Rect; 5] = [
        Rect::new(rx, row_y0 + stride + 4.0, ctrl_w, bh - 4.0),
        Rect::new(rx, row_y0 + stride * 2.0 + 4.0, ctrl_w, bh - 4.0),
        Rect::new(rx, row_y0 + stride * 3.0 + 4.0, ctrl_w, bh - 4.0),
        Rect::new(cx + 20.0, foot_y, half_w, bh),
        Rect::new(cx + 28.0 + half_w, foot_y, half_w, bh),
    ];
    (Rect::new(cx, cy, cw, ch), btns)
}

/// Computes the panel rectangle and back button for the controls guide screen.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
///
/// # Returns
///
/// - `(Rect, Rect)` - Card rectangle and Back button rectangle.
pub(crate) fn controls_menu_layout(vp_w: f32, vp_h: f32) -> (Rect, Rect) {
    let max_cw: f32 = (vp_w - 16.0).max(240.0);
    let max_ch: f32 = (vp_h - 16.0).max(240.0);
    let cw: f32 = (vp_w - 24.0).clamp(280.0_f32.min(max_cw), 680.0);
    let ch: f32 = (vp_h - 20.0).clamp(280.0_f32.min(max_ch), 460.0);
    let cx: f32 = (vp_w - cw) * 0.5;
    let cy: f32 = (vp_h - ch) * 0.5;
    let back_h: f32 = if ch < 380.0 { 34.0 } else { 42.0 };
    let back_w: f32 = (cw - 64.0).min(200.0);
    let back: Rect = Rect::new(
        cx + (cw - back_w) * 0.5,
        cy + ch - back_h - 14.0,
        back_w,
        back_h,
    );
    (Rect::new(cx, cy, cw, ch), back)
}

/// Hit-tests primary mouse or touch clicks against the active AAA menu screen.
///
/// # Arguments
///
/// - `&InputState` - Current frame input state.
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
/// - `&MenuStateSnapshot` - Active menu screen state.
///
/// # Returns
///
/// - `Option<MenuAction>` - Triggered menu action if a button was clicked.
pub(crate) fn poll_menu_click(
    input: &InputState,
    vp_w: f32,
    vp_h: f32,
    state: &MenuStateSnapshot,
) -> Option<MenuAction> {
    if !input.is_button_just_pressed(PointerButton::Primary) {
        return None;
    }
    let ptr: Point = input.get_pointer_position();
    match state.get_screen() {
        UiScreen::Playing => None,
        UiScreen::MainMenu => {
            for (rect, _, action, _) in main_menu_buttons(vp_w, vp_h) {
                if point_in_rect(ptr, rect) {
                    return Some(action);
                }
            }
            None
        }
        UiScreen::PauseMenu => {
            let (card, btns): (Rect, [(Rect, &'static str, MenuAction, bool); 5]) =
                pause_menu_layout(vp_w, vp_h);
            for (rect, _, dim) in pause_dimension_buttons(card, vp_h) {
                if point_in_rect(ptr, rect) {
                    return Some(MenuAction::SwitchDimension(dim));
                }
            }
            for (rect, _, action, _) in btns {
                if point_in_rect(ptr, rect) {
                    return Some(action);
                }
            }
            None
        }
        UiScreen::WorldSelect => {
            let (_, list_r, btns): (Rect, Rect, [Rect; 5]) = world_select_layout(vp_w, vp_h);
            let row_h: f32 = 46.0;
            let visible_rows: usize = state.get_world_count().min(5);
            for i in 0..visible_rows {
                let row_r: Rect = Rect::new(
                    list_r.get_x() + 6.0,
                    list_r.get_y() + 6.0 + i as f32 * (row_h + 6.0),
                    list_r.get_width() - 12.0,
                    row_h,
                );
                if point_in_rect(ptr, row_r) {
                    return Some(MenuAction::SelectWorldRow(i));
                }
            }
            let actions: [MenuAction; 5] = [
                MenuAction::PlaySelectedWorld,
                MenuAction::OpenCreateWorld,
                MenuAction::RenameSelectedWorld,
                MenuAction::DeleteSelectedWorld,
                MenuAction::BackFromSubmenu,
            ];
            for (idx, rect) in btns.iter().enumerate() {
                if point_in_rect(ptr, *rect) {
                    return Some(actions[idx]);
                }
            }
            None
        }
        UiScreen::CreateWorld => {
            let (_, btns): (Rect, [Rect; 5]) = create_world_layout(vp_w, vp_h);
            let actions: [MenuAction; 5] = [
                MenuAction::CreateWorldRandomSeed,
                MenuAction::CreateWorldCycleMode,
                MenuAction::CreateWorldCycleGen,
                MenuAction::CreateWorldConfirm,
                MenuAction::BackFromSubmenu,
            ];
            for (idx, rect) in btns.iter().enumerate() {
                if point_in_rect(ptr, *rect) {
                    return Some(actions[idx]);
                }
            }
            None
        }
        UiScreen::Settings => {
            let (_, ctrls, back, _, _): (Rect, [Rect; 12], Rect, f32, f32) =
                settings_menu_layout(vp_w, vp_h);
            let actions: [MenuAction; 12] = [
                MenuAction::RadiusDown,
                MenuAction::RadiusUp,
                MenuAction::FovDown,
                MenuAction::FovUp,
                MenuAction::CycleShaderPreset,
                MenuAction::SensDown,
                MenuAction::SensUp,
                MenuAction::ToggleMute,
                MenuAction::ToggleWeather,
                MenuAction::CycleTime,
                MenuAction::ToggleMinimap,
                MenuAction::CycleTouchMode,
            ];
            for (idx, rect) in ctrls.iter().enumerate() {
                if point_in_rect(ptr, *rect) {
                    return Some(actions[idx]);
                }
            }
            if point_in_rect(ptr, back) {
                return Some(MenuAction::BackFromSubmenu);
            }
            None
        }
        UiScreen::Controls => {
            let (_, back): (Rect, Rect) = controls_menu_layout(vp_w, vp_h);
            if point_in_rect(ptr, back) {
                Some(MenuAction::BackFromSubmenu)
            } else {
                None
            }
        }
    }
}

/// Renders the active voxel-crafted title, world select, create world, pause, settings, or controls screen.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
/// - `Point` - Current pointer coordinates for hover highlights.
/// - `&MenuStateSnapshot` - Live settings and telemetry snapshot.
/// - `&[WorldMeta]` - Persisted worlds shown on the World Selection screen.
/// - `&WorldCreateDraft` - Editable draft shown on the Create/Rename World screen.
pub(crate) fn draw_game_menu(
    ctx: &mut GameRenderContext<'_>,
    vp_w: f32,
    vp_h: f32,
    ptr: Point,
    state: &MenuStateSnapshot,
    worlds: &[WorldMeta],
    draft: &WorldCreateDraft,
) {
    let stone_body: Color = Color::rgba(48, 52, 58, 244);
    let stone_hl: Color = Color::rgba(110, 116, 126, 224);
    let stone_sh: Color = Color::rgba(28, 31, 36, 246);
    let stone_out: Color = Color::rgba(14, 16, 18, 252);
    let oak_hdr: Color = Color::rgba(104, 74, 46, 242);
    let oak_hl: Color = Color::rgba(148, 110, 72, 225);
    let oak_sh: Color = Color::rgba(62, 42, 24, 245);
    match state.get_screen() {
        UiScreen::Playing => {}
        UiScreen::MainMenu => {
            let narrow: bool = vp_w < 680.0;
            let short: bool = vp_h < 500.0;
            let scrim_w: f32 = if narrow {
                vp_w * 0.85
            } else {
                (vp_w * 0.46).clamp(360.0, 560.0)
            };
            let strips: usize = 64;
            let sw: f32 = scrim_w / strips as f32;
            for i in 0..strips {
                let x0: f32 = (i as f32 * sw).floor();
                let x1: f32 = ((i + 1) as f32 * sw).floor().max(x0 + 1.0);
                let ramp: f32 = 1.0 - (i as f32 / (strips - 1) as f32);
                let t: f32 = if narrow { ramp * 0.68 } else { ramp };
                let smooth_t: f32 = t * t * (3.0 - 2.0 * t);
                let alpha: u8 = (smooth_t * 178.0).clamp(0.0, 178.0) as u8;
                if alpha > 0 {
                    ctx.fill_rect(
                        Rect::new(x0, 0.0, x1 - x0, vp_h),
                        Color::rgba(14, 18, 22, alpha),
                    );
                }
            }
            let btns: [(Rect, &'static str, MenuAction, bool); 5] = main_menu_buttons(vp_w, vp_h);
            let left_x: f32 = btns[0].0.get_x();
            let title_y: f32 = if short {
                36.0
            } else {
                (vp_h * 0.14).clamp(58.0, 148.0)
            };
            let badge_h: f32 = if short { 20.0 } else { 24.0 };
            let badge_y: f32 = if short {
                (title_y - 24.0).max(8.0)
            } else {
                title_y - 30.0
            };
            let badge_font: f32 = if short { 10.0 } else { 11.0 };
            let badge_w: f32 =
                (if short { 216.0_f32 } else { 236.0_f32 }).min(vp_w - left_x - 20.0);
            let badge_r: Rect = Rect::new(left_x, badge_y, badge_w, badge_h);
            draw_voxel_panel(ctx, badge_r, oak_hdr, oak_hl, oak_sh, stone_out);
            ctx.draw_text(
                Point::new(left_x + 10.0, badge_y + (badge_h - badge_font * 1.25) * 0.5),
                MENU_BADGE_ZH.to_string(),
                badge_font,
                Color::rgba(255, 242, 206, 250),
            );
            let title_font: f32 = if short { 30.0 } else { 44.0 };
            ctx.draw_text(
                Point::new(left_x + 3.0, title_y + 3.0),
                MENU_TITLE_EN.to_string(),
                title_font,
                Color::rgba(16, 18, 20, 235),
            );
            ctx.draw_text(
                Point::new(left_x, title_y),
                MENU_TITLE_EN.to_string(),
                title_font,
                Color::rgba(248, 252, 244, 255),
            );
            let bar_y: f32 = title_y + title_font + if short { 5.0 } else { 8.0 };
            ctx.fill_rect(
                Rect::new(left_x, bar_y, 52.0, 5.0),
                Color::rgba(92, 198, 66, 250),
            );
            ctx.fill_rect(
                Rect::new(left_x + 56.0, bar_y, 26.0, 5.0),
                Color::rgba(196, 146, 86, 250),
            );
            ctx.fill_rect(
                Rect::new(left_x + 86.0, bar_y, 12.0, 5.0),
                Color::rgba(92, 228, 236, 250),
            );
            ctx.draw_text(
                Point::new(left_x, bar_y + 11.0),
                MENU_SUBTITLE_ZH.to_string(),
                if short { 12.0 } else { 13.5 },
                Color::rgba(222, 230, 224, 242),
            );
            for (rect, label, _, primary) in btns {
                draw_menu_button(ctx, rect, label, point_in_rect(ptr, rect), primary);
            }
            let footer: &str = if state.get_touch_active() {
                MENU_FOOTER_TOUCH_ZH
            } else {
                MENU_FOOTER_ZH
            };
            ctx.draw_text(
                Point::new(left_x, vp_h - 28.0),
                footer.to_string(),
                11.5,
                Color::rgba(210, 218, 214, 220),
            );
        }
        UiScreen::PauseMenu => {
            ctx.fill_rect(
                Rect::new(0.0, 0.0, vp_w, vp_h),
                Color::rgba(12, 14, 16, 148),
            );
            let (card, btns): (Rect, [(Rect, &'static str, MenuAction, bool); 5]) =
                pause_menu_layout(vp_w, vp_h);
            draw_voxel_panel(ctx, card, stone_body, stone_hl, stone_sh, stone_out);
            let short: bool = vp_h < 480.0;
            let hdr_h: f32 = if short { 54.0 } else { 78.0 };
            draw_voxel_panel(
                ctx,
                Rect::new(
                    card.get_x() + 4.0,
                    card.get_y() + 4.0,
                    card.get_width() - 8.0,
                    hdr_h,
                ),
                oak_hdr,
                oak_hl,
                oak_sh,
                stone_out,
            );
            draw_centered_in_rect(
                ctx,
                Rect::new(
                    card.get_x(),
                    card.get_y() + if short { 10.0 } else { 16.0 },
                    card.get_width(),
                    28.0,
                ),
                PAUSE_TITLE_ZH,
                if short { 17.5 } else { 21.0 },
                Color::rgba(255, 248, 224, 255),
            );
            let sub: String = format!(
                "{} · {} · 视距 {} 区块",
                state.get_dimension().name_zh(),
                state.get_mode().name_zh(),
                state.get_render_radius()
            );
            draw_centered_in_rect(
                ctx,
                Rect::new(
                    card.get_x(),
                    card.get_y() + if short { 34.0 } else { 50.0 },
                    card.get_width(),
                    20.0,
                ),
                &sub,
                12.0,
                Color::rgba(234, 224, 200, 236),
            );
            for (d_rect, d_label, dim) in pause_dimension_buttons(card, vp_h) {
                let active_dim: bool = state.get_dimension() == dim;
                draw_menu_button(ctx, d_rect, d_label, point_in_rect(ptr, d_rect), active_dim);
            }
            for (rect, label, _, primary) in btns {
                draw_menu_button(ctx, rect, label, point_in_rect(ptr, rect), primary);
            }
            if !short {
                draw_centered_in_rect(
                    ctx,
                    Rect::new(
                        card.get_x(),
                        card.get_y() + card.get_height() - 34.0,
                        card.get_width(),
                        22.0,
                    ),
                    PAUSE_FOOTER_ZH,
                    11.5,
                    Color::rgba(196, 204, 208, 218),
                );
            }
        }
        UiScreen::WorldSelect => {
            ctx.fill_rect(
                Rect::new(0.0, 0.0, vp_w, vp_h),
                Color::rgba(10, 14, 18, 168),
            );
            let (card, list_r, btns): (Rect, Rect, [Rect; 5]) = world_select_layout(vp_w, vp_h);
            draw_voxel_panel(ctx, card, stone_body, stone_hl, stone_sh, stone_out);
            let hdr_h: f32 = if card.get_height() < 380.0 {
                48.0
            } else {
                68.0
            };
            draw_voxel_panel(
                ctx,
                Rect::new(
                    card.get_x() + 4.0,
                    card.get_y() + 4.0,
                    card.get_width() - 8.0,
                    hdr_h,
                ),
                oak_hdr,
                oak_hl,
                oak_sh,
                stone_out,
            );
            draw_centered_in_rect(
                ctx,
                Rect::new(card.get_x(), card.get_y() + 10.0, card.get_width(), 28.0),
                WORLDS_TITLE_ZH,
                19.5,
                Color::rgba(255, 248, 224, 255),
            );
            if hdr_h > 56.0 {
                draw_centered_in_rect(
                    ctx,
                    Rect::new(card.get_x(), card.get_y() + 40.0, card.get_width(), 20.0),
                    WORLDS_SUB_ZH,
                    11.5,
                    Color::rgba(234, 224, 200, 232),
                );
            }
            draw_voxel_slot(ctx, list_r, false, Color::rgba(24, 28, 34, 238));
            if worlds.is_empty() {
                draw_centered_in_rect(
                    ctx,
                    list_r,
                    WORLDS_EMPTY_ZH,
                    13.0,
                    Color::rgba(196, 206, 212, 226),
                );
            } else {
                let row_h: f32 = 46.0;
                for (i, meta) in worlds.iter().take(5).enumerate() {
                    let row_r: Rect = Rect::new(
                        list_r.get_x() + 6.0,
                        list_r.get_y() + 6.0 + i as f32 * (row_h + 6.0),
                        list_r.get_width() - 12.0,
                        row_h,
                    );
                    let sel: bool = i == state.get_selected_world_idx();
                    let hovered: bool = point_in_rect(ptr, row_r);
                    let row_bg: Color = if sel {
                        Color::rgba(46, 74, 52, 242)
                    } else if hovered {
                        Color::rgba(46, 52, 62, 238)
                    } else {
                        Color::rgba(34, 38, 46, 234)
                    };
                    draw_voxel_slot(ctx, row_r, sel, row_bg);
                    let title: String = if meta.get_hardcore_dead() {
                        format!("{} [极限已阵亡]", meta.get_name())
                    } else {
                        meta.get_name().clone()
                    };
                    ctx.draw_text(
                        Point::new(row_r.get_x() + 12.0, row_r.get_y() + 6.0),
                        title,
                        14.0,
                        Color::rgba(248, 252, 246, 255),
                    );
                    let sub: String = format!(
                        "{} · {} · 种子 {} · 修改 {} 块",
                        meta.get_mode().name_zh(),
                        meta.get_gen_type().name_zh(),
                        meta.get_seed(),
                        meta.get_modified_blocks()
                    );
                    ctx.draw_text(
                        Point::new(row_r.get_x() + 12.0, row_r.get_y() + 25.0),
                        sub,
                        11.0,
                        Color::rgba(192, 214, 198, 236),
                    );
                }
            }
            let labels: [(&str, bool); 5] = [
                (BTN_PLAY_WORLD_ZH, !worlds.is_empty()),
                (BTN_CREATE_WORLD_ZH, worlds.is_empty()),
                (BTN_RENAME_WORLD_ZH, false),
                (BTN_DELETE_WORLD_ZH, false),
                (BTN_BACK_ZH, false),
            ];
            for (idx, (label, primary)) in labels.into_iter().enumerate() {
                draw_menu_button(
                    ctx,
                    btns[idx],
                    label,
                    point_in_rect(ptr, btns[idx]),
                    primary,
                );
            }
        }
        UiScreen::CreateWorld => {
            ctx.fill_rect(
                Rect::new(0.0, 0.0, vp_w, vp_h),
                Color::rgba(10, 14, 18, 174),
            );
            let (card, btns): (Rect, [Rect; 5]) = create_world_layout(vp_w, vp_h);
            draw_voxel_panel(ctx, card, stone_body, stone_hl, stone_sh, stone_out);
            let hdr_h: f32 = if card.get_height() < 340.0 {
                52.0
            } else {
                70.0
            };
            draw_voxel_panel(
                ctx,
                Rect::new(
                    card.get_x() + 4.0,
                    card.get_y() + 4.0,
                    card.get_width() - 8.0,
                    hdr_h,
                ),
                oak_hdr,
                oak_hl,
                oak_sh,
                stone_out,
            );
            let is_rename: bool = draft.try_get_renaming_world_id().is_some();
            draw_centered_in_rect(
                ctx,
                Rect::new(card.get_x(), card.get_y() + 10.0, card.get_width(), 28.0),
                if is_rename {
                    UI_RENAME_TITLE_ZH
                } else {
                    CREATE_TITLE_ZH
                },
                19.0,
                Color::rgba(255, 248, 224, 255),
            );
            if hdr_h > 56.0 {
                draw_centered_in_rect(
                    ctx,
                    Rect::new(card.get_x(), card.get_y() + 42.0, card.get_width(), 20.0),
                    CREATE_SUB_ZH,
                    11.5,
                    Color::rgba(234, 224, 200, 232),
                );
            }
            let row_y0: f32 = card.get_y()
                + if card.get_height() < 340.0 {
                    66.0
                } else {
                    86.0
                };
            let stride: f32 = if card.get_height() < 340.0 {
                44.0
            } else {
                54.0
            };
            let row_h: f32 = if card.get_height() < 340.0 {
                36.0
            } else {
                44.0
            };
            let labels: [&str; 4] = [
                CREATE_NAME_LABEL_ZH,
                CREATE_SEED_LABEL_ZH,
                CREATE_MODE_LABEL_ZH,
                CREATE_GEN_LABEL_ZH,
            ];
            for (idx, label) in labels.iter().enumerate() {
                let ry: f32 = row_y0 + idx as f32 * stride;
                let row_r: Rect =
                    Rect::new(card.get_x() + 18.0, ry, card.get_width() - 36.0, row_h);
                draw_voxel_slot(ctx, row_r, idx == 0, Color::rgba(32, 36, 44, 238));
                ctx.draw_text(
                    Point::new(row_r.get_x() + 12.0, ry + (row_h - 16.0) * 0.5),
                    (*label).to_string(),
                    13.0,
                    Color::rgba(234, 240, 238, 245),
                );
            }
            ctx.draw_text(
                Point::new(card.get_x() + 116.0, row_y0 + (row_h - 17.0) * 0.5),
                format!("{}_", draft.get_name()),
                13.5,
                Color::rgba(255, 246, 198, 255),
            );
            ctx.draw_text(
                Point::new(card.get_x() + 116.0, row_y0 + stride + (row_h - 16.0) * 0.5),
                format!("{}", draft.get_seed()),
                13.0,
                Color::rgba(164, 242, 134, 250),
            );
            draw_menu_button(
                ctx,
                btns[0],
                BTN_RANDOM_SEED_ZH,
                point_in_rect(ptr, btns[0]),
                false,
            );
            draw_menu_button(
                ctx,
                btns[1],
                draft.get_mode().name_zh(),
                point_in_rect(ptr, btns[1]),
                false,
            );
            draw_menu_button(
                ctx,
                btns[2],
                draft.get_gen_type().name_zh(),
                point_in_rect(ptr, btns[2]),
                false,
            );
            draw_menu_button(
                ctx,
                btns[3],
                if draft.try_get_renaming_world_id().is_some() {
                    UI_RENAME_CONFIRM_ZH
                } else {
                    BTN_CONFIRM_CREATE_ZH
                },
                point_in_rect(ptr, btns[3]),
                true,
            );
            draw_menu_button(
                ctx,
                btns[4],
                BTN_BACK_ZH,
                point_in_rect(ptr, btns[4]),
                false,
            );
        }
        UiScreen::Settings => {
            ctx.fill_rect(
                Rect::new(0.0, 0.0, vp_w, vp_h),
                Color::rgba(12, 14, 16, 158),
            );
            let (card, ctrls, back, row_y0, stride): (Rect, [Rect; 12], Rect, f32, f32) =
                settings_menu_layout(vp_w, vp_h);
            let short: bool = vp_h < 560.0;
            let row_h: f32 = (stride - if short { 4.0 } else { 6.0 }).max(20.0);
            draw_voxel_panel(ctx, card, stone_body, stone_hl, stone_sh, stone_out);
            let hdr_h: f32 = if short { 38.0 } else { 62.0 };
            draw_voxel_panel(
                ctx,
                Rect::new(
                    card.get_x() + 4.0,
                    card.get_y() + 4.0,
                    card.get_width() - 8.0,
                    hdr_h,
                ),
                oak_hdr,
                oak_hl,
                oak_sh,
                stone_out,
            );
            draw_centered_in_rect(
                ctx,
                Rect::new(
                    card.get_x(),
                    card.get_y() + if short { 7.0 } else { 10.0 },
                    card.get_width(),
                    26.0,
                ),
                SETTINGS_TITLE_ZH,
                if short { 16.0 } else { 19.5 },
                Color::rgba(255, 248, 224, 255),
            );
            if !short {
                draw_centered_in_rect(
                    ctx,
                    Rect::new(card.get_x(), card.get_y() + 38.0, card.get_width(), 20.0),
                    SETTINGS_SUB_ZH,
                    11.5,
                    Color::rgba(234, 224, 200, 232),
                );
            }
            let labels: [&str; 9] = [
                SET_RADIUS_LABEL_ZH,
                SET_FOV_LABEL_ZH,
                SET_SHADER_LABEL_ZH,
                SET_SENS_LABEL_ZH,
                SET_AUDIO_LABEL_ZH,
                SET_WEATHER_LABEL_ZH,
                SET_TIME_LABEL_ZH,
                SET_MINIMAP_LABEL_ZH,
                SET_TOUCH_LABEL_ZH,
            ];
            let label_font: f32 = if short { 11.0 } else { 12.5 };
            for (idx, label) in labels.iter().enumerate() {
                let ry: f32 = row_y0 + idx as f32 * stride;
                let row_rect: Rect =
                    Rect::new(card.get_x() + 16.0, ry, card.get_width() - 32.0, row_h);
                draw_voxel_slot(ctx, row_rect, false, Color::rgba(34, 38, 44, 236));
                ctx.draw_text(
                    Point::new(
                        row_rect.get_x() + 10.0,
                        ry + (row_h - label_font * 1.25) * 0.5,
                    ),
                    (*label).to_string(),
                    label_font,
                    Color::rgba(240, 244, 242, 248),
                );
            }
            draw_menu_button(ctx, ctrls[0], "-", point_in_rect(ptr, ctrls[0]), false);
            draw_menu_button(ctx, ctrls[1], "+", point_in_rect(ptr, ctrls[1]), false);
            let rad_val: String = format!("{} 区块", state.get_render_radius());
            let mid0_x: f32 = ctrls[0].get_x() + ctrls[0].get_width();
            let mid0_w: f32 = (ctrls[1].get_x() - mid0_x).max(40.0);
            draw_centered_in_rect(
                ctx,
                Rect::new(mid0_x, ctrls[0].get_y(), mid0_w, ctrls[0].get_height()),
                &rad_val,
                12.0,
                Color::rgba(156, 242, 114, 255),
            );
            draw_menu_button(ctx, ctrls[2], "-", point_in_rect(ptr, ctrls[2]), false);
            draw_menu_button(ctx, ctrls[3], "+", point_in_rect(ptr, ctrls[3]), false);
            let fov_val: String = format!("{:.0}°", state.get_fov_deg());
            let mid1_x: f32 = ctrls[2].get_x() + ctrls[2].get_width();
            let mid1_w: f32 = (ctrls[3].get_x() - mid1_x).max(40.0);
            draw_centered_in_rect(
                ctx,
                Rect::new(mid1_x, ctrls[2].get_y(), mid1_w, ctrls[2].get_height()),
                &fov_val,
                12.0,
                Color::rgba(156, 242, 114, 255),
            );
            draw_menu_button(
                ctx,
                ctrls[4],
                state.get_shader_preset().name_zh(),
                point_in_rect(ptr, ctrls[4]),
                true,
            );
            draw_menu_button(ctx, ctrls[5], "-", point_in_rect(ptr, ctrls[5]), false);
            draw_menu_button(ctx, ctrls[6], "+", point_in_rect(ptr, ctrls[6]), false);
            let sens_val: String = format!("{:.1}x", state.get_mouse_sens_scale());
            let mid2_x: f32 = ctrls[5].get_x() + ctrls[5].get_width();
            let mid2_w: f32 = (ctrls[6].get_x() - mid2_x).max(40.0);
            draw_centered_in_rect(
                ctx,
                Rect::new(mid2_x, ctrls[5].get_y(), mid2_w, ctrls[5].get_height()),
                &sens_val,
                12.0,
                Color::rgba(156, 242, 114, 255),
            );
            let audio_label: &str = if state.get_muted() {
                SET_AUDIO_OFF_ZH
            } else {
                SET_AUDIO_ON_ZH
            };
            draw_menu_button(
                ctx,
                ctrls[7],
                audio_label,
                point_in_rect(ptr, ctrls[7]),
                !state.get_muted(),
            );
            draw_menu_button(
                ctx,
                ctrls[8],
                state.get_weather().name_zh(),
                point_in_rect(ptr, ctrls[8]),
                false,
            );
            let time_btn: String = format!("{} · 切换", state.get_time_label());
            draw_menu_button(
                ctx,
                ctrls[9],
                &time_btn,
                point_in_rect(ptr, ctrls[9]),
                false,
            );
            let map_label: &str = if state.get_minimap_enabled() {
                SET_MINIMAP_ON_ZH
            } else {
                SET_MINIMAP_OFF_ZH
            };
            draw_menu_button(
                ctx,
                ctrls[10],
                map_label,
                point_in_rect(ptr, ctrls[10]),
                state.get_minimap_enabled(),
            );
            draw_menu_button(
                ctx,
                ctrls[11],
                state.get_touch_mode().label_zh(),
                point_in_rect(ptr, ctrls[11]),
                state.get_touch_active(),
            );
            draw_menu_button(ctx, back, BTN_BACK_ZH, point_in_rect(ptr, back), true);
        }
        UiScreen::Controls => {
            ctx.fill_rect(
                Rect::new(0.0, 0.0, vp_w, vp_h),
                Color::rgba(12, 14, 16, 158),
            );
            let (card, back): (Rect, Rect) = controls_menu_layout(vp_w, vp_h);
            let compact: bool = card.get_width() < 560.0 || card.get_height() < 390.0;
            draw_voxel_panel(ctx, card, stone_body, stone_hl, stone_sh, stone_out);
            let hdr_h: f32 = if compact { 42.0 } else { 70.0 };
            draw_voxel_panel(
                ctx,
                Rect::new(
                    card.get_x() + 4.0,
                    card.get_y() + 4.0,
                    card.get_width() - 8.0,
                    hdr_h,
                ),
                oak_hdr,
                oak_hl,
                oak_sh,
                stone_out,
            );
            draw_centered_in_rect(
                ctx,
                Rect::new(
                    card.get_x(),
                    card.get_y() + if compact { 10.0 } else { 15.0 },
                    card.get_width(),
                    28.0,
                ),
                CONTROLS_TITLE_ZH,
                if compact { 17.5 } else { 20.5 },
                Color::rgba(255, 248, 224, 255),
            );
            let box_y: f32 = card.get_y() + if compact { 52.0 } else { 86.0 };
            let box_h: f32 = (back.get_y() - box_y - 12.0).max(156.0);
            if !compact {
                draw_centered_in_rect(
                    ctx,
                    Rect::new(card.get_x(), card.get_y() + 46.0, card.get_width(), 22.0),
                    CONTROLS_SUB_ZH,
                    12.5,
                    Color::rgba(234, 224, 200, 232),
                );
            }
            if card.get_width() < 520.0 {
                let single_x: f32 = card.get_x() + 16.0;
                let single_w: f32 = card.get_width() - 32.0;
                draw_voxel_slot(
                    ctx,
                    Rect::new(single_x, box_y, single_w, box_h),
                    false,
                    Color::rgba(34, 38, 44, 236),
                );
                ctx.draw_text(
                    Point::new(single_x + 12.0, box_y + 10.0),
                    CONTROLS_RIGHT_HEADER_ZH.to_string(),
                    13.0,
                    Color::rgba(156, 242, 114, 252),
                );
                let line_step: f32 = ((box_h - 42.0) / 7.0).clamp(20.0, 32.0);
                for (idx, line) in CONTROLS_RIGHT_LINES_ZH.iter().enumerate() {
                    ctx.draw_text(
                        Point::new(single_x + 12.0, box_y + 36.0 + idx as f32 * line_step),
                        (*line).to_string(),
                        11.5,
                        Color::rgba(236, 240, 242, 245),
                    );
                }
            } else {
                let pad: f32 = if compact { 16.0 } else { 26.0 };
                let col_w: f32 = (card.get_width() - pad * 2.0 - 14.0) * 0.5;
                let left_x: f32 = card.get_x() + pad;
                let right_x: f32 = left_x + col_w + 14.0;
                draw_voxel_slot(
                    ctx,
                    Rect::new(left_x, box_y, col_w, box_h),
                    false,
                    Color::rgba(34, 38, 44, 236),
                );
                draw_voxel_slot(
                    ctx,
                    Rect::new(right_x, box_y, col_w, box_h),
                    false,
                    Color::rgba(34, 38, 44, 236),
                );
                let hdr_font: f32 = if compact { 12.5 } else { 14.0 };
                let line_font: f32 = if compact { 11.0 } else { 12.5 };
                let line_step: f32 = ((box_h - 44.0) / 7.0).clamp(20.0, 32.0);
                ctx.draw_text(
                    Point::new(left_x + 14.0, box_y + 12.0),
                    CONTROLS_LEFT_HEADER_ZH.to_string(),
                    hdr_font,
                    Color::rgba(248, 224, 152, 252),
                );
                ctx.draw_text(
                    Point::new(right_x + 14.0, box_y + 12.0),
                    CONTROLS_RIGHT_HEADER_ZH.to_string(),
                    hdr_font,
                    Color::rgba(156, 242, 114, 252),
                );
                for (idx, line) in CONTROLS_LEFT_LINES_ZH.iter().enumerate() {
                    ctx.draw_text(
                        Point::new(left_x + 14.0, box_y + 40.0 + idx as f32 * line_step),
                        (*line).to_string(),
                        line_font,
                        Color::rgba(236, 240, 242, 245),
                    );
                }
                for (idx, line) in CONTROLS_RIGHT_LINES_ZH.iter().enumerate() {
                    ctx.draw_text(
                        Point::new(right_x + 14.0, box_y + 40.0 + idx as f32 * line_step),
                        (*line).to_string(),
                        line_font,
                        Color::rgba(236, 240, 242, 245),
                    );
                }
            }
            draw_menu_button(ctx, back, BTN_BACK_ZH, point_in_rect(ptr, back), true);
        }
    }
}

/// Draws the Minecraft-style F3 debug telemetry lines in the upper-left corner.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `f32` - Viewport width in logical points.
/// - `&F3Telemetry<'_>` - Telemetry values to display.
pub(crate) fn draw_f3_overlay(ctx: &mut GameRenderContext<'_>, vp_w: f32, t: &F3Telemetry<'_>) {
    let pos: [f32; 3] = t.get_pos();
    let vel: [f32; 3] = t.get_vel();
    let cx: i32 = (pos[0].floor() as i32).div_euclid(16);
    let cz: i32 = (pos[2].floor() as i32).div_euclid(16);
    let speed: f32 = vel[0].hypot(vel[2]);
    let left_lines: [String; 6] = [
        UI_F3_TITLE.to_string(),
        format!(
            "{:.0} FPS | Vis Chunks: {}/{} (R={}) | Tris: {} | Batches: {}",
            t.get_fps(),
            t.get_visible_chunks(),
            t.get_loaded_chunks(),
            t.get_render_radius(),
            t.get_total_triangles(),
            t.get_draw_batches()
        ),
        format!(
            "XYZ: {:.2} / {:.2} / {:.2}  |  Chunk: ({}, {})  |  Speed: {:.2} m/s",
            pos[0], pos[1], pos[2], cx, cz, speed
        ),
        format!(
            "Facing: {} ({:.1}° / {:.1}°)  |  Dim: {}  |  Camera: {}  |  Biome: {}",
            t.get_facing_zh(),
            t.get_yaw_deg(),
            t.get_pitch_deg(),
            t.get_dimension().name_zh(),
            t.get_perspective().name_zh(),
            t.get_biome().name_zh()
        ),
        format!(
            "Light: Sky {} / Block {}  |  Mode: {}  |  Shader: {}",
            t.get_sky_light(),
            t.get_block_light(),
            t.get_mode().name_zh(),
            t.get_shader_preset().name_zh()
        ),
        format!(
            "Seed: {}  |  Target: {}",
            t.get_seed(),
            t.get_target_name().unwrap_or(UI_NONE_ZH)
        ),
    ];
    let bg: Color = Color::rgba(10, 14, 20, 186);
    let fg: Color = Color::rgba(235, 244, 255, 245);
    let font: f32 = 12.0;
    let safe_top: f32 = resolve_safe_top_inset(0.0, vp_w, 720.0, false);
    let mut y: f32 = safe_top + 84.0;
    for line in &left_lines {
        let w: f32 = estimate_ui_width(line, font) + 16.0;
        ctx.fill_rect(Rect::new(14.0, y, w.min(vp_w - 28.0), 20.0), bg);
        ctx.draw_text(Point::new(22.0, y + 3.0), line.clone(), font, fg);
        y += 22.0;
    }
}

/// Draws a cardinal compass strip inside an arbitrary bounding rectangle.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `Rect` - Compass bar bounding rectangle.
/// - `f32` - Player yaw angle in radians.
pub(crate) fn draw_compass_strip_in_rect(ctx: &mut GameRenderContext<'_>, rect: Rect, yaw: f32) {
    let x: f32 = rect.get_x();
    let y: f32 = rect.get_y();
    let w: f32 = rect.get_width();
    let h: f32 = rect.get_height();
    if w < 100.0 || h < 16.0 {
        return;
    }
    let compact: bool = h < 22.0 || w < 200.0;
    ctx.fill_rect(rect, Color::rgba(18, 22, 28, 198));
    ctx.stroke_rect(rect, 1.0, Color::rgba(116, 128, 138, 185));
    let heading_deg: f32 = yaw.to_degrees().rem_euclid(360.0);
    for step in 0..24_usize {
        let deg: f32 = step as f32 * 15.0;
        let delta: f32 = (heading_deg - deg + 540.0).rem_euclid(360.0) - 180.0;
        if delta.abs() <= 72.0 {
            let px: f32 = x + w * 0.5 + (delta / 72.0) * (w * 0.44);
            let tick_h: f32 = if step % 3 == 0 { 4.5 } else { 2.5 };
            ctx.fill_rect(
                Rect::new(px - 0.5, y + h - tick_h - 1.0, 1.0, tick_h),
                Color::rgba(148, 162, 178, 145),
            );
        }
    }
    for &(label, deg) in &COMPASS_LABELS {
        let mut delta: f32 = (heading_deg - deg + 540.0).rem_euclid(360.0) - 180.0;
        if delta.abs() <= 72.0 {
            delta /= 72.0;
            let px: f32 = x + w * 0.5 + delta * (w * 0.44);
            let is_active: bool = delta.abs() < 0.22;
            let is_cardinal: bool = label.len() == 1;
            let font_sz: f32 = if compact {
                if is_active { 10.5 } else { 9.0 }
            } else if is_active {
                12.5
            } else {
                10.5
            };
            let col: Color = if is_active {
                Color::rgba(255, 250, 210, 255)
            } else if is_cardinal {
                Color::rgba(222, 232, 240, 226)
            } else {
                Color::rgba(176, 190, 204, 192)
            };
            let tw: f32 = estimate_ui_width(label, font_sz);
            ctx.draw_text(
                Point::new(px - tw * 0.5, y + (h - font_sz * 1.25) * 0.42),
                label.to_string(),
                font_sz,
                col,
            );
        }
    }
    ctx.fill_rect(
        Rect::new(x + w * 0.5 - 1.5, y, 3.0, 4.5),
        Color::rgba(126, 244, 108, 255),
    );
}

/// Draws a sleek top-center cardinal compass strip tracking the player's horizontal yaw.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `f32` - Viewport width in logical points.
/// - `f32` - Effective top safe-area inset in logical points.
/// - `f32` - Player yaw angle in radians.
pub(crate) fn draw_compass_strip(
    ctx: &mut GameRenderContext<'_>,
    vp_w: f32,
    safe_top: f32,
    yaw: f32,
) {
    if vp_w < 540.0 {
        return;
    }
    let w: f32 = 240.0;
    let h: f32 = 24.0;
    let x: f32 = (vp_w - w) * 0.5;
    let y: f32 = safe_top + 10.0;
    draw_compass_strip_in_rect(ctx, Rect::new(x, y, w, h), yaw);
}

/// Draws a live terrain minimap inside a caller-provided bounding rectangle.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `Rect` - Outer minimap panel rectangle.
/// - `i32` - Odd grid sample count per axis (`15` compact, `21` desktop).
/// - `&InfiniteWorld` - Active world for terrain color sampling.
/// - `[f32; 3]` - Current player world position.
/// - `f32` - Current player yaw in radians.
pub(crate) fn draw_minimap_in_rect(
    ctx: &mut GameRenderContext<'_>,
    rect: Rect,
    cells: i32,
    world: &InfiniteWorld,
    pos: [f32; 3],
    yaw: f32,
) {
    let fx: f32 = rect.get_x();
    let fy: f32 = rect.get_y();
    let frame_w: f32 = rect.get_width();
    let frame_h: f32 = rect.get_height();
    let grid: i32 = cells.max(7);
    let map_px: f32 = (frame_w - 8.0).min(frame_h - 22.0).max(28.0);
    let cell_px: f32 = map_px / grid as f32;
    draw_voxel_panel(
        ctx,
        rect,
        Color::rgba(26, 30, 36, 218),
        Color::rgba(96, 104, 114, 186),
        Color::rgba(14, 16, 20, 234),
        Color::rgba(10, 12, 16, 248),
    );
    let ox: f32 = fx + (frame_w - map_px) * 0.5;
    let oy: f32 = fy + 4.0;
    let px0: i32 = pos[0].floor() as i32;
    let py0: i32 = pos[1].floor() as i32;
    let pz0: i32 = pos[2].floor() as i32;
    let active_dim: DimensionId = world.active_dimension();
    let half: i32 = grid / 2;
    for dz in -half..=half {
        for dx in -half..=half {
            let wx: i32 = px0 + dx * 2;
            let wz: i32 = pz0 + dz * 2;
            let (sy, top_b): (i32, BlockId) = if active_dim == DimensionId::Nether {
                let scan_top: i32 = (py0 + 12).clamp(34, 112);
                let mut found_y: i32 = 28;
                let mut found_b: BlockId = BlockId::Lava;
                let mut seen_air: bool = false;
                for y in (24..=scan_top).rev() {
                    let b: BlockId = world.get_block(wx, y, wz);
                    if b.is_air() || b.is_portal() {
                        seen_air = true;
                    } else if seen_air {
                        found_y = y;
                        found_b = b;
                        break;
                    }
                }
                if !seen_air {
                    found_y = py0;
                    found_b = BlockId::Netherrack;
                }
                (found_y, found_b)
            } else {
                let s_y: i32 = world.surface_y(wx, wz);
                let b: BlockId = if active_dim == DimensionId::Overworld && s_y < SEA_LEVEL {
                    BlockId::Water
                } else {
                    world.get_block(wx, s_y, wz)
                };
                (s_y, b)
            };
            let (rgb, _): ([u8; 3], [u8; 3]) = icon_block_colors(top_b);
            let ref_y: i32 = match active_dim {
                DimensionId::Overworld => SEA_LEVEL,
                DimensionId::Nether => 36,
                DimensionId::Heaven => 72,
                DimensionId::End => 54,
            };
            let shade: f32 = (0.78 + ((sy - ref_y) as f32 * 0.012)).clamp(0.58, 1.18);
            let col: Color = Color::rgba(
                (rgb[0] as f32 * shade).clamp(0.0, 255.0) as u8,
                (rgb[1] as f32 * shade).clamp(0.0, 255.0) as u8,
                (rgb[2] as f32 * shade).clamp(0.0, 255.0) as u8,
                245,
            );
            ctx.fill_rect(
                Rect::new(
                    ox + (dx + half) as f32 * cell_px,
                    oy + (dz + half) as f32 * cell_px,
                    cell_px + 0.5,
                    cell_px + 0.5,
                ),
                col,
            );
        }
    }
    let cx: f32 = ox + map_px * 0.5;
    let cy: f32 = oy + map_px * 0.5;
    let dot_r: f32 = if map_px < 72.0 { 2.6 } else { 3.2 };
    ctx.fill_circle(Point::new(cx, cy), dot_r, Color::rgba(255, 246, 132, 255));
    let arrow_len: f32 = if map_px < 72.0 { 6.5 } else { 8.0 };
    let dir_x: f32 = -yaw.sin() * arrow_len;
    let dir_z: f32 = -yaw.cos() * arrow_len;
    ctx.draw_line(
        Point::new(cx, cy),
        Point::new(cx + dir_x, cy + dir_z),
        1.6,
        Color::rgba(255, 246, 132, 255),
    );
    let coord_txt: String = format!("{:.0}, {:.0}", pos[0], pos[2]);
    let n_box: Rect = Rect::new(cx - 7.0, oy - 1.0, 14.0, 12.0);
    ctx.fill_rect(n_box, Color::rgba(16, 20, 26, 220));
    draw_centered_in_rect(ctx, n_box, "N", 8.5, Color::rgba(255, 238, 148, 255));
    let footer_font: f32 = if frame_w < 84.0 { 8.5 } else { 10.0 };
    draw_centered_in_rect(
        ctx,
        Rect::new(
            fx,
            oy + map_px + 1.0,
            frame_w,
            (frame_h - map_px - 5.0).max(14.0),
        ),
        &coord_txt,
        footer_font,
        Color::rgba(222, 232, 228, 240),
    );
}

/// Draws a live corner terrain minimap sampling surface block colors around the player.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `f32` - Viewport width in logical points.
/// - `f32` - Effective top safe-area inset in logical points.
/// - `&InfiniteWorld` - Active world for terrain color sampling.
/// - `[f32; 3]` - Current player world position.
/// - `f32` - Current player yaw in radians.
pub(crate) fn draw_minimap(
    ctx: &mut GameRenderContext<'_>,
    vp_w: f32,
    safe_top: f32,
    world: &InfiniteWorld,
    pos: [f32; 3],
    yaw: f32,
) {
    if vp_w < 720.0 {
        return;
    }
    let cells: i32 = 21;
    let map_px: f32 = cells as f32 * 4.5;
    let frame_w: f32 = map_px + 8.0;
    let frame_h: f32 = map_px + 24.0;
    let fx: f32 = vp_w - frame_w - 14.0;
    let fy: f32 = safe_top + 92.0;
    draw_minimap_in_rect(
        ctx,
        Rect::new(fx, fy, frame_w, frame_h),
        cells,
        world,
        pos,
        yaw,
    );
}

/// Draws an item icon, stack count, and optional durability bar inside a slot rectangle.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `Rect` - Slot bounding rectangle.
/// - `ItemStack` - Item stack to render.
/// - `&ImageBuffer` - Cached item icon image.
/// - `bool` - Whether to display the numeric stack count badge.
pub(crate) fn draw_item_stack_overlay(
    ctx: &mut GameRenderContext<'_>,
    r: Rect,
    stack: ItemStack,
    icon: &ImageBuffer,
    show_count: bool,
) {
    let sx: f32 = r.get_x();
    let sy: f32 = r.get_y();
    let sw: f32 = r.get_width();
    let sh: f32 = r.get_height();
    let pad: f32 = (sw * 0.14).clamp(3.0, 6.0);
    let is_enchanted: bool = stack
        .get_enchants()
        .get_entries()
        .iter()
        .any(Option::is_some);
    if is_enchanted {
        ctx.fill_rect(
            Rect::new(sx + 2.0, sy + 2.0, (sw - 4.0).max(4.0), (sh - 4.0).max(4.0)),
            Color::rgba(148, 86, 244, 58),
        );
    }
    ctx.draw_image(
        Rect::new(
            sx + pad,
            sy + pad,
            (sw - pad * 2.0).max(12.0),
            (sh - pad * 2.0).max(12.0),
        ),
        icon.clone(),
    );
    let max_d: u16 = stack.get_item().max_durability();
    if max_d > 0 && stack.get_durability() < max_d {
        let ratio: f32 = stack.durability_ratio().clamp(0.0, 1.0);
        let bw: f32 = (sw - 8.0).max(10.0);
        let bx: f32 = sx + 4.0;
        let by: f32 = sy + sh - 5.5;
        ctx.fill_rect(Rect::new(bx, by, bw, 3.0), Color::rgba(14, 16, 18, 236));
        let col: Color = if ratio > 0.55 {
            Color::rgba(98, 232, 86, 250)
        } else if ratio > 0.25 {
            Color::rgba(246, 206, 62, 250)
        } else {
            Color::rgba(238, 66, 60, 250)
        };
        ctx.fill_rect(Rect::new(bx, by, bw * ratio, 2.5), col);
    } else if show_count && stack.get_count() > 1 {
        let txt: String = format!("{}", stack.get_count());
        let tw: f32 = estimate_ui_width(&txt, 10.0);
        ctx.draw_text(
            Point::new(sx + sw - tw - 3.0, sy + sh - 13.0),
            txt,
            10.0,
            Color::rgba(255, 248, 218, 250),
        );
    }
}

/// Draws the authentic notched Minecraft Boss Health Bar centered near the top of the HUD.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `f32` - Viewport width in logical points.
/// - `f32` - Top Y offset below compass and safe area.
/// - `&str` - Localized Boss display name.
/// - `f32` - Remaining health fraction in `0.0..=1.0`.
/// - `BossBarStyle` - Color theme matching the active dimensional boss.
pub(crate) fn draw_boss_bar_hud(
    ctx: &mut GameRenderContext<'_>,
    vp_w: f32,
    top_y: f32,
    name_zh: &str,
    health_ratio: f32,
    style: BossBarStyle,
) {
    let bw: f32 = (vp_w - 48.0).clamp(210.0, 390.0);
    let bx: f32 = (vp_w - bw) * 0.5;
    let ratio: f32 = health_ratio.clamp(0.0, 1.0);
    let (fill_col, glow_col, title_col): (Color, Color, Color) = match style {
        BossBarStyle::EnderDragon => (
            Color::rgba(204, 54, 232, 248),
            Color::rgba(242, 134, 255, 242),
            Color::rgba(248, 206, 255, 255),
        ),
        BossBarStyle::Wither => (
            Color::rgba(186, 42, 58, 248),
            Color::rgba(238, 102, 114, 242),
            Color::rgba(255, 214, 218, 255),
        ),
        BossBarStyle::SunSpirit => (
            Color::rgba(242, 178, 36, 248),
            Color::rgba(255, 234, 128, 246),
            Color::rgba(255, 246, 202, 255),
        ),
        BossBarStyle::Warden => (
            Color::rgba(32, 168, 184, 248),
            Color::rgba(114, 238, 246, 242),
            Color::rgba(208, 248, 252, 255),
        ),
    };
    let bar_panel: Rect = Rect::new(bx - 10.0, top_y, bw + 20.0, 38.0);
    draw_voxel_panel(
        ctx,
        bar_panel,
        Color::rgba(18, 16, 26, 214),
        Color::rgba(116, 98, 146, 198),
        Color::rgba(10, 8, 16, 236),
        Color::rgba(6, 6, 12, 246),
    );
    draw_centered_in_rect(
        ctx,
        Rect::new(bx, top_y + 2.0, bw, 18.0),
        name_zh,
        12.5,
        title_col,
    );
    let track_y: f32 = top_y + 22.0;
    let track_h: f32 = 9.0;
    ctx.fill_rect(
        Rect::new(bx, track_y, bw, track_h),
        Color::rgba(24, 20, 32, 240),
    );
    let fill_w: f32 = (bw - 2.0) * ratio;
    if fill_w > 1.0 {
        ctx.fill_rect(
            Rect::new(bx + 1.0, track_y + 1.0, fill_w, track_h - 2.0),
            fill_col,
        );
        ctx.fill_rect(Rect::new(bx + 1.0, track_y + 1.0, fill_w, 2.5), glow_col);
    }
    for seg in 1..10_usize {
        let sx: f32 = bx + bw * (seg as f32 / 10.0);
        ctx.fill_rect(
            Rect::new(sx, track_y, 1.5, track_h),
            Color::rgba(10, 8, 14, 196),
        );
    }
}

/// Draws active potion and beacon status effect badges along the right HUD margin.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `f32` - Viewport width in logical points.
/// - `f32` - Top Y offset below minimap or safe area.
/// - `&[(String, [u8; 3], f32, u8)]` - Active effect `(label, badge_rgb, remaining_secs, amplifier)` tuples.
pub(crate) fn draw_status_effects_hud(
    ctx: &mut GameRenderContext<'_>,
    vp_w: f32,
    top_y: f32,
    badges: &[(String, [u8; 3], f32, u8)],
) {
    if badges.is_empty() {
        return;
    }
    let bw: f32 = 136.0;
    let bh: f32 = 24.0;
    let bx: f32 = (vp_w - bw - 14.0).max(8.0);
    for (idx, (label, rgb, rem, amp)) in badges.iter().take(6).enumerate() {
        let by: f32 = top_y + idx as f32 * (bh + 5.0);
        let r: Rect = Rect::new(bx, by, bw, bh);
        draw_voxel_panel(
            ctx,
            r,
            Color::rgba(22, 26, 34, 212),
            Color::rgba(rgb[0], rgb[1], rgb[2], 210),
            Color::rgba(10, 12, 16, 232),
            Color::rgba(8, 10, 14, 240),
        );
        ctx.fill_rect(
            Rect::new(bx + 6.0, by + 6.0, 12.0, 12.0),
            Color::rgba(rgb[0], rgb[1], rgb[2], 250),
        );
        let secs: u32 = rem.max(0.0).ceil() as u32;
        let tier: &str = if *amp >= 2 { "II" } else { "I" };
        let txt: String = format!("{label} {tier} {:02}:{:02}", secs / 60, secs % 60);
        ctx.draw_text(
            Point::new(bx + 23.0, by + 5.0),
            txt,
            10.5,
            Color::rgba(244, 248, 252, 248),
        );
    }
}

/// Draws armor shield icons cleanly above the survival health bar.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `f32` - Left edge of the HUD vitals row.
/// - `f32` - Top Y coordinate for the armor icons.
/// - `f32` - Horizontal stride per icon.
/// - `f32` - Square icon side length.
/// - `f32` - Total equipped armor defense points in `0.0..=20.0`.
pub(crate) fn draw_armor_bar(
    ctx: &mut GameRenderContext<'_>,
    bar_x: f32,
    y: f32,
    icon_step: f32,
    icon_box: f32,
    armor_points: f32,
) {
    if armor_points <= 0.1 {
        return;
    }
    let filled: usize = (armor_points / 2.0).ceil().clamp(0.0, 10.0) as usize;
    let outline: Color = Color::rgba(14, 16, 18, 242);
    for i in 0..10_usize {
        let ax: f32 = bar_x + i as f32 * icon_step;
        let r: Rect = Rect::new(ax, y, icon_box, icon_box);
        let fill: Color = if i < filled {
            Color::rgba(186, 202, 224, 248)
        } else {
            Color::rgba(40, 44, 52, 185)
        };
        ctx.fill_rect(r, fill);
        if i < filled {
            ctx.fill_rect(
                Rect::new(ax + 1.5, y + 1.5, (icon_box * 0.45).max(2.0), 2.0),
                Color::rgba(240, 248, 255, 240),
            );
        }
        ctx.stroke_rect(r, 1.0, outline);
    }
}

/// Estimates horizontal text width for mixed ASCII and CJK HUD labels.
///
/// # Arguments
///
/// - `&str` - String to measure.
/// - `f32` - Font size in logical points.
///
/// # Returns
///
/// - `f32` - Estimated width in logical points.
pub(crate) fn estimate_ui_width(text: &str, font: f32) -> f32 {
    text.chars()
        .map(|c: char| {
            if c.is_ascii() {
                font * 0.58
            } else {
                font * 1.02
            }
        })
        .sum()
}

/// Generates a crisp 32x32 RGBA8 isometric cube or tool icon for hotbar and inventory slots.
///
/// # Arguments
///
/// - `HotbarItem` - Item to render into an icon image buffer.
///
/// # Returns
///
/// - `ImageBuffer` - 32x32 RGBA8 icon image buffer.
pub(crate) fn build_item_icon(item: HotbarItem) -> ImageBuffer {
    let size: u32 = 32;
    let mut px: Vec<u8> = vec![0; (size * size * 4) as usize];
    match item {
        HotbarItem::DiamondPickaxe => {
            for y in 0..size {
                for x in 0..size {
                    let xf: f32 = x as f32 / 31.0;
                    let yf: f32 = y as f32 / 31.0;
                    let diag: f32 = ((1.0 - xf) - yf).abs();
                    let head_r: f32 = ((xf - 0.42).powi(2) + (yf - 0.58).powi(2)).sqrt();
                    let is_head: bool = (0.37..=0.49).contains(&head_r)
                        && xf >= 0.28
                        && yf <= 0.72
                        && (xf + (1.0 - yf)) >= 1.08;
                    let is_shaft: bool = diag < 0.08 && xf > 0.14 && xf < 0.78 && yf > 0.22;
                    let idx: usize = ((y * size + x) * 4) as usize;
                    if is_head {
                        let crown: bool = head_r >= 0.43;
                        px[idx] = if crown { 128 } else { 58 };
                        px[idx + 1] = if crown { 248 } else { 222 };
                        px[idx + 2] = if crown { 252 } else { 232 };
                        px[idx + 3] = 255;
                    } else if is_shaft {
                        px[idx] = 148;
                        px[idx + 1] = 102;
                        px[idx + 2] = 58;
                        px[idx + 3] = 255;
                    }
                }
            }
        }
        HotbarItem::DiamondSword => {
            for y in 0..size {
                for x in 0..size {
                    let xf: f32 = x as f32 / 31.0;
                    let yf: f32 = y as f32 / 31.0;
                    let diag: f32 = ((1.0 - xf) - yf).abs();
                    let guard: bool = (xf + yf - 1.0).abs() < 0.08 && xf > 0.16 && xf < 0.56;
                    let blade: bool = diag < 0.095 && xf > 0.34 && yf < 0.66;
                    let hilt: bool = diag < 0.08 && (0.14..=0.34).contains(&xf) && yf >= 0.66;
                    let idx: usize = ((y * size + x) * 4) as usize;
                    if blade {
                        px[idx] = 82;
                        px[idx + 1] = 240;
                        px[idx + 2] = 246;
                        px[idx + 3] = 255;
                    } else if guard {
                        px[idx] = 44;
                        px[idx + 1] = 178;
                        px[idx + 2] = 192;
                        px[idx + 3] = 255;
                    } else if hilt {
                        px[idx] = 148;
                        px[idx + 1] = 102;
                        px[idx + 2] = 58;
                        px[idx + 3] = 255;
                    }
                }
            }
        }
        HotbarItem::DiamondAxe => {
            for y in 0..size {
                for x in 0..size {
                    let xf: f32 = x as f32 / 31.0;
                    let yf: f32 = y as f32 / 31.0;
                    let diag: f32 = ((1.0 - xf) - yf).abs();
                    let is_head: bool = xf > 0.44 && xf < 0.86 && yf > 0.12 && yf < 0.48;
                    let is_shaft: bool = diag < 0.09 && xf > 0.14 && xf < 0.72 && yf > 0.28;
                    let idx: usize = ((y * size + x) * 4) as usize;
                    if is_head {
                        px[idx] = 72;
                        px[idx + 1] = 232;
                        px[idx + 2] = 240;
                        px[idx + 3] = 255;
                    } else if is_shaft {
                        px[idx] = 148;
                        px[idx + 1] = 102;
                        px[idx + 2] = 58;
                        px[idx + 3] = 255;
                    }
                }
            }
        }
        HotbarItem::DiamondShovel => {
            for y in 0..size {
                for x in 0..size {
                    let xf: f32 = x as f32 / 31.0;
                    let yf: f32 = y as f32 / 31.0;
                    let diag: f32 = ((1.0 - xf) - yf).abs();
                    let tip: f32 = ((xf - 0.74).powi(2) + (yf - 0.26).powi(2)).sqrt();
                    let is_shaft: bool = diag < 0.085 && xf > 0.14 && xf < 0.66 && yf > 0.34;
                    let idx: usize = ((y * size + x) * 4) as usize;
                    if tip < 0.18 {
                        px[idx] = 76;
                        px[idx + 1] = 236;
                        px[idx + 2] = 242;
                        px[idx + 3] = 255;
                    } else if is_shaft {
                        px[idx] = 148;
                        px[idx + 1] = 102;
                        px[idx + 2] = 58;
                        px[idx + 3] = 255;
                    }
                }
            }
        }
        HotbarItem::Bow => {
            for y in 0..size {
                for x in 0..size {
                    let xf: f32 = x as f32 / 31.0;
                    let yf: f32 = y as f32 / 31.0;
                    let arc: f32 = ((xf - 0.34).powi(2) + (yf - 0.50).powi(2)).sqrt();
                    let is_wood: bool = arc > 0.26 && arc < 0.38 && xf > 0.34;
                    let is_string: bool = (xf - 0.34).abs() < 0.045 && yf > 0.16 && yf < 0.84;
                    let idx: usize = ((y * size + x) * 4) as usize;
                    if is_wood {
                        px[idx] = 158;
                        px[idx + 1] = 110;
                        px[idx + 2] = 62;
                        px[idx + 3] = 255;
                    } else if is_string {
                        px[idx] = 236;
                        px[idx + 1] = 232;
                        px[idx + 2] = 224;
                        px[idx + 3] = 255;
                    }
                }
            }
        }
        HotbarItem::Apple => {
            for y in 0..size {
                for x in 0..size {
                    let dx: f32 = x as f32 - 15.5;
                    let dy: f32 = y as f32 - 17.5;
                    let r: f32 = dx.hypot(dy);
                    let idx: usize = ((y * size + x) * 4) as usize;
                    if r < 9.5 {
                        px[idx] = 222;
                        px[idx + 1] = 42;
                        px[idx + 2] = 46;
                        px[idx + 3] = 255;
                    } else if (14..=17).contains(&x) && (4..=9).contains(&y) {
                        px[idx] = 92;
                        px[idx + 1] = 168;
                        px[idx + 2] = 54;
                        px[idx + 3] = 255;
                    }
                }
            }
        }
        HotbarItem::CookedSteak => {
            for y in 0..size {
                for x in 0..size {
                    let dx: f32 = (x as f32 - 15.5) / 11.5;
                    let dy: f32 = (y as f32 - 16.0) / 7.5;
                    let r: f32 = dx.hypot(dy);
                    let idx: usize = ((y * size + x) * 4) as usize;
                    if r < 1.0 {
                        let rim: bool = r > 0.72;
                        px[idx] = if rim { 104 } else { 156 };
                        px[idx + 1] = if rim { 52 } else { 78 };
                        px[idx + 2] = if rim { 34 } else { 48 };
                        px[idx + 3] = 255;
                    }
                }
            }
        }
        HotbarItem::EmptyBucket | HotbarItem::WaterBucket | HotbarItem::LavaBucket => {
            for y in 0..size {
                for x in 0..size {
                    let idx: usize = ((y * size + x) * 4) as usize;
                    let in_body: bool = (7..=24).contains(&x) && (9..=26).contains(&y);
                    let in_top: bool = (9..=22).contains(&x) && (10..=15).contains(&y);
                    if in_top && item != HotbarItem::EmptyBucket {
                        let c: [u8; 3] = if item == HotbarItem::WaterBucket {
                            [42, 148, 236]
                        } else {
                            [252, 110, 24]
                        };
                        px[idx] = c[0];
                        px[idx + 1] = c[1];
                        px[idx + 2] = c[2];
                        px[idx + 3] = 255;
                    } else if in_body {
                        px[idx] = 186;
                        px[idx + 1] = 194;
                        px[idx + 2] = 204;
                        px[idx + 3] = 255;
                    }
                }
            }
        }
        HotbarItem::WindCharge => {
            for y in 0..size {
                for x in 0..size {
                    let dx: f32 = x as f32 - 15.5;
                    let dy: f32 = y as f32 - 15.5;
                    let r: f32 = dx.hypot(dy);
                    let idx: usize = ((y * size + x) * 4) as usize;
                    if r < 11.5 {
                        let k: f32 = (1.0 - r / 11.5).clamp(0.0, 1.0);
                        px[idx] = (140.0 + k * 115.0) as u8;
                        px[idx + 1] = (218.0 + k * 37.0) as u8;
                        px[idx + 2] = 255;
                        px[idx + 3] = 255;
                    }
                }
            }
        }
        HotbarItem::Block(BlockId::Torch) => {
            for y in 0..size {
                for x in 0..size {
                    let idx: usize = ((y * size + x) * 4) as usize;
                    let in_stick: bool = (13..=18).contains(&x) && (12..=28).contains(&y);
                    let in_flame_outer: bool = (12..=19).contains(&x) && (4..=12).contains(&y);
                    let in_flame_core: bool = (14..=17).contains(&x) && (5..=10).contains(&y);
                    let rgb: Option<[u8; 3]> = if in_flame_core {
                        Some([255, 246, 178])
                    } else if in_flame_outer {
                        Some([248, 152, 42])
                    } else if in_stick {
                        if x <= 15 {
                            Some([154, 108, 60])
                        } else {
                            Some([116, 78, 40])
                        }
                    } else {
                        None
                    };
                    if let Some(c) = rgb {
                        px[idx] = c[0];
                        px[idx + 1] = c[1];
                        px[idx + 2] = c[2];
                        px[idx + 3] = 255;
                    }
                }
            }
        }
        HotbarItem::Block(BlockId::Lantern) => {
            for y in 0..size {
                for x in 0..size {
                    let idx: usize = ((y * size + x) * 4) as usize;
                    let ring: bool = ((13..=18).contains(&x) && y == 4)
                        || ((x == 13 || x == 18) && (4..=7).contains(&y));
                    let cap: bool =
                        (10..=21).contains(&x) && ((8..=10).contains(&y) || (24..=27).contains(&y));
                    let side_bar: bool =
                        ((9..=10).contains(&x) || (21..=22).contains(&x)) && (10..=25).contains(&y);
                    let core: bool = (11..=20).contains(&x) && (11..=23).contains(&y);
                    let inner: bool = (13..=18).contains(&x) && (13..=21).contains(&y);
                    let frame_hit: bool = ring || cap;
                    let rgb: Option<[u8; 3]> = if frame_hit || side_bar {
                        Some([62, 68, 76])
                    } else if inner {
                        Some([255, 242, 168])
                    } else if core {
                        Some([246, 186, 68])
                    } else {
                        None
                    };
                    if let Some(c) = rgb {
                        px[idx] = c[0];
                        px[idx + 1] = c[1];
                        px[idx + 2] = c[2];
                        px[idx + 3] = 255;
                    }
                }
            }
        }
        HotbarItem::Block(BlockId::Bed) => {
            for y in 0..size {
                for x in 0..size {
                    let idx: usize = ((y * size + x) * 4) as usize;
                    let pillow: bool = (5..=12).contains(&x) && (12..=18).contains(&y);
                    let blanket: bool = (12..=27).contains(&x) && (13..=20).contains(&y);
                    let frame: bool = (4..=28).contains(&x) && (20..=23).contains(&y);
                    let legs: bool =
                        ((4..=7).contains(&x) || (25..=28).contains(&x)) && (23..=27).contains(&y);
                    let rgb: Option<[u8; 3]> = if pillow {
                        Some([244, 244, 240])
                    } else if blanket {
                        if y <= 16 {
                            Some([208, 48, 48])
                        } else {
                            Some([164, 34, 34])
                        }
                    } else if frame || legs {
                        Some([152, 108, 62])
                    } else {
                        None
                    };
                    if let Some(c) = rgb {
                        px[idx] = c[0];
                        px[idx + 1] = c[1];
                        px[idx + 2] = c[2];
                        px[idx + 3] = 255;
                    }
                }
            }
        }
        HotbarItem::Block(block) => {
            let (top_c, side_c): ([u8; 3], [u8; 3]) = icon_block_colors(block);
            for y in 0..size {
                for x in 0..size {
                    let u: f32 = (x as f32 - 15.5) / 13.0;
                    let v: f32 = (y as f32 - 15.5) / 13.0;
                    let idx: usize = ((y * size + x) * 4) as usize;
                    let seam_v: f32 = 0.08 - u.abs() * 0.52;
                    let in_top: bool = u.abs() * 0.52 + (v + 0.42).abs() <= 0.50;
                    let in_left: bool =
                        (-0.96..=0.0).contains(&u) && v >= seam_v && v <= seam_v + 0.84;
                    let in_right: bool = u > 0.0 && u <= 0.96 && v >= seam_v && v <= seam_v + 0.84;
                    let mut rgb: Option<[u8; 3]> = if in_top {
                        Some(top_c)
                    } else if in_left {
                        Some([
                            (side_c[0] as f32 * 0.86) as u8,
                            (side_c[1] as f32 * 0.86) as u8,
                            (side_c[2] as f32 * 0.86) as u8,
                        ])
                    } else if in_right {
                        Some([
                            (side_c[0] as f32 * 0.66) as u8,
                            (side_c[1] as f32 * 0.66) as u8,
                            (side_c[2] as f32 * 0.66) as u8,
                        ])
                    } else {
                        None
                    };
                    match block {
                        BlockId::CraftingTable => {
                            if in_top {
                                let gu: f32 = ((u * 0.5 + (v + 0.42)) * 3.0).fract().abs();
                                let gv: f32 = ((-u * 0.5 + (v + 0.42)) * 3.0).fract().abs();
                                if gu < 0.14 || gv < 0.14 {
                                    rgb = Some([84, 52, 28]);
                                }
                            } else if in_left
                                && (-0.64..=-0.42).contains(&u)
                                && v > seam_v + 0.22
                                && v < seam_v + 0.72
                            {
                                rgb = Some([168, 176, 186]);
                            }
                        }
                        BlockId::Chest => {
                            if (in_left || in_right) && (v - (seam_v + 0.26)).abs() < 0.055 {
                                rgb = Some([62, 38, 18]);
                            }
                            if in_left
                                && (-0.58..=-0.34).contains(&u)
                                && v >= seam_v + 0.16
                                && v <= seam_v + 0.42
                            {
                                rgb = Some([216, 222, 232]);
                            }
                        }
                        BlockId::Furnace | BlockId::LitFurnace
                            if in_left && (-0.76..=-0.18).contains(&u) =>
                        {
                            let top_slit: bool = v >= seam_v + 0.12 && v <= seam_v + 0.28;
                            let hearth: bool = v >= seam_v + 0.46 && v <= seam_v + 0.76;
                            if top_slit {
                                rgb = Some([32, 34, 38]);
                            } else if hearth {
                                rgb = Some(if block == BlockId::LitFurnace {
                                    [248, 146, 42]
                                } else {
                                    [26, 28, 32]
                                });
                            }
                        }
                        _ => {}
                    }
                    if let Some(c) = rgb {
                        px[idx] = c[0];
                        px[idx + 1] = c[1];
                        px[idx + 2] = c[2];
                        px[idx + 3] = 255;
                    }
                }
            }
        }
        other => {
            paint_generic_item_icon(&mut px, size, other);
        }
    }
    ImageBuffer::new(size, size, px)
}

/// Paints a crisp 32x32 RGBA8 icon for tiered tools, armor pieces, ingots, gems, and consumables.
///
/// # Arguments
///
/// - `&mut [u8]` - Destination RGBA8 pixel buffer of length `size * size * 4`.
/// - `u32` - Icon width and height in pixels.
/// - `HotbarItem` - Item variant to paint.
fn paint_generic_item_icon(px: &mut [u8], size: u32, item: HotbarItem) {
    let head_col: [u8; 3] = match item {
        HotbarItem::WoodSword
        | HotbarItem::WoodPickaxe
        | HotbarItem::WoodAxe
        | HotbarItem::WoodShovel
        | HotbarItem::Stick => [168, 124, 68],
        HotbarItem::StoneSword
        | HotbarItem::StonePickaxe
        | HotbarItem::StoneAxe
        | HotbarItem::StoneShovel
        | HotbarItem::Flint => [136, 140, 148],
        HotbarItem::IronSword
        | HotbarItem::IronPickaxe
        | HotbarItem::IronAxe
        | HotbarItem::IronShovel
        | HotbarItem::IronHelmet
        | HotbarItem::IronChestplate
        | HotbarItem::IronLeggings
        | HotbarItem::IronBoots
        | HotbarItem::IronIngot => [214, 218, 224],
        HotbarItem::DiamondHelmet
        | HotbarItem::DiamondChestplate
        | HotbarItem::DiamondLeggings
        | HotbarItem::DiamondBoots
        | HotbarItem::Diamond => [72, 232, 238],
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
        | HotbarItem::SunRelic
        | HotbarItem::TotemOfUndying
        | HotbarItem::Clock => [246, 202, 64],
        HotbarItem::NetheriteSword
        | HotbarItem::NetheritePickaxe
        | HotbarItem::NetheriteAxe
        | HotbarItem::NetheriteShovel
        | HotbarItem::NetheriteHelmet
        | HotbarItem::NetheriteChestplate
        | HotbarItem::NetheriteLeggings
        | HotbarItem::NetheriteBoots
        | HotbarItem::NetheriteIngot
        | HotbarItem::NetheriteScrap => [138, 118, 134],
        HotbarItem::ZaniteSword
        | HotbarItem::ZanitePickaxe
        | HotbarItem::ZaniteAxe
        | HotbarItem::ZaniteShovel
        | HotbarItem::ZaniteHelmet
        | HotbarItem::ZaniteChestplate
        | HotbarItem::ZaniteLeggings
        | HotbarItem::ZaniteBoots
        | HotbarItem::ZaniteGem
        | HotbarItem::EnchantedBook
        | HotbarItem::EnchantedGoldenApple => [164, 88, 236],
        HotbarItem::GravititeSword
        | HotbarItem::GravititePickaxe
        | HotbarItem::GravititeAxe
        | HotbarItem::GravititeShovel
        | HotbarItem::GravititeHelmet
        | HotbarItem::GravititeChestplate
        | HotbarItem::GravititeLeggings
        | HotbarItem::GravititeBoots
        | HotbarItem::GravititeIngot => [236, 118, 194],
        HotbarItem::Trident | HotbarItem::PrismarineShard | HotbarItem::EyeOfEnder => {
            [68, 212, 186]
        }
        HotbarItem::EnderPearl => [34, 134, 122],
        HotbarItem::Emerald => [44, 218, 96],
        HotbarItem::BlazeRod | HotbarItem::BlazePowder | HotbarItem::FireCharge => [252, 152, 34],
        HotbarItem::NetherStar | HotbarItem::GhastTear | HotbarItem::NetherQuartz => {
            [238, 246, 254]
        }
        HotbarItem::AmbrosiumShard | HotbarItem::GlowstoneDust | HotbarItem::Honeycomb => {
            [252, 218, 72]
        }
        HotbarItem::ShulkerShell | HotbarItem::ChorusFruit | HotbarItem::PoppedChorusFruit => {
            [176, 118, 198]
        }
        HotbarItem::PotionHealing | HotbarItem::GlisteringMelon | HotbarItem::MelonSlice => {
            [244, 58, 74]
        }
        HotbarItem::PotionSwiftness | HotbarItem::WaterBottle => [118, 206, 248],
        HotbarItem::PotionStrength | HotbarItem::NetherWart => [198, 42, 52],
        HotbarItem::PotionFireResistance | HotbarItem::MagmaCream => [248, 146, 44],
        HotbarItem::PotionNightVision => [64, 96, 236],
        HotbarItem::PotionRegeneration | HotbarItem::DragonBreath => [234, 96, 188],
        HotbarItem::PotionSlowFalling | HotbarItem::PhantomMembrane | HotbarItem::Elytra => {
            [218, 224, 238]
        }
        HotbarItem::PotionWaterBreathing => [48, 148, 228],
        HotbarItem::PotionInvisibility | HotbarItem::AwkwardPotion | HotbarItem::GlassBottle => {
            [184, 198, 214]
        }
        HotbarItem::SplashPotionHarming
        | HotbarItem::SpiderEye
        | HotbarItem::FermentedSpiderEye => [118, 32, 84],
        HotbarItem::Slimeball => [124, 218, 92],
        HotbarItem::WitherSkull | HotbarItem::Coal | HotbarItem::Charcoal => [46, 46, 52],
        HotbarItem::LeatherHelmet
        | HotbarItem::LeatherChestplate
        | HotbarItem::LeatherLeggings
        | HotbarItem::LeatherBoots
        | HotbarItem::Leather
        | HotbarItem::Shield
        | HotbarItem::Crossbow
        | HotbarItem::Book => [156, 94, 54],
        HotbarItem::RawIron => [190, 152, 118],
        HotbarItem::Redstone => [224, 46, 40],
        HotbarItem::LapisLazuli => [46, 94, 214],
        HotbarItem::Bread | HotbarItem::Wheat | HotbarItem::Cake => [212, 156, 76],
        HotbarItem::RawBeef | HotbarItem::RawPorkchop | HotbarItem::RawMutton => [198, 66, 64],
        HotbarItem::CookedPorkchop | HotbarItem::CookedChicken | HotbarItem::CookedMutton => {
            [208, 134, 96]
        }
        HotbarItem::Carrot => [242, 134, 34],
        HotbarItem::Wool
        | HotbarItem::Bone
        | HotbarItem::StringItem
        | HotbarItem::Arrow
        | HotbarItem::Feather
        | HotbarItem::Paper
        | HotbarItem::Sugar => [234, 232, 226],
        HotbarItem::Gunpowder | HotbarItem::FlintAndSteel => [118, 122, 130],
        _ => [186, 186, 192],
    };
    let kind: ToolKind = item.tool_kind();
    let armor_opt: Option<ArmorSlot> = item.armor_slot();
    let bright_col: [u8; 3] = [
        (f32::from(head_col[0]) * 1.18).min(255.0) as u8,
        (f32::from(head_col[1]) * 1.18).min(255.0) as u8,
        (f32::from(head_col[2]) * 1.18).min(255.0) as u8,
    ];
    let dark_col: [u8; 3] = [
        (f32::from(head_col[0]) * 0.72) as u8,
        (f32::from(head_col[1]) * 0.72) as u8,
        (f32::from(head_col[2]) * 0.72) as u8,
    ];
    for y in 0..size {
        for x in 0..size {
            let xf: f32 = x as f32 / 31.0;
            let yf: f32 = y as f32 / 31.0;
            let diag: f32 = ((1.0 - xf) - yf).abs();
            let idx: usize = ((y * size + x) * 4) as usize;
            let rgb: Option<[u8; 3]> = match kind {
                ToolKind::Sword => {
                    if diag < 0.095 && xf > 0.34 && yf < 0.66 {
                        Some(if diag < 0.04 { bright_col } else { head_col })
                    } else if (xf + yf - 1.0).abs() < 0.08 && xf > 0.16 && xf < 0.56 {
                        Some(dark_col)
                    } else if diag < 0.08 && (0.14..=0.34).contains(&xf) && yf >= 0.66 {
                        Some([144, 98, 56])
                    } else {
                        None
                    }
                }
                ToolKind::Pickaxe => {
                    let head_r: f32 = ((xf - 0.42).powi(2) + (yf - 0.58).powi(2)).sqrt();
                    let is_head: bool = (0.37..=0.49).contains(&head_r)
                        && xf >= 0.28
                        && yf <= 0.72
                        && (xf + (1.0 - yf)) >= 1.08;
                    if is_head {
                        Some(if head_r >= 0.43 { bright_col } else { head_col })
                    } else if diag < 0.08 && xf > 0.14 && xf < 0.78 && yf > 0.22 {
                        Some([144, 98, 56])
                    } else {
                        None
                    }
                }
                ToolKind::Axe => {
                    let blade: bool =
                        xf > 0.44 && xf < 0.86 && yf > 0.12 && yf < 0.48 && (xf - yf) > 0.14;
                    if blade {
                        Some(if xf > 0.72 { bright_col } else { head_col })
                    } else if diag < 0.08 && xf > 0.14 && xf < 0.72 && yf > 0.28 {
                        Some([144, 98, 56])
                    } else {
                        None
                    }
                }
                ToolKind::Shovel => {
                    let tip: f32 = ((xf - 0.74).powi(2) + (yf - 0.26).powi(2)).sqrt();
                    if tip < 0.18 {
                        Some(if tip < 0.10 { bright_col } else { head_col })
                    } else if diag < 0.08 && xf > 0.14 && xf < 0.66 && yf > 0.34 {
                        Some([144, 98, 56])
                    } else {
                        None
                    }
                }
                _ => match armor_opt {
                    Some(ArmorSlot::Helmet) => {
                        let dome: bool = (6..=25).contains(&x) && (7..=22).contains(&y);
                        let visor: bool = (10..=21).contains(&x) && (15..=22).contains(&y);
                        if dome && !visor {
                            Some(if y <= 12 { bright_col } else { head_col })
                        } else {
                            None
                        }
                    }
                    Some(ArmorSlot::Chestplate) => {
                        let body: bool = (8..=23).contains(&x) && (6..=26).contains(&y);
                        let sleeves: bool = (4..=27).contains(&x) && (7..=15).contains(&y);
                        let collar: bool = (12..=19).contains(&x) && (6..=10).contains(&y);
                        if (body || sleeves) && !collar {
                            Some(if y <= 14 { bright_col } else { head_col })
                        } else {
                            None
                        }
                    }
                    Some(ArmorSlot::Leggings) => {
                        let waist: bool = (7..=24).contains(&x) && (6..=13).contains(&y);
                        let legs: bool = ((7..=13).contains(&x) || (18..=24).contains(&x))
                            && (13..=26).contains(&y);
                        if waist || legs { Some(head_col) } else { None }
                    }
                    Some(ArmorSlot::Boots) => {
                        let boots: bool = ((6..=13).contains(&x) || (18..=25).contains(&x))
                            && (14..=26).contains(&y);
                        let toes: bool = ((4..=13).contains(&x) || (18..=27).contains(&x))
                            && (21..=26).contains(&y);
                        if boots || toes { Some(head_col) } else { None }
                    }
                    None => match item {
                        HotbarItem::Stick => {
                            if diag < 0.072 && xf > 0.16 && xf < 0.84 && yf > 0.16 && yf < 0.84 {
                                Some(if xf + yf < 0.98 {
                                    [168, 122, 72]
                                } else {
                                    [122, 82, 44]
                                })
                            } else {
                                None
                            }
                        }
                        HotbarItem::Arrow => {
                            let tip: bool = xf >= 0.62 && yf <= 0.38 && (xf - yf) >= 0.34;
                            let fletch: bool = xf <= 0.34 && yf >= 0.66 && diag < 0.16;
                            if tip {
                                Some([188, 194, 202])
                            } else if fletch {
                                Some([242, 242, 238])
                            } else if diag < 0.055
                                && xf > 0.18
                                && xf < 0.78
                                && yf > 0.22
                                && yf < 0.82
                            {
                                Some([148, 102, 58])
                            } else {
                                None
                            }
                        }
                        HotbarItem::IronIngot | HotbarItem::GoldIngot => {
                            let dx: f32 = (x as f32 - 15.5) / 11.5;
                            let dy: f32 = (y as f32 - 15.5) / 11.5;
                            let in_bar: bool =
                                (dx + dy * 0.45).abs() < 0.72 && (dy - dx * 0.25).abs() < 0.36;
                            if in_bar {
                                Some(if dy - dx * 0.25 < -0.06 {
                                    bright_col
                                } else if dy - dx * 0.25 > 0.16 {
                                    dark_col
                                } else {
                                    head_col
                                })
                            } else {
                                None
                            }
                        }
                        HotbarItem::Coal
                        | HotbarItem::Diamond
                        | HotbarItem::LapisLazuli
                        | HotbarItem::Redstone => {
                            let dx: f32 = (x as f32 - 15.5) / 11.0;
                            let dy: f32 = (y as f32 - 15.5) / 11.0;
                            let d: f32 = dx.abs() * 1.05 + dy.abs() * 0.92;
                            if d < 0.82 {
                                Some(if d < 0.40 && dy < 0.0 {
                                    bright_col
                                } else if dy > 0.22 {
                                    dark_col
                                } else {
                                    head_col
                                })
                            } else {
                                None
                            }
                        }
                        HotbarItem::GlassBottle
                        | HotbarItem::WaterBottle
                        | HotbarItem::AwkwardPotion
                        | HotbarItem::PotionHealing
                        | HotbarItem::PotionSwiftness
                        | HotbarItem::PotionStrength
                        | HotbarItem::PotionFireResistance
                        | HotbarItem::PotionNightVision
                        | HotbarItem::PotionRegeneration
                        | HotbarItem::PotionSlowFalling
                        | HotbarItem::PotionWaterBreathing
                        | HotbarItem::PotionInvisibility
                        | HotbarItem::SplashPotionHarming => {
                            let cork: bool = (13..=18).contains(&x) && (4..=7).contains(&y);
                            let neck: bool = (12..=19).contains(&x) && (7..=12).contains(&y);
                            let bx: f32 = (x as f32 - 15.5) / 8.5;
                            let by: f32 = (y as f32 - 19.5) / 8.2;
                            let bd: f32 = bx.hypot(by);
                            if cork {
                                Some([176, 126, 78])
                            } else if neck {
                                Some(if x == 13 || x == 18 {
                                    [222, 236, 248]
                                } else {
                                    [168, 196, 218]
                                })
                            } else if bd <= 1.0 {
                                if bd > 0.84 {
                                    Some([216, 232, 246])
                                } else if item == HotbarItem::GlassBottle {
                                    Some([142, 168, 192])
                                } else if y >= 15 {
                                    let glint: bool =
                                        (x == 11 || x == 12) && (16..=21).contains(&y);
                                    Some(if glint {
                                        [248, 252, 255]
                                    } else if y <= 17 {
                                        bright_col
                                    } else {
                                        head_col
                                    })
                                } else {
                                    Some([176, 202, 224])
                                }
                            } else {
                                None
                            }
                        }
                        HotbarItem::GlisteringMelon | HotbarItem::MelonSlice => {
                            let dx: f32 = (x as f32 - 15.5) / 11.5;
                            let dy: f32 = (y as f32 - 17.5) / 10.5;
                            let d: f32 = dx.hypot(dy);
                            if d < 0.96 && dy > -0.35 {
                                if d > 0.78 {
                                    Some(if item == HotbarItem::GlisteringMelon {
                                        [250, 214, 72]
                                    } else {
                                        [66, 148, 52]
                                    })
                                } else if (x + y) % 6 == 0 && d < 0.55 {
                                    Some(if item == HotbarItem::GlisteringMelon {
                                        [255, 242, 152]
                                    } else {
                                        [38, 28, 28]
                                    })
                                } else {
                                    Some(head_col)
                                }
                            } else {
                                None
                            }
                        }
                        HotbarItem::Bread => {
                            let dx: f32 = (x as f32 - 15.5) / 12.0;
                            let dy: f32 = (y as f32 - 16.5) / 7.2;
                            if dx.hypot(dy) < 0.95 {
                                let score: bool = ((x + y) % 7 == 0) && y < 18;
                                Some(if score {
                                    [148, 96, 40]
                                } else if dy < -0.15 {
                                    [234, 182, 98]
                                } else {
                                    [192, 134, 62]
                                })
                            } else {
                                None
                            }
                        }
                        _ => {
                            let dx: f32 = (x as f32 - 15.5) / 10.5;
                            let dy: f32 = (y as f32 - 15.5) / 8.5;
                            if dx.hypot(dy) < 0.95 {
                                Some(if dy < -0.15 { bright_col } else { head_col })
                            } else {
                                None
                            }
                        }
                    },
                },
            };
            if let Some(c) = rgb {
                px[idx] = c[0];
                px[idx + 1] = c[1];
                px[idx + 2] = c[2];
                px[idx + 3] = 255;
            }
        }
    }
}

/// Returns top and side RGB colors for a block's isometric hotbar icon.
///
/// # Arguments
///
/// - `BlockId` - Block kind.
///
/// # Returns
///
/// - `([u8; 3], [u8; 3])` - Top face and side face RGB colors.
fn icon_block_colors(block: BlockId) -> ([u8; 3], [u8; 3]) {
    match block {
        BlockId::Grass => ([94, 158, 66], [134, 96, 62]),
        BlockId::Dirt => ([134, 96, 62], [122, 86, 54]),
        BlockId::Stone => ([138, 142, 148], [128, 132, 138]),
        BlockId::Cobblestone => ([116, 120, 126], [104, 108, 114]),
        BlockId::Deepslate => ([74, 78, 86], [64, 68, 76]),
        BlockId::TuffBricks => ([110, 114, 106], [98, 102, 94]),
        BlockId::OakLog => ([168, 132, 84], [108, 78, 46]),
        BlockId::OakPlanks => ([186, 144, 88], [176, 134, 80]),
        BlockId::OakLeaves => ([66, 140, 52], [58, 128, 46]),
        BlockId::BirchLog => ([218, 214, 206], [198, 194, 186]),
        BlockId::BirchPlanks => ([214, 196, 148], [202, 184, 136]),
        BlockId::BirchLeaves => ([108, 162, 62], [96, 148, 54]),
        BlockId::SpruceLog => ([82, 56, 36], [64, 42, 26]),
        BlockId::SprucePlanks => ([122, 84, 52], [112, 76, 46]),
        BlockId::SpruceLeaves => ([48, 96, 66], [42, 86, 58]),
        BlockId::CherryLog => ([204, 152, 142], [72, 44, 52]),
        BlockId::CherryPlanks => ([234, 182, 194], [224, 168, 182]),
        BlockId::CherryLeaves => ([246, 162, 198], [236, 144, 184]),
        BlockId::Sand => ([226, 208, 156], [216, 198, 146]),
        BlockId::Gravel => ([136, 132, 128], [122, 118, 114]),
        BlockId::Sandstone => ([222, 202, 148], [206, 186, 132]),
        BlockId::Clay => ([158, 166, 178], [146, 154, 166]),
        BlockId::Snow => ([244, 248, 254], [234, 240, 248]),
        BlockId::Ice => ([146, 206, 248], [132, 194, 240]),
        BlockId::Water => ([58, 148, 214], [48, 132, 198]),
        BlockId::Glass => ([188, 226, 248], [166, 212, 238]),
        BlockId::Brick => ([178, 84, 68], [164, 74, 58]),
        BlockId::CopperBlock => ([206, 122, 86], [192, 110, 76]),
        BlockId::Amethyst => ([168, 104, 236], [152, 88, 220]),
        BlockId::CoalOre => ([44, 44, 50], [112, 114, 120]),
        BlockId::IronOre => ([198, 162, 128], [128, 130, 136]),
        BlockId::RedstoneOre => ([224, 52, 46], [122, 124, 130]),
        BlockId::LapisOre => ([48, 92, 206], [120, 124, 132]),
        BlockId::GoldOre => ([234, 194, 72], [148, 140, 114]),
        BlockId::DiamondOre => ([74, 234, 242], [122, 148, 154]),
        BlockId::Obsidian => ([36, 24, 54], [28, 18, 44]),
        BlockId::Torch => ([255, 206, 78], [144, 98, 54]),
        BlockId::Lantern => ([255, 212, 108], [76, 84, 96]),
        BlockId::Glowstone => ([252, 214, 118], [242, 196, 98]),
        BlockId::Lava => ([255, 116, 28], [232, 84, 18]),
        BlockId::Tnt => ([214, 186, 146], [206, 54, 46]),
        BlockId::CraftingTable => ([172, 124, 68], [146, 102, 56]),
        BlockId::Furnace => ([128, 132, 138], [96, 100, 106]),
        BlockId::LitFurnace => ([128, 132, 138], [236, 134, 42]),
        BlockId::Chest => ([174, 118, 56], [154, 102, 46]),
        BlockId::Bed => ([198, 56, 56], [148, 104, 58]),
        BlockId::TallGrass => ([84, 148, 54], [74, 136, 48]),
        BlockId::Poppy => ([218, 44, 42], [72, 136, 48]),
        BlockId::Dandelion => ([246, 214, 52], [76, 142, 50]),
        BlockId::NetherPortal => ([174, 54, 238], [136, 36, 206]),
        BlockId::HeavenPortal => ([86, 226, 248], [248, 214, 118]),
        BlockId::EndPortal => ([28, 18, 64], [18, 12, 46]),
        BlockId::Netherrack => ([122, 44, 42], [104, 34, 34]),
        BlockId::SoulSand => ([84, 64, 52], [72, 54, 44]),
        BlockId::SoulSoil => ([76, 58, 48], [64, 48, 40]),
        BlockId::Basalt => ([84, 86, 94], [64, 66, 74]),
        BlockId::Blackstone => ([46, 44, 52], [36, 34, 42]),
        BlockId::NetherBricks => ([62, 28, 34], [52, 22, 28]),
        BlockId::MagmaBlock => ([224, 94, 28], [142, 44, 24]),
        BlockId::NetherQuartzOre => ([232, 226, 216], [116, 44, 42]),
        BlockId::NetherGoldOre => ([242, 198, 66], [116, 44, 42]),
        BlockId::AncientDebris => ([114, 84, 72], [86, 62, 54]),
        BlockId::CrimsonNylium => ([164, 38, 48], [116, 40, 40]),
        BlockId::CrimsonStem => ([136, 44, 64], [108, 34, 52]),
        BlockId::NetherWartBlock => ([146, 22, 28], [122, 16, 22]),
        BlockId::WarpedNylium => ([38, 152, 142], [104, 42, 44]),
        BlockId::WarpedStem => ([42, 122, 128], [32, 98, 104]),
        BlockId::WarpedWartBlock => ([24, 146, 134], [18, 122, 112]),
        BlockId::AetherGrass => ([88, 214, 198], [136, 148, 158]),
        BlockId::AetherDirt => ([132, 144, 156], [118, 130, 142]),
        BlockId::Holystone => ([206, 212, 222], [188, 196, 208]),
        BlockId::HolystoneBricks => ([218, 224, 234], [198, 206, 218]),
        BlockId::GoldenOakLog => ([224, 178, 72], [176, 132, 54]),
        BlockId::GoldenOakLeaves => ([248, 208, 78], [228, 184, 58]),
        BlockId::GoldenOakPlanks => ([234, 192, 96], [216, 174, 82]),
        BlockId::SkyrootLog => ([198, 196, 182], [168, 166, 152]),
        BlockId::SkyrootLeaves => ([128, 224, 196], [108, 204, 176]),
        BlockId::BlueAercloud => ([154, 218, 252], [128, 198, 242]),
        BlockId::GoldAercloud => ([252, 228, 138], [238, 208, 112]),
        BlockId::AmbrosiumOre => ([248, 216, 76], [196, 204, 216]),
        BlockId::ZaniteOre => ([168, 92, 232], [194, 202, 214]),
        BlockId::GravititeOre => ([236, 122, 194], [196, 204, 216]),
        BlockId::AetherMarble => ([244, 242, 234], [228, 224, 212]),
        BlockId::Sunstone => ([255, 224, 98], [244, 178, 42]),
        BlockId::EndStone => ([224, 226, 168], [206, 208, 152]),
        BlockId::EndStoneBricks => ([232, 234, 182], [212, 214, 164]),
        BlockId::PurpurBlock => ([178, 126, 182], [156, 106, 162]),
        BlockId::ChorusPlant => ([96, 62, 108], [78, 48, 92]),
        BlockId::ChorusFlower => ([186, 146, 204], [122, 84, 138]),
        BlockId::EndRod => ([244, 238, 248], [196, 168, 216]),
        BlockId::EndPortalFrame => ([84, 142, 126], [212, 214, 164]),
        BlockId::EndPortalFrameLit => ([64, 226, 174], [212, 214, 164]),
        BlockId::EndCrystal => ([246, 118, 248], [218, 224, 242]),
        BlockId::DragonEgg => ([42, 22, 54], [28, 14, 38]),
        BlockId::Sculk => ([18, 48, 62], [14, 36, 48]),
        BlockId::MossBlock => ([92, 148, 56], [78, 128, 46]),
        BlockId::Bookshelf => ([182, 142, 86], [136, 92, 62]),
        BlockId::EnchantingTable => ([172, 42, 52], [38, 26, 56]),
        BlockId::BrewingStand => ([224, 184, 78], [116, 120, 128]),
        BlockId::Anvil => ([82, 84, 90], [62, 64, 70]),
        BlockId::SmithingTable => ([74, 80, 92], [92, 56, 44]),
        BlockId::Stonecutter => ([142, 146, 152], [118, 122, 128]),
        BlockId::BlastFurnace => ([92, 96, 104], [74, 78, 86]),
        BlockId::Smoker => ([114, 92, 68], [88, 86, 84]),
        BlockId::Beacon => ([148, 246, 248], [116, 218, 224]),
        BlockId::EnderChest => ([34, 62, 66], [24, 46, 52]),
        BlockId::ShulkerBox => ([154, 104, 168], [132, 86, 146]),
        BlockId::SoulTorch => ([86, 238, 248], [144, 98, 54]),
        BlockId::Campfire => ([252, 148, 42], [122, 84, 48]),
        BlockId::RedstoneBlock => ([218, 38, 32], [186, 28, 24]),
        BlockId::Piston => ([182, 144, 92], [128, 132, 138]),
        BlockId::Rail => ([184, 188, 196], [132, 98, 58]),
        BlockId::EmeraldOre => ([54, 226, 108], [126, 134, 136]),
        BlockId::Bedrock | BlockId::Air => ([64, 66, 70], [54, 56, 60]),
    }
}
