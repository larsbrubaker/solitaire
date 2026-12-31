//! Looks for a winning line of play for a Spider deal, to make and prove
//! the bundled lists of winnable deals. `SPEC_SPIDER_SOLVER.md` tells how
//! it got its shape.
//!
//! It sees all cards, face down ones too, and searches the game one stock
//! deal at a time. Between two deals it always goes on from the best
//! looking board so far. Then it deals onto the best of all the boards it
//! saw and starts again from those. A failed search says nothing about the
//! deal; a win comes with its moves and can be replayed.

use std::collections::BinaryHeap;

use super::compact::{rank, suit, Columns, KeySet, FACE_DOWN};
use super::spider::{CASCADE_FIRST, CASCADE_LAST, N_CASCADES, STOCK};
use crate::piles::PileSet;
use crate::session::Move;

/// One thing the player does: a move, or the ten of a stock deal, as
/// `try_apply_batch` takes them. Finished suits leave by themselves.
pub type Turn = Vec<Move>;

/// How a board is judged; higher is better.
#[derive(Clone, Copy, Debug)]
pub(super) struct Weights {
    /// For each card still face down.
    down: i32,
    /// For a card on the next higher one of its suit.
    suited: i32,
    /// For a card on the next higher one of another suit.
    ranked: i32,
    /// For a card on any other.
    broken: i32,
    /// For each empty column.
    empty: i32,
    /// For each suit put away, besides its 12 suited cards.
    done: i32,
    /// For each column without cards face down.
    open: i32,
}

/// How hard to try. No clock, so every machine finds the same.
#[derive(Clone, Copy, Debug)]
pub(super) struct Effort {
    /// Different boards to look at between two deals.
    boards: usize,
    /// Boards to deal onto.
    kept: usize,
}

/// A deal of cards takes the place of a move.
const DEAL: u8 = 0;

#[derive(Clone, Copy)]
struct Step {
    from: u8,
    /// Cards moved, or [`DEAL`].
    take: u8,
    to: u8,
}

const DEAL_STEP: Step = Step {
    from: 0,
    take: DEAL,
    to: 0,
};

#[derive(Clone, Copy)]
struct Board {
    columns: Columns<N_CASCADES, 104>,
    done: u8,
}

struct Node {
    board: Board,
    parent: u32,
    step: Step,
}

impl Board {
    /// Take finished suits away and turn up the card below.
    fn collapse(&mut self, i: usize) {
        let column = self.columns.col(i);
        if column.len() >= 13 && run_length(column) == 13 {
            for _ in 0..13 {
                self.columns.pop(i);
            }
            self.done += 1;
            self.turn_up(i);
        }
    }

    fn turn_up(&mut self, i: usize) {
        if let Some(card) = self.columns.top(i) {
            if card & FACE_DOWN != 0 {
                self.columns.pop(i);
                self.columns.push(i, card & !FACE_DOWN);
            }
        }
    }

    fn after(&self, step: Step, row: &[u8]) -> Self {
        let mut next = *self;
        if step.take == DEAL {
            for (i, &card) in row.iter().enumerate() {
                next.columns.push(i, card);
                next.collapse(i);
            }
        } else {
            let (from, to) = (step.from as usize, step.to as usize);
            next.columns.move_tail(from, step.take as usize, to);
            next.turn_up(from);
            next.collapse(to);
        }
        next
    }

    fn score(&self, w: &Weights) -> i32 {
        let mut score = i32::from(self.done) * (w.done + 12 * w.suited);
        for i in 0..N_CASCADES {
            let column = self.columns.col(i);
            let down = column.iter().take_while(|&&c| c & FACE_DOWN != 0).count();
            score += down as i32 * w.down;
            if down == 0 {
                score += w.open;
            }
            if column.is_empty() {
                score += w.empty;
            }
            for pair in column[down..].windows(2) {
                score += if pair[0] == pair[1] + 1 {
                    w.suited
                } else if rank(pair[0]) == rank(pair[1]) + 1 {
                    w.ranked
                } else {
                    w.broken
                };
            }
        }
        score
    }

    /// The moves worth looking at.
    fn steps(&self, out: &mut Vec<Step>) {
        out.clear();
        let first_empty = self.columns.first_empty();
        for from in 0..N_CASCADES {
            let column = self.columns.col(from);
            let run = run_length(column);
            for take in 1..=run {
                let head = column[column.len() - take];
                for to in 0..N_CASCADES {
                    let fits = match self.columns.top(to) {
                        Some(top) => to != from && rank(top) == rank(head) + 1,
                        // One empty column is like another, and a whole
                        // column gains nothing by moving there.
                        None => Some(to) == first_empty && take < column.len(),
                    };
                    if fits {
                        out.push(Step {
                            from: from as u8,
                            take: take as u8,
                            to: to as u8,
                        });
                    }
                }
            }
        }
    }
}

