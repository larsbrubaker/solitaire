//! One Menu hosts compact toolbar overflow, deals, settings and help.
use std::sync::Arc;

use agg_gui::draw_ctx::DrawCtx;
use agg_gui::event::{Event, EventResult};
use agg_gui::geometry::{Point, Rect, Size};
use agg_gui::text::Font;
use agg_gui::widget::Widget;
use agg_gui::widgets::menu::{
    menu_bar_height, MenuBar, MenuEntry, MenuItem, MenuOrientation, TopMenu,
};

use crate::cards::Suit;
use crate::games::GameKind;

use super::app_model::{AppModel, CollectionDeal, HelpKind, SharedModel};
use super::layout;

mod collection;

/// Snapshot of every `AppModel` field that affects the menu's text or
/// radio state. The hosts compare a freshly-computed snapshot against
/// the last-built one each paint and rebuild the inner `MenuBar` if
/// anything changed — without this, switching Spider from 4-suit to
/// 1-suit via the Options menu left the "● 2 Suits" / "● 4 Suits"
/// radio dots stale (the radios were locked in at construction).
#[derive(Clone, PartialEq, Eq)]
struct MenuSnapshot {
    overflow: Vec<(super::hud_widget::Action, bool)>,
    reduced_motion: bool,
    kind: Option<GameKind>,
    klondike_draw_count: u8,
    spider_suit_count: u8,
    spider_one_suit: Suit,
    spider_winnable_only: bool,
    freecell_winnable_only: bool,
    klondike_winnable_only: bool,
    freecell_auto_finish: bool,
    /// Active session's seed — drives the deal-info row in the
    /// Game menu so it rebuilds when New Deal fires.
    session_seed: Option<u64>,
    /// Performance-window visibility: drives the radio-dot indicator
    /// on the "Performance Window" menu item.
    show_performance_window: bool,
    /// Whether a game is currently being played — drives whether
    /// Undo / Hint / Shuffle appear in the Game menu.
    in_game: bool,
    /// The More Games game on the table, if any.
    collection: Option<collection::Snapshot>,
}

impl MenuSnapshot {
    fn from(model: &AppModel) -> Self {
        Self {
            overflow: model
                .overflow
                .iter()
                .map(|a| (*a, a.enabled(model)))
                .collect(),
            reduced_motion: model.reduced_motion,
            kind: model.kind,
            klondike_draw_count: model.klondike_draw_count,
            spider_suit_count: model.spider_suit_count,
            spider_one_suit: model.spider_one_suit,
            spider_winnable_only: model.spider_winnable_only,
            freecell_winnable_only: model.freecell_winnable_only,
            klondike_winnable_only: model.klondike_winnable_only,
            freecell_auto_finish: model.freecell_auto_finish,
            show_performance_window: model.show_performance_window.get(),
            in_game: model.session.is_some(),
            session_seed: model.session.as_ref().map(|s| s.seed()),
            collection: collection::Snapshot::from(model),
        }
    }
}

/// Horizontal menu bar across the top of the viewport. Hidden in
/// sidebar mode (its actions are mirrored by `SidebarMenuHost`).
pub struct MenuBarHost {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    model: SharedModel,
    font: Arc<Font>,
    current_snapshot: MenuSnapshot,
}

impl MenuBarHost {
    pub fn new(model: SharedModel, font: Arc<Font>) -> Self {
        let snapshot = MenuSnapshot::from(&model.borrow());
        // Top-of-viewport chrome — `Horizontal` opens popups
        // DOWNWARD (toward smaller y in Y-up) so the menu drops
        // into the playfield area below.
        let bar = build_menu_bar(model.clone(), font.clone(), MenuOrientation::Horizontal);
        Self {
            bounds: Rect::default(),
            children: vec![Box::new(bar)],
            model,
            font,
            current_snapshot: snapshot,
        }
    }
}

fn build_menu_bar(model: SharedModel, font: Arc<Font>, orientation: MenuOrientation) -> MenuBar {
    let menus = build_menus(&model.borrow());
    let model_for_action = model.clone();
    MenuBar::new(font, menus, move |action| {
        let mut m = model_for_action.borrow_mut();
        handle_action(&mut m, action);
        agg_gui::animation::request_draw();
    })
    .with_orientation(orientation)
}

