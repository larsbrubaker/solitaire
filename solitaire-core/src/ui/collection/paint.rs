//! Paints the game list and the table onto the shared felt.
use super::{
    list::{Hit, ListLayout},
    status_text, Board, Collection,
};
use crate::{
    cards::{Card, Rank, Suit},
    render::{paint_card_at, paint_empty_slot, CardSpriteAtlas},
    ui::{
        game_widget::banners::paint_win_banner,
        title_widget::{paint_heading, paint_menu_button},
        toast::paint_toast,
    },
};
use agg_gui::{
    color::Color,
    draw_ctx::DrawCtx,
    geometry::{Point, Rect},
};

const GOLD: Color = Color::from_rgb8(255, 215, 0);
const WHITE: Color = Color::from_rgb8(255, 255, 255);

/// Kept clear beside a line of text, both sides together.
const TEXT_MARGIN: f64 = 12.;

/// Draw `label` centred in `r`, shrunk to its width.
fn text(c: &mut dyn DrawCtx, r: Rect, label: &str, size: f64, color: Color) {
    c.set_font_size(size);
    if let Some(m) = c.measure_text(label) {
        let k = ((r.width - TEXT_MARGIN) / m.width.max(1.)).clamp(0.01, 1.);
        c.set_font_size(size * k);
        c.set_fill_color(color);
        c.fill_text(
            label,
            r.x + (r.width - m.width * k) / 2.,
            r.y + (r.height * (1. - k) / 2. + m.centered_baseline_y(r.height) * k),
        );
    }
}

/// Where a board and its status text go below the chrome strip.
///
/// Every board carries a margin of its own around the cards, so the board
/// spans the window rather than the padded playfield; the cards still stop
/// short of the edges and are as large as they can be on a phone.
pub(super) struct TablePlace {
    /// Left edge of the board.
    x: f64,
    /// Top edge of the board; table coordinates run down from here.
    y: f64,
    scale: f64,
    /// Status rows, top first. Their number depends on the window alone, so
    /// a longer message never moves the cards.
    status: Vec<Rect>,
    font_size: f64,
}

impl TablePlace {
    pub fn new(b: &Board, strip: Rect) -> Option<Self> {
        let (w, h) = (strip.width, strip.y);
        let rows = if w >= 800. {
            1
        } else if w >= 500. {
            2
        } else {
            4
        };
        let font_size = if h < 420. {
            13.
        } else if rows == 4 {
            14.
        } else {
            16.
        };
        let row_h = font_size + 4.;
        let status: Vec<_> = (0..rows)
            .map(|i| Rect::new(0., h - 2. - (i + 1) as f64 * row_h, w, row_h))
            .collect();
        let top = h - 2. - rows as f64 * row_h;
        let [bw, _] = b.size;
        let bh = table_height(b);
        let scale = (w / bw).min(top / bh);
        (scale > 0.).then(|| Self {
            x: (w - bw * scale) / 2.,
            // Hang from the status text, as the main games hang from the strip.
            y: top - ((top - bh * scale) / 2.).min(8.),
            scale,
            status,
            font_size,
        })
    }

    /// A point in the window as table coordinates.
    pub fn to_table(&self, p: Point) -> (f64, f64) {
        ((p.x - self.x) / self.scale, (self.y - p.y) / self.scale)
    }

    fn paint_status(&self, c: &mut dyn DrawCtx, b: &Board) {
        let Some(row) = self.status.first() else {
            return;
        };
        c.set_font_size(self.font_size);
        let (lines, size) = status_text::fit(
            [b.title, &b.progress, &b.message],
            self.status.len(),
            row.width - TEXT_MARGIN,
            self.font_size,
            &|line| c.measure_text(line).map_or(0., |m| m.width) / self.font_size,
        );
        for (row, line) in self.status.iter().zip(&lines) {
            text(c, *row, line, size, WHITE);
        }
    }
}

impl Collection {
    pub(super) fn draw(&mut self, c: &mut dyn DrawCtx) {
        c.set_font(self.font.clone());
        let chrome = self.chrome();
        let model = self.model.clone();
        let model = model.borrow();
        let mut won = false;
        let mut celebrate = false;
        let mut seed = 0;
        if let Some(b) = model.collection_board() {
            won = b.won;
            celebrate = model.collection.as_ref().is_some_and(|c| c.celebrate);
            seed = super::parse_id(&b.seed).unwrap_or_default() as u64;
            if let Some(place) = TablePlace::new(b, chrome.strip_rect) {
                place.paint_status(c, b);
                self.sync_atlas(50. * place.scale);
                if let Some(atlas) = &self.atlas {
                    draw_table(c, b, atlas, place.x, place.y, place.scale);
                }
            }
        } else if let Some(list) = self.list() {
            self.draw_list(c, &list);
        }
        let area = chrome.playfield_rect;
        if won {
            paint_win_banner(c, &self.font, area);
        }
        if let Some((message, started)) = &model.toast {
            let y = area.y + area.height - 80.;
            paint_toast(c, &self.font, area.x, y, area.width, message, *started);
        }
        self.celebration.paint(c, celebrate, area, seed);
    }

