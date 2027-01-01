//! Vector card illustrations for the title banner and game tiles.
use super::*;
use crate::cards::{CardColor, Suit};

pub struct Art {
    script: Arc<Font>,
}
impl Art {
    pub fn new() -> Self {
        Self {
            script: Arc::new(
                Font::from_slice(include_bytes!("../../../assets/Lobster.ttf")).unwrap(),
            ),
        }
    }
    // Draw the miniature cards as vector paths. The software backend only
    // provides a bounding-box fallback for transformed image quads.
    fn fan(&self, c: &mut dyn DrawCtx, x: f64, y: f64, w: f64, style: usize) {
        use Suit::*;
        let suits = match style {
            0 => [Clubs, Spades, Hearts],
            1 => [Hearts, Spades, Diamonds],
            2 => [Spades; 3],
            3 => [Diamonds, Clubs, Hearts],
            _ => [Spades, Diamonds, Hearts],
        };
        for (i, suit) in suits.into_iter().enumerate() {
            let k = i as f64 - 1.;
            let (dx, dy, angle) = match style {
                1 => (k * 0.86, 0., 0.),
                2 => (k * 0.62, -k * 0.21, -0.1),
                3 => (k * 0.69, -k.abs() * 0.13, -k * 0.23),
                _ => (k * 0.59, -k.abs() * 0.11, -k * 0.38),
            };
            c.save();
            c.translate(x + w * dx, y + w * dy);
            c.rotate(angle);

            // A soft outer shadow and a tighter contact shadow between cards.
            let card = |inset: f64, drop: f64| {
                Rect::new(
                    (-0.49 + inset) * w,
                    (-0.67 + inset - drop) * w,
                    (0.98 - 2. * inset) * w,
                    (1.34 - 2. * inset) * w,
                )
            };
            fill(
                c,
                card(-0.025, 0.048),
                0.11 * w,
                Color::from_rgba8(0, 14, 29, 45),
            );
            fill(
                c,
                card(-0.012, 0.027),
                0.10 * w,
                Color::from_rgba8(0, 14, 29, 65),
            );
            fill(c, card(0., 0.), 0.09 * w, PAPER);

            c.set_fill_color(match suit.color() {
                CardColor::Red => Color::from_rgb8(223, 51, 76),
                CardColor::Black => Color::from_rgb8(24, 42, 62),
            });
            for (u, v, s) in [(-0.32, 0.48, 0.113), (0., 0., 0.34), (0.32, -0.48, -0.113)] {
                // Avoid a sliver of the inverted pip at an overlap.
                if s < 0. && i < 2 {
                    continue;
                }
                c.save();
                c.translate(u * w, v * w);
                // The GPU backend flattens curves before applying the transform.
                // Draw at a generous resolution even for the tiny corner pips.
                let scale = s * w / 100.;
                c.scale(scale, scale);
                Self::pip(c, suit);
                c.restore();
            }
            c.restore();
        }
    }

    fn pip(c: &mut dyn DrawCtx, suit: Suit) {
        c.begin_path();
        match suit {
            Suit::Hearts => {
                c.move_to(0., -98.);
                c.cubic_to(-18., -70., -94., -19., -94., 31.);
                c.cubic_to(-94., 87., -28., 102., 0., 48.);
                c.cubic_to(28., 102., 94., 87., 94., 31.);
                c.cubic_to(94., -19., 18., -70., 0., -98.);
            }
            Suit::Diamonds => {
                c.move_to(0., 100.);
                c.line_to(80., 0.);
                c.line_to(0., -100.);
                c.line_to(-80., 0.);
            }
            Suit::Spades | Suit::Clubs => {
                c.move_to(-10., -34.);
                if suit == Suit::Spades {
                    c.cubic_to(-33., -72., -84., -56., -84., -12.);
                    c.cubic_to(-84., 25., -34., 53., 0., 100.);
                    c.cubic_to(34., 53., 84., 25., 84., -12.);
                    c.cubic_to(84., -56., 33., -72., 10., -34.);
                } else {
                    c.cubic_to(-35., -78., -91., -55., -91., -14.);
                    c.cubic_to(-91., 18., -57., 38., -27., 22.);
                    c.cubic_to(-61., 53., -39., 100., 0., 100.);
                    c.cubic_to(39., 100., 61., 53., 27., 22.);
                    c.cubic_to(57., 38., 91., 18., 91., -14.);
                    c.cubic_to(91., -55., 35., -78., 10., -34.);
                }
                // Both black suits share the same flared stem.
                c.cubic_to(12., -60., 20., -79., 39., -93.);
                c.line_to(-39., -93.);
                c.cubic_to(-20., -79., -12., -60., -10., -34.);
            }
        }
        c.close_path();
        c.fill();
    }

