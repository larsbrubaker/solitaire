//! In-process Klondike solver — iterative DFS + transposition
//! table. Generates legal moves
//! for the four families (tableau→tableau, tableau→foundation,
//! waste→tableau / waste→foundation, stock click), prioritises
//! face-down exposure + foundation progression, and uses
//! `apply_move` directly so it doesn't drift from the live game's
//! rules. Makes the bundled winnable lists: draw 1 through the
//! Debug → Generate Seed Games window, draw 3 through
//! `klondike_seed_tests.rs`.
//!
//! It never moves a card back off a foundation, so `Exhausted` means
//! "not winnable this way" rather than unwinnable. `Won` comes with
//! its moves and can be replayed.
//!
//! Solves 1-draw and 3-draw Klondike, as `SolverBudget::draw_count`
//! says; it must match the dealt session's.
//! Per Solvitaire's published winnability numbers, ~82 % of
//! 1-draw deals are winnable and the solver classifies most of
//! them under a second; the long tail caps at the caller's
//! deadline + node budget.

use crate::cards::{Card, Rank};
use crate::piles::{PileId, PileSet};
use crate::session::{apply_move, revert_move, Move};

use super::compact::{code, hash, KeySet};

const STOCK: PileId = 0;
const WASTE: PileId = 1;
const FOUND_FIRST: PileId = 2;
const FOUND_LAST: PileId = 5;
const TABLEAU_FIRST: PileId = 6;
const TABLEAU_LAST: PileId = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolveResult {
    Won,
    Exhausted,
    Timeout,
}

#[derive(Clone, Copy, Debug)]
pub struct SolverBudget {
    pub deadline: web_time::Instant,
    pub max_nodes: u64,
    pub draw_count: u8,
}

impl SolverBudget {
    pub fn from_duration(duration: std::time::Duration, max_nodes: u64, draw_count: u8) -> Self {
        Self {
            deadline: web_time::Instant::now() + duration,
            max_nodes,
            draw_count,
        }
    }
}

pub fn solve(piles: &PileSet, budget: SolverBudget) -> SolveResult {
    solve_line(piles, budget).0
}

/// [`solve`], with the moves that win from `piles` when it says `Won`.
///
/// Searches one table, making moves and taking them back, so that a line
/// thousands of moves deep costs little more than its list of moves.
pub fn solve_line(piles: &PileSet, budget: SolverBudget) -> (SolveResult, Vec<Move>) {
    let mut table = piles.clone();
    if is_won(&table) {
        return (SolveResult::Won, Vec::new());
    }
    let mut visited: KeySet = KeySet::default();
    visited.insert(table_key(&table));
    let mut stack = vec![Frame {
        made: None,
        left: moves_to_try(&table, budget.draw_count),
    }];

    let mut nodes = 0u64;
    while let Some(frame) = stack.last_mut() {
        let Some(m) = frame.left.pop() else {
            if let Some(made) = frame.made {
                revert_move(&mut table, &made);
            }
            stack.pop();
            continue;
        };
        nodes += 1;
        if nodes > budget.max_nodes
            || nodes & 4095 == 0 && web_time::Instant::now() >= budget.deadline
        {
            return (SolveResult::Timeout, Vec::new());
        }
        apply_move(&mut table, &m);
        if is_won(&table) {
            let line = stack.iter().filter_map(|f| f.made).chain([m]).collect();
            return (SolveResult::Won, line);
        }
        if !visited.insert(table_key(&table)) {
            revert_move(&mut table, &m);
            continue;
        }
        stack.push(Frame {
            made: Some(m),
            left: moves_to_try(&table, budget.draw_count),
        });
    }
    (SolveResult::Exhausted, Vec::new())
}

/// One table on the line being tried.
struct Frame {
    /// The move that led here; `None` for the first table.
    made: Option<Move>,
    /// Moves still to try from here, best last.
    left: Vec<Move>,
}

fn moves_to_try(table: &PileSet, draw_count: u8) -> Vec<Move> {
    let mut moves = generate_ordered_moves(table, draw_count);
    moves.reverse();
    moves.shrink_to_fit();
    moves
}

fn is_won(piles: &PileSet) -> bool {
    for fid in FOUND_FIRST..=FOUND_LAST {
        if piles.get(fid).cards.len() != 13 {
            return false;
        }
    }
    true
}

/// A key for the whole table, the order of its piles included.
fn table_key(piles: &PileSet) -> u64 {
    piles.iter().fold(0, |key: u64, pile| {
        let mut cards = [0u8; 52];
        for (byte, card) in cards.iter_mut().zip(&pile.cards) {
            *byte = code(card);
        }
        key.rotate_left(9) ^ hash(&cards[..pile.cards.len().min(52)])
    })
}

fn alt_color_descending(top: &Card, cand: &Card) -> bool {
    top.suit.color() != cand.suit.color() && Some(cand.rank) == top.rank.next_down()
}

fn same_suit_ascending(top: &Card, cand: &Card) -> bool {
    top.suit == cand.suit && Some(cand.rank) == top.rank.next_up()
}