/// Build the menu structure for the variant currently in `model`.
///
/// Single top-level "Menu" entry whose popup is a 3-row list of
/// **Game / Options / Help** submenus — i.e. one button on the
/// menu bar, two clicks to reach any leaf action. The previous
/// three-button bar (Game / Options / Help) was driving the
/// bar's natural width past the available HUD strip in narrow
/// viewports; nesting it all under one entry keeps the bar
/// compact and matches the "hamburger of menus" pattern.
fn build_menus(model: &AppModel) -> Vec<TopMenu> {
    let mut items: Vec<MenuEntry> = Vec::new();
    for (i, a) in model.overflow.iter().enumerate() {
        let item = MenuItem::action(a.label(), format!("toolbar-{i}"));
        items.push(
            if a.enabled(model) {
                item
            } else {
                item.disabled()
            }
            .into(),
        );
    }
    if !items.is_empty() {
        items.push(MenuEntry::Separator);
    }
    if model.session.is_some() || model.collection_board().is_some() {
        items.push(MenuItem::submenu("Game", game_menu_items(model)).into());
    }
    items.push(MenuItem::submenu("Options", options_menu_items(model, model.kind)).into());
    items.push(MenuItem::submenu("Help", help_menu_items(model)).into());
    vec![TopMenu::new("Menu", items)]
}

fn game_menu_items(model: &AppModel) -> Vec<MenuEntry> {
    if let Some(board) = model.collection_board() {
        return collection::game_items(board);
    }
    let mut items: Vec<MenuEntry> = Vec::new();
    if model.session.is_some() {
        items.push(
            MenuItem::action("Undo", "undo")
                .shortcut("U / Ctrl+Z")
                .into(),
        );
        match model.kind {
            Some(GameKind::Spider | GameKind::Klondike | GameKind::FreeCell) => {
                items.push(MenuItem::action("Hint", "hint").shortcut("H").into());
            }
            Some(GameKind::MomsSolitaire) => {
                items.push(MenuItem::action("Hint", "hint").shortcut("H").into());
                items.push(MenuItem::action("Shuffle", "shuffle").into());
            }
            _ => {}
        }
        items.push(MenuEntry::Separator);
    }
    items.push(
        MenuItem::action("New Deal", "new-deal")
            .shortcut("F2")
            .into(),
    );
    // Show the active deal's identifier as an info row directly
    // above "Play Deal Number…". Disabled so it can't be clicked;
    // it's there for players who want to write the number down or
    // share it. Only shown when a game is in progress.
    if let Some(label) = current_deal_label(model) {
        items.push(MenuItem::action(label, "deal-info").disabled().into());
    }
    items.push(MenuItem::action("Play Deal Number\u{2026}", "play-deal-number").into());
    items.push(MenuItem::action("Restart this Deal", "restart").into());
    items.push(MenuEntry::Separator);
    items.push(MenuItem::action("Library", "title").into());
    items
}

/// Format the active session's deal identifier for the disabled
/// info row above "Play Deal Number…". `None` if no game is in
/// progress. FreeCell in winnable-only mode shows the Microsoft
/// game number in decimal so players can share / recall a
/// familiar `Game #11234`; other variants show the raw `u64` seed
/// in hex.
pub(super) fn current_deal_label(model: &AppModel) -> Option<String> {
    let seed = model.session.as_ref()?.seed();
    let kind = model.kind?;
    let label = match kind {
        GameKind::FreeCell if model.freecell_winnable_only => format!("Game #{}", seed),
        _ => format!("Deal #{:016x}", seed),
    };
    Some(label)
}

fn help_menu_items(model: &AppModel) -> Vec<MenuEntry> {
    let mut items: Vec<MenuEntry> = Vec::new();
    if model.kind.is_some() || model.collection_board().is_some() {
        items.push(MenuItem::action("How to play", "help-rules").into());
    }
    // Per-game About sits ON TOP when a game is active. The suite-
    // level About below it talks about OneAndDone.games and the
    // overall app.
    if let Some(kind) = model.kind {
        let label = format!("About {}\u{2026}", kind.display_name());
        items.push(MenuItem::action(label, "help-about").into());
    }

    items.push(MenuItem::action("About\u{2026}", "help-about-suite").into());
    items
}

