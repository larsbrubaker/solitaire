use super::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

struct StorageGuard {
    _store: Rc<RefCell<HashMap<String, String>>>,
}

impl Drop for StorageGuard {
    fn drop(&mut self) {
        crate::platform::clear_storage_io_for_test();
    }
}

fn install_test_storage() -> StorageGuard {
    let store = Rc::new(RefCell::new(HashMap::new()));
    let load_store = store.clone();
    let save_store = store.clone();
    crate::platform::set_storage_io(
        move |k| load_store.borrow().get(k).cloned(),
        move |k, v| {
            save_store.borrow_mut().insert(k.to_string(), v.to_string());
        },
    );
    StorageGuard { _store: store }
}

#[test]
fn app_model_loads_persisted_spider_options() {
    let _guard = install_test_storage();
    UserSettings {
        klondike_draw_count: 3,
        spider_suit_count: 1,
        spider_one_suit: Suit::Spades,
        spider_winnable_only: false,
        freecell_winnable_only: false,
        klondike_winnable_only: false,
        freecell_auto_finish: true,
        perf_window: PerfWindowState::default(),
    }
    .save();

    let mut model = AppModel::new();
    assert_eq!(model.klondike_draw_count, 3);
    assert_eq!(model.spider_suit_count, 1);
    assert_eq!(model.spider_one_suit, Suit::Spades);

    model.start_game_with_seed(GameKind::Spider, 7);
    let session = model.session.as_ref().unwrap();
    for cid in 9..=18u8 {
        let top = session.piles().get(cid).top().unwrap();
        assert_eq!(top.suit, Suit::Spades);
    }
}

#[test]
fn perf_window_state_round_trips_through_settings() {
    let _guard = install_test_storage();

    // Seed the settings store with a non-default perf window
    // layout (open + offset + resized).
    UserSettings {
        klondike_draw_count: 1,
        spider_suit_count: 1,
        spider_one_suit: Suit::Spades,
        spider_winnable_only: false,
        freecell_winnable_only: false,
        klondike_winnable_only: false,
        freecell_auto_finish: true,
        perf_window: PerfWindowState {
            visible: true,
            x: 240.0,
            y: 180.0,
            width: 480.0,
            height: 240.0,
        },
    }
    .save();

    // First model load must surface the saved perf window.
    let model = AppModel::new();
    assert!(model.show_performance_window.get());
    assert_eq!(
        model.perf_window_bounds.get(),
        Rect::new(240.0, 180.0, 480.0, 240.0)
    );

    // Simulate the agg-gui Window writing fresh bounds back into
    // the position cell after the user dragged the window — the
    // model should detect the diff and persist on the next tick.
    model
        .perf_window_bounds
        .set(Rect::new(300.0, 220.0, 480.0, 240.0));
    model.maybe_save_perf_window_settings();
    let reloaded = UserSettings::load().perf_window;
    assert_eq!(reloaded.x, 300.0);
    assert_eq!(reloaded.y, 220.0);
    assert!(reloaded.visible);

    // Subsequent ticks with no further changes are no-ops (the
    // diff guard short-circuits before touching the storage
    // backend) — verify by re-reading the same blob.
    model.maybe_save_perf_window_settings();
    let again = UserSettings::load().perf_window;
    assert_eq!(again, reloaded);
}

#[test]
fn new_deal_request_on_fresh_game_skips_confirmation() {
    let _guard = install_test_storage();
    let mut model = AppModel::new();
    model.start_game_with_seed(GameKind::Spider, 123);
    let original_seed = model.session.as_ref().unwrap().seed();

    model.request_new_deal(GameKind::Spider);

    assert_eq!(model.confirm, None);
    assert_eq!(model.screen, Screen::Game);
    assert_ne!(model.session.as_ref().unwrap().seed(), original_seed);
}

#[test]
fn new_deal_request_after_move_requires_confirmation() {
    let _guard = install_test_storage();
    let mut model = AppModel::new();
    model.start_game_with_seed(GameKind::Spider, 123);
    let original_seed = model.session.as_ref().unwrap().seed();
    apply_spider_stock_deal(&mut model);

    model.request_new_deal(GameKind::Spider);

    assert_eq!(
        model.confirm,
        Some(ConfirmAction::NewDeal(GameKind::Spider))
    );
    assert_eq!(model.session.as_ref().unwrap().seed(), original_seed);

    model.confirm_pending_action();

    assert_eq!(model.confirm, None);
    assert_eq!(model.screen, Screen::Game);
    assert_ne!(model.session.as_ref().unwrap().seed(), original_seed);
}