    fn sync_atlas(&mut self, card_w: f64) {
        let dpr = agg_gui::device_scale();
        if self
            .atlas
            .as_ref()
            .is_none_or(|a| a.card_w_logical != card_w || a.render_scale != dpr)
        {
            let mut atlas = CardSpriteAtlas::build(&self.font, card_w, card_w * 1.4, dpr);
            atlas.wide_touch = card_w < 80.;
            self.atlas = Some(atlas);
        }
    }

    fn draw_list(&self, c: &mut dyn DrawCtx, list: &ListLayout) {
        let model = self.model.borrow();
        let Some(state) = &model.collection else {
            return;
        };
        let title_size = (list.title.height * 0.72).min(52.);
        paint_heading(
            c,
            &self.font,
            "Marlin Eller\u{2019}s Solitaire",
            list.title,
            title_size,
        );
        // One size for every page, small enough for the longest name.
        let mut size = 18.0_f64;
        if let Some((cell, _)) = list.games.first() {
            c.set_font_size(size);
            let longest = state
                .games
                .iter()
                .filter_map(|(_, name)| c.measure_text(name))
                .fold(1., |w: f64, m| w.max(m.width));
            size *= ((cell.width - 16.) / longest).min(1.);
        }
        for &(rect, game) in &list.games {
            let hovered = self.hover == Some(Hit::Game(game));
            paint_menu_button(c, &self.font, rect, &state.games[game].1, size, hovered);
        }
        if let Some((previous, number, next)) = list.pager {
            let label = format!("{} / {}", list.page + 1, list.pages);
            text(c, number, &label, 18., GOLD);
            for (rect, label, hit) in [
                (previous, "Previous", Hit::Previous),
                (next, "Next", Hit::Next),
            ] {
                paint_menu_button(c, &self.font, rect, label, size, self.hover == Some(hit));
            }
        }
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
    for (a, z, angle, rank, suit) in cards_to_draw(&b.cards, s) {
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

/// Least distance on screen between the edges of two stacked cards. Closer
/// than this, a pile's outlines run together into a black slab.
const MIN_EDGE: f64 = 2.;

type BoardCard = (f64, f64, f64, i8, usize);

/// The cards worth drawing at `scale`: of a tightly stacked pile the top card
/// and a few evenly spaced edges under it. Only the picture is thinned; taps
/// and highlights still work from every card's real place.
fn cards_to_draw(cards: &[BoardCard], scale: f64) -> Vec<BoardCard> {
    let mut drawn: Vec<BoardCard> = vec![];
    for &card in cards.iter().rev() {
        let hidden = drawn.last().is_some_and(|above| {
            let step = (card.0 - above.0).abs().max((card.1 - above.1).abs());
            card.3 != 0 && above.3 != 0 && card.2 == above.2 && step * scale < MIN_EDGE
        });
        if !hidden {
            drawn.push(card);
        }
    }
    drawn.reverse();
    drawn
}

#[test]
fn tight_piles_draw_the_top_card_and_a_few_edges() {
    // Canfield's reserve: 13 cards half a unit apart.
    let pile: Vec<_> = (0..13)
        .map(|i| (40., 50. + i as f64 * 0.5, 0., -1, 0))
        .collect();
    let mut cards = vec![(40., 50., 0., 0, 0)];
    cards.extend(&pile);
    let drawn = cards_to_draw(&cards, 1.2);
    assert_eq!(drawn[0], cards[0], "the slot stays");
    assert_eq!(drawn.last(), pile.last(), "the top card stays put");
    assert_eq!(drawn.len(), 5, "the slot, the top card and three edges");
    for pair in drawn[1..].windows(2) {
        assert!((pair[1].1 - pair[0].1) * 1.2 >= MIN_EDGE);
    }
    // An ordinary fan is drawn whole.
    let fan: Vec<_> = (0..13).map(|i| (40., i as f64 * 7., 0., -1, 0)).collect();
    assert_eq!(cards_to_draw(&fan, 0.6), fan);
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