    fn gleam(c: &mut dyn DrawCtx, x: f64, y: f64, s: f64) {
        c.begin_path();
        c.move_to(x, y + s);
        for (u, v) in [
            (0.22, 0.22),
            (0.8, 0.),
            (0.22, -0.22),
            (0., -1.),
            (-0.22, -0.22),
            (-0.8, 0.),
            (-0.22, 0.22),
        ] {
            c.line_to(x + u * s, y + v * s);
        }
        c.close_path();
        c.set_fill_color(GOLD);
        c.fill();
    }
    pub fn header(&self, c: &mut dyn DrawCtx, a: Rect, window: Rect) {
        let field = search(a);
        let wide = wide(a);
        let height = banner_height(a);
        let r = Rect::new(
            0.,
            a.top() - height,
            window.width,
            window.height - a.top() + height,
        );
        fill(c, r, 0., PINE);
        fill(c, Rect::new(0., r.y, r.width, 3.), 0., GOLD);
        let available = if wide { field.x - a.x - 14. } else { a.width };
        let y = a.top() - height / 2. + 6.;
        let w = (height * 0.5).min(available * 0.14);
        let size = (height * 0.74).min(available * 0.145);
        let title = Rect::new(a.x + 5., y - size * 0.52, available - w * 2.9 - 8., size);
        c.set_font(self.script.clone());
        label(
            c,
            Rect::new(title.x + 2., title.y - 3., title.width, title.height),
            "Solitaire",
            size,
            Color::from_rgb8(3, 31, 26),
            false,
        );
        label(c, title, "Solitaire", size, CREAM, false);
        let x = (title.x + size * 3.95 + w * 1.65).min(a.x + available - 1.3 * w);
        self.fan(c, x, y, w, 4);
        for (u, v, s) in [
            (-1.36, 0.4, 0.19),
            (-1.12, 0.76, 0.08),
            (1.22, -0.32, 0.16),
            (1.31, 0.58, 0.09),
        ] {
            Self::gleam(c, x + u * w, y + v * w, w * s);
        }
    }
    pub fn tile(&self, c: &mut dyn DrawCtx, r: Rect, i: usize, hover: bool) {
        let (bg, edge) = match i {
            0 => (Color::from_rgb8(21, 119, 100), Color::from_rgb8(13, 85, 74)),
            1 => (Color::from_rgb8(37, 99, 162), Color::from_rgb8(24, 70, 124)),
            2 => (
                Color::from_rgb8(109, 72, 155),
                Color::from_rgb8(71, 49, 112),
            ),
            _ => (Color::from_rgb8(179, 61, 77), Color::from_rgb8(131, 40, 55)),
        };
        fill(c, Rect::new(r.x, r.y - 3., r.width, r.height), 14., edge);
        fill(c, r, 14., bg);
        // Leave room for the outer sparkles even on narrow, hovered tiles.
        let size = ((r.height - 52.) * 0.5).min((r.width - 16.) / (2. * 1.54 * 1.11));
        let x = r.x + r.width / 2.;
        let y = r.top() - (r.height - 48.) / 2.;
        let size = if hover { size * 1.11 } else { size };
        self.fan(c, x, y, size, i);
        Self::gleam(
            c,
            x - size * 1.54,
            y + size * 0.25,
            if hover { 8. } else { 5. },
        );
        Self::gleam(c, x + size * 1.54, y - size * 0.43, 4.);
    }
}
