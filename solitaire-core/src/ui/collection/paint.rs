use super::*;
use crate::{
    cards::{Card, Rank, Suit},
    render::{paint_card_at, paint_empty_slot},
};
use agg_gui::color::Color;
const GOLD: Color = Color::from_rgb8(255, 215, 60);
const WHITE: Color = Color::from_rgb8(250, 255, 248);
const FELT: Color = Color::from_rgb8(15, 67, 41);
const BAR: Color = Color::from_rgb8(12, 44, 29);
fn fill(c: &mut dyn DrawCtx, r: Rect, color: Color, radius: f64) {
    c.begin_path();
    c.rounded_rect(r.x, r.y, r.width, r.height, radius);
    c.set_fill_color(color);
    c.fill();
}
fn text(c: &mut dyn DrawCtx, r: Rect, label: &str, size: f64, color: Color) {
    c.set_font_size(size);
    if let Some(m) = c.measure_text(label) {
        let k = ((r.width - 12.) / m.width.max(1.)).clamp(0.01, 1.);
        c.set_font_size(size * k);
        c.set_fill_color(color);
        c.fill_text(
            label,
            r.x + (r.width - m.width * k) / 2.,
            r.y + (r.height * (1. - k) / 2. + m.centered_baseline_y(r.height) * k),
        );
    }
}
struct Panel<'a> {
    c: &'a mut dyn DrawCtx,
    buttons: &'a mut Vec<(Rect, Action)>,
    w: f64,
    h: f64,
}
impl Panel<'_> {
    fn button(&mut self, r: Rect, label: &str, a: Action) {
        let disabled = matches!(a, Action::Ignore);
        fill(
            self.c,
            Rect::new(r.x + 2., r.y + 2., r.width - 4., r.height - 4.),
            if disabled {
                BAR
            } else {
                Color::from_rgb8(36, 96, 61)
            },
            7.,
        );
        text(
            self.c,
            r,
            label,
            if r.height > 45. { 19. } else { 15. },
            if disabled {
                Color::from_rgb8(137, 164, 143)
            } else {
                WHITE
            },
        );
        self.buttons.push((r, a));
    }
    fn catalog(&mut self, state: &mut CollectionState) {
        let (w, h) = (self.w, self.h);
        let cols = ((w / 172.).floor() as usize).clamp(2, 5);
        let rows = (((h - 106.) / 48.).floor() as usize).clamp(1, 9);
        let n = rows * cols;
        let pages = state.games.len().div_ceil(n);
        state.page = state.page.min(pages - 1);
        let width = (w - 12.).min(cols as f64 * 245.) / cols as f64;
        let height = ((h - 106.) / rows as f64).min(70.);
        text(
            self.c,
            Rect::new(6., h - 56., w - 12., 56.),
            "Marlin Eller's Solitaire",
            29.,
            GOLD,
        );
        for (i, (_, title)) in state.games.iter().enumerate().skip(state.page * n).take(n) {
            let x = (w - width * cols as f64) / 2. + (i % cols) as f64 * width;
            let y = h - 56. - ((i % n / cols) + 1) as f64 * height;
            self.button(Rect::new(x, y, width, height), title, Action::Open(i));
        }
        self.button(Rect::new(4., 3., w * 0.24, 42.), "Home", Action::Home);
        if pages > 1 {
            self.button(
                Rect::new(w * 0.26, 3., w * 0.24, 42.),
                "Previous",
                Action::Page((state.page + pages - 1) % pages),
            );
            text(
                self.c,
                Rect::new(w * 0.5, 3., w * 0.24, 42.),
                &format!("{} / {pages}", state.page + 1),
                17.,
                GOLD,
            );
            self.button(
                Rect::new(w * 0.75, 3., w * 0.24, 42.),
                "Next",
                Action::Page((state.page + 1) % pages),
            );
        }
    }
    fn keypad(&mut self, code: &str) {
        let (w, h) = (self.w, self.h);
        self.button(Rect::new(4., h - 46., 78., 44.), "Back", Action::Back);
        text(
            self.c,
            Rect::new(84., h - 46., w - 168., 44.),
            &format!("Deal  {code}"),
            23.,
            GOLD,
        );
        self.button(
            Rect::new(w - 82., h - 46., 78., 44.),
            "Delete",
            Action::Code(code.chars().take(code.len().saturating_sub(1)).collect()),
        );
        let chars = if code.is_empty() {
            "0123456789"
        } else {
            "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"
        };
        let cols = if w >= 590. { 13 } else { 7 };
        let rows = chars.len().div_ceil(cols);
        let dx = (w / cols as f64).min(62.);
        let dy = ((h - 104.) / rows as f64).min(55.);
        for (i, ch) in chars.chars().enumerate() {
            let r = Rect::new(
                (w - cols as f64 * dx) / 2. + (i % cols) as f64 * dx,
                h - 50. - (i / cols + 1) as f64 * dy,
                dx,
                dy,
            );
            self.button(
                r,
                &ch.to_string(),
                if code.len() < 7 {
                    Action::Code(format!("{code}{ch}"))
                } else {
                    Action::Ignore
                },
            );
        }
        self.button(
            Rect::new((w - 210.) / 2., 4., 210., 44.),
            "Play deal",
            if code.is_empty() {
                Action::Ignore
            } else {
                Action::Confirm(Command::Code(code.into()))
            },
        );
    }
    fn rules(&mut self, b: &Board) {
        let (w, h) = (self.w, self.h);
        self.button(Rect::new(4., h - 44., 76., 42.), "Back", Action::Back);
        text(
            self.c,
            Rect::new(84., h - 44., w - 202., 42.),
            &b.title,
            22.,
            GOLD,
        );
        self.button(
            Rect::new(w - 116., h - 44., 112., 42.),
            &format!("Deal {}", b.seed),
            Action::Code(String::new()),
        );
        let width = w.min(820.) - 20.;
        let x = (w - width) / 2.;
        let mut footer = 8.;
        if !b.options.is_empty() {
            let step = width / b.options.len() as f64;
            for (i, label) in b.options.iter().enumerate() {
                self.button(
                    Rect::new(x + i as f64 * step, footer, step, 42.),
                    &format!("{label}  ›"),
                    Action::Confirm(Command::Variant),
                );
            }
            footer += 44.;
        }
        text(
            self.c,
            Rect::new(x, footer, width, 28.),
            &b.counts,
            16.,
            GOLD,
        );
        footer += 30.;
        let mut size = 19.;
        loop {
            self.c.set_font_size(size);
            let mut lines = vec![String::new()];
            for word in b.rules.split_whitespace() {
                let last = lines.last_mut().unwrap();
                let next = format!("{last} {word}");
                if self.c.measure_text(&next).is_some_and(|m| m.width > width) {
                    lines.push(word.to_string());
                } else {
                    *last = next;
                }
            }
            let lh = size * 1.3;
            if lines.len() as f64 * lh <= h - 48. - footer || size <= 8. {
                self.c.set_fill_color(WHITE);
                for (i, line) in lines.iter().enumerate() {
                    self.c
                        .fill_text(line.trim(), x, h - 48. - (i + 1) as f64 * lh);
                }
                break;
            }
            size -= 1.;
        }
    }
    fn toolbar(&mut self, b: &Board) -> (f64, f64) {
        let (w, h) = (self.w, self.h);
        let bar = if h < 460. { 36. } else { 44. };
        let mut actions = vec![
            ("Games", Action::List),
            (
                "Undo",
                if b.undo > 0 {
                    Action::Send(Command::Undo)
                } else {
                    Action::Ignore
                },
            ),
            ("Restart", Action::Confirm(Command::Deal(None))),
            ("New", Action::Confirm(Command::Deal(Some(seed())))),
            ("Rules", Action::Rules),
        ];
        let stacked = w < 620. && !b.buttons.is_empty();
        let lower = if stacked { bar } else { 0. };
        let count = actions.len();
        for (i, (label, enabled)) in b.buttons.iter().enumerate() {
            actions.push((
                label.as_str(),
                if *enabled {
                    Action::Send(Command::Button(i))
                } else {
                    Action::Ignore
                },
            ));
        }
        let total = actions.len();
        fill(
            self.c,
            Rect::new(0., h - bar - lower, w, bar + lower),
            BAR,
            0.,
        );
        for (i, (label, a)) in actions.into_iter().enumerate() {
            let (idx, n, y) = if !stacked {
                (i, total, h - bar)
            } else if i < count {
                (i, count, h - bar)
            } else {
                (i - count, total - count, h - bar - lower)
            };
            let step = w / n as f64;
            self.button(Rect::new(idx as f64 * step, y, step, bar), label, a);
        }
        let status = if b.message.is_empty() {
            &b.counts
        } else {
            &b.message
        };
        let status = format!("{}   {}", b.title, status);
        let mut lines = vec![String::new()];
        let size = if h < 460. { 13. } else { 16. };
        self.c.set_font_size(size);
        for word in status.split_whitespace() {
            let last = lines.last_mut().unwrap();
            let next = format!("{last} {word}");
            if self
                .c
                .measure_text(&next)
                .is_some_and(|m| m.width > w - 18.)
            {
                lines.push(word.to_string());
            } else {
                *last = next;
            }
        }
        let line_h = size + 3.;
        let footer = lines.len().max(2) as f64 * line_h + 6.;
        fill(self.c, Rect::new(0., 0., w, footer), BAR, 0.);
        for (i, line) in lines.iter().rev().enumerate() {
            text(
                self.c,
                Rect::new(
                    4.,
                    (footer - lines.len() as f64 * line_h) / 2. + i as f64 * line_h,
                    w - 8.,
                    line_h,
                ),
                line.trim(),
                size,
                GOLD,
            );
        }
        (footer, h - bar - lower)
    }
}
impl Collection {
    pub(super) fn draw(&mut self, c: &mut dyn DrawCtx) {
        self.buttons.clear();
        self.transform = None;
        c.set_font(self.font.clone());
        fill(c, self.bounds, FELT, 0.);
        let (w, h) = (self.bounds.width, self.bounds.height);
        let mut panel = Panel {
            c,
            buttons: &mut self.buttons,
            w,
            h,
        };
        let Some(state) = self.state.as_mut() else {
            text(
                panel.c,
                Rect::new(8., h / 2., w - 16., 40.),
                self.error.as_deref().unwrap_or_default(),
                18.,
                WHITE,
            );
            panel.button(Rect::new(8., 8., 100., 44.), "Home", Action::Home);
            return;
        };
        let Some(b) = &state.board else {
            return panel.catalog(state);
        };
        if let Some(msg) = &state.confirm {
            text(
                panel.c,
                Rect::new(8., h / 2., w - 16., 52.),
                "Replace the current deal?",
                24.,
                WHITE,
            );
            panel.button(
                Rect::new(w / 2. - 150., h / 2. - 50., 150., 46.),
                "Cancel",
                Action::Back,
            );
            panel.button(
                Rect::new(w / 2., h / 2. - 50., 150., 46.),
                "Deal",
                Action::Send(msg.clone()),
            );
            return;
        }
        if let Some(code) = &state.code {
            return panel.keypad(code);
        }
        if state.rules {
            return panel.rules(b);
        }
        let (bottom, top) = panel.toolbar(b);
        let bw = b.size[0];
        let bh = table_height(b);
        let scale = (w / bw).min((top - bottom) / bh);
        if scale <= 0. {
            return;
        }
        let x = (w - bw * scale) / 2.;
        let y = (top + bottom + bh * scale) / 2.;
        self.transform = Some((x, y, scale));
        let dpr = agg_gui::device_scale();
        let cw = 50. * scale;
        if self
            .atlas
            .as_ref()
            .is_none_or(|a| a.card_w_logical != cw || a.render_scale != dpr)
        {
            let mut atlas = CardSpriteAtlas::build(&self.font, cw, 70. * scale, dpr);
            atlas.wide_touch = cw < 80.;
            self.atlas = Some(atlas);
        }
        draw_table(c, b, self.atlas.as_ref().unwrap(), x, y, scale);
    }
}
fn draw_table(c: &mut dyn DrawCtx, b: &Board, atlas: &CardSpriteAtlas, x: f64, y: f64, s: f64) {
    for (a, z, label, left) in &b.labels {
        let width = if *left {
            130.
        } else {
            (a.min(b.size[0] - a) * 2.).min(280.)
        };
        text(
            c,
            Rect::new(
                x + (a - if *left { 0. } else { width / 2. }) * s,
                y - (z + 3.) * s,
                width * s,
                15. * s,
            ),
            label,
            11. * s,
            WHITE,
        );
    }
    for &(a, z, angle, rank, suit) in &b.cards {
        let (cx, cy) = (x + a * s, y - z * s);
        let (w, h) = (50. * s, 70. * s);
        if rank == 0 {
            let (w, h) = if angle != 0. { (h, w) } else { (w, h) };
            paint_empty_slot(c, cx - w / 2., cy - h / 2., w, h);
            continue;
        }
        let mut card = Card::new(Suit::ALL[suit], Rank::ALL[(rank.max(1) - 1) as usize]);
        card.face_up = rank > 0;
        if angle == 0. {
            paint_card_at(c, &card, cx - w / 2., cy - h / 2., w, h, atlas);
        } else {
            let (sin, cos) = (-angle.to_radians()).sin_cos();
            let pts = [(-w, -h), (w, -h), (w, h), (-w, h)].map(|(dx, dy)| {
                (
                    cx + (dx * cos - dy * sin) / 2.,
                    cy + (dx * sin + dy * cos) / 2.,
                )
            });
            let sprite = if card.face_up {
                atlas.face(card.suit, card.rank)
            } else {
                atlas.back()
            };
            c.draw_image_rgba_corners(&sprite, atlas.px_w, atlas.px_h, pts);
        }
    }
    for (a, z, u, v, angle, class) in &b.rings {
        let (w, h) = if *angle == 0. { (54., 74.) } else { (74., 54.) };
        c.begin_path();
        c.rounded_rect(
            x + (a.min(*u) - w / 2.) * s,
            y - (z.max(*v) + h / 2.) * s,
            ((a - u).abs() + w) * s,
            ((z - v).abs() + h) * s,
            5. * s,
        );
        c.set_line_width((2. * s).max(1.5));
        c.set_stroke_color(if class == "m-placed" {
            Color::from_rgb8(164, 194, 173)
        } else if class == "m-option" {
            Color::from_rgb8(80, 230, 255)
        } else {
            GOLD
        });
        c.stroke();
    }
}