fn options_menu_items(model: &AppModel, kind: Option<GameKind>) -> Vec<MenuEntry> {
    let mut items: Vec<MenuEntry> = Vec::new();
    match kind {
        Some(GameKind::Klondike) => {
            let draw = model.klondike_draw_count;
            items.push(
                MenuItem::action("Draw 1", "draw-1")
                    .radio(draw == 1)
                    .keep_open()
                    .into(),
            );
            items.push(
                MenuItem::action("Draw 3", "draw-3")
                    .radio(draw == 3)
                    .keep_open()
                    .into(),
            );
            items.push(MenuEntry::Separator);
            items.push(
                MenuItem::action("Winnable deals only", "klondike-winnable-only")
                    .radio(model.klondike_winnable_only)
                    .keep_open()
                    .into(),
            );
            items.push(MenuEntry::Separator);
        }
        Some(GameKind::FreeCell) => {
            items.push(
                MenuItem::action("Winnable deals only", "freecell-winnable-only")
                    .radio(model.freecell_winnable_only)
                    .keep_open()
                    .into(),
            );
            items.push(
                MenuItem::action("Auto-finish", "freecell-auto-finish")
                    .radio(model.freecell_auto_finish)
                    .keep_open()
                    .into(),
            );
            items.push(MenuEntry::Separator);
        }
        Some(GameKind::Spider) => {
            let count = model.spider_suit_count;
            // 1-suit Spider hosts a sub-menu where the player picks the
            // active suit; the parent row's radio reflects whether
            // 1-suit mode is the current count, the children's radios
            // reflect which suit is selected within 1-suit mode.
            items.push(
                MenuItem::submenu(
                    "1 Suit",
                    vec![
                        spider_one_suit_item(model, Suit::Spades, "Spades", "spider-suit-spades"),
                        spider_one_suit_item(model, Suit::Hearts, "Hearts", "spider-suit-hearts"),
                        spider_one_suit_item(
                            model,
                            Suit::Diamonds,
                            "Diamonds",
                            "spider-suit-diamonds",
                        ),
                        spider_one_suit_item(model, Suit::Clubs, "Clubs", "spider-suit-clubs"),
                    ],
                )
                .radio(count == 1)
                .into(),
            );
            items.push(
                MenuItem::action("2 Suits", "spider-2-suit")
                    .radio(count == 2)
                    .keep_open()
                    .into(),
            );
            items.push(
                MenuItem::action("4 Suits", "spider-4-suit")
                    .radio(count == 4)
                    .keep_open()
                    .into(),
            );
            items.push(MenuEntry::Separator);
            items.push(
                MenuItem::action("Winnable deals only", "spider-winnable-only")
                    .radio(model.spider_winnable_only)
                    .keep_open()
                    .into(),
            );
            items.push(MenuEntry::Separator);
        }
        _ => {}
    }
    if let Some(board) = model.collection_board() {
        items.extend(collection::option_items(board));
    }
    items.push(
        MenuItem::action("Reduce motion", "motion")
            .radio(model.reduced_motion)
            .keep_open()
            .into(),
    );
    items.push(MenuItem::action("Toggle Fullscreen", "toggle-fullscreen").into());
    items.push(MenuEntry::Separator);
    items.push(debug_menu(model).into());
    items
}

/// Developer-only submenu nested under Options.  Currently hosts a
/// single toggle for the Performance window (Mean CPU usage +
/// sparkline); future debug overlays should slot in as additional
/// entries here so they all live behind one parent label.
fn debug_menu(model: &AppModel) -> MenuItem {
    let busy = crate::games::seed_generator::seed_generation_running();
    let label = if busy {
        "Generate Seed Games\u{2026} (running)"
    } else {
        "Generate Seed Games\u{2026}"
    };
    MenuItem::submenu(
        "Debug",
        vec![
            MenuItem::action("Performance Window", "toggle-performance-window")
                .radio(model.show_performance_window.get())
                .keep_open()
                .into(),
            MenuEntry::Separator,
            MenuItem::action(label, "generate-seeds").into(),
        ],
    )
}