/// How many cards at the end of a column can move together.
fn run_length(column: &[u8]) -> usize {
    if column.is_empty() {
        return 0;
    }
    1 + column
        .windows(2)
        .rev()
        .take_while(|pair| {
            pair[0] == pair[1] + 1 && suit(pair[0]) == suit(pair[1]) && pair[1] & FACE_DOWN == 0
        })
        .count()
}

/// What to try on a deal, one after the other: most deals fall to the first
/// and cheapest. The weights were found by trying random changes on deals
/// that aren't on the lists; each of the three wins some the others don't.
pub(super) const TRIES: [(Effort, Weights); 4] = [
    (
        Effort {
            boards: 10_000,
            kept: 300,
        },
        WEIGHTS[0],
    ),
    (
        Effort {
            boards: 100_000,
            kept: 500,
        },
        WEIGHTS[0],
    ),
    (
        Effort {
            boards: 100_000,
            kept: 500,
        },
        WEIGHTS[1],
    ),
    (
        Effort {
            boards: 100_000,
            kept: 500,
        },
        WEIGHTS[2],
    ),
];

const WEIGHTS: [Weights; 3] = [
    Weights {
        down: -14,
        suited: 12,
        ranked: -14,
        broken: -9,
        empty: 7,
        done: 70,
        open: 30,
    },
    Weights {
        down: -30,
        suited: 9,
        ranked: -14,
        broken: -10,
        empty: 7,
        done: 130,
        open: 82,
    },
    Weights {
        down: -12,
        suited: 10,
        ranked: -4,
        broken: -11,
        empty: -1,
        done: 30,
        open: 18,
    },
];

/// The tables of a search. They are large, so searching many deals with the
/// same ones keeps memory in bounds.
#[derive(Default)]
pub struct Search {
    nodes: Vec<Node>,
    /// Keys of the boards seen since the last deal.
    seen: KeySet,
    /// Boards to go on from, the best on top.
    open: BinaryHeap<(i32, u32)>,
    /// All boards seen since the last deal.
    scores: Vec<(i32, u32)>,
}

impl Search {
    /// A line that wins from `piles`, if one of the [`TRIES`] finds it.
    pub fn solve(&mut self, piles: &PileSet) -> Option<Vec<Turn>> {
        self.solve_within(piles, TRIES.len())
    }

    /// [`Self::solve`] with only the first few tries.
    pub(super) fn solve_within(&mut self, piles: &PileSet, tries: usize) -> Option<Vec<Turn>> {
        TRIES[..tries]
            .iter()
            .find_map(|(effort, weights)| self.run(piles, *effort, weights))
    }

    /// Search from a fresh deal, or any board, for a line that wins.
    fn run(&mut self, piles: &PileSet, effort: Effort, w: &Weights) -> Option<Vec<Turn>> {
        let columns =
            Columns::new((CASCADE_FIRST..=CASCADE_LAST).map(|id| &piles.get(id).cards[..]))?;
        let mut done = 0;
        for pile in piles.iter().take(STOCK as usize) {
            done += u8::from(pile.cards.len() == 13);
        }
        let stock: Vec<u8> = piles
            .get(STOCK)
            .cards
            .iter()
            .rev()
            .map(|c| super::compact::code(c) & !FACE_DOWN)
            .collect();
        if done == 8 {
            return Some(Vec::new());
        }

        let Self {
            nodes,
            seen,
            open,
            scores,
        } = self;
        nodes.clear();
        let rows = stock.len() / N_CASCADES;
        nodes.reserve_exact((rows + 1) * (effort.boards + effort.kept) + 1);
        seen.reserve(effort.boards + effort.kept);
        open.reserve(effort.boards + effort.kept);
        scores.reserve(effort.boards + effort.kept);
        nodes.push(Node {
            board: Board { columns, done },
            parent: 0,
            step: DEAL_STEP,
        });
        let mut steps = Vec::new();
        let mut rows = stock.as_chunks::<N_CASCADES>().0.iter();
        let mut begin = 0;
        loop {
            seen.clear();
            open.clear();
            for (i, node) in nodes.iter().enumerate().skip(begin) {
                if seen.insert(node.board.columns.key()) {
                    open.push((node.board.score(w), i as u32));
                }
            }
            scores.clear();
            scores.extend(open.iter());
            let end = nodes.len() + effort.boards;
            'deal: while let Some((_, at)) = open.pop() {
                let board = nodes[at as usize].board;
                board.steps(&mut steps);
                for &step in &steps {
                    let next = board.after(step, &[]);
                    if next.done == 8 {
                        return Some(turns(nodes, at, step));
                    }
                    if !seen.insert(next.columns.key()) {
                        continue;
                    }
                    let scored = (next.score(w), nodes.len() as u32);
                    open.push(scored);
                    scores.push(scored);
                    nodes.push(Node {
                        board: next,
                        parent: at,
                        step,
                    });
                    if nodes.len() >= end {
                        break 'deal;
                    }
                }
            }
            let row = rows.next()?;
            scores.sort_unstable_by(|a, b| b.cmp(a));
            scores.truncate(effort.kept);
            begin = nodes.len();
            for &(_, at) in scores.iter() {
                let next = nodes[at as usize].board.after(DEAL_STEP, row);
                if next.done == 8 {
                    return Some(turns(nodes, at, DEAL_STEP));
                }
                nodes.push(Node {
                    board: next,
                    parent: at,
                    step: DEAL_STEP,
                });
            }
        }
    }
}

