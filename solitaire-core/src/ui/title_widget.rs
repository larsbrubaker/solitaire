//! Title screen — collection and four buttons (Klondike, FreeCell, Spider, Mom's
//! Solitaire) + the toast for transient status messages.
//!
//! Visible only while `model.screen == Screen::Title`. Lays out the
//! title heading + buttons directly in screen coordinates; the chrome
//! layout module decides what rect we get and we center inside it.

use std::sync::Arc;

use agg_gui::color::Color;
use agg_gui::draw_ctx::DrawCtx;
use agg_gui::event::{Event, EventResult, MouseButton};
use agg_gui::geometry::{Rect, Size};
use agg_gui::text::Font;
use agg_gui::widget::Widget;

use crate::games::GameKind;

use super::app_model::{Screen, SharedModel};

const BTN_W: f64 = 320.0;
const BTN_H: f64 = 84.0;
const BTN_GAP_Y: f64 = 22.0;
const TITLE_FONT_SIZE: f64 = 72.0;
const TITLE_BUTTONS_GAP: f64 = 42.0;

const BTN_BG: Color = Color::from_rgb8(0x1f, 0x4d, 0x2e);
const BTN_BG_HOVER: Color = Color::from_rgb8(0x29, 0x68, 0x3e);
const BTN_BG_DISABLED: Color = Color::from_rgba8(0x1f, 0x4d, 0x2e, 0x80);
const BTN_BORDER: Color = Color::from_rgb8(0xff, 0xd7, 0x00);
const BTN_TEXT: Color = Color::from_rgb8(0xff, 0xff, 0xff);
const TITLE_COLOR: Color = Color::from_rgb8(0xff, 0xd7, 0x00);

pub struct TitleWidget {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    model: SharedModel,
    font: Arc<Font>,
    hover_idx: Option<usize>,
}

const KINDS: [GameKind; 4] = [
    GameKind::Klondike,
    GameKind::FreeCell,
    GameKind::Spider,
    GameKind::MomsSolitaire,
];

impl TitleWidget {
    pub fn new(model: SharedModel, font: Arc<Font>) -> Self {
        Self {
            bounds: Rect::default(),
            children: Vec::new(),
            model,
            font,
            hover_idx: None,
        }
    }

    fn playfield(&self) -> Rect {
        super::layout::compute(Size::new(self.bounds.width, self.bounds.height)).playfield_rect
    }

    fn columns(&self) -> usize {
        let area = self.playfield();
        if area.height < 400.0 && area.width >= 480.0 {
            2
        } else {
            1
        }
    }

    fn block_height(&self) -> f64 {
        let rows = (KINDS.len() + 1).div_ceil(self.columns()) as f64;
        rows * BTN_H + (rows - 1.0) * BTN_GAP_Y + TITLE_BUTTONS_GAP + TITLE_FONT_SIZE
    }

    fn fit_scale(&self) -> f64 {
        let area = self.playfield();
        let columns = self.columns() as f64;
        let width = columns * BTN_W + (columns - 1.0) * BTN_GAP_Y;
        (area.width / width)
            .min(area.height / self.block_height())
            .min(1.0)
    }

    fn block_top(&self) -> f64 {
        let area = self.playfield();
        area.y + (area.height + self.block_height() * self.fit_scale()) / 2.0
    }

    fn button_rect(&self, idx: usize) -> (f64, f64, f64, f64) {
        let cols = self.columns();
        let s = self.fit_scale();
        let width = (cols as f64 * (BTN_W + BTN_GAP_Y) - BTN_GAP_Y) * s;
        let x = (self.bounds.width - width) / 2.0 + (idx % cols) as f64 * (BTN_W + BTN_GAP_Y) * s;
        let y = self.block_top()
            - (TITLE_FONT_SIZE
                + TITLE_BUTTONS_GAP
                + BTN_H
                + (idx / cols) as f64 * (BTN_H + BTN_GAP_Y))
                * s;
        if idx == KINDS.len() {
            ((self.bounds.width - width) / 2., y, width, BTN_H * s)
        } else {
            (x, y, BTN_W * s, BTN_H * s)
        }
    }

    fn click_at(&mut self, x: f64, y: f64) -> bool {
        for i in 0..=KINDS.len() {
            let (bx, by, bw, bh) = self.button_rect(i);
            if x >= bx && x <= bx + bw && y >= by && y <= by + bh {
                let mut m = self.model.borrow_mut();
                if let Some(kind) = KINDS.get(i) {
                    m.start_game(*kind);
                } else {
                    m.screen = Screen::Collection;
                }
                return true;
            }
        }
        false
    }

    fn paint_title(&self, ctx: &mut dyn DrawCtx) {
        let s = self.fit_scale();
        ctx.set_fill_color(TITLE_COLOR);
        ctx.set_font(self.font.clone());
        let label = "Solitaire";
        let size = TITLE_FONT_SIZE * s;
        ctx.set_font_size(size);
        let width = ctx.measure_text(label).map_or(1.0, |m| m.width);
        ctx.set_font_size(size * (self.playfield().width / width).min(1.0));
        let Some(metrics) = ctx.measure_text(label) else {
            return;
        };
        let x = (self.bounds.width - metrics.width) / 2.0;
        let y = self.block_top() - size + metrics.centered_baseline_y(size);
        ctx.fill_text(label, x, y);
    }

