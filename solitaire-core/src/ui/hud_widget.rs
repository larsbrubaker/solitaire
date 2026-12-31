//! HUD widget — action buttons (Undo / New Deal / Hint / Shuffle /
//! Main Menu / Full Screen) plus the Mom's-Solitaire shuffle
//! counter. Visible whenever a game is active, and on the More Games
//! screen, whose games add buttons of their own.
//!
//! Each action is an `agg_gui::widgets::Button` with a Font Awesome
//! glyph painted to the left of its label. The buttons live in
//! `self.children` and the framework's hit-test + paint walk does
//! the heavy lifting — the HUD itself just decides which subset
//! to show for the active variant and positions them as a
//! strip across the top. Narrow windows put overflow actions in a
//! dropdown, keeping Undo visible whenever there is space.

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
    FA_ARROW_UP, FA_BARS, FA_CLONE, FA_EXPAND, FA_FORWARD, FA_GRID, FA_HOME, FA_LIGHTBULB,
    FA_REFRESH, FA_SHUFFLE, FA_UNDO,
};
use super::layout;

const BTN_BG: Color = Color::from_rgb8(0x1f, 0x4d, 0x2e);
const BTN_BG_HOVER: Color = Color::from_rgb8(0x29, 0x68, 0x3e);
const BTN_BG_PRESSED: Color = Color::from_rgb8(0x18, 0x3d, 0x24);
const BTN_BORDER: Color = Color::from_rgba8(0xff, 0xff, 0xff, 0x80);
const BTN_TEXT: Color = Color::from_rgb8(0xff, 0xff, 0xff);
const TXT: Color = Color::from_rgb8(0xff, 0xff, 0xff);

/// Horizontal gap between HUD action buttons. The button HEIGHT is not
/// a constant — it comes from [`layout::hud_button_height`], which
/// floors at the 44 px touch minimum when a touch profile is active.
const STD_BTN_GAP: f64 = 12.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Fullscreen,
    Undo,
    NewDeal,
    Shuffle,
    Hint,
    Home,
    /// Button of the current More Games game: its place in the game's own
    /// button list, and its label. The label is part of the value so that
    /// two games with as many buttons still differ.
    Board(usize, &'static str),
    /// Back to the More Games list.
    MoreGames,
    /// Pseudo-action used in compact mode — clicking the
    /// hamburger toggles `model.hud_hamburger_open`. Doesn't
    /// appear in `actions_for()`; only `sync_children` may
    /// append it.
    Hamburger,
}

