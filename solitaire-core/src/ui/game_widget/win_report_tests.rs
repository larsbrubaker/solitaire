//! A won deal is announced to the host exactly once.
//!
//! Each test deals a real game, lays out a board one move from won and
//! plays that move through `GameWidget`'s own handlers (the ones the mouse
//! reaches), with a recorder standing in for the platform shell behind
//! `platform::set_game_won_reporter`.

use std::cell::RefCell;
use std::rc::Rc;

use agg_gui::geometry::Rect;

use crate::cards::{Card, Rank, Suit};
use crate::games::moms::cell_id;
use crate::games::GameKind;
use crate::piles::PileId;
use crate::render::CardSpriteAtlas;
use crate::ui::app_model::{shared_model, Screen, SharedModel};
use crate::ui::load_default_font;

use super::GameWidget;

/// What the host has been told, in order. Dropping it unregisters the
/// recorder so the next test on this thread starts unheard.
pub(super) struct Wins(Rc<RefCell<Vec<String>>>);

impl Wins {
    pub(super) fn listen() -> Self {
        let log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        crate::platform::set_game_won_reporter(move |game| {
            sink.borrow_mut().push(game.to_string());
        });
        Self(log)
    }

    pub(super) fn heard(&self) -> Vec<String> {
        self.0.borrow().clone()
    }
}

impl Drop for Wins {
    fn drop(&mut self) {
        crate::platform::clear_game_won_reporter_for_test();
    }
}

pub(super) fn widget() -> (GameWidget, SharedModel) {
    let model = shared_model();
    let font = load_default_font();
    let atlas = CardSpriteAtlas::build(&font, 90.0, 126.0, 1.0);
    (GameWidget::new(model.clone(), font, atlas), model)
}

/// One suit, Ace up to King, face up: a full foundation.
fn ace_to_king(suit: Suit) -> Vec<Card> {
    Rank::ALL
        .iter()
        .map(|&r| Card::new(suit, r).face_up())
        .collect()
}

/// Deal `kind` from `seed`, then replace the dealt cards with a board that
/// is `left` plays from won (`left` is 1, or 2 for FreeCell). Returns the
/// plays in order, each as (pile holding the card, pile it goes to).
fn deal_almost_won(
    model: &SharedModel,
    kind: GameKind,
    seed: u64,
    left: usize,
) -> Vec<(PileId, PileId)> {
    let mut model = model.borrow_mut();
    model.start_game_with_seed(kind, seed);
    let session = model.session.as_mut().unwrap();
    let piles = session.piles_mut();
    for p in piles.iter_mut() {
        p.cards.clear();
    }
    let plays = match kind {
        // Four foundations, then the first tableau column. The last suit's
        // top `left` cards wait one to a column, lowest rightmost.
        GameKind::Klondike | GameKind::FreeCell => {
            let (found_first, column_first): (PileId, PileId) = match kind {
                GameKind::Klondike => (2, 6),
                _ => (4, 8),
            };
            let mut plays = Vec::new();
            for (i, suit) in Suit::ALL.into_iter().enumerate() {
                let foundation = found_first + i as PileId;
                let mut cards = ace_to_king(suit);
                if i == 3 {
                    for (n, card) in cards.split_off(13 - left).into_iter().enumerate() {
                        let column = column_first + (left - 1 - n) as PileId;
                        piles.get_mut(column).cards.push(card);
                        plays.push((column, foundation));
                    }
                }
                piles.get_mut(foundation).cards = cards;
            }
            plays
        }
        // Seven of the eight foundations are full; the last run is King
        // down to Two on the first cascade with its Ace on the second.
        // Playing the Ace completes the run, which collapses by itself.
        GameKind::Spider => {
            assert_eq!(left, 1);
            for foundation in 0..7 {
                piles.get_mut(foundation).cards = ace_to_king(Suit::Hearts);
            }
            let mut run = ace_to_king(Suit::Spades);
            run.reverse();
            let ace = run.pop().unwrap();
            piles.get_mut(9).cards = run;
            piles.get_mut(10).cards.push(ace);
            vec![(10, 9)]
        }
        // Every row reads King down to Two with its Ace (the gap) at the
        // end, except the top row, whose Two and gap are the wrong way
        // round.
        GameKind::MomsSolitaire => {
            assert_eq!(left, 1);
            for (y, suit) in Suit::ALL.into_iter().enumerate() {
                let y = y as u8;
                let mut row = ace_to_king(suit);
                row.reverse();
                if y == 0 {
                    row.swap(11, 12);
                }
                for (x, card) in row.into_iter().enumerate() {
                    piles.get_mut(cell_id(x as u8, y)).cards.push(card);
                }
            }
            vec![(cell_id(12, 0), cell_id(11, 0))]
        }
    };
    session.relayout(Rect::new(0.0, 0.0, 1200.0, 800.0));
    plays
}

/// Centre of the top card of `pile`, where the mouse would take or drop it.
fn top_card_centre(model: &SharedModel, pile: PileId) -> (f64, f64) {
    let model = model.borrow();
    let p = model.session.as_ref().unwrap().piles().get(pile);
    let (x, y, w, h) = p.card_rect(p.cards.len() - 1);
    (x + w / 2.0, y + h / 2.0)
}

/// Drag the top card of `from` onto the top card of `to`, as the mouse does.
fn drag(widget: &mut GameWidget, model: &SharedModel, (from, to): (PileId, PileId)) {
    let (sx, sy) = top_card_centre(model, from);
    let (tx, ty) = top_card_centre(model, to);
    assert!(widget.try_start_drag(sx, sy), "the card can be picked up");
    widget.finish_drag(tx, ty);
}