    fn paint_button(&self, ctx: &mut dyn DrawCtx, idx: usize, label: &str, enabled: bool) {
        let (x, y, w, h) = self.button_rect(idx);
        let bg = if !enabled {
            BTN_BG_DISABLED
        } else if self.hover_idx == Some(idx) {
            BTN_BG_HOVER
        } else {
            BTN_BG
        };
        ctx.begin_path();
        ctx.rounded_rect(x, y, w, h, 12.0);
        ctx.set_fill_color(bg);
        ctx.fill();
        ctx.begin_path();
        ctx.rounded_rect(x, y, w, h, 12.0);
        ctx.set_stroke_color(BTN_BORDER);
        ctx.set_line_width(2.0);
        ctx.stroke();

        ctx.set_fill_color(BTN_TEXT);
        ctx.set_font(self.font.clone());
        ctx.set_font_size(28.0 * self.fit_scale());

        let Some(m) = ctx.measure_text(label) else {
            return;
        };
        let lx = x + (w - m.width) / 2.0;
        let ly = y + m.centered_baseline_y(h);
        ctx.fill_text(label, lx, ly);
    }

    fn paint_toast(&self, ctx: &mut dyn DrawCtx) {
        let toast = self.model.borrow().toast.clone();
        let Some((msg, started)) = toast else { return };
        super::toast::paint_toast(
            ctx,
            &self.font,
            self.bounds.x,
            self.bounds.y + 80.0,
            self.bounds.width,
            &msg,
            started,
        );
    }
}

impl Widget for TitleWidget {
    fn type_name(&self) -> &'static str {
        "TitleWidget"
    }
    fn bounds(&self) -> Rect {
        self.bounds
    }
    fn set_bounds(&mut self, bounds: Rect) {
        self.bounds = bounds;
    }
    fn children(&self) -> &[Box<dyn Widget>] {
        &self.children
    }
    fn children_mut(&mut self) -> &mut Vec<Box<dyn Widget>> {
        &mut self.children
    }
    fn layout(&mut self, available: Size) -> Size {
        available
    }

    fn is_visible(&self) -> bool {
        self.model.borrow().screen == Screen::Title
    }

    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        self.model.borrow_mut().tick_toast();
        self.paint_title(ctx);
        for (i, kind) in KINDS.iter().enumerate() {
            self.paint_button(ctx, i, kind.display_name(), true);
        }
        self.paint_button(ctx, KINDS.len(), "More Games", true);
        self.paint_toast(ctx);
    }

    fn on_event(&mut self, event: &Event) -> EventResult {
        if !self.is_visible() {
            return EventResult::Ignored;
        }
        match event {
            Event::MouseDown {
                pos,
                button: MouseButton::Left,
                ..
            } => {
                if self.click_at(pos.x, pos.y) {
                    agg_gui::animation::request_draw();
                    return EventResult::Consumed;
                }
                EventResult::Ignored
            }
            Event::MouseMove { pos } => {
                let mut new_hover = None;
                for i in 0..=KINDS.len() {
                    let (bx, by, bw, bh) = self.button_rect(i);
                    if pos.x >= bx && pos.x <= bx + bw && pos.y >= by && pos.y <= by + bh {
                        new_hover = Some(i);
                        break;
                    }
                }
                if new_hover != self.hover_idx {
                    self.hover_idx = new_hover;
                    agg_gui::animation::request_draw();
                }
                EventResult::Ignored
            }
            _ => EventResult::Ignored,
        }
    }

    // Toast is a static (non-animating) overlay that disappears 3 s
    // after `show_toast` was called.  We don't want a continuous
    // 60 fps repaint while it sits on screen — that would defeat the
    // reactive event loop the platform shells run for battery life.
    // Instead, surface the expiry as a `next_draw_deadline` so the
    // host wakes the loop exactly once when the toast should clear.
    fn next_draw_deadline(&self) -> Option<web_time::Instant> {
        self.model
            .borrow()
            .toast
            .as_ref()
            .map(|(_, started)| *started + super::app_model::TOAST_LIFETIME)
    }
}

#[cfg(test)]
#[test]
fn more_games_round_trip() {
    use agg_gui::{framebuffer::Framebuffer, GfxCtx, Modifiers};
    for (w, h) in [(844, 390), (390, 844), (1024, 768)] {
        let (mut app, model) = super::build_solitaire_app();
        let size = Size::new(w as f64, h as f64);
        let mut fb = Framebuffer::new(w, h);
        let mut title = TitleWidget::new(model.clone(), super::load_default_font());
        title.set_bounds(Rect::new(0., 0., size.width, size.height));
        let (x, y, width, height) = title.button_rect(KINDS.len());
        app.layout(size);
        app.paint(&mut GfxCtx::new(&mut fb));
        let mut tap = |x: f64, y: f64| {
            app.on_mouse_down(x, size.height - y, MouseButton::Left, Modifiers::default());
            app.on_mouse_up(x, size.height - y, MouseButton::Left, Modifiers::default());
            app.layout(size);
            app.paint(&mut GfxCtx::new(&mut fb));
        };
        tap(x + width / 2., y + height / 2.);
        assert_eq!(model.borrow().screen, Screen::Collection);
        tap(size.width * 0.12, 22.);
        assert_eq!(model.borrow().screen, Screen::Title);
    }
}
