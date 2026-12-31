//! Makes and proves the lists of winnable Klondike deals.
//!
//! A deal counts as winnable only when `klondike_solver` finds a line of
//! play and that line replays to a win through `GameSession`, whose rules
//! check every move. See `docs/winnable-seeds.md`.

use rand::rngs::StdRng;
use rand::{RngCore, SeedableRng};
use web_time::{Duration, Instant};

use super::klondike::{Klondike, STOCK};
use super::klondike_solver::{solve_line, SolveResult, SolverBudget};
use super::seed_lists::{self, Recipe};
use super::winnable_seeds::klondike_seeds;
use super::GameRules;
use crate::session::GameSession;

/// Where the random seeds to try begin; the n-th is always the same.
const START: u64 = 3;

/// Moves tried per deal. No clock, so every machine makes the same list.
const MAX_NODES: u64 = 3_000_000;

/// Solve the deal and play the solution. `Won` means it was seen to win.
fn prove(draw_count: u8, seed: u64, max_nodes: u64) -> SolveResult {
    let mut s = GameSession::new(Klondike::with_draw_count(draw_count), seed);
    let budget = SolverBudget::from_duration(Duration::from_secs(3_600), max_nodes, draw_count);
    let (result, line) = solve_line(&s.piles, budget);
    if result == SolveResult::Won {
        for (i, m) in line.iter().enumerate() {
            // The rules allow a short draw; a player's click takes the full count.
            if m.from == STOCK || m.to == STOCK {
                let click = s.rules.on_pile_click(&s.piles, STOCK);
                assert_eq!(click, [*m], "seed {seed}: move {i} is not a click");
            }
            assert!(s.try_apply(*m), "seed {seed}: move {i} is illegal: {m:?}");
        }
        assert!(s.is_won(), "seed {seed}: the line doesn't win");
    }
    result
}

/// How many random deals different budgets solve, and how fast.
/// `cargo test --release -p solitaire-core sample_klondike -- --ignored --nocapture`
#[test]
#[ignore]
fn sample_klondike_yield() {
    for max_nodes in [30_000, 300_000, 3_000_000] {
        let mut rng = StdRng::seed_from_u64(START);
        let started = Instant::now();
        let (mut won, mut lost, mut unknown) = (0, 0, 0);
        while won + lost + unknown < 60 && started.elapsed() < Duration::from_secs(30) {
            match prove(3, rng.next_u64(), max_nodes) {
                SolveResult::Won => won += 1,
                SolveResult::Exhausted => lost += 1,
                SolveResult::Timeout => unknown += 1,
            }
        }
        println!(
            "{max_nodes} nodes: {won} won, {lost} lost, {unknown} unknown in {:?}",
            started.elapsed()
        );
    }
}

/// Make the draw-3 list. One thread, about 50 MB.
/// `cargo test --release -p solitaire-core make_klondike -- --ignored --nocapture`
#[test]
#[ignore]
fn make_klondike_draw3_list() {
    let recipe = Recipe {
        name: "klondike_draw3",
        start: START,
        target: 1_000,
        run: Duration::from_secs(600),
    };
    seed_lists::make(&recipe, |seed| prove(3, seed, MAX_NODES));
}

fn unproven(draw_count: u8, seeds: &[u64]) -> Vec<u64> {
    seed_lists::unproven(&format!("draw {draw_count}"), seeds, |seed| {
        prove(draw_count, seed, MAX_NODES) == SolveResult::Won
    })
}

/// `cargo test --release -p solitaire-core every_shipped_draw3 -- --ignored --nocapture --test-threads=1`
#[test]
#[ignore]
fn every_shipped_draw3_seed_is_winnable_first_half() {
    let seeds = klondike_seeds(3);
    assert!(unproven(3, &seeds[..seeds.len() / 2]).is_empty());
}

#[test]
#[ignore]
fn every_shipped_draw3_seed_is_winnable_second_half() {
    let seeds = klondike_seeds(3);
    assert!(unproven(3, &seeds[seeds.len() / 2..]).is_empty());
}

/// Only reports: that list was made with a larger budget, and a seed the
/// solver gives up on may still be winnable.
#[test]
#[ignore]
fn report_the_shipped_draw1_seeds() {
    unproven(1, &klondike_seeds(1));
}

/// A few of each list, so that a changed deal, rule or draw shows up in
/// the everyday tests.
#[test]
fn some_shipped_klondike_seeds_still_win() {
    for draw_count in [1, 3] {
        let seeds = klondike_seeds(draw_count);
        let quick = seeds
            .iter()
            .filter(|&&seed| prove(draw_count, seed, 5_000) == SolveResult::Won)
            .take(5);
        assert_eq!(quick.count(), 5, "draw {draw_count}");
    }
}