#[test]
fn main_menu_request_on_fresh_game_skips_confirmation() {
    let _guard = install_test_storage();
    let mut model = AppModel::new();
    model.start_game_with_seed(GameKind::Spider, 456);

    model.request_main_menu();

    assert_eq!(model.confirm, None);
    assert_eq!(model.screen, Screen::Title);
    assert!(model.session.is_none());
}

#[test]
fn library_preserves_hand_and_undo() {
    let _guard = install_test_storage();
    let mut m = AppModel::new();
    m.start_game_with_seed(GameKind::Spider, 456);
    apply_spider_stock_deal(&mut m);
    m.request_main_menu();
    assert_eq!(m.screen, Screen::Title);
    assert_eq!(m.confirm, None);
    m.resume(GameKind::Spider);
    assert!(m.session.as_ref().unwrap().has_moves());
    m.undo();
    assert!(!m.session.as_ref().unwrap().has_moves());
}

#[test]
fn show_spider_hint_does_not_mutate_session() {
    let _guard = install_test_storage();
    let mut model = AppModel::new();
    model.start_game_with_seed(GameKind::Spider, 123);

    let snapshot: Vec<Vec<crate::cards::Card>> = model
        .session
        .as_ref()
        .unwrap()
        .piles()
        .iter()
        .map(|p| p.cards.clone())
        .collect();

    model.show_hint();

    let after: Vec<Vec<crate::cards::Card>> = model
        .session
        .as_ref()
        .unwrap()
        .piles()
        .iter()
        .map(|p| p.cards.clone())
        .collect();
    assert_eq!(snapshot, after, "Hint must not mutate piles");
    assert!(
        model.spider_hint.is_some(),
        "Fresh Spider deal always has at least the stock deal hint"
    );
}

#[test]
fn show_spider_hint_sets_no_moves_toast_on_dead_board() {
    // Mirrors the user-reported wedge: every legal cascade move
    // is sterile (duplicate-parent shuffle or a wholesale
    // relocation to an empty cascade) and the stock is empty.
    // The Hint button must drop a "No useful moves left" toast on the model
    // instead of leaving the highlight on a misleading move.
    use crate::cards::{Card, Rank, Suit};
    let _guard = install_test_storage();
    let mut model = AppModel::new();
    model.start_game_with_seed(GameKind::Spider, 7);
    // Wipe the dealt state and rebuild the dead board by hand.
    {
        let session = model.session.as_mut().unwrap();
        let piles = session.piles_mut();
        for p in piles.iter_mut() {
            p.cards.clear();
        }
        for r in [Rank::Queen, Rank::Jack] {
            piles
                .get_mut(9)
                .cards
                .push(Card::new(Suit::Spades, r).face_up());
        }
        for r in [
            Rank::Queen,
            Rank::Jack,
            Rank::Ten,
            Rank::Nine,
            Rank::Eight,
            Rank::Seven,
            Rank::Six,
            Rank::Five,
            Rank::Four,
            Rank::Three,
            Rank::Two,
            Rank::Ace,
        ] {
            piles
                .get_mut(10)
                .cards
                .push(Card::new(Suit::Spades, r).face_up());
        }
        piles
            .get_mut(11)
            .cards
            .push(Card::new(Suit::Spades, Rank::Two).face_up());
    }

    model.show_hint();

    assert!(
        model.spider_hint.is_none(),
        "dead board must not surface a hint"
    );
    assert!(
        model
            .toast
            .as_ref()
            .is_some_and(|(msg, _)| msg.contains("No useful moves left")),
        "expected a `No useful moves left` toast, got {:?}",
        model.toast.as_ref().map(|(m, _)| m.clone())
    );
}

