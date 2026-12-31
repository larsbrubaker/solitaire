//! Spider hints: a move that gets the player somewhere, or a stock deal.
//!
//! Progress is a completed run, a face-down card turned up, or two cards
//! of a suit joined without parting two others. When no single move makes
//! progress, a search looks for the fewest moves that lead to it.
//!
//! Following hints never goes in circles: moves on the way to progress
//! leave the count of joined cards alone, so each hint leaves a shorter
//! way to go, and progress is only ever given up for a better kind.
//! Emptying a column is not progress by itself, only a means to it.

use crate::piles::{PileId, PileSet};
use crate::session::{apply_move, Move};

use super::compact::{nearest, rank, suit, Columns, Edge, Found, FACE_DOWN};
use super::hint::{Advice, Hint};
use super::spider::{
    has_complete_run_on_top, is_suited_run, suited_run_len_on_top, SpiderHint, CASCADE_FIRST,
    CASCADE_LAST, N_CASCADES, STOCK,
};

/// Boards the search may remember. Enough to look several moves ahead
/// without the player noticing the wait.
const MAX_BOARDS: usize = 12_000;

/// Stock deal is legal as long as the stock has at least one card
/// per cascade. The classic Spider rule also requires every cascade
/// to be non-empty before a deal; we relax that here because boards
/// where all productive moves are blocked but a cascade or two is
/// empty are otherwise dead-locked even though the stock still has
/// rows to deal. Dealing onto an empty cascade just plants a single
/// face-up card there.
fn stock_deal_legal(piles: &PileSet) -> bool {
    piles.get(STOCK).len() >= N_CASCADES
}

struct HintCandidate {
    completes: bool,
    exposes: bool,
    dst_run_after: usize,
    dst_empty: bool,
    src_x: f64,
    dst_x: f64,
    src_id: PileId,
    dst_id: PileId,
    hint: SpiderHint,
}

/// The hint for the current board: a move that makes progress, else the
/// first of the fewest moves that lead to one, else a stock deal, else
/// `None`.
pub fn best_spider_hint(piles: &PileSet) -> Option<SpiderHint> {
    spider_advice(piles).hint()
}

/// [`best_spider_hint`], telling a dead end from a search cut short.
pub fn spider_advice(piles: &PileSet) -> Advice {
    if let Some(hint) = direct_progress(piles) {
        return Advice::Do(hint);
    }
    match search(piles) {
        Advice::Do(hint) => Advice::Do(hint),
        _ if stock_deal_legal(piles) => Advice::Do(Hint::StockDeal { stock: STOCK }),
        neither => neither,
    }
}