fn spider_one_suit_item(model: &AppModel, suit: Suit, label: &str, action: &str) -> MenuEntry {
    // Radio fires only when 1-suit Spider is already active AND this is
    // the chosen suit. Picking a suit while in 2/4-suit mode SWITCHES
    // to 1-suit mode with the chosen suit (handled in handle_action).
    let selected = model.spider_suit_count == 1 && model.spider_one_suit == suit;
    MenuItem::action(label.to_string(), action.to_string())
        .radio(selected)
        .keep_open()
        .into()
}

pub(super) fn handle_action(model: &mut AppModel, action: &str) {
    if let Some(i) = action
        .strip_prefix("toolbar-")
        .and_then(|s| s.parse::<usize>().ok())
    {
        if let Some(a) = model.overflow.get(i).copied().filter(|a| a.enabled(model)) {
            a.run(model);
        }
        return;
    }
    match action {
        "undo" => model.undo(),
        "hint" => model.show_hint(),
        "shuffle" => {
            model.try_moms_shuffle();
        }
        "new-deal" => {
            if let Some(kind) = model.kind {
                model.request_new_deal(kind);
            } else {
                model.request_collection_deal(CollectionDeal::New);
            }
        }
        "restart" => model.restart_current_deal(),
        "play-deal-number" => model.open_play_deal_dialog(),
        "title" => model.request_main_menu(),
        "draw-1" => model.set_klondike_draw_count(1),
        "draw-3" => model.set_klondike_draw_count(3),
        "spider-2-suit" => model.set_spider_suit_count(2),
        "spider-4-suit" => model.set_spider_suit_count(4),
        "spider-winnable-only" => model.set_spider_winnable_only(!model.spider_winnable_only),
        "freecell-winnable-only" => model.set_freecell_winnable_only(!model.freecell_winnable_only),
        "freecell-auto-finish" => model.set_freecell_auto_finish(!model.freecell_auto_finish),
        "klondike-winnable-only" => model.set_klondike_winnable_only(!model.klondike_winnable_only),
        "spider-suit-spades" => spider_set_one_suit(model, Suit::Spades),
        "spider-suit-hearts" => spider_set_one_suit(model, Suit::Hearts),
        "spider-suit-diamonds" => spider_set_one_suit(model, Suit::Diamonds),
        "spider-suit-clubs" => spider_set_one_suit(model, Suit::Clubs),
        "motion" => {
            model.reduced_motion = !model.reduced_motion;
            crate::platform::storage_save(
                "reduce-motion",
                if model.reduced_motion {
                    "true"
                } else {
                    "false"
                },
            );
        }
        "help-rules" => model.show_rules(),
        "help-about" if model.collection_board().is_some() => {
            model.help = Some(HelpKind::Collection);
        }
        "help-about" => model.help = model.kind.map(HelpKind::About),
        "help-about-suite" => model.help = Some(HelpKind::AboutSuite),
        "toggle-fullscreen" => crate::platform::request_toggle_fullscreen(),
        "toggle-performance-window" => {
            let now_open = model.show_performance_window.get();
            model.set_performance_window_open(!now_open)
        }
        "generate-seeds" => {
            crate::games::seed_generator::start_seed_generation();
            model.set_seed_gen_window_open(true);
        }
        "stop-seed-generation" => {
            crate::games::seed_generator::stop_seed_generation();
        }
        _ => collection::handle_action(model, action),
    }
}

/// Pick `suit` AND switch to 1-suit Spider (re-deal). Picking a 1-suit
/// item while 2/4-suit is active should switch modes — that's what the
/// player asked for. The setters handle the no-op-when-unchanged case.
fn spider_set_one_suit(model: &mut AppModel, suit: Suit) {
    model.set_spider_one_suit(suit);
    model.set_spider_suit_count(1);
}

