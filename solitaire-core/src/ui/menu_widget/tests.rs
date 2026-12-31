use super::*;
use crate::ui::app_model::ConfirmAction;

#[test]
fn draw_count_action_updates_model() {
    let mut m = AppModel::new();
    assert_eq!(m.klondike_draw_count, 1);
    handle_action(&mut m, "draw-3");
    assert_eq!(m.klondike_draw_count, 3);
    handle_action(&mut m, "draw-1");
    assert_eq!(m.klondike_draw_count, 1);
}

#[test]
fn draw_count_change_on_fresh_klondike_redeals_immediately() {
    // Fresh deal has no moves yet, so the change applies without
    // a confirm prompt and the visible board re-deals so the
    // player sees the new rules at once.
    let mut m = AppModel::new();
    m.start_game_with_seed(GameKind::Klondike, 42);
    m.set_klondike_draw_count(3);
    assert_eq!(m.klondike_draw_count, 3);
    assert_eq!(m.confirm, None, "no confirm needed for a fresh deal");
    let waste = m
        .session
        .as_ref()
        .unwrap()
        .piles()
        .get(crate::games::klondike::KLONDIKE_WASTE);
    assert_eq!(waste.fan_top_n, 3, "active deal switched to draw-3 rules");
}

#[test]
fn draw_count_change_with_moves_prompts_first() {
    // After a move there's progress to lose, so the setter queues
    // a confirm action instead of re-dealing silently.
    let mut m = AppModel::new();
    m.klondike_winnable_only = false; // so the same deal comes back
    m.start_game_with_seed(GameKind::Klondike, 42);
    // Click the stock to make the deal "in progress" (counts as a
    // user move on the undo stack).
    let session = m.session.as_mut().unwrap();
    let moves = session.on_pile_click(crate::games::klondike::KLONDIKE_STOCK);
    assert!(!moves.is_empty(), "fresh Klondike stock should deal");
    assert!(session.try_apply_batch(moves));
    let original_seed = m.session.as_ref().unwrap().seed();

    m.set_klondike_draw_count(3);
    assert_eq!(
        m.confirm,
        Some(ConfirmAction::ApplyKlondikeDrawCount(3)),
        "setter must queue the confirm instead of applying"
    );
    assert_eq!(
        m.klondike_draw_count, 1,
        "setting must NOT change until the user confirms"
    );
    assert_eq!(m.session.as_ref().unwrap().seed(), original_seed);

    // Confirm — now setting changes and the deal restarts.
    m.confirm_pending_action();
    assert_eq!(m.klondike_draw_count, 3);
    assert_eq!(m.confirm, None);
    assert_eq!(
        m.session.as_ref().unwrap().seed(),
        original_seed,
        "restart_current_deal keeps the same seed"
    );
}

#[test]
fn draw_count_change_cancelled_reverts_setting() {
    let mut m = AppModel::new();
    m.start_game_with_seed(GameKind::Klondike, 42);
    let session = m.session.as_mut().unwrap();
    let moves = session.on_pile_click(crate::games::klondike::KLONDIKE_STOCK);
    assert!(session.try_apply_batch(moves));

    m.set_klondike_draw_count(3);
    m.cancel_pending_action();
    assert_eq!(m.confirm, None);
    assert_eq!(
        m.klondike_draw_count, 1,
        "cancel keeps the original setting"
    );
}

#[test]
fn changing_draw_count_during_freecell_does_not_restart() {
    let mut m = AppModel::new();
    m.start_game_with_seed(GameKind::FreeCell, 99);
    let pre_slug = m.session.as_ref().unwrap().game_slug();
    m.set_klondike_draw_count(3);
    let post = m.session.as_ref().unwrap();
    assert_eq!(post.game_slug(), pre_slug);
    assert_eq!(post.seed(), 99);
    assert_eq!(m.klondike_draw_count, 3);
}

#[test]
fn spider_suit_count_change_on_fresh_deal_redeals_immediately() {
    let mut m = AppModel::new();
    m.start_game_with_seed(GameKind::Spider, 7);
    let pre_piles: Vec<Vec<_>> = m
        .session
        .as_ref()
        .unwrap()
        .piles()
        .iter()
        .map(|p| p.cards.clone())
        .collect();
    m.set_spider_suit_count(2);
    assert_eq!(m.spider_suit_count, 2);
    assert_eq!(m.confirm, None);
    let post_piles: Vec<Vec<_>> = m
        .session
        .as_ref()
        .unwrap()
        .piles()
        .iter()
        .map(|p| p.cards.clone())
        .collect();
    assert_ne!(
        pre_piles, post_piles,
        "fresh deal re-shuffled under the new suit count"
    );
}