// The Workbench view boxes reserve room for very long runs. Keep every
// exposed slot, card, highlight and label in bounds, growing in steps so
// single-card moves usually leave the table and tap targets stationary.
fn table_height(b: &Board) -> f64 {
    let cards = b.cards.iter().map(|&(_, y, angle, ..)| {
        let (sin, cos) = angle.to_radians().sin_cos();
        y + 25. * sin.abs() + 35. * cos.abs()
    });
    let labels = b.labels.iter().map(|(_, y, ..)| y + 5.);
    let bottom = cards.chain(labels).fold(0.0, f64::max);
    let needed = ((bottom + 10.) / 48.).ceil() * 48.;
    needed.max(288.).min(b.size[1])
}

#[test]
fn reserve_room_for_growing_piles() {
    let mut b = Board {
        size: [560., 780.],
        cards: vec![(40., 310., 0., 1, 0)],
        ..Board::default()
    };
    assert_eq!(table_height(&b), 384.);
    b.cards.push((40., 334., 0., 2, 1));
    assert_eq!(table_height(&b), 384.);
    b.labels.push((50., 460., "Stock".into(), false));
    assert_eq!(table_height(&b), 480.);
    b.cards.push((40., 735., 0., 3, 1));
    assert_eq!(table_height(&b), 780.);
}
