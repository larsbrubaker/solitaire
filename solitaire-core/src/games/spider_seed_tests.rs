//! Makes and proves the lists of winnable Spider deals.
//!
//! A deal counts as winnable only when `spider_solver` finds a line of play
//! and that line replays to a win through `GameSession`, whose rules check
//! every move. See `docs/winnable-seeds.md`.

use rand::rngs::StdRng;
use rand::{RngCore, SeedableRng};
use web_time::{Duration, Instant};

use super::klondike_solver::SolveResult;
use super::seed_lists::{self, Recipe};
use super::spider::{Spider, STOCK};
use super::spider_solver::{Search, TRIES};
use super::winnable_seeds::spider_seeds;
use super::GameRules;
use crate::cards::Suit;
use crate::session::GameSession;

/// Where the random seeds to try begin; the n-th is always the same.
const START: u64 = 5;

/// Solve the deal and play the solution. `true` means it was seen to win.
fn prove(search: &mut Search, suits: u8, seed: u64, tries: usize) -> bool {
    let mut s = GameSession::new(Spider::new(suits), seed);
    let Some(line) = search.solve_within(&s.piles, tries) else {
        return false;
    };
    for (i, turn) in line.into_iter().enumerate() {
        // The rules allow any one card of a deal; a player's click deals the row.
        let click = s.rules.on_pile_click(&s.piles, STOCK);
        assert!(
            if turn[0].from == STOCK {
                turn == click
            } else {
                turn.len() == 1
            },
            "{suits} suits, seed {seed}: turn {i} is not one a player can make: {turn:?}"
        );
        let applied = s.try_apply_batch_recording(turn.clone());
        let applied: Vec<_> = applied.into_iter().flatten().map(|r| r.m).collect();
        assert!(
            applied.starts_with(&turn),
            "{suits} suits, seed {seed}: turn {i} is illegal: {turn:?}"
        );
    }
    assert!(
        s.is_won(),
        "{suits} suits, seed {seed}: the line doesn't win"
    );
    true
}

/// How many random deals each number of tries solves, and how fast.
/// `cargo test --release -p solitaire-core sample_spider -- --ignored --nocapture`
#[test]
#[ignore]
fn sample_spider_yield() {
    let mut search = Search::default();
    for suits in [1, 2, 4] {
        for tries in 1..=TRIES.len() {
            let mut rng = StdRng::seed_from_u64(START + 1);
            let started = Instant::now();
            let (mut won, mut tried) = (0, 0);
            while tried < 100 && started.elapsed() < Duration::from_secs(30) {
                won += usize::from(prove(&mut search, suits, rng.next_u64(), tries));
                tried += 1;
            }
            println!(
                "{suits} suits, {tries} tries: {won} of {tried} won in {:?}",
                started.elapsed()
            );
            if won == tried {
                break;
            }
        }
    }
}

/// Make the three lists. One thread, about 100 MB.
/// `cargo test --release -p solitaire-core make_spider -- --ignored --nocapture --test-threads=1`
#[test]
#[ignore]
fn make_spider_lists() {
    let mut search = Search::default();
    for (suits, name) in [
        (1, "spider_1suit"),
        (2, "spider_2suit"),
        (4, "spider_4suit"),
    ] {
        let recipe = Recipe {
            name,
            start: START,
            target: 1_000,
            run: Duration::from_secs(600),
        };
        seed_lists::make(&recipe, |seed| {
            if prove(&mut search, suits, seed, TRIES.len()) {
                SolveResult::Won
            } else {
                SolveResult::Timeout
            }
        });
    }
}

fn prove_again(suits: u8, seeds: &[u64]) {
    let mut search = Search::default();
    let unproven = seed_lists::unproven(&format!("{suits} suits"), seeds, |seed| {
        prove(&mut search, suits, seed, TRIES.len())
    });
    assert!(unproven.is_empty());
}

/// `cargo test --release -p solitaire-core every_shipped_spider -- --ignored --nocapture --test-threads=1`
#[test]
#[ignore]
fn every_shipped_spider_seed_is_winnable_1_suit() {
    prove_again(1, &spider_seeds(1));
}

#[test]
#[ignore]
fn every_shipped_spider_seed_is_winnable_2_suits() {
    prove_again(2, &spider_seeds(2));
}

/// The 4-suit list takes longer, so it comes in quarters.
fn prove_quarter(quarter: usize) {
    let seeds = spider_seeds(4);
    let n = seeds.len();
    prove_again(4, &seeds[n * quarter / 4..n * (quarter + 1) / 4]);
}

#[test]
#[ignore]
fn every_shipped_spider_seed_is_winnable_4_suits_part_1() {
    prove_quarter(0);
}

#[test]
#[ignore]
fn every_shipped_spider_seed_is_winnable_4_suits_part_2() {
    prove_quarter(1);
}

#[test]
#[ignore]
fn every_shipped_spider_seed_is_winnable_4_suits_part_3() {
    prove_quarter(2);
}

#[test]
#[ignore]
fn every_shipped_spider_seed_is_winnable_4_suits_part_4() {
    prove_quarter(3);
}

/// A few of each list, so that a changed deal or rule shows up in the
/// everyday tests.
#[test]
fn some_shipped_spider_seeds_still_win() {
    let mut search = Search::default();
    for suits in [1, 2, 4] {
        let seeds = spider_seeds(suits);
        let quick = seeds
            .iter()
            .take(30)
            .filter(|&&seed| prove(&mut search, suits, seed, 1))
            .take(3);
        assert_eq!(quick.count(), 3, "{suits} suits");
    }
}

/// One list serves all four suits: the suit only changes the faces.
#[test]
fn the_one_suit_deal_is_the_same_in_every_suit() {
    let ranks = |suit, seed| -> Vec<Vec<_>> {
        let s = GameSession::new(Spider::one_suit_of(suit), seed);
        let cards = |p: &crate::piles::Pile| {
            assert!(p.cards.iter().all(|c| c.suit == suit));
            p.cards.iter().map(|c| (c.rank, c.face_up)).collect()
        };
        s.piles.iter().map(cards).collect()
    };
    for &seed in spider_seeds(1).iter().take(20) {
        let spades = ranks(Suit::Spades, seed);
        for suit in [Suit::Hearts, Suit::Diamonds, Suit::Clubs] {
            assert_eq!(ranks(suit, seed), spades);
        }
    }
}