#[test]
fn show_spider_hint_sets_deal_toast_when_only_stock_left() {
    // User reported a board where every tableau move is sterile
    // but stock still has cards waiting to deal. The Hint button
    // must surface a StockDeal recommendation AND a "Deal more
    // cards" toast so the player understands the next action.
    use crate::cards::{Card, Rank, Suit};
    use crate::games::spider::SpiderHint;
    let _guard = install_test_storage();
    let mut model = AppModel::new();
    model.start_game_with_seed(GameKind::Spider, 11);
    {
        let session = model.session.as_mut().unwrap();
        let piles = session.piles_mut();
        for p in piles.iter_mut() {
            p.cards.clear();
        }
        // 10 cascades, each topped with a single King — Kings can
        // only land on empty cascades, and none are empty, so the
        // ranker has no tableau candidate. The stock still has
        // cards to deal, so the right hint is `StockDeal`.
        for i in 0..10u8 {
            piles
                .get_mut(9 + i)
                .cards
                .push(Card::new(Suit::Spades, Rank::King).face_up());
        }
        // Stock has at least 10 cards so a deal is legal.
        for _ in 0..10 {
            piles
                .get_mut(8)
                .cards
                .push(Card::new(Suit::Spades, Rank::Two));
        }
    }

    model.show_hint();

    assert!(matches!(
        model.spider_hint,
        Some(SpiderHint::StockDeal { .. })
    ));
    assert!(
        model
            .toast
            .as_ref()
            .is_some_and(|(msg, _)| msg.contains("Deal")),
        "expected `Deal more cards` toast, got {:?}",
        model.toast.as_ref().map(|(m, _)| m.clone())
    );
}

#[test]
fn moms_hint_is_opt_in() {
    let _guard = install_test_storage();
    let mut model = AppModel::new();
    model.start_game_with_seed(GameKind::MomsSolitaire, 1);
    assert!(model.spider_hint.is_none());
    model.show_hint();
    assert!(model.spider_hint.is_some() || model.toast.is_some());
}

#[test]
fn show_hint_works_for_klondike_and_freecell() {
    let _guard = install_test_storage();
    for kind in [GameKind::Klondike, GameKind::FreeCell] {
        let mut model = AppModel::new();
        model.start_game_with_seed(kind, 1);
        model.show_hint();
        assert!(model.spider_hint.is_some(), "{kind:?}");
        assert_eq!(model.spider_hint_seq, 1);
    }
}

#[test]
fn a_freecell_board_that_cannot_be_won_says_so() {
    use crate::cards::{Card, Rank, Suit};
    let _guard = install_test_storage();
    let mut model = AppModel::new();
    model.start_game_with_seed(GameKind::FreeCell, 1);
    let piles = model.session.as_mut().unwrap().piles_mut();
    for p in piles.iter_mut() {
        p.cards.clear();
    }
    // Full cells, and eight columns that end in cards with no place to go.
    for (i, suit) in Suit::ALL.into_iter().enumerate() {
        let i = i as u8;
        let card = |rank| Card::new(suit, rank).face_up();
        piles.get_mut(i).cards = vec![card(Rank::Seven)];
        piles.get_mut(8 + i).cards = vec![card(Rank::Ace), card(Rank::King)];
        piles.get_mut(12 + i).cards = vec![card(Rank::Five), card(Rank::Nine)];
    }
    model.show_hint();
    assert!(model.spider_hint.is_none());
    let (message, _) = model.toast.as_ref().expect("the press is answered");
    assert_eq!(message, "Can't be won from here - try Undo");
}

fn apply_spider_stock_deal(model: &mut AppModel) {
    let session = model.session.as_mut().expect("test starts a game");
    let moves = session.on_pile_click(8);
    assert!(!moves.is_empty(), "fresh Spider stock should deal");
    assert!(session.try_apply_batch(moves));
    assert!(session.has_moves());
}

/// Ranks of a cascade, bottom-to-top — used to assert that a suit
/// swap leaves pile shapes untouched.
fn cascade_ranks(model: &AppModel, cid: u8) -> Vec<crate::cards::Rank> {
    model
        .session
        .as_ref()
        .unwrap()
        .piles()
        .get(cid)
        .cards
        .iter()
        .map(|c| c.rank)
        .collect()
}

