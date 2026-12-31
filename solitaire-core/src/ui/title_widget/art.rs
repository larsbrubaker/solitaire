//! Original table-top arrangements, drawn with the playing deck used in the game.
use super::*;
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
        let suits = match style {
            0 => [3, 0, 1],
            1 => [1, 0, 2],
            2 => [0, 0, 0],
            3 => [2, 3, 1],
            _ => [0, 2, 1],
        };
        for (i, suit) in suits.into_iter().enumerate() {
            let k = i as f64 - 1.;
            let (dx, dy, angle) = match style {
                1 => (k * 0.77, 0., 0.),
                2 => (k * 0.55, -k * 0.21, -0.1),
                3 => (k * 0.64, -k.abs() * 0.13, -k * 0.23),
                _ => (k * 0.55, -k.abs() * 0.11, -k * 0.38),
            };
            let (sin, cos) = angle.sin_cos();
            let transform = |u: f64, v: f64| {
                (
                    x + w * (dx + u * cos - v * sin),
                    y + w * (dy + u * sin + v * cos),
                )
            };
            let mut polygon = |points: &[(f64, f64)], color: Color| {
                c.begin_path();
                for (i, &(u, v)) in points.iter().enumerate() {
                    let (px, py) = transform(u, v);
                    if i == 0 {
                        c.move_to(px, py)
                    } else {
                        c.line_to(px, py)
                    }
                }
                c.close_path();
                c.set_fill_color(color);
                c.fill();
            };
            let mut outline = Vec::new();
            for j in 0..4 {
                for n in 0..=4 {
                    let a = (j as f64 + n as f64 / 4.) * std::f64::consts::FRAC_PI_2;
                    outline.push((
                        if j == 0 || j == 3 { 0.41 } else { -0.41 } + 0.08 * a.cos(),
                        if j < 2 { 0.59 } else { -0.59 } + 0.08 * a.sin(),
                    ));
                }
            }
            let shade: Vec<_> = outline
                .iter()
                .map(|&(u, v)| (u * 1.055, v * 1.04 - 0.045))
                .collect();
            polygon(&shade, Color::from_rgba8(0, 14, 29, 105));
            polygon(&outline, PAPER);
            let color = if suit == 1 || suit == 2 {
                Color::from_rgb8(223, 51, 76)
            } else {
                Color::from_rgb8(24, 42, 62)
            };
            let pip: &[(f64, f64)] = match suit {
                0 => &[
                    (0., 1.),
                    (0.7, 0.25),
                    (0.8, -0.1),
                    (0.7, -0.4),
                    (0.42, -0.55),
                    (0.12, -0.39),
                    (0.36, -0.9),
                    (-0.36, -0.9),
                    (-0.12, -0.39),
                    (-0.42, -0.55),
                    (-0.7, -0.4),
                    (-0.8, -0.1),
                    (-0.7, 0.25),
                ],
                1 => &[
                    (0., 0.47),
                    (0.26, 0.74),
                    (0.57, 0.78),
                    (0.83, 0.62),
                    (0.94, 0.3),
                    (0.82, -0.07),
                    (0., -0.98),
                    (-0.82, -0.07),
                    (-0.94, 0.3),
                    (-0.83, 0.62),
                    (-0.57, 0.78),
                    (-0.26, 0.74),
                ],
                2 => &[(0., 1.), (0.8, 0.), (0., -1.), (-0.8, 0.)],
                _ => &[
                    (0., 1.),
                    (0.35, 0.83),
                    (0.42, 0.5),
                    (0.24, 0.22),
                    (0.64, 0.25),
                    (0.91, -0.1),
                    (0.76, -0.47),
                    (0.47, -0.57),
                    (0.13, -0.35),
                    (0.36, -0.93),
                    (-0.36, -0.93),
                    (-0.13, -0.35),
                    (-0.47, -0.57),
                    (-0.76, -0.47),
                    (-0.91, -0.1),
                    (-0.64, 0.25),
                    (-0.24, 0.22),
                    (-0.42, 0.5),
                    (-0.35, 0.83),
                ],
            };
            for (u, v, s) in [(-0.32, 0.48, 0.113), (0., 0., 0.34), (0.32, -0.48, -0.113)] {
                let points: Vec<_> = pip.iter().map(|&(a, b)| (u + s * a, v + s * b)).collect();
                polygon(&points, color);
            }
        }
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
        let size = (r.height - 52.) * 0.5;
        let x = r.x + r.width / 2.;
        let y = r.top() - (r.height - 48.) / 2.;
        self.fan(c, x, y, if hover { size * 1.11 } else { size }, i);
        Self::gleam(
            c,
            x - size * 1.44,
            y + size * 0.25,
            if hover { 8. } else { 5. },
        );
        Self::gleam(c, x + size * 1.32, y - size * 0.43, 4.);
    }
}