/// The best single move that makes progress.
///
/// Ranking (higher is better, lexicographic):
/// 1. Move completes a K→A suited run on the destination (auto-collapse).
/// 2. Move exposes a face-down card on the source cascade.
/// 3. Suited descending run length on the destination after the move.
/// 4. A destination that has cards, so an empty column stays free.
/// 5. Tie-breaks: leftmost source X, leftmost destination X, then pile ids.
fn direct_progress(piles: &PileSet) -> Option<SpiderHint> {
    let mut cands: Vec<HintCandidate> = Vec::new();
    for src_id in CASCADE_FIRST..=CASCADE_LAST {
        let src = piles.get(src_id);
        let n = src.cards.len();
        if n == 0 {
            continue;
        }
        for start_idx in 0..n {
            if !src.cards[start_idx].face_up {
                continue;
            }
            let tail = &src.cards[start_idx..];
            let take = tail.len();
            if take > 1 && !is_suited_run(tail) {
                continue;
            }
            let head_rank = tail[0].rank;
            for dst_id in CASCADE_FIRST..=CASCADE_LAST {
                if dst_id == src_id {
                    continue;
                }
                let dst = piles.get(dst_id);
                let legal = match dst.top() {
                    None => true,
                    Some(top) => Some(head_rank) == top.rank.next_down(),
                };
                if !legal {
                    continue;
                }
                let exposes = start_idx > 0 && !src.cards[start_idx - 1].face_up;
                let moved_head = &src.cards[start_idx];
                // Net suited-junction delta: a useful move either
                // creates a new suited adjacency at the destination
                // join (moved head is suited with `dst.top()`) without
                // destroying one at the source split (src predecessor
                // was suited with moved head). Cards moved together
                // preserve their internal suited pairs, so only the
                // two junction points matter.
                let created_at_dst = dst.top().is_some_and(|t| {
                    t.face_up
                        && t.suit == moved_head.suit
                        && Some(moved_head.rank) == t.rank.next_down()
                });
                let destroyed_at_src = start_idx > 0 && {
                    let pred = &src.cards[start_idx - 1];
                    pred.face_up
                        && pred.suit == moved_head.suit
                        && Some(moved_head.rank) == pred.rank.next_down()
                };
                let mut m = Move::simple(src_id, take as u8, dst_id);
                if exposes {
                    m = m.with_flip_source();
                }
                let mut sim = piles.clone();
                apply_move(&mut sim, &m);
                let dst_run_after = suited_run_len_on_top(sim.get(dst_id));
                let completes = has_complete_run_on_top(sim.get(dst_id));
                // Filter out moves with no real progress: not a
                // completion, not a face-down reveal, and the suited
                // junction count is no better than before. Catches
                // both the duplicate-parent shuffle (gain 1, lose 1)
                // and the wholesale relocation onto an empty cascade
                // (gain 0, lose 0).
                let junction_delta = (created_at_dst as i32) - (destroyed_at_src as i32);
                if !completes && !exposes && junction_delta <= 0 {
                    continue;
                }
                cands.push(HintCandidate {
                    completes,
                    exposes,
                    dst_run_after,
                    dst_empty: dst.is_empty(),
                    src_x: src.origin_x,
                    dst_x: dst.origin_x,
                    src_id,
                    dst_id,
                    hint: SpiderHint::Move {
                        from: src_id,
                        start_idx,
                        take: take as u8,
                        to: dst_id,
                    },
                });
            }
        }
    }
    cands.sort_by(|a, b| {
        b.completes
            .cmp(&a.completes)
            .then_with(|| b.exposes.cmp(&a.exposes))
            .then_with(|| b.dst_run_after.cmp(&a.dst_run_after))
            .then_with(|| a.dst_empty.cmp(&b.dst_empty))
            .then_with(|| a.src_x.total_cmp(&b.src_x))
            .then_with(|| a.dst_x.total_cmp(&b.dst_x))
            .then_with(|| a.src_id.cmp(&b.src_id))
            .then_with(|| a.dst_id.cmp(&b.dst_id))
    });
    cands.into_iter().next().map(|best| best.hint)
}

/// The ten columns, face-down cards included.
type Tableau = Columns<10, 104>;

/// One tableau move: `take` cards of column `from` onto column `to`.
#[derive(Clone, Copy)]
struct Shift {
    from: usize,
    take: usize,
    to: usize,
}

/// `card` continues the suited run that `on` ends.
fn continues_run(on: u8, card: u8) -> bool {
    on & FACE_DOWN == 0 && suit(on) == suit(card) && rank(card) + 1 == rank(on)
}

/// Look past a board where no single move makes progress.
fn search(piles: &PileSet) -> Advice {
    let columns = (CASCADE_FIRST..=CASCADE_LAST).map(|id| &piles.get(id).cards[..]);
    let Some(root) = Tableau::new(columns) else {
        return Advice::NotFound;
    };
    let path = match nearest(root, MAX_BOARDS, Tableau::key, |_| false, expand) {
        Found::Path(path) => path,
        Found::Exhausted => return Advice::NothingLeft,
        Found::Stopped | Found::Capped => return Advice::NotFound,
    };
    let first = path[0];
    let from = CASCADE_FIRST + first.from as PileId;
    Advice::Do(Hint::Move {
        from,
        start_idx: piles.get(from).cards.len() - first.take,
        take: first.take as u8,
        to: CASCADE_FIRST + first.to as PileId,
    })
}