#[test]
fn spider_one_suit_swap_remaps_in_place_and_preserves_undo() {
    use crate::cards::{Card, Rank, Suit};
    use crate::session::Move;
    let _guard = install_test_storage();
    let mut model = AppModel::new();
    // Defaults: 1-suit Spider, Spades.
    assert_eq!(model.spider_suit_count, 1);
    assert_eq!(model.spider_one_suit, Suit::Spades);
    model.start_game_with_seed(GameKind::Spider, 42);

    // Build a tiny controlled board: cascade 9 holds a lone Nine,
    // cascade 10 a lone Ten (both Spades). Moving the Nine onto the
    // Ten is a legal single-card cascade move and records an undo
    // entry.
    {
        let piles = model.session.as_mut().unwrap().piles_mut();
        for p in piles.iter_mut() {
            p.cards.clear();
        }
        piles
            .get_mut(9)
            .cards
            .push(Card::new(Suit::Spades, Rank::Nine).face_up());
        piles
            .get_mut(10)
            .cards
            .push(Card::new(Suit::Spades, Rank::Ten).face_up());
    }
    assert!(model
        .session
        .as_mut()
        .unwrap()
        .try_apply(Move::simple(9, 1, 10)));
    assert_eq!(cascade_ranks(&model, 9), vec![]);
    assert_eq!(cascade_ranks(&model, 10), vec![Rank::Ten, Rank::Nine]);

    // Swap the active suit. In 1-suit mode this is cosmetic: no
    // confirm dialog, no re-deal.
    model.set_spider_one_suit(Suit::Hearts);
    assert!(
        model.confirm.is_none(),
        "1-suit swap must not queue a confirm dialog"
    );
    assert_eq!(model.spider_one_suit, Suit::Hearts);

    // Every card everywhere now carries the new suit.
    for pile in model.session.as_ref().unwrap().piles().iter() {
        for card in &pile.cards {
            assert_eq!(card.suit, Suit::Hearts, "every card should be remapped");
        }
    }
    // Pile shapes/ranks are untouched by the swap.
    assert_eq!(cascade_ranks(&model, 9), vec![]);
    assert_eq!(cascade_ranks(&model, 10), vec![Rank::Ten, Rank::Nine]);

    // The new suit persisted to settings (round-trip).
    assert_eq!(UserSettings::load().spider_one_suit, Suit::Hearts);

    // Undo still reverts the last move, and the undone cards carry the
    // NEW suit (remapped history stays consistent with remapped piles).
    assert!(model.session.as_mut().unwrap().try_undo());
    assert_eq!(cascade_ranks(&model, 9), vec![Rank::Nine]);
    assert_eq!(cascade_ranks(&model, 10), vec![Rank::Ten]);
    let nine = *model
        .session
        .as_ref()
        .unwrap()
        .piles()
        .get(9)
        .top()
        .unwrap();
    assert_eq!(nine.suit, Suit::Hearts, "undone card carries the new suit");
}

#[test]
fn spider_suit_swap_while_four_suit_only_persists() {
    use crate::cards::Suit;
    let _guard = install_test_storage();
    let mut model = AppModel::new();
    // 4-suit Spider is active — the swap must not touch the session.
    model.spider_suit_count = 4;
    model.start_game_with_seed(GameKind::Spider, 7);

    let before: Vec<Vec<crate::cards::Card>> = model
        .session
        .as_ref()
        .unwrap()
        .piles()
        .iter()
        .map(|p| p.cards.clone())
        .collect();

    model.set_spider_one_suit(Suit::Hearts);

    let after: Vec<Vec<crate::cards::Card>> = model
        .session
        .as_ref()
        .unwrap()
        .piles()
        .iter()
        .map(|p| p.cards.clone())
        .collect();
    assert_eq!(before, after, "4-suit session must not be remapped");
    assert!(model.confirm.is_none());
    // The preference still persisted for the next 1-suit game.
    assert_eq!(model.spider_one_suit, Suit::Hearts);
    assert_eq!(UserSettings::load().spider_one_suit, Suit::Hearts);
}

/// New Deal deals a new hand: the seed behind each deal is fresh, so a
/// long run of New Deals never repeats one. (The seed used to be the time
/// since an `Instant` taken one line earlier: 2000 deals shared 13 seeds.)
#[test]
fn consecutive_new_deals_get_distinct_seeds() {
    const DEALS: usize = 2000;
    let _guard = install_test_storage();
    let mut model = AppModel::new();
    model.klondike_winnable_only = false;
    let mut seeds = std::collections::HashSet::new();
    for _ in 0..DEALS {
        model.start_game(GameKind::Klondike);
        seeds.insert(model.session.as_ref().unwrap().seed());
    }
    assert_eq!(seeds.len(), DEALS, "every New Deal is a different hand");
}