fn is_valid_run(cards: &[Card]) -> bool {
    if cards.iter().any(|c| !c.face_up) {
        return false;
    }
    for w in cards.windows(2) {
        if !alt_color_descending(&w[0], &w[1]) {
            return false;
        }
    }
    true
}

fn legal_to_foundation(piles: &PileSet, card: &Card) -> Option<PileId> {
    for fid in FOUND_FIRST..=FOUND_LAST {
        let f = piles.get(fid);
        match f.top() {
            None => {
                if card.rank == Rank::Ace {
                    return Some(fid);
                }
            }
            Some(top) => {
                if same_suit_ascending(top, card) {
                    return Some(fid);
                }
            }
        }
    }
    None
}

fn generate_ordered_moves(piles: &PileSet, draw_count: u8) -> Vec<Move> {
    let mut scored: Vec<(i32, Move)> = Vec::new();

    // 1) Tableau-top → foundation.
    for tid in TABLEAU_FIRST..=TABLEAU_LAST {
        let pile = piles.get(tid);
        let Some(top) = pile.top() else { continue };
        if !top.face_up {
            continue;
        }
        if let Some(fid) = legal_to_foundation(piles, top) {
            let exposes = pile.cards.len() > 1 && !pile.cards[pile.cards.len() - 2].face_up;
            let mut m = Move::simple(tid, 1, fid);
            if exposes {
                m = m.with_flip_source();
            }
            // Foundation moves are nearly always good — high score
            // so the DFS commits to them first.
            scored.push((2000, m));
        }
    }

    // 2) Waste top → foundation.
    {
        let waste = piles.get(WASTE);
        if let Some(top) = waste.top() {
            if let Some(fid) = legal_to_foundation(piles, top) {
                scored.push((1900, Move::simple(WASTE, 1, fid)));
            }
        }
    }

    // 3) Tableau face-up run → tableau (alt-color descending).
    for src_id in TABLEAU_FIRST..=TABLEAU_LAST {
        let src = piles.get(src_id);
        let n = src.cards.len();
        for start_idx in 0..n {
            if !src.cards[start_idx].face_up {
                continue;
            }
            let tail = &src.cards[start_idx..];
            if !is_valid_run(tail) {
                continue;
            }
            let take = tail.len();
            let head = &tail[0];
            let exposes = start_idx > 0 && !src.cards[start_idx - 1].face_up;
            let empties = start_idx == 0;
            for dst_id in TABLEAU_FIRST..=TABLEAU_LAST {
                if dst_id == src_id {
                    continue;
                }
                let dst = piles.get(dst_id);
                let legal = match dst.top() {
                    None => head.rank == Rank::King,
                    Some(top) => top.face_up && alt_color_descending(top, head),
                };
                if !legal {
                    continue;
                }
                // Skip moving a King-led full column into another
                // empty column — pure shuffle.
                if empties && dst.is_empty() && head.rank == Rank::King {
                    continue;
                }
                let mut score = 0i32;
                if exposes {
                    score += 1000;
                }
                score += take as i32 * 3;
                let mut m = Move::simple(src_id, take as u8, dst_id);
                if exposes {
                    m = m.with_flip_source();
                }
                scored.push((score, m));
            }
        }
    }

    // 4) Waste top → tableau.
    {
        let waste = piles.get(WASTE);
        if let Some(top) = waste.top() {
            for dst_id in TABLEAU_FIRST..=TABLEAU_LAST {
                let dst = piles.get(dst_id);
                let legal = match dst.top() {
                    None => top.rank == Rank::King,
                    Some(dt) => dt.face_up && alt_color_descending(dt, top),
                };
                if legal {
                    scored.push((500, Move::simple(WASTE, 1, dst_id)));
                }
            }
        }
    }

    // 5) Stock click — last priority because it doesn't change
    // piles' face-up content, just shuffles stock↔waste.
    scored.sort_by_key(|b| std::cmp::Reverse(b.0));
    let mut out: Vec<Move> = scored.into_iter().map(|(_, m)| m).collect();

    let stock = piles.get(STOCK);
    let waste = piles.get(WASTE);
    if !stock.is_empty() {
        let n = (stock.len() as u8).min(draw_count.max(1));
        out.push(
            Move::simple(STOCK, n, WASTE)
                .with_flip_moved()
                .with_reverse(),
        );
    } else if !waste.is_empty() {
        out.push(
            Move::simple(WASTE, waste.cards.len() as u8, STOCK)
                .with_flip_moved()
                .with_reverse(),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::klondike::Klondike;
    use crate::session::GameSession;

    #[test]
    fn solver_recognises_pre_won_board() {
        let mut s = GameSession::new(Klondike::with_draw_count(1), 1);
        for fid in FOUND_FIRST..=FOUND_LAST {
            s.piles.get_mut(fid).cards.clear();
            for _ in 0..13 {
                s.piles.get_mut(fid).cards.push(crate::cards::Card::new(
                    crate::cards::Suit::Spades,
                    Rank::King,
                ));
            }
        }
        let budget = SolverBudget::from_duration(std::time::Duration::from_millis(50), 1_000, 1);
        assert_eq!(solve(&s.piles, budget), SolveResult::Won);
    }
}
