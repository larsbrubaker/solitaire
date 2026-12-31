//! The table toolbar. Overflow uses the same menu as settings and deal actions.
use std::sync::Arc;

use agg_gui::color::Color;
use agg_gui::draw_ctx::DrawCtx;
use agg_gui::event::{Event, EventResult, Key, Modifiers};
use agg_gui::geometry::{Point, Rect, Size};
use agg_gui::text::Font;
use agg_gui::widget::Widget;
use agg_gui::widgets::{Button, ButtonTheme, LabelAlign};

use super::app_model::{CollectionDeal, Screen, SharedModel};
use super::collection::Command;
use super::icons::{
    FA_ARROW_UP, FA_CLONE, FA_FORWARD, FA_HOME, FA_LIGHTBULB, FA_REFRESH, FA_SHUFFLE, FA_UNDO,
};
use super::layout;

const BTN_BG: Color = crate::ui::theme::CONTROL;
const BTN_BG_HOVER: Color = crate::ui::theme::HOVER;
const BTN_BG_PRESSED: Color = crate::ui::theme::FELT;
const BTN_BORDER: Color = Color::from_rgba8(0xff, 0xff, 0xff, 0x80);
const BTN_TEXT: Color = Color::from_rgb8(0xff, 0xff, 0xff);
const TXT: Color = Color::from_rgb8(0xff, 0xff, 0xff);

/// Horizontal gap between HUD action buttons. The button HEIGHT is not
/// a constant — it comes from [`layout::hud_button_height`], which
/// floors at the 44 px touch minimum when a touch profile is active.
const STD_BTN_GAP: f64 = 12.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    Undo,
    NewDeal,
    Shuffle,
    Hint,
    Rules,
    Home,
    /// Button of the current More Games game: its place in the game's own
    /// button list, and its label. The label is part of the value so that
    /// two games with as many buttons still differ.
    Board(usize, &'static str),
}

impl Action {
    pub(super) fn label(self) -> &'static str {
        match self {
            Action::Undo => "Undo",
            Action::NewDeal => "New Deal",
            Action::Shuffle => "Shuffle",
            Action::Hint => "Hint",
            Action::Rules => "Rules",
            Action::Home => "Library",
            Action::Board(_, label) => label,
        }
    }

    fn icon(self) -> char {
        match self {
            Action::Undo => FA_UNDO,
            Action::NewDeal => FA_REFRESH,
            // Shuffle reuses the refresh glyph — Mom's variant has
            // no truly unique action so we use the same circular-
            // arrows mark.
            Action::Shuffle => FA_REFRESH,
            Action::Hint => FA_LIGHTBULB,
            Action::Rules => super::icons::FA_BOOK,
            Action::Home => FA_HOME,
            Action::Board(_, "All to foundations") => FA_ARROW_UP,
            Action::Board(_, "Play to the end") => FA_FORWARD,
            Action::Board(_, "Redeal" | "Reshuffle" | "Restack" | "Rearrange") => FA_SHUFFLE,
            Action::Board(..) => FA_CLONE,
        }
    }

    /// Only the collection's rules say in advance whether a button would do
    /// anything; the main games' buttons are always on.
    pub(super) fn enabled(self, model: &super::app_model::AppModel) -> bool {
        let Some(board) = model.collection_board() else {
            return match self {
                Action::Undo => model.session.as_ref().is_some_and(|s| s.has_moves()),
                Action::Hint => model.screen == Screen::Game,
                _ => true,
            };
        };
        match self {
            Action::Hint => !board.done,
            Action::Undo => board.undo > 0,
            Action::Board(i, _) => board.buttons.get(i).is_some_and(|&(_, enabled)| enabled),
            _ => true,
        }
    }

    fn invoke(self, model: &SharedModel) {
        self.run(&mut model.borrow_mut());
    }
    pub(super) fn run(self, m: &mut super::app_model::AppModel) {
        match self {
            Action::Undo => m.undo(),
            Action::NewDeal => {
                if let Some(kind) = m.kind {
                    m.request_new_deal(kind);
                } else {
                    m.request_collection_deal(CollectionDeal::New);
                }
            }
            Action::Shuffle => {
                m.try_moms_shuffle();
            }
            Action::Rules => {
                m.show_rules();
            }
            Action::Hint => {
                m.show_hint();
            }
            Action::Home => {
                m.request_main_menu();
            }
            Action::Board(i, _) => m.send_collection(Command::Button(i)),
        }
        agg_gui::animation::request_draw();
    }
}

/// Shared HUD button theme — matches the green palette of the
/// menu / dialogs.
fn hud_button_theme() -> ButtonTheme {
    ButtonTheme {
        background: BTN_BG,
        background_hovered: BTN_BG_HOVER,
        background_pressed: BTN_BG_PRESSED,
        label_color: BTN_TEXT,
        border_radius: 8.0,
        focus_ring_color: BTN_BORDER,
        focus_ring_width: 1.5,
    }
}

