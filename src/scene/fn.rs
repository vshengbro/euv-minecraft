use super::*;

/// Estimates pixel width of a mixed ASCII and CJK HUD string.
///
/// # Arguments
///
/// - `&str` - String to measure.
/// - `f32` - Font size in logical points.
///
/// # Returns
///
/// - `f32` - Estimated horizontal width in logical points.
pub(crate) fn estimate_scene_text_width(text: &str, font_size: f32) -> f32 {
    let mut w: f32 = 0.0;
    for ch in text.chars() {
        if ch.is_ascii() {
            w += if ch == ' ' || ch == '.' || ch == ':' || ch == '|' || ch == '·' {
                font_size * 0.36
            } else {
                font_size * 0.58
            };
        } else {
            w += font_size * 1.03;
        }
    }
    w
}

/// Draws horizontally centered text inside a bounding box.
///
/// # Arguments
///
/// - `&mut GameRenderContext<'_>` - Active frame render context.
/// - `f32` - Left edge of the bounding box.
/// - `f32` - Width of the bounding box.
/// - `f32` - Top Y baseline coordinate.
/// - `&str` - Text string to render.
/// - `f32` - Font size in logical points.
/// - `Color` - Text fill color.
pub(crate) fn draw_scene_centered_text(
    ctx: &mut GameRenderContext<'_>,
    box_x: f32,
    box_w: f32,
    top_y: f32,
    text: &str,
    font_size: f32,
    color: Color,
) {
    let tw: f32 = estimate_scene_text_width(text, font_size);
    let x: f32 = box_x + ((box_w - tw) * 0.5).max(12.0);
    ctx.draw_text(Point::new(x, top_y), text.to_string(), font_size, color);
}