/// The moves that make progress, as goals, and those that lose nothing.
/// Moves that break up a suited run without mending another are left out:
/// putting the run back together would look like progress.
fn expand(board: &Tableau, edges: &mut Vec<Edge<Tableau, Shift>>) {
    let first_empty = board.first_empty();
    for from in 0..N_CASCADES {
        let col = board.col(from);
        for take in 1..=col.len() {
            let start = col.len() - take;
            let head = col[start];
            if head & FACE_DOWN != 0 || take > 1 && !continues_run(head, col[start + 1]) {
                break;
            }
            let under = start.checked_sub(1).map(|i| col[i]);
            let turns_up = under.is_some_and(|c| c & FACE_DOWN != 0);
            let parts = under.is_some_and(|c| continues_run(c, head));
            for to in (0..N_CASCADES).filter(|&to| to != from) {
                let joins = match board.top(to) {
                    Some(top) if rank(head) + 1 == rank(top) => continues_run(top, head),
                    // One empty column is as good as another, and a whole
                    // column gains nothing by moving to one.
                    None if first_empty == Some(to) && start > 0 => false,
                    _ => continue,
                };
                let goal = turns_up
                    || joins && !parts
                    || joins && rank(col[col.len() - 1]) == 1 && starts_at_king(board.col(to));
                if !goal && joins != parts {
                    continue;
                }
                let mut next = *board;
                next.move_tail(from, take, to);
                edges.push(Edge {
                    mv: Shift { from, take, to },
                    board: next,
                    goal,
                });
            }
        }
    }
}

/// The suited run on top of `col` starts at its King.
fn starts_at_king(col: &[u8]) -> bool {
    let mut at = col.len() - 1;
    while at > 0 && continues_run(col[at - 1], col[at]) {
        at -= 1;
    }
    rank(col[at]) == 13
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::Suit::{self, Hearts, Spades};
    use crate::cards::{Card, Rank};
    use crate::games::spider::Spider;
    use crate::games::GameRules;

    fn board(columns: &[&[(Suit, u8)]]) -> PileSet {
        let slots = Spider::four_suit().pile_layout(crate::session::DEFAULT_PLAYFIELD_RECT);
        let mut piles = PileSet::from_slots(&slots);
        for (i, column) in columns.iter().enumerate() {
            piles.get_mut(CASCADE_FIRST + i as PileId).cards = column
                .iter()
                .map(|&(s, r)| Card::new(s, Rank::from_u8(r).unwrap()).face_up())
                .collect();
        }
        piles
    }

    #[test]
    fn a_move_that_makes_room_for_progress_is_hinted() {
        // The Five of Hearts keeps the Nine of Spades from the Ten. Moving
        // it to the other Six joins nothing, but frees the Nine.
        let mut piles = board(&[&[(Spades, 9), (Hearts, 5)], &[(Spades, 10)], &[(Spades, 6)]]);
        for i in 3..10 {
            piles.get_mut(CASCADE_FIRST + i).cards = vec![Card::new(Spades, Rank::King).face_up()];
        }
        assert_eq!(
            best_spider_hint(&piles),
            Some(Hint::Move {
                from: CASCADE_FIRST,
                start_idx: 1,
                take: 1,
                to: CASCADE_FIRST + 2,
            })
        );
    }

    #[test]
    fn an_empty_column_is_kept_when_another_place_will_do() {
        let mut piles = board(&[&[], &[(Hearts, 2), (Hearts, 6)], &[(Spades, 7)]]);
        piles.get_mut(CASCADE_FIRST + 1).cards[0].face_up = false;
        let Some(Hint::Move { from, to, .. }) = best_spider_hint(&piles) else {
            panic!("a face-down card can be turned up");
        };
        assert_eq!((from, to), (CASCADE_FIRST + 1, CASCADE_FIRST + 2));
    }
}