pub struct HudWidget {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    model: SharedModel,
    font: Arc<Font>,
    fa_font: Arc<Font>,
    /// Action assigned to each child button, parallel-indexed.
    /// Rebuilt by `sync_children` when the active variant changes.
    actions: Vec<Action>,
    /// Last variant we built buttons for; used to detect the need
    /// to rebuild the children vec.
    last_actions: Vec<Action>,
}

impl HudWidget {
    pub fn new(model: SharedModel, font: Arc<Font>, fa_font: Arc<Font>) -> Self {
        Self {
            bounds: Rect::default(),
            children: Vec::new(),
            model,
            font,
            fa_font,
            actions: Vec::new(),
            last_actions: Vec::new(),
        }
    }

    /// Buttons to render for the active variant. Mom's Solitaire
    /// gets `Shuffle`; Spider, Klondike and FreeCell get `Hint`;
    /// everything else gets the base four (Fullscreen / Undo / New Deal /
    /// Main Menu).
    fn actions_for(&self) -> Vec<Action> {
        let model = self.model.borrow();
        let mut actions = vec![Action::Undo, Action::Hint];
        if let Some(board) = model.collection_board() {
            actions.extend(
                board
                    .buttons
                    .iter()
                    .enumerate()
                    .map(|(i, &(label, _))| Action::Board(i, label)),
            );
        } else if model.screen == Screen::Collection {
            return vec![Action::Home];
        } else if model.kind == Some(crate::games::GameKind::MomsSolitaire) {
            actions.push(Action::Shuffle);
        }
        actions.extend([Action::Rules, Action::NewDeal]);

        actions.push(Action::Home);
        actions
    }

    // Preserve button state during pointer capture and ordinary relayout.
    fn sync_children(&mut self) {
        let want = self.actions_for();
        if want == self.last_actions {
            return;
        }
        self.last_actions = want.clone();
        self.children.clear();
        self.actions.clear();
        let font_size: f64 = 16.0;
        for action in &want {
            let model = self.model.clone();
            let enabled_model = self.model.clone();
            let a = *action;
            let btn = Button::new(action.label(), self.font.clone())
                .with_font_size(font_size)
                .with_theme(hud_button_theme())
                .with_icon(action.icon(), self.fa_font.clone())
                .with_label_align(LabelAlign::Center)
                .with_enabled_fn(move || a.enabled(&enabled_model.borrow()))
                .on_click(move || a.invoke(&model));
            self.children.push(Box::new(btn));
            self.actions.push(*action);
        }
    }

    fn chrome(&self) -> layout::ChromeLayout {
        layout::compute(Size::new(self.bounds.width, self.bounds.height))
    }

    fn layout_buttons(&mut self) {
        let chrome = self.chrome();
        let hud = chrome.hud_rect;
        let btn_h = layout::hud_button_height();
        let n = self.children.len();
        if n == 0 {
            return;
        }
        let action_count = n;
        let counter_w = if self.actions.contains(&Action::Shuffle) && hud.width >= 350. {
            128.0
        } else {
            0.0
        };
        let probe = Size::new(self.bounds.width, btn_h);
        let widths: Vec<_> = self
            .children
            .iter_mut()
            .map(|c| c.layout(probe).width)
            .collect();
        // Tighten only the gaps before sending actions to More. Keep
        // the full button sizes, including the 44-point touch targets.
        let buttons_w = widths[..action_count].iter().sum::<f64>();
        let gap = ((hud.width - counter_w - buttons_w) / (action_count + 1) as f64)
            .clamp(4.0, STD_BTN_GAP);
        let strip_w = buttons_w + gap * (action_count - 1) as f64;
        let y = hud.y + (hud.height - btn_h) / 2.0;
        let hidden = Rect::new(-9999.0, -9999.0, 0.0, 0.0);
        if strip_w + gap * 2.0 + counter_w <= hud.width {
            let mut x = hud.x + counter_w + (hud.width - counter_w - strip_w) / 2.0;
            for (child, &w) in self.children.iter_mut().zip(&widths).take(action_count) {
                child.set_bounds(Rect::new(x, y, w, btn_h));
                x += w + gap;
            }
            self.model.borrow_mut().overflow.clear();
            return;
        }
        let inline = self.inline_actions(&widths, hud.x + counter_w.min(90.), hud.right());
        let mut m = self.model.borrow_mut();
        m.overflow.clear();
        for (i, child) in self.children.iter_mut().take(action_count).enumerate() {
            if let Some(x) = inline[i] {
                child.set_bounds(Rect::new(x, y, widths[i], btn_h));
            } else {
                m.overflow.push(self.actions[i]);
                child.set_bounds(hidden);
            }
        }
    }
    fn inline_actions(&self, widths: &[f64], left: f64, more_x: f64) -> Vec<Option<f64>> {
        let rank = |action: &Action| match action {
            Action::Undo => Some(0),
            Action::Board(i, _) => Some(1 + i),
            Action::Shuffle => Some(1),
            Action::Hint => Some(20),
            Action::Home => Some(21),
            Action::Rules => Some(22),
            Action::NewDeal => Some(23),
        };
        let mut wanted: Vec<_> = (0..self.actions.len())
            .filter_map(|i| Some((rank(&self.actions[i])?, i)))
            .collect();
        wanted.sort_unstable();
        let mut room = more_x - left;
        let mut kept = vec![false; self.actions.len()];
        for (_, i) in wanted {
            let w = widths[i] + STD_BTN_GAP;
            if w <= room {
                room -= w;
                kept[i] = true;
            }
        }
        let mut x = more_x;
        let mut edges: Vec<_> = (0..kept.len())
            .rev()
            .map(|i| {
                kept[i].then(|| {
                    x -= STD_BTN_GAP + widths[i];
                    x
                })
            })
            .collect();
        edges.reverse();
        edges
    }

