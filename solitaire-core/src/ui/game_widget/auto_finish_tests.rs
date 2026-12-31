//! FreeCell plays itself out when every card left can go straight up: it
//! starts after a player's move, never by itself, and the win counts once
//! whatever happens while the cards are in the air.

use web_time::{Duration, Instant};

use agg_gui::event::{Event, EventResult, Modifiers, MouseButton};
use agg_gui::geometry::{Point, Rect};
use agg_gui::widget::Widget;

use crate::cards::{Card, Rank, Suit};
use crate::games::GameKind;
use crate::piles::PileId;
use crate::ui::app_model::{AutoFinish, Screen, SharedModel};

use super::win_report_tests::{widget, Wins};
use super::GameWidget;

const CELL: PileId = 0;
const FOUNDATION: PileId = 4;
const COLUMN: PileId = 8;

/// A FreeCell board with the Eights and up in play, each suit in a column
/// of its own, King first. When `stuck`, Hearts lies the other way round,
/// with its Eight under all the rest.
fn deal(model: &SharedModel, stuck: bool) {
    let mut model = model.borrow_mut();
    model.start_game_with_seed(GameKind::FreeCell, 7);
    let session = model.session.as_mut().unwrap();
    let piles = session.piles_mut();
    for p in piles.iter_mut() {
        p.cards.clear();
    }
    for (i, suit) in Suit::ALL.into_iter().enumerate() {
        let i = i as PileId;
        let mut cards: Vec<Card> = Rank::ALL
            .iter()
            .map(|&r| Card::new(suit, r).face_up())
            .collect();
        let mut column = cards.split_off(7);
        column.reverse();
        piles.get_mut(FOUNDATION + i).cards = cards;
        piles.get_mut(COLUMN + i).cards = column;
    }
    if stuck {
        piles.get_mut(COLUMN + 1).cards.reverse();
    }
    session.relayout(Rect::new(0.0, 0.0, 1200.0, 800.0));
}

/// Park the top card of the Diamonds column, to a cell, by hand.
fn park(widget: &mut GameWidget, model: &SharedModel) {
    let (x, y, tx, ty) = {
        let model = model.borrow();
        let piles = model.session.as_ref().unwrap().piles();
        let (x, y, w, h) = {
            let p = piles.get(COLUMN + 2);
            p.card_rect(p.len() - 1)
        };
        let cell = piles.get(CELL);
        (
            x + w / 2.0,
            y + h / 2.0,
            cell.origin_x + w / 2.0,
            cell.origin_y + h / 2.0,
        )
    };
    assert!(widget.try_start_drag(x, y));
    widget.finish_drag(tx, ty);
    assert_eq!(
        model
            .borrow()
            .session
            .as_ref()
            .unwrap()
            .piles()
            .get(CELL)
            .len(),
        1
    );
}

/// A frame, `later` than now as far as the finish can tell.
fn frame(widget: &mut GameWidget, model: &SharedModel, later: Duration) {
    for a in &mut widget.animations {
        a.start_at -= later;
    }
    let mut m = model.borrow_mut();
    if let AutoFinish::Playing { lands_at } = m.auto_finish {
        m.auto_finish = AutoFinish::Playing {
            lands_at: lands_at - later,
        };
    }
    drop(m);
    widget.animations.retain(|a| !a.done());
    widget.tick_auto_finish();
}

const NOW: Duration = Duration::ZERO;
const LONG: Duration = Duration::from_secs(10);

fn is_won(model: &SharedModel) -> bool {
    model.borrow().session.as_ref().unwrap().is_won()
}

fn playing(widget: &mut GameWidget, model: &SharedModel) {
    deal(model, false);
    park(widget, model);
    frame(widget, model, LONG);
    assert!(model.borrow().auto_finish_playing());
}

#[test]
fn a_move_that_leaves_the_board_sorted_plays_it_out() {
    let wins = Wins::listen();
    let (mut widget, model) = widget();
    deal(&model, false);
    frame(&mut widget, &model, NOW);
    assert!(
        !is_won(&model),
        "a sorted board waits for the player's move"
    );
    park(&mut widget, &model);
    frame(&mut widget, &model, LONG);
    assert!(is_won(&model));
    assert_eq!(widget.animations.len(), 24, "one flight for each card");
    let last = widget
        .animations
        .iter()
        .map(|a| a.start_at + a.duration)
        .max();
    let time = last.unwrap() - Instant::now();
    assert!(
        time > Duration::from_secs(1) && time < Duration::from_secs(3),
        "{time:?}"
    );
    assert_eq!(
        model.borrow().screen,
        Screen::Game,
        "not until the cards land"
    );
    assert!(wins.heard().is_empty());
    assert!(widget.needs_draw());

    frame(&mut widget, &model, LONG);
    assert_eq!(model.borrow().screen, Screen::Won);
    assert_eq!(wins.heard(), ["freecell"]);
    frame(&mut widget, &model, LONG);
    assert_eq!(wins.heard(), ["freecell"], "only once");
    assert!(!model.borrow().auto_finish_wants_draw());
}