#[test]
fn spider_suit_count_change_with_moves_prompts_first() {
    let mut m = AppModel::new();
    m.start_game_with_seed(GameKind::Spider, 7);
    // Stock click counts as a user move on Spider.
    let session = m.session.as_mut().unwrap();
    let moves = session.on_pile_click(8);
    assert!(session.try_apply_batch(moves));
    let pre_piles: Vec<Vec<_>> = m
        .session
        .as_ref()
        .unwrap()
        .piles()
        .iter()
        .map(|p| p.cards.clone())
        .collect();
    m.set_spider_suit_count(2);
    assert_eq!(m.confirm, Some(ConfirmAction::ApplySpiderSuitCount(2)));
    assert_eq!(m.spider_suit_count, 1, "setting waits for confirm");
    let post_piles: Vec<Vec<_>> = m
        .session
        .as_ref()
        .unwrap()
        .piles()
        .iter()
        .map(|p| p.cards.clone())
        .collect();
    assert_eq!(pre_piles, post_piles, "active piles unchanged pre-confirm");
}

#[test]
fn picking_spider_one_suit_on_fresh_deal_redeals() {
    let mut m = AppModel::new();
    m.start_game_with_seed(GameKind::Spider, 11);
    assert_eq!(m.spider_suit_count, 1);
    handle_action(&mut m, "spider-suit-hearts");
    assert_eq!(m.spider_one_suit, Suit::Hearts);
    assert_eq!(m.confirm, None);
    let session = m.session.as_ref().unwrap();
    for cid in 9..=18u8 {
        let top = session.piles().get(cid).top().unwrap();
        assert_eq!(top.suit, Suit::Hearts, "deck swapped to Hearts");
    }
}

#[test]
fn options_menu_always_present_even_on_title_screen() {
    let m = AppModel::new();
    assert!(
        m.kind.is_none(),
        "fresh AppModel must start on the title screen"
    );
    let menus = build_menus(&m);
    // Single top-level "Menu" entry with Game/Options/Help as
    // submenus underneath.
    assert_eq!(menus.len(), 1);
    assert_eq!(menus[0].label, "Menu");
    let labels = submenu_labels(&menus[0].items);
    assert!(
        labels.contains(&"Options".to_string()),
        "Options submenu should be present on the title screen, got {labels:?}"
    );
}

#[test]
fn debug_submenu_exposes_performance_window_toggle() {
    let mut m = AppModel::new();
    // The Debug submenu hosts a single "Performance Window" entry
    // (no separate Debug Mode gate — opening the window IS the
    // debug intent).  Visible on every screen, including the title.
    let items = options_menu_items(&m, m.kind);
    let debug = find_submenu(&items, "Debug").expect("Debug submenu");
    assert_eq!(
        visible_action_labels(&debug),
        vec!["Performance Window", "Generate Seed Games\u{2026}"]
    );
    assert!(!m.show_performance_window.get());

    // Triggering the Performance Window action flips the model cell.
    handle_action(&mut m, "toggle-performance-window");
    assert!(m.show_performance_window.get());
    handle_action(&mut m, "toggle-performance-window");
    assert!(!m.show_performance_window.get());
}

#[test]
fn freecell_has_a_hint_and_an_auto_finish_option() {
    let mut m = AppModel::new();
    m.start_game_with_seed(GameKind::FreeCell, 1);
    let game = MenuItem::submenu("Game", game_menu_items(&m));
    assert!(visible_action_labels(&game).contains(&"Hint".to_string()));
    let options = MenuItem::submenu("Options", options_menu_items(&m, m.kind));
    assert!(visible_action_labels(&options).contains(&"Auto-finish".to_string()));

    let before = MenuSnapshot::from(&m);
    assert!(m.freecell_auto_finish, "on unless turned off");
    handle_action(&mut m, "freecell-auto-finish");
    assert!(!m.freecell_auto_finish);
    assert!(MenuSnapshot::from(&m) != before, "the dot is redrawn");
}

fn submenu_labels(items: &[MenuEntry]) -> Vec<String> {
    items
        .iter()
        .filter_map(|e| match e {
            MenuEntry::Item(it) if it.has_submenu() => Some(it.label.clone()),
            _ => None,
        })
        .collect()
}

/// Walk an entry list and return a clone of the nested submenu
/// whose label matches `title`.  Used by the Debug-menu tests
/// above to assert what the user sees.
fn find_submenu(items: &[MenuEntry], title: &str) -> Option<MenuItem> {
    for entry in items {
        if let MenuEntry::Item(item) = entry {
            if item.label == title && item.has_submenu() {
                return Some(item.clone());
            }
        }
    }
    None
}

/// Collect the action-row labels in a submenu (skips separators
/// and any nested submenus).  Test helper.
fn visible_action_labels(submenu: &MenuItem) -> Vec<String> {
    submenu
        .submenu
        .iter()
        .filter_map(|e| match e {
            MenuEntry::Item(item) if !item.has_submenu() => Some(item.label.clone()),
            _ => None,
        })
        .collect()
}