    /// Position + paint the Mom's-Solitaire shuffle counter.
    fn paint_moms_counter(&self, ctx: &mut dyn DrawCtx) {
        let model = self.model.borrow();
        if !matches!(model.kind, Some(crate::games::GameKind::MomsSolitaire)) {
            return;
        }
        if self.chrome().hud_rect.width < 350. {
            return;
        }
        let count = model.session.as_ref().map_or(0, |s| s.shuffle_count());
        let chrome = self.chrome();
        let hud = chrome.hud_rect;
        let label = if model.moms_waiting_king_at.is_some()
            && crate::games::wide_touch_board(chrome.playfield_rect)
        {
            "Tap a King".to_string()
        } else {
            format!("Shuffles: {count}")
        };
        ctx.set_fill_color(TXT);
        ctx.set_font(self.font.clone());
        let room = self
            .children
            .iter()
            .map(|c| c.bounds())
            .filter(|b| b.y >= hud.y)
            .map(|b| b.x - hud.x)
            .fold(hud.width, f64::min);
        ctx.set_font_size(
            16.0_f64
                .min((room - 8.0) / (label.len() as f64 * 0.6))
                .max(1.0),
        );
        let Some(m) = ctx.measure_text(&label) else {
            return;
        };
        let baseline = hud.y + m.centered_baseline_y(hud.height);
        ctx.fill_text(&label, hud.x + 4.0, baseline);
    }
}

impl Widget for HudWidget {
    fn type_name(&self) -> &'static str {
        "HudWidget"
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
        if !self.is_visible() {
            self.model.borrow_mut().overflow.clear();
            return available;
        }
        self.sync_children();
        self.layout_buttons();
        available
    }

    fn is_visible(&self) -> bool {
        let s = self.model.borrow().screen;
        matches!(s, Screen::Game | Screen::Won | Screen::Collection)
    }

    fn hit_test(&self, local_pos: Point) -> bool {
        self.chrome().hud_rect.contains(local_pos)
    }
    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        self.paint_moms_counter(ctx);
        let m = self.model.borrow();
        if let Some(kind) = m
            .kind
            .filter(|k| *k != crate::games::GameKind::MomsSolitaire)
        {
            let hud = self.chrome().hud_rect;
            let right = self
                .children
                .iter()
                .map(|b| b.bounds())
                .filter(|b| b.width > 0.)
                .map(|b| b.x)
                .fold(hud.right(), f64::min);
            if right - hud.x > 112. {
                ctx.set_font(self.font.clone());
                super::theme::label(
                    ctx,
                    Rect::new(hud.x, hud.y, right - hud.x - 10., hud.height),
                    kind.display_name(),
                    18.,
                    super::theme::GOLD,
                    false,
                );
            }
        }
    }
    fn on_event(&mut self, _event: &Event) -> EventResult {
        EventResult::Ignored
    }

    /// Game-screen hotkeys. The framework only calls this if no
    /// focused widget consumed the key first, so dialogs (Confirm,
    /// Help) and menu popups still win.
    fn on_unconsumed_key(&mut self, key: &Key, modifiers: Modifiers) -> EventResult {
        if !self.is_visible() {
            return EventResult::Ignored;
        }
        let Key::Char(c) = key else {
            return EventResult::Ignored;
        };
        let kind = self.model.borrow().kind;
        let lower = c.to_ascii_lowercase();
        match lower {
            'u' if !modifiers.ctrl && !modifiers.alt && !modifiers.meta => {
                Action::Undo.invoke(&self.model);
                EventResult::Consumed
            }
            'z' if (modifiers.ctrl || modifiers.meta) && !modifiers.shift && !modifiers.alt => {
                Action::Undo.invoke(&self.model);
                EventResult::Consumed
            }
            'h' if (kind.is_some() || self.model.borrow().collection_board().is_some())
                && !modifiers.ctrl
                && !modifiers.alt
                && !modifiers.meta =>
            {
                self.model.borrow_mut().show_hint();
                agg_gui::animation::request_draw();
                EventResult::Consumed
            }
            _ => EventResult::Ignored,
        }
    }
}
