//! Shared surfaces and text for the library, chrome and dialogs.
use agg_gui::{color::Color, draw_ctx::DrawCtx, geometry::Rect};

pub const INK: Color = Color::from_rgb8(21, 60, 52);
pub const PINE: Color = Color::from_rgb8(16, 56, 49);
pub const FELT: Color = Color::from_rgb8(14, 76, 64);
pub const CREAM: Color = Color::from_rgb8(246, 243, 233);
pub const PAPER: Color = Color::from_rgb8(255, 254, 249);
pub const GOLD: Color = Color::from_rgb8(244, 206, 128);
pub const MUTED: Color = Color::from_rgb8(76, 104, 95);
pub const CONTROL: Color = Color::from_rgb8(32, 83, 72);
pub const HOVER: Color = Color::from_rgb8(42, 107, 91);
pub fn fill(c: &mut dyn DrawCtx, r: Rect, radius: f64, color: Color) {
    c.begin_path();
    c.rounded_rect(r.x, r.y, r.width, r.height, radius);
    c.set_fill_color(color);
    c.fill();
}
pub fn label(c: &mut dyn DrawCtx, r: Rect, text: &str, size: f64, color: Color, center: bool) {
    c.set_font_size(size);
    if let Some(m) = c.measure_text(text) {
        let scale = (r.width / m.width.max(1.)).clamp(0.1, 1.);
        c.set_font_size(size * scale);
        c.set_fill_color(color);
        let x = if center {
            r.x + (r.width - m.width * scale) / 2.
        } else {
            r.x
        };
        c.fill_text(
            text,
            x,
            r.y + m.centered_baseline_y(r.height / scale) * scale,
        );
    }
}