/// "Winnable deals only" picks from the bundled list with the same fresh
/// seed, so New Deal walks the whole list instead of a few of its entries.
#[test]
fn winnable_only_new_deals_spread_over_the_bundled_list() {
    const DEALS: usize = 400;
    let _guard = install_test_storage();
    let mut model = AppModel::new();
    model.klondike_winnable_only = true;
    let list = crate::games::winnable_seeds::klondike_seeds(model.klondike_draw_count);
    assert!(
        list.len() >= 100,
        "the bundled list is worth spreading over"
    );
    let mut picked = std::collections::HashSet::new();
    for _ in 0..DEALS {
        model.start_game(GameKind::Klondike);
        let seed = model.session.as_ref().unwrap().seed();
        assert!(list.contains(&seed), "a winnable deal comes from the list");
        picked.insert(seed);
    }
    // 400 uniform picks from 100 or more entries leave well over 60 distinct.
    assert!(
        picked.len() >= 60,
        "{} distinct winnable deals in {DEALS} New Deals",
        picked.len()
    );
}

/// A deal proven winnable with one draw count isn't with the other, so with
/// "Winnable deals only" a new draw count means a new deal from its list.
/// Otherwise the same cards are dealt again.
#[test]
fn a_new_draw_count_deals_from_its_own_winnable_list() {
    use crate::games::winnable_seeds::klondike_seeds;
    let _guard = install_test_storage();
    for winnable_only in [true, false] {
        for has_moves in [false, true] {
            let mut model = AppModel::new();
            model.klondike_winnable_only = winnable_only;
            model.klondike_draw_count = 1;
            for draw_count in [3, 1] {
                model.start_game(GameKind::Klondike);
                let session = model.session.as_mut().unwrap();
                let seed = session.seed();
                if has_moves {
                    let draw = session.on_pile_click(crate::games::klondike::KLONDIKE_STOCK);
                    assert!(session.try_apply_batch(draw));
                }
                model.set_klondike_draw_count(draw_count);
                assert_eq!(model.confirm.is_some(), has_moves);
                if has_moves {
                    assert_eq!(model.session.as_ref().unwrap().seed(), seed);
                    model.confirm_pending_action();
                }
                assert_eq!(model.klondike_draw_count, draw_count);
                let session = model.session.as_ref().unwrap();
                assert!(!session.has_moves());
                if winnable_only {
                    assert!(klondike_seeds(draw_count).contains(&session.seed()));
                } else {
                    assert_eq!(session.seed(), seed, "the same cards again");
                }
            }
        }
    }
}

/// The same for Spider's suit count, also when picking a suit for 1-suit
/// Spider from the menu changes it.
#[test]
fn a_new_suit_count_deals_from_its_own_winnable_list() {
    use crate::games::winnable_seeds::spider_seeds;
    let _guard = install_test_storage();
    for winnable_only in [true, false] {
        for has_moves in [false, true] {
            let mut model = AppModel::new();
            model.spider_winnable_only = winnable_only;
            model.spider_suit_count = 1;
            for (action, suit_count) in [
                ("spider-2-suit", 2),
                ("spider-4-suit", 4),
                ("spider-suit-hearts", 1),
            ] {
                model.start_game(GameKind::Spider);
                let session = model.session.as_mut().unwrap();
                let seed = session.seed();
                if has_moves {
                    let deal = session.on_pile_click(8);
                    assert!(session.try_apply_batch(deal));
                }
                crate::ui::menu_widget::handle_action(&mut model, action);
                assert_eq!(model.confirm.is_some(), has_moves);
                if has_moves {
                    assert_eq!(model.session.as_ref().unwrap().seed(), seed);
                    model.confirm_pending_action();
                }
                assert_eq!(model.spider_suit_count, suit_count);
                let session = model.session.as_ref().unwrap();
                assert!(!session.has_moves());
                if winnable_only {
                    assert!(spider_seeds(suit_count).contains(&session.seed()));
                } else {
                    assert_eq!(session.seed(), seed, "the same shuffle again");
                }
                let top = session.piles().get(9).top().unwrap().suit;
                assert!(suit_count > 1 || top == Suit::Hearts);
            }
            // Another suit is no other deal.
            let seed = model.session.as_ref().unwrap().seed();
            crate::ui::menu_widget::handle_action(&mut model, "spider-suit-clubs");
            assert_eq!(model.confirm, None);
            assert_eq!(model.session.as_ref().unwrap().seed(), seed);
        }
    }
}

