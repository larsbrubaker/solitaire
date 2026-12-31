//! Following the hints gets somewhere, in every game that has them: they
//! never lead back to a board already seen, and they end in a win or in
//! being told there is nothing left to do.

use std::collections::HashSet;

use web_time::{Duration, Instant};

use super::freecell::FreeCell;
use super::freecell_hint::FreeCellHinter;
use super::hint::{Advice, Hint};
use super::klondike::Klondike;
use super::klondike_hint::KlondikeHinter;
use super::spider::{best_spider_hint, Spider};
use super::GameRules;
use crate::cards::Card;
use crate::session::{apply_move, GameSession, Move};

/// Do what the hint says, the way the player would.
fn follow<R: GameRules>(s: &mut GameSession<R>, hint: Hint) {
    match hint {
        Hint::Move {
            from,
            start_idx,
            take,
            to,
        } => {
            let cards = &s.piles.get(from).cards;
            assert_eq!(start_idx + take as usize, cards.len(), "the whole tail");
            let mut m = Move::simple(from, take, to);
            if start_idx > 0 && !cards[start_idx - 1].face_up {
                m = m.with_flip_source();
            }
            assert!(s.try_apply(m), "a hint must be legal: {hint:?}");
        }
        Hint::StockDeal { stock } => {
            let moves = s.rules.on_pile_click(&s.piles, stock);
            assert!(s.try_apply_batch(moves), "the stock can be clicked");
        }
    }
}

#[derive(Default)]
struct Tally {
    games: usize,
    won: usize,
    hints: usize,
    slowest: Duration,
    /// Games given up although a take-back would have helped, and games
    /// where the search hit its limit.
    missed: usize,
    /// Games in which a hint took a card back off a foundation.
    took_back: usize,
    gave_up: usize,
    /// Time spent on all hints together.
    total: Duration,
}

fn follow_to_the_end<R: GameRules>(
    mut s: GameSession<R>,
    tally: &mut Tally,
    mut hint: impl FnMut(&GameSession<R>) -> Option<Hint>,
) -> GameSession<R> {
    let seed = s.seed;
    let mut seen: HashSet<Vec<Vec<Card>>> = HashSet::new();
    loop {
        let board = s.piles.iter().map(|p| p.cards.clone()).collect();
        assert!(seen.insert(board), "seed {seed}: the hints go in circles");
        assert!(seen.len() < 3_000, "seed {seed}: the hints never end");
        let started = Instant::now();
        let next = hint(&s);
        let took = started.elapsed();
        tally.slowest = tally.slowest.max(took);
        tally.total += took;
        let Some(next) = next.filter(|_| !s.is_won()) else {
            break;
        };
        tally.hints += 1;
        follow(&mut s, next);
    }
    tally.games += 1;
    tally.won += usize::from(s.is_won());
    s
}

fn klondike(draw_count: u8, seeds: std::ops::Range<u64>) -> Tally {
    let mut tally = Tally::default();
    for seed in seeds {
        let mut hinter = KlondikeHinter::default();
        let (mut gave_up, mut took_back) = (0, false);
        let s = GameSession::new(Klondike::with_draw_count(draw_count), seed);
        let s = follow_to_the_end(s, &mut tally, |s| {
            let advice = hinter.hint(&s.rules, &s.piles);
            gave_up += usize::from(advice == Advice::NotFound);
            took_back |= matches!(advice, Advice::Do(Hint::Move { from: 2..=5, .. }));
            advice.hint()
        });
        tally.gave_up += gave_up;
        tally.took_back += usize::from(took_back);
        if !s.is_won() {
            tally.missed += usize::from(take_back_helps(&s));
        }
    }
    tally
}