/// Make one play of `deal_almost_won`'s the way the mouse makes it in
/// `kind`. Mom's is played by clicking the gap, which brings its card over
/// (`GameWidget::on_event` sends every Mom's press to `try_moms_click`);
/// the other games drag the card to its pile.
fn play(
    widget: &mut GameWidget,
    model: &SharedModel,
    kind: GameKind,
    (from, to): (PileId, PileId),
) {
    if kind == GameKind::MomsSolitaire {
        let (x, y) = top_card_centre(model, to);
        assert!(widget.try_moms_click(x, y), "the gap takes its card");
    } else {
        drag(widget, model, (from, to));
    }
}

#[test]
fn each_game_reports_its_own_key_when_its_last_card_is_played() {
    for (kind, key) in [
        (GameKind::Klondike, "klondike"),
        (GameKind::FreeCell, "freecell"),
        (GameKind::Spider, "spider"),
        (GameKind::MomsSolitaire, "moms"),
    ] {
        let wins = Wins::listen();
        let (mut widget, model) = widget();
        let plays = deal_almost_won(&model, kind, 7, 1);
        assert!(wins.heard().is_empty(), "{key}: a deal is not a win");
        play(&mut widget, &model, kind, plays[0]);
        assert_eq!(model.borrow().screen, Screen::Won, "{key}: the play wins");
        assert_eq!(wins.heard(), [key], "{key}: reported once, as itself");
    }
}

#[test]
fn an_unfinished_deal_reports_nothing_until_its_last_card() {
    let wins = Wins::listen();
    let (mut widget, model) = widget();
    let plays = deal_almost_won(&model, GameKind::FreeCell, 7, 2);
    drag(&mut widget, &model, plays[0]);
    assert_eq!(model.borrow().screen, Screen::Game);
    assert!(wins.heard().is_empty(), "one card is still to play");
    drag(&mut widget, &model, plays[1]);
    assert_eq!(wins.heard(), ["freecell"]);
}

#[test]
fn undoing_the_win_and_winning_again_reports_once() {
    let wins = Wins::listen();
    let (mut widget, model) = widget();
    let plays = deal_almost_won(&model, GameKind::Klondike, 7, 1);
    drag(&mut widget, &model, plays[0]);
    assert_eq!(wins.heard(), ["klondike"]);

    // Undo, as the HUD's button does, then play the same card again.
    model.borrow_mut().undo();
    assert_eq!(model.borrow().screen, Screen::Game);
    assert!(!model.borrow().session.as_ref().unwrap().is_won());
    drag(&mut widget, &model, plays[0]);
    assert!(model.borrow().session.as_ref().unwrap().is_won());
    // Coming back to the won screen any other way is the same win too.
    model.borrow_mut().mark_won();
    assert_eq!(wins.heard(), ["klondike"], "one deal, one win");
}

#[test]
fn the_next_deal_won_reports_again() {
    let wins = Wins::listen();
    let (mut widget, model) = widget();
    let plays = deal_almost_won(&model, GameKind::Klondike, 7, 1);
    drag(&mut widget, &model, plays[0]);
    let plays = deal_almost_won(&model, GameKind::Spider, 8, 1);
    assert_eq!(model.borrow().screen, Screen::Game);
    drag(&mut widget, &model, plays[0]);
    assert_eq!(wins.heard(), ["klondike", "spider"]);
}

#[test]
fn a_click_that_plays_the_last_card_reports_the_win() {
    let wins = Wins::listen();
    let (mut widget, model) = widget();
    let plays = deal_almost_won(&model, GameKind::Klondike, 7, 1);
    // A click on the column's one card sends it to its foundation.
    assert!(widget.try_single_click_move(plays[0].0, 0));
    assert_eq!(model.borrow().screen, Screen::Won);
    assert_eq!(wins.heard(), ["klondike"]);
}

#[test]
fn a_double_click_that_plays_the_last_card_reports_the_win() {
    let wins = Wins::listen();
    let (mut widget, model) = widget();
    let plays = deal_almost_won(&model, GameKind::FreeCell, 7, 1);
    let (x, y) = top_card_centre(&model, plays[0].0);
    assert!(widget.try_double_click_to_foundation(x, y));
    assert_eq!(model.borrow().screen, Screen::Won);
    assert_eq!(wins.heard(), ["freecell"]);
}

/// Mom's Shuffle deals the misplaced cards again among their own cells.
/// With only a Two and the gap beside it out of place, a shuffle either
/// leaves them or swaps them, and the swap finishes the hand: no gap can
/// take a card after that, so the shuffle itself has to notice the win.
#[test]
fn a_moms_shuffle_that_finishes_the_hand_reports_the_win() {
    let wins = Wins::listen();
    let (_widget, model) = widget();
    deal_almost_won(&model, GameKind::MomsSolitaire, 7, 1);
    let won = |model: &SharedModel| model.borrow().session.as_ref().unwrap().is_won();
    for _ in 0..200 {
        if won(&model) {
            break;
        }
        assert_eq!(model.borrow().screen, Screen::Game);
        assert!(wins.heard().is_empty(), "nothing is won yet");
        model.borrow_mut().try_moms_shuffle();
    }
    assert!(won(&model), "200 shuffles of two cards put them right");
    assert_eq!(model.borrow().screen, Screen::Won);
    assert_eq!(wins.heard(), ["moms"]);
}

#[test]
fn with_no_host_listening_a_win_still_shows_the_won_screen() {
    let (mut widget, model) = widget();
    let plays = deal_almost_won(&model, GameKind::Klondike, 7, 1);
    drag(&mut widget, &model, plays[0]);
    assert_eq!(model.borrow().screen, Screen::Won);
}
