//! One spatial keyboard cursor for the library and either table. It remains
//! invisible until an arrow key is used and never consults legal moves.
use agg_gui::{
    draw_ctx::DrawCtx,
    event::Key,
    geometry::{Point, Rect},
};

#[derive(Default)]
pub(super) struct Cursor(Option<Point>);
impl Cursor {
    pub fn clear(&mut self) {
        self.0 = None;
    }
    pub fn current(&self) -> Option<Point> {
        self.0
    }
    pub fn navigate(&mut self, key: &Key, rects: impl Iterator<Item = Rect>) -> bool {
        let (x, y) = match key {
            Key::ArrowLeft => (-1., 0.),
            Key::ArrowRight => (1., 0.),
            Key::ArrowUp => (0., 1.),
            Key::ArrowDown => (0., -1.),
            Key::Escape if self.0.is_some() => {
                self.clear();
                return true;
            }
            _ => return false,
        };
        let mut best = f64::INFINITY;
        let mut next = None;
        for r in rects {
            let p = Point::new(r.x + r.width / 2., r.y + r.height / 2.);
            let score = if let Some(old) = self.0 {
                let (dx, dy) = (p.x - old.x, p.y - old.y);
                let along = x * dx + y * dy;
                if along < 1. {
                    continue;
                }
                along + 3. * (x * dy - y * dx).abs()
            } else {
                p.x - 1000. * p.y
            };
            if score < best {
                best = score;
                next = Some(p);
            }
        }
        if next.is_some() {
            self.0 = next;
        }
        true
    }
    pub fn paint(&self, c: &mut dyn DrawCtx) {
        if let Some(p) = self.0 {
            for (w, color) in [(5., super::theme::INK), (2.5, super::theme::GOLD)] {
                c.begin_path();
                c.rounded_rect(p.x - 10., p.y - 10., 20., 20., 10.);
                c.set_line_width(w);
                c.set_stroke_color(color);
                c.stroke();
            }
        }
    }
}