/// The line that leads to node `at` and goes on with `last`.
fn turns(nodes: &[Node], at: u32, last: Step) -> Vec<Turn> {
    let mut line = vec![(at, last)];
    let mut at = at;
    while at != 0 {
        let node = &nodes[at as usize];
        line.push((node.parent, node.step));
        at = node.parent;
    }
    line.reverse();
    line.into_iter()
        .map(|(before, step)| {
            if step.take == DEAL {
                return (CASCADE_FIRST..=CASCADE_LAST)
                    .map(|to| Move::simple(STOCK, 1, to).with_flip_moved())
                    .collect();
            }
            let column = nodes[before as usize].board.columns.col(step.from as usize);
            let m = Move::simple(
                CASCADE_FIRST + step.from,
                step.take,
                CASCADE_FIRST + step.to,
            );
            let below = column.len().checked_sub(step.take as usize + 1);
            vec![match below {
                Some(i) if column[i] & FACE_DOWN != 0 => m.with_flip_source(),
                _ => m,
            }]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::{Card, Rank, Suit};
    use crate::games::spider::Spider;
    use crate::session::GameSession;

    /// A 4-suit game with these columns and an empty stock; `done` suits
    /// are away already.
    fn game(done: u8, columns: &[Vec<Card>]) -> GameSession<Spider> {
        let mut s = GameSession::new(Spider::four_suit(), 1);
        for id in 0..=CASCADE_LAST {
            s.piles.get_mut(id).cards.clear();
        }
        for id in 0..done {
            s.piles.get_mut(id).cards = run(Suit::Clubs, 13, 1);
        }
        for (i, column) in columns.iter().enumerate() {
            s.piles.get_mut(CASCADE_FIRST + i as u8).cards = column.clone();
        }
        s
    }

    fn run(suit: Suit, from: u8, to: u8) -> Vec<Card> {
        (to..=from)
            .rev()
            .map(|r| Card::new(suit, Rank::from_u8(r).unwrap()).face_up())
            .collect()
    }

    #[test]
    fn a_won_board_needs_no_moves() {
        let s = game(8, &[]);
        assert_eq!(Search::default().solve(&s.piles), Some(Vec::new()));
    }

    #[test]
    fn a_board_without_moves_is_given_up() {
        let kings = vec![run(Suit::Spades, 13, 13); N_CASCADES];
        let s = game(0, &kings);
        assert_eq!(Search::default().solve(&s.piles), None);
    }

    /// The last suit lies in three parts, one of them on a card face down.
    #[test]
    fn the_line_plays_out_and_turns_cards_up() {
        let mut buried = run(Suit::Spades, 1, 1);
        buried[0].face_up = false;
        buried.extend(run(Suit::Spades, 7, 2));
        let columns = [run(Suit::Spades, 13, 10), buried, run(Suit::Spades, 9, 8)];
        let mut s = game(7, &columns);
        let line = Search::default().solve(&s.piles).expect("it can be won");
        for turn in line {
            assert!(s.try_apply_batch(turn));
        }
        assert!(s.is_won());
    }
}