#[test]
fn a_click_starts_it_too_but_only_once_its_card_has_landed() {
    let (mut widget, model) = widget();
    deal(&model, false);
    assert!(widget.try_single_click_move(COLUMN, 5));
    frame(&mut widget, &model, NOW);
    assert!(!is_won(&model), "the clicked card is still in the air");
    assert!(widget.needs_draw());
    frame(&mut widget, &model, LONG);
    assert!(is_won(&model));
}

#[test]
fn a_board_out_of_order_or_the_option_off_leaves_it_to_the_player() {
    let (mut widget, model) = widget();
    deal(&model, true);
    park(&mut widget, &model);
    frame(&mut widget, &model, LONG);
    assert!(!is_won(&model), "Hearts can't go straight up");

    model.borrow_mut().set_freecell_auto_finish(false);
    deal(&model, false);
    park(&mut widget, &model);
    frame(&mut widget, &model, LONG);
    assert!(!is_won(&model), "turned off");

    model.borrow_mut().set_freecell_auto_finish(true);
    frame(&mut widget, &model, LONG);
    assert!(is_won(&model), "turning it on starts it");
}

#[test]
fn one_undo_takes_the_whole_finish_back_and_it_waits_for_the_next_move() {
    let wins = Wins::listen();
    let (mut widget, model) = widget();
    // Once with the cards in the air, once from the won screen.
    for wait in [NOW, LONG] {
        playing(&mut widget, &model);
        frame(&mut widget, &model, wait);
        model.borrow_mut().undo();
        frame(&mut widget, &model, NOW);
        assert!(widget.animations.is_empty(), "nothing is left in the air");
        let column = |id| {
            model
                .borrow()
                .session
                .as_ref()
                .unwrap()
                .piles()
                .get(id)
                .len()
        };
        assert_eq!(
            (column(CELL), column(COLUMN), column(COLUMN + 2)),
            (1, 6, 5)
        );
        frame(&mut widget, &model, LONG);
        assert!(!is_won(&model), "it doesn't start again by itself");
        assert_eq!(model.borrow().screen, Screen::Game);
    }
    assert_eq!(
        wins.heard().len(),
        1,
        "only the finish that was seen through"
    );
    assert!(widget.try_single_click_move(COLUMN, 5));
    frame(&mut widget, &model, LONG);
    assert!(is_won(&model), "the next move sets it off");
    frame(&mut widget, &model, LONG);
    assert_eq!(wins.heard().len(), 1, "still the same hand");
}

#[test]
fn leaving_while_the_cards_fly_counts_the_win_without_asking() {
    let wins = Wins::listen();
    let (mut widget, model) = widget();
    playing(&mut widget, &model);
    model.borrow_mut().request_new_deal(GameKind::FreeCell);
    assert!(model.borrow().confirm.is_none(), "there is nothing to lose");
    assert_eq!(wins.heard().len(), 1);
    assert_eq!(model.borrow().screen, Screen::Game);
    frame(&mut widget, &model, NOW);
    assert!(widget.animations.is_empty());
    frame(&mut widget, &model, LONG);
    assert_eq!(
        model.borrow().screen,
        Screen::Game,
        "the new hand isn't won"
    );

    playing(&mut widget, &model);
    model.borrow_mut().request_main_menu();
    assert_eq!(model.borrow().screen, Screen::Title);
    assert_eq!(wins.heard().len(), 2);
}

#[test]
fn a_dialog_holds_it_back() {
    let (mut widget, model) = widget();
    deal(&model, false);
    park(&mut widget, &model);
    model.borrow_mut().request_new_deal(GameKind::FreeCell);
    frame(&mut widget, &model, LONG);
    assert!(!is_won(&model));
    model.borrow_mut().cancel_pending_action();
    frame(&mut widget, &model, LONG);
    assert!(is_won(&model));
}

#[test]
fn clicks_do_nothing_and_a_resize_lands_the_cards() {
    let wins = Wins::listen();
    let (mut widget, model) = widget();
    playing(&mut widget, &model);
    let foundation = {
        let m = model.borrow();
        let p = m.session.as_ref().unwrap().piles().get(FOUNDATION);
        Point::new(p.origin_x + p.card_w / 2.0, p.origin_y + p.card_h / 2.0)
    };
    for event in [
        Event::MouseDown {
            pos: foundation,
            button: MouseButton::Left,
            modifiers: Modifiers::default(),
        },
        Event::MouseUp {
            pos: foundation,
            button: MouseButton::Left,
            modifiers: Modifiers::default(),
        },
    ] {
        let result = widget.on_event(&event);
        if matches!(event, Event::MouseDown { .. }) {
            assert!(result == EventResult::Consumed);
        }
    }
    assert!(is_won(&model), "a King stays on its foundation");
    assert!(widget.drag.is_none());

    widget.set_bounds(Rect::new(0.0, 0.0, 700.0, 500.0));
    assert!(widget.animations.is_empty());
    frame(&mut widget, &model, NOW);
    assert_eq!(model.borrow().screen, Screen::Won);
    assert_eq!(wins.heard(), ["freecell"]);
}