impl Action {
    fn label(self) -> &'static str {
        match self {
            Action::Fullscreen => "Full Screen",
            Action::Undo => "Undo",
            Action::NewDeal => "New Deal",
            Action::Shuffle => "Shuffle",
            Action::Hint => "Hint",
            Action::Home => "Main Menu",
            Action::Board(_, label) => label,
            Action::MoreGames => "More Games",
            Action::Hamburger => "More",
        }
    }

    fn icon(self) -> char {
        match self {
            Action::Fullscreen => FA_EXPAND,
            Action::Undo => FA_UNDO,
            Action::NewDeal => FA_REFRESH,
            // Shuffle reuses the refresh glyph — Mom's variant has
            // no truly unique action so we use the same circular-
            // arrows mark.
            Action::Shuffle => FA_REFRESH,
            Action::Hint => FA_LIGHTBULB,
            Action::Home => FA_HOME,
            Action::Board(_, "All to foundations") => FA_ARROW_UP,
            Action::Board(_, "Play to the end") => FA_FORWARD,
            Action::Board(_, "Redeal" | "Reshuffle" | "Restack" | "Rearrange") => FA_SHUFFLE,
            Action::Board(..) => FA_CLONE,
            Action::MoreGames => FA_GRID,
            Action::Hamburger => FA_BARS,
        }
    }

    /// Only the collection's rules say in advance whether a button would do
    /// anything; the main games' buttons are always on.
    fn enabled(self, model: &SharedModel) -> bool {
        let model = model.borrow();
        let Some(board) = model.collection_board() else {
            return true;
        };
        match self {
            Action::Undo => board.undo > 0,
            Action::Board(i, _) => board.buttons.get(i).is_some_and(|&(_, enabled)| enabled),
            _ => true,
        }
    }

    fn invoke(self, model: &SharedModel) {
        let mut m = model.borrow_mut();
        match self {
            Action::Fullscreen => {
                m.hud_hamburger_open = false;
                drop(m);
                crate::platform::request_toggle_fullscreen();
                return;
            }
            Action::Undo => m.undo(),
            Action::NewDeal => {
                if let Some(kind) = m.kind {
                    m.request_new_deal(kind);
                } else {
                    m.request_collection_deal(CollectionDeal::New);
                }
                m.hud_hamburger_open = false;
            }
            Action::Shuffle => {
                m.try_moms_shuffle();
                m.hud_hamburger_open = false;
            }
            Action::Hint => {
                m.show_hint();
                m.hud_hamburger_open = false;
            }
            Action::Home => {
                m.request_main_menu();
                m.hud_hamburger_open = false;
            }
            Action::Board(i, _) => m.send_collection(Command::Button(i)),
            Action::MoreGames => m.open_collection(),
            Action::Hamburger => {
                m.hud_hamburger_open = !m.hud_hamburger_open;
            }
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
        if model.screen == Screen::Collection {
            let mut actions = vec![Action::Fullscreen];
            if let Some(board) = model.collection_board() {
                actions.extend([Action::Undo, Action::NewDeal]);
                let own = board.buttons.iter().enumerate();
                actions.extend(own.map(|(i, &(label, _))| Action::Board(i, label)));
                actions.push(Action::MoreGames);
            }
            actions.push(Action::Home);
            return actions;
        }
        match model.kind {
            Some(crate::games::GameKind::MomsSolitaire) => vec![
                Action::Fullscreen,
                Action::Undo,
                Action::NewDeal,
                Action::Shuffle,
                Action::Home,
            ],
            Some(
                crate::games::GameKind::Spider
                | crate::games::GameKind::Klondike
                | crate::games::GameKind::FreeCell,
            ) => vec![
                Action::Fullscreen,
                Action::Undo,
                Action::NewDeal,
                Action::Hint,
                Action::Home,
            ],
            _ => vec![
                Action::Fullscreen,
                Action::Undo,
                Action::NewDeal,
                Action::Home,
            ],
        }
    }

    /// Rebuild `self.children` if `actions_for()` changed since
    /// the last call. Each button captures `self.model` + its
    /// `Action` in its `on_click` closure. The hamburger button
    /// (Action::Hamburger) is always appended at the end — it's
    /// only visible in compact mode, but we keep it built so we
    /// don't have to rebuild the entire vec when the viewport
    /// resizes between wide and narrow.
    fn sync_children(&mut self) {
        // Cache key is the per-variant action list WITHOUT the
        // hamburger; the hamburger is always appended, so we'd
        // otherwise rebuild every layout because `actions_for()`
        // never includes it. (Rebuilding every frame tears down
        // every Button's internal pressed/hovered state, so click
        // capture between MouseDown and MouseUp gets lost.)
        let want = self.actions_for();
        if want == self.last_actions {
            return;
        }
        self.last_actions = want.clone();
        self.children.clear();
        self.actions.clear();
        let font_size: f64 = 16.0;
        let mut all = want;
        all.push(Action::Hamburger);
        for action in &all {
            let model = self.model.clone();
            let enabled_model = self.model.clone();
            let a = *action;
            let btn = Button::new(action.label(), self.font.clone())
                .with_font_size(font_size)
                .with_theme(hud_button_theme())
                .with_icon(action.icon(), self.fa_font.clone())
                .with_label_align(LabelAlign::Center)
                .with_enabled_fn(move || a.enabled(&enabled_model))
                .on_click(move || a.invoke(&model));
            self.children.push(Box::new(btn));
            self.actions.push(*action);
        }
    }

    /// Index of the hamburger child (always last after
    /// `sync_children`).
    fn hamburger_idx(&self) -> usize {
        self.children.len().saturating_sub(1)
    }

    fn hamburger_open(&self) -> bool {
        self.model.borrow().hud_hamburger_open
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
        let ham = self.hamburger_idx();
        let popup_open = self.hamburger_open();
        let action_count = n.saturating_sub(1);
        let counter_w = if self.actions.contains(&Action::Shuffle) {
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
            self.model.borrow_mut().hud_hamburger_open = false;
            let mut x = hud.x + counter_w + (hud.width - counter_w - strip_w) / 2.0;
            for (child, &w) in self.children.iter_mut().zip(&widths).take(action_count) {
                child.set_bounds(Rect::new(x, y, w, btn_h));
                x += w + gap;
            }
            self.children[ham].set_bounds(hidden);
            return;
        }

        let right = self.bounds.width - STD_BTN_GAP;
        let ham_x = right - widths[ham];
        self.children[ham].set_bounds(Rect::new(ham_x, y, widths[ham], btn_h));
        let col_w = widths.iter().copied().fold(0.0, f64::max);
        let mut top = hud.y;
        // The strip sits at the top in Y-up coordinates. Grow down and
        // align right so the longest label also stays on the screen.
        let inline = self.inline_beside_more(&widths, hud.x + counter_w.min(110.0), ham_x);
        for (i, child) in self.children.iter_mut().take(action_count).enumerate() {
            if let Some(x) = inline[i] {
                child.set_bounds(Rect::new(x, y, widths[i], btn_h));
            } else if popup_open {
                top -= btn_h + 6.0;
                child.set_bounds(Rect::new(right - col_w, top, col_w, btn_h));
            } else {
                child.set_bounds(hidden);
            }
        }
    }

    /// Left edge of each action that stays in the strip beside More, which
    /// starts at `more_x`: Undo, then on the More Games screen the game's
    /// own buttons (dealing is part of every turn) and New Deal, while they
    /// fit right of `left`.
    fn inline_beside_more(&self, widths: &[f64], left: f64, more_x: f64) -> Vec<Option<f64>> {
        let rank = |action: &Action| match action {
            Action::Undo => Some(0),
            Action::Board(i, _) => Some(1 + i),
            Action::NewDeal if self.model.borrow().screen == Screen::Collection => Some(usize::MAX),
            _ => None,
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
        self.sync_children();
        self.layout_buttons();
        available
    }

    fn is_visible(&self) -> bool {
        let s = self.model.borrow().screen;
        matches!(s, Screen::Game | Screen::Won | Screen::Collection)
    }

    /// Only claim pointer events that fall inside the HUD rect (or
    /// the open hamburger popup) for the current chrome mode.
    /// Without this override the widget's full-bounds default
    /// would swallow every click on the playfield and `GameWidget`
    /// (added earlier in the OverlayStack) would never receive a
    /// drag start.
    fn hit_test(&self, local_pos: Point) -> bool {
        let hud = self.chrome().hud_rect;
        let in_strip = local_pos.x >= hud.x
            && local_pos.x <= hud.x + hud.width
            && local_pos.y >= hud.y
            && local_pos.y <= hud.y + hud.height;
        // Intercept taps behind the dropdown so dismissal cannot play a card.
        in_strip || self.hamburger_open()
    }

    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        // The continuous chrome-strip background is painted once by the
        // felt layer (`AppRootWidget`) so the menu area and this HUD
        // area read as ONE bar. Here we only paint HUD-local content
        // (the Mom's shuffle counter); the Button children paint
        // themselves through the framework's child walk afterwards.
        if self.hamburger_open() {
            ctx.begin_path();
            ctx.rect(0.0, 0.0, self.bounds.width, self.chrome().hud_rect.y);
            ctx.set_fill_color(Color::from_rgba8(0, 0, 0, 90));
            ctx.fill();
        }
        self.paint_moms_counter(ctx);
    }

    fn on_event(&mut self, event: &Event) -> EventResult {
        if self.hamburger_open() && matches!(event, Event::MouseDown { .. }) {
            self.model.borrow_mut().hud_hamburger_open = false;
            agg_gui::animation::request_draw();
            return EventResult::Consumed;
        }
        EventResult::Ignored
    }

    /// Game-screen hotkeys. The framework only calls this if no
    /// focused widget consumed the key first, so dialogs (Confirm,
    /// Help) and menu popups still win.
    fn on_unconsumed_key(&mut self, key: &Key, modifiers: Modifiers) -> EventResult {
        if !self.is_visible() {
            return EventResult::Ignored;
        }
        if matches!(key, Key::Escape) && self.hamburger_open() {
            self.model.borrow_mut().hud_hamburger_open = false;
            agg_gui::animation::request_draw();
            return EventResult::Consumed;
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
            'h' if matches!(
                kind,
                Some(
                    crate::games::GameKind::Spider
                        | crate::games::GameKind::Klondike
                        | crate::games::GameKind::FreeCell
                )
            ) && !modifiers.ctrl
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