impl MenuBarHost {
    /// Rebuild the inner `MenuBar` if any menu-visible state has
    /// changed since last sync — variant, draw count, Spider suit
    /// count + active suit. Called from `paint()` so per-frame menu
    /// rebuilds pick up state changes. The rebuild discards transient
    /// hover/open state on the bar — acceptable because the changes
    /// that trigger a rebuild (radio click in Options, "New Deal",
    /// etc.) close the popup on their own first.
    fn sync_state(&mut self) {
        let snapshot = MenuSnapshot::from(&self.model.borrow());
        if self.current_snapshot == snapshot {
            return;
        }
        self.current_snapshot = snapshot;
        let bar = build_menu_bar(
            self.model.clone(),
            self.font.clone(),
            MenuOrientation::Horizontal,
        );
        self.children = vec![Box::new(bar)];
        // Menu cascade button shares the top strip with the HUD
        // action buttons. Position the inner bar inside the menu
        // slice with a vertical centring offset so its 26 px
        // height sits in the middle of the 48 px strip.
        let chrome = super::layout::compute(Size::new(self.bounds.width, self.bounds.height));
        let bar_rect = inner_bar_rect(chrome.menu_rect);
        if let Some(bar) = self.children.first_mut() {
            bar.layout(Size::new(bar_rect.width, bar_rect.height));
            bar.set_bounds(bar_rect);
        }
        agg_gui::animation::request_draw();
    }
}

/// Position the inner `MenuBar` widget INSIDE the chrome's menu
/// slice — vertically centred so the menu bar sits in the middle of
/// the combined strip and lines up visually with the action buttons
/// next to it. Both the bar height and the strip height are queried
/// per layout (`menu_bar_height()` grows on touch) so the centring
/// stays correct after the runtime touch latch flips.
fn inner_bar_rect(menu_slot: Rect) -> Rect {
    let bar_h = menu_bar_height();
    let y = menu_slot.y + (menu_slot.height - bar_h) * 0.5;
    Rect::new(menu_slot.x, y, menu_slot.width, bar_h)
}

impl Widget for MenuBarHost {
    fn type_name(&self) -> &'static str {
        "MenuBarHost"
    }
    fn bounds(&self) -> Rect {
        self.bounds
    }
    fn set_bounds(&mut self, bounds: Rect) {
        self.bounds = bounds;
        // Position the inner `MenuBar` inside the menu slice of
        // the shared top strip — `inner_bar_rect` vertically
        // centres the 26 px bar inside the 48 px strip so it lines
        // up with the HUD action buttons next to it.
        let chrome = layout::compute(Size::new(bounds.width, bounds.height));
        if let Some(bar) = self.children.first_mut() {
            bar.set_bounds(inner_bar_rect(chrome.menu_rect));
        }
    }
    fn children(&self) -> &[Box<dyn Widget>] {
        &self.children
    }
    fn children_mut(&mut self) -> &mut Vec<Box<dyn Widget>> {
        &mut self.children
    }
    fn layout(&mut self, available: Size) -> Size {
        let chrome = layout::compute(available);
        let bar_rect = inner_bar_rect(chrome.menu_rect);
        if let Some(bar) = self.children.first_mut() {
            bar.layout(Size::new(bar_rect.width, bar_rect.height));
        }
        available
    }
    fn is_visible(&self) -> bool {
        // Visible on every screen — the title screen wants the
        // same Options/Help menus the gameplay screens get (so
        // e.g. the Debug submenu and Toggle Fullscreen are always
        // reachable). The chrome strip lives at the top of the
        // viewport regardless of which screen is active.
        true
    }
    /// Claim only the menu-slice rect of the shared top strip;
    /// without this the OverlayStack's top→bottom hit-test stops
    /// at us (full window bounds) and never reaches HudWidget /
    /// GameWidget below — same gotcha HudWidget calls out in its
    /// own `hit_test` override. Open-popup events go through
    /// `has_active_modal` on the inner `MenuBar` so we don't need
    /// to forward those here.
    fn hit_test(&self, local_pos: Point) -> bool {
        if !self.is_visible() {
            return false;
        }
        let m = layout::compute(Size::new(self.bounds.width, self.bounds.height)).menu_rect;
        local_pos.x >= m.x
            && local_pos.x <= m.x + m.width
            && local_pos.y >= m.y
            && local_pos.y <= m.y + m.height
    }
    fn paint(&mut self, _ctx: &mut dyn DrawCtx) {
        self.sync_state();
    }
    fn on_event(&mut self, _event: &Event) -> EventResult {
        EventResult::Ignored
    }
    fn needs_draw(&self) -> bool {
        self.children.iter().any(|c| c.needs_draw())
    }
}

#[cfg(test)]
mod tests;
