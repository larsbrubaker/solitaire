//! Procedural face renderer for a single playing card.
//!
//! `begin_path()` is required before every shape — `rounded_rect` /
//! `rect` / `circle` ADD to the active path, and `fill` / `stroke`
//! rasterise everything accumulated so far. Skipping `begin_path` makes
//! frame time grow O(n²) with the number of cards on the board.

use std::sync::Arc;

use agg_gui::draw_ctx::DrawCtx;
use agg_gui::text::Font;

use crate::cards::{Card, CardColor};
use crate::consts::CARD_CORNER_R;

use super::{CARD_BLACK, CARD_BORDER, CARD_FACE_BG, CARD_RED};

pub fn paint_card_face(
    ctx: &mut dyn DrawCtx,
    card: &Card,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    font: &Arc<Font>,
) {
    // Background.
    ctx.begin_path();
    ctx.rounded_rect(x, y, w, h, CARD_CORNER_R);
    ctx.set_fill_color(CARD_FACE_BG);
    ctx.fill();

    // Outline.
    ctx.begin_path();
    ctx.rounded_rect(x, y, w, h, CARD_CORNER_R);
    ctx.set_stroke_color(CARD_BORDER);
    ctx.set_line_width(1.5);
    ctx.stroke();

    let color = match card.suit.color() {
        CardColor::Red => CARD_RED,
        CardColor::Black => CARD_BLACK,
    };

    let label = card.rank.label();
    let suit_glyph = card.suit.glyph().to_string();

    ctx.set_fill_color(color);
    ctx.set_font(font.clone());

    // Top-left corner pair.
    let pad = 8.0;
    ctx.set_font_size(20.0);
    ctx.fill_text(label, x + pad, y + h - 24.0);
    ctx.set_font_size(16.0);
    ctx.fill_text(&suit_glyph, x + pad, y + h - 44.0);

    // Center suit glyph (large).
    ctx.set_font_size(48.0);
    let metric_c = ctx.measure_text(&suit_glyph);
    let cw = metric_c.map(|m| m.width).unwrap_or(0.0);
    let cx = x + (w - cw) / 2.0;
    let cy = y + h / 2.0 - 16.0;
    ctx.fill_text(&suit_glyph, cx, cy);
}

/// Narrow boards need the rank and suit side by side in the exposed
/// strip of a cascade. Rasterize once at the atlas's physical resolution.
pub(super) fn compact_face(
    font: &Arc<Font>,
    suit: crate::cards::Suit,
    rank: crate::cards::Rank,
    width: u32,
    height: u32,
    art: Option<&[u8]>,
) -> Vec<u8> {
    use agg_gui::framebuffer::{unpremultiply_rgba_inplace, Framebuffer};
    use agg_gui::GfxCtx;
    let mut fb = Framebuffer::new(width, height);
    let mut ctx = GfxCtx::new(&mut fb);
    let (w, h) = (f64::from(width), f64::from(height));
    ctx.begin_path();
    ctx.rounded_rect(0., 0., w, h, w * 0.09);
    ctx.set_fill_color(if art.is_some() {
        agg_gui::color::Color::from_rgb8(255, 255, 255)
    } else {
        CARD_FACE_BG
    });
    ctx.fill();
    ctx.set_stroke_color(CARD_BORDER);
    ctx.set_line_width((w * 0.03).max(1.0));
    ctx.begin_path();
    ctx.rounded_rect(0., 0., w, h, w * 0.09);
    ctx.stroke();
    ctx.set_font(font.clone());
    ctx.set_fill_color(match suit.color() {
        CardColor::Red => CARD_RED,
        CardColor::Black => CARD_BLACK,
    });
    let pip = suit.glyph().to_string();
    if let Some(face) = art {
        // Keep both symbols visible in the exposed top strip. Crop the
        // tiny corner indices from the deck and retain its center art.
        ctx.set_font_size(w * 0.28);
        ctx.fill_text(rank.label(), w * 0.075, h - w * 0.235);
        ctx.fill_text(&pip, w * 0.755, h - w * 0.235);
        ctx.clip_rect(w * 0.14, h * 0.045, w * 0.72, h * 0.755);
        ctx.draw_image_rgba(face, width, height, 0., h * 0.01, w, h * 0.825);
    } else {
        ctx.set_font_size(w * 0.44);
        ctx.fill_text(rank.label(), w * 0.07, h - w * 0.39);
        ctx.fill_text(&pip, w * 0.65, h - w * 0.39);
        ctx.set_font_size(w * 0.94);
        ctx.fill_text(&pip, w * 0.22, h * 0.11);
    }
    drop(ctx);
    let mut pixels = fb.pixels_flipped();
    unpremultiply_rgba_inplace(&mut pixels);
    pixels
}