/// Whether taking one card back off a foundation makes room at once for a
/// card of the stock or waste, or for a run that lies on a face-down card.
/// Written against the rules alone, to check the search.
fn take_back_helps(s: &GameSession<Klondike>) -> bool {
    let (stock, waste, foundations, columns) = (0u8, 1u8, 2..=5u8, 6..=12u8);
    // Every card the stock can bring to the top of the waste.
    let mut tables = Vec::new();
    let mut talon = GameSession::new(Klondike::with_draw_count(s.rules.draw_count), 0);
    talon.piles = s.piles.clone();
    for _ in 0..60 {
        tables.push(talon.piles.clone());
        let moves = talon.rules.on_pile_click(&talon.piles, stock);
        if moves.is_empty() || !talon.try_apply_batch(moves) {
            break;
        }
    }
    tables.iter().any(|table| {
        foundations.clone().any(|foundation| {
            columns.clone().any(|column| {
                let back = Move::simple(foundation, 1, column);
                if table.get(foundation).is_empty() || !s.rules.legal_move(table, &back) {
                    return false;
                }
                let mut after = table.clone();
                apply_move(&mut after, &back);
                let play = Move::simple(waste, 1, column);
                if !after.get(waste).is_empty() && s.rules.legal_move(&after, &play) {
                    return true;
                }
                columns.clone().filter(|&from| from != column).any(|from| {
                    let cards = &after.get(from).cards;
                    let run = cards.iter().filter(|c| c.face_up).count();
                    let m = Move::simple(from, run as u8, column);
                    run < cards.len() && s.rules.legal_move(&after, &m)
                })
            })
        })
    })
}

fn spider(suits: u8, seeds: std::ops::Range<u64>) -> Tally {
    let mut tally = Tally::default();
    for seed in seeds {
        let s = GameSession::new(Spider::new(suits), seed);
        follow_to_the_end(s, &mut tally, |s| best_spider_hint(&s.piles));
    }
    tally
}

#[test]
fn klondike_hints_end_without_going_in_circles() {
    for draw_count in [1, 3] {
        let tally = klondike(draw_count, 0..100);
        assert!(tally.won > 0, "draw {draw_count}: hints win some deals");
        assert_eq!(tally.missed, 0, "draw {draw_count}: a way on was missed");
        assert!(tally.took_back > 0, "draw {draw_count}: cards come back");
    }
}

/// Found in review: these deals ended in "no useful moves" with a way on.
/// The first needs a card back off a foundation; the second was dealt with
/// draw three.
#[test]
fn klondike_hints_get_past_two_former_dead_ends() {
    let tally = klondike(1, 4..5);
    assert_eq!((tally.missed, tally.took_back), (0, 1));
    assert_eq!(klondike(3, 6..7).missed, 0);
}

#[test]
fn spider_hints_end_without_going_in_circles() {
    for suits in [1, 2, 4] {
        spider(suits, 0..5);
    }
}

#[test]
fn freecell_hints_win_microsoft_deals() {
    let mut tally = Tally::default();
    for deal in 1..=20 {
        let mut hinter = FreeCellHinter::default();
        let s = GameSession::new(FreeCell::with_ms_game_number(deal), u64::from(deal));
        follow_to_the_end(s, &mut tally, |s| hinter.hint(&s.piles).hint());
    }
    assert_eq!(tally.won, tally.games, "every one of these can be won");
}

/// How long hints take and how far they get. Run alone, in release:
/// `cargo test --release -p solitaire-core measure_hints -- --ignored --nocapture`
#[test]
#[ignore]
fn measure_hints() {
    let show = |name: &str, t: Tally| {
        println!(
            "{name}: {} of {} won, {} hints, {:?} on average, slowest {:?}, \
             {} missed a take-back, {} took one, {} gave up",
            t.won,
            t.games,
            t.hints,
            t.total / (t.hints as u32).max(1),
            t.slowest,
            t.missed,
            t.took_back,
            t.gave_up
        );
    };
    for draw_count in [1, 3] {
        show(
            &format!("Klondike draw {draw_count}"),
            klondike(draw_count, 0..3_000),
        );
    }
    for suits in [1, 2, 4] {
        show(&format!("Spider {suits} suits"), spider(suits, 0..40));
    }
}