/// The clock fallback behind `fresh_seed` never repeats within a run
/// either, even when asked faster than the clock ticks.
#[test]
fn clock_fallback_seeds_are_distinct() {
    let seeds: std::collections::HashSet<u64> = (0..2000).map(|_| clock_seed()).collect();
    assert_eq!(seeds.len(), 2000);
}

#[test]
fn both_klondikes_resume_after_reload_with_distinct_undo_and_no_hint() {
    let _guard = install_test_storage();
    let mut m = AppModel::new();
    m.start_game_with_seed(GameKind::Klondike, 42);
    let s = m.session.as_mut().unwrap();
    let moves = s.on_pile_click(crate::games::klondike::KLONDIKE_STOCK);
    assert!(s.try_apply_batch(moves));
    m.show_hint();
    m.request_main_menu();
    let i = m
        .collection
        .as_ref()
        .unwrap()
        .games
        .iter()
        .position(|g| g.0 == "klondike")
        .unwrap();
    m.open_collection_game(i);
    m.send_collection(Command::Deal(Some(43120)));
    m.send_collection(Command::Orient(true));
    m.send_collection(Command::Button(0));
    let before = m.collection_board().unwrap().cards.clone();
    m.show_hint();
    let mut m = AppModel::new();
    m.resume(GameKind::Klondike);
    assert_eq!(m.session.as_ref().unwrap().seed(), 42);
    assert!(m.spider_hint.is_none());
    assert!(m.session.as_ref().unwrap().has_moves());
    m.undo();
    assert!(!m.session.as_ref().unwrap().has_moves());
    m.request_main_menu();
    m.open_collection_game(i);
    assert_eq!(m.collection_board().unwrap().cards, before);
    assert_eq!(m.collection_board().unwrap().undo, 1);
    assert!(m.collection_board().unwrap().rings.is_empty());
    m.undo();
    assert_eq!(m.collection_board().unwrap().undo, 0);
}

#[test]
fn freecell_opens_with_low_cards_up_and_resumes_the_same_hand() {
    use crate::games::GameRules;
    use crate::session::Move;
    let _guard = install_test_storage();
    let mut m = AppModel::new();
    m.freecell_auto_finish = false;
    m.freecell_winnable_only = true;
    let cards = |m: &AppModel| {
        m.session
            .as_ref()
            .unwrap()
            .piles()
            .iter()
            .map(|p| p.cards.clone())
            .collect::<Vec<_>>()
    };
    for seed in 1..=100 {
        m.start_game_with_seed(GameKind::FreeCell, seed);
        if !m.opening_motion.is_empty() {
            break;
        }
    }
    assert!(!m.opening_motion.is_empty());
    let initial = cards(&m);
    let s = m.session.as_mut().unwrap();
    assert!(!s.has_moves());
    assert!(FreeCell::new().after_move(s.piles()).is_none());
    assert!(s.try_apply(Move::simple(8, 1, 0)));
    let moved = cards(&m);
    m.save_hand();
    let mut restored = AppModel::new();
    restored.freecell_winnable_only = true;
    restored.resume(GameKind::FreeCell);
    assert_eq!(cards(&restored), moved);
    restored.undo();
    assert_eq!(cards(&restored), initial);
    assert!(!restored.session.as_ref().unwrap().has_moves());
}

#[test]
fn freecell_promotes_exposed_cards_when_loading_a_pre_automation_hand() {
    use crate::games::GameRules;
    let _guard = install_test_storage();
    let seed = (1..=100)
        .find(|&n| {
            let hand = GameSession::new(FreeCell::with_ms_game_number(n), n.into());
            hand.rules.after_move(&hand.piles).is_some()
        })
        .unwrap();
    let saved = serde_json::json!([seed,"true",{"history":[],"shuffles":0},false]);
    crate::platform::storage_save("classic-v1-freecell", &saved.to_string());
    let mut model = AppModel::new();
    model.freecell_winnable_only = true;
    model.resume(GameKind::FreeCell);
    let hand = model.session.as_ref().unwrap();
    assert_eq!(hand.seed(), u64::from(seed));
    assert!(!model.opening_motion.is_empty());
    assert!(!hand.has_moves());
    assert!(FreeCell::new().after_move(hand.piles()).is_none());
}
