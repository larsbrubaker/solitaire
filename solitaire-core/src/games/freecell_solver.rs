//! FreeCell solver: a whole line of play from any board to the win.
//!
//! Best-first search over byte-sized boards. Moves are the ones a player
//! makes, runs included, and a run is never longer than
//! `FreeCell::legal_move` allows. Boards that differ only in the order of
//! their columns or cells count as one, so the search can also prove a
//! board lost by running out of new ones.

use web_time::{Duration, Instant};

use crate::piles::{Pile, PileId, PileKind, PileSet};

use super::compact::{
    builds_down, code, hash, is_red, nearest, rank, suit, Columns, Edge, Found, KeySet,
};

const COLUMNS: usize = 8;
const CELLS: usize = 4;

/// Where a move puts its cards, named by card so that a line of play still
/// holds when the player used another cell or empty column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum To {
    Foundation,
    Cell,
    EmptyColumn,
    Onto(u8),
}

/// One player move: the run of `take` cards that `card` heads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub card: u8,
    pub take: u8,
    pub to: To,
}

pub enum Outcome {
    Won(Vec<Step>),
    /// Every board that can be reached was tried.
    Lost,
    OutOfBudget,
    /// Lost, unless taking cards back off the foundations saves it. There
    /// was no time to try all of that.
    LostWithoutTakeBacks,
}

#[derive(Clone, Copy)]
pub struct Budget {
    pub time: Duration,
    /// Boards to remember, about 80 bytes each.
    pub boards: usize,
}

/// A source: a column, a cell, or the foundation of a suit.
#[derive(Clone, Copy)]
enum From {
    Column(usize),
    Cell(usize),
    Foundation(usize),
}

#[derive(Clone, Copy)]
pub(super) struct Board {
    columns: Columns<COLUMNS, 52>,
    /// 0 is an empty cell.
    cells: [u8; CELLS],
    /// Highest rank on each suit's foundation.
    foundations: [u8; 4],
}

impl Board {
    /// `None` when `piles` is no FreeCell board.
    pub(super) fn new(piles: &PileSet) -> Option<Self> {
        let of = |kind| piles.iter().filter(move |p| p.kind == kind);
        let mut board = Self {
            columns: Columns::new(of(PileKind::Tableau).map(|p| &p.cards[..]))?,
            cells: [0; CELLS],
            foundations: [0; 4],
        };
        for (i, cell) in of(PileKind::Cell).enumerate() {
            *board.cells.get_mut(i)? = cell.top().map_or(0, code);
        }
        for top in of(PileKind::Foundation).filter_map(|p| p.top()) {
            board.foundations[suit(code(top))] = rank(code(top));
        }
        Some(board)
    }

    pub(super) fn key(&self) -> u64 {
        let cells = self.cells.iter().filter(|&&c| c != 0);
        let cells = cells.fold(0u64, |sum, &c| sum.wrapping_add(hash(&[0xff, c])));
        (self.columns.key().wrapping_add(cells)) ^ hash(&self.foundations)
    }

    pub(super) fn is_won(&self) -> bool {
        self.cells == [0; CELLS] && (0..COLUMNS).all(|i| self.columns.col(i).is_empty())
    }

    fn free_cells(&self) -> usize {
        self.cells.iter().filter(|&&c| c == 0).count()
    }

    fn empty_columns(&self) -> usize {
        (0..COLUMNS)
            .filter(|&i| self.columns.col(i).is_empty())
            .count()
    }

    /// The longest run that can move, as `freecell::max_movable` has it.
    fn max_run(&self, to_empty: bool) -> usize {
        (1 + self.free_cells()) << (self.empty_columns() - usize::from(to_empty))
    }

    fn goes_up(&self, card: u8) -> bool {
        rank(card) == self.foundations[suit(card)] + 1
    }

    /// No card still in play could want to lie on `card`, so it can go up
    /// at no cost. With `take_backs` it could still hold a card from a
    /// foundation for a lower one in play, so none may be left at all.
    fn is_done_with(&self, card: u8, take_backs: bool) -> bool {
        self.goes_up(card)
            && (rank(card) <= 2
                || (0..4u8)
                    .filter(|&s| take_backs || is_red(s << 4) != is_red(card))
                    .all(|s| self.foundations[s as usize] + 1 >= rank(card)))
    }

    fn sources(&self) -> impl Iterator<Item = (From, u8)> + '_ {
        let columns =
            (0..COLUMNS).filter_map(|i| self.columns.top(i).map(|card| (From::Column(i), card)));
        let cells = (0..CELLS).filter_map(|i| {
            let card = self.cells[i];
            (card != 0).then_some((From::Cell(i), card))
        });
        columns.chain(cells)
    }

    fn take_one(&mut self, from: From) -> Option<u8> {
        match from {
            From::Column(i) => self.columns.pop(i),
            From::Cell(i) => Some(std::mem::take(&mut self.cells[i])),
            From::Foundation(suit) => {
                let card = (suit as u8) << 4 | self.foundations[suit];
                self.foundations[suit] -= 1;
                Some(card)
            }
        }
    }

    fn play_up(&mut self, from: From) {
        if let Some(card) = self.take_one(from) {
            self.foundations[suit(card)] = rank(card);
        }
    }

    /// Play the cards that are done with, telling `each` about them.
    fn play_done(&mut self, take_backs: bool, mut each: impl FnMut(Step)) {
        loop {
            let done = self
                .sources()
                .find(|&(_, c)| self.is_done_with(c, take_backs));
            let Some((from, card)) = done else { return };
            self.play_up(from);
            each(Step {
                card,
                take: 1,
                to: To::Foundation,
            });
        }
    }

    /// Every sensible move with the board it leads to. Left out are moves
    /// that change nothing: cell to cell, and a whole column to an empty one.
    /// Cards come back off the foundations only with `take_backs`.
    fn moves(&self, take_backs: bool, mut each: impl FnMut(Step, Board)) {
        let empty = self.columns.first_empty();
        for (from, card) in self.sources() {
            if self.goes_up(card) {
                let mut next = *self;
                next.play_up(from);
                each(
                    Step {
                        card,
                        take: 1,
                        to: To::Foundation,
                    },
                    next,
                );
            }
        }
        for from in 0..COLUMNS {
            let col = self.columns.col(from);
            for take in 1..=col.len() {
                let start = col.len() - take;
                let card = col[start];
                if take > 1 && !builds_down(card, col[start + 1]) {
                    break;
                }
                let mut shift = |to: usize, name: To| {
                    let mut next = *self;
                    next.columns.move_tail(from, take, to);
                    each(
                        Step {
                            card,
                            take: take as u8,
                            to: name,
                        },
                        next,
                    );
                };
                if take <= self.max_run(false) {
                    for to in 0..COLUMNS {
                        if let Some(top) = self.columns.top(to).filter(|&t| builds_down(t, card)) {
                            shift(to, To::Onto(top));
                        }
                    }
                }
                if let Some(to) = empty.filter(|_| start > 0 && take <= self.max_run(true)) {
                    shift(to, To::EmptyColumn);
                }
            }
        }
        let foundations = (0..4usize)
            .filter(|&s| take_backs && self.foundations[s] > 2)
            .map(|s| (From::Foundation(s), (s as u8) << 4 | self.foundations[s]));
        for (from, card) in self.sources().chain(foundations) {
            let mut put = |name: To, place: &dyn Fn(&mut Board)| {
                let mut next = *self;
                next.take_one(from);
                place(&mut next);
                each(
                    Step {
                        card,
                        take: 1,
                        to: name,
                    },
                    next,
                );
            };
            if !matches!(from, From::Cell(_)) {
                if let Some(cell) = self.cells.iter().position(|&c| c == 0) {
                    put(To::Cell, &|b| b.cells[cell] = card);
                }
            }
            // Columns' cards have been to the other columns above.
            if let From::Column(_) = from {
                continue;
            }
            for to in 0..COLUMNS {
                if let Some(top) = self.columns.top(to).filter(|&t| builds_down(t, card)) {
                    put(To::Onto(top), &|b| b.columns.push(to, card));
                }
            }
            if let Some(to) = empty {
                put(To::EmptyColumn, &|b| b.columns.push(to, card));
            }
        }
    }

    /// The board after `step`, if it is a legal move here.
    fn after(&self, step: Step) -> Option<Board> {
        let mut found = None;
        self.moves(true, |s, next| {
            if s == step {
                found = Some(next);
            }
        });
        found
    }

    /// How far from won the board looks; lower is better.
    fn distance(&self) -> usize {
        let mut in_play = 0;
        let mut buried = 0;
        let mut out_of_order = 0;
        let mut breaks = 0;
        for i in 0..COLUMNS {
            let col = self.columns.col(i);
            in_play += col.len();
            let mut lowest = u8::MAX;
            for (at, &card) in col.iter().enumerate() {
                if self.goes_up(card) {
                    buried += col.len() - 1 - at;
                }
                if at > 0 && !builds_down(col[at - 1], card) {
                    breaks += 1;
                }
                if rank(card) > lowest {
                    out_of_order += 1;
                }
                lowest = lowest.min(rank(card));
            }
        }
        let used = CELLS - self.free_cells();
        in_play += used;
        let w = WEIGHTS;
        (w.in_play * in_play
            + w.buried * buried
            + w.out_of_order * out_of_order
            + w.breaks * breaks
            + w.cells * used
            + w.empty * COLUMNS)
            - w.empty * self.empty_columns()
    }

    /// Cards in place: on the foundations, then in ordered pairs, then
    /// columns emptied. What the fallback calls progress.
    fn order(&self) -> (usize, usize, usize) {
        let up = self.foundations.iter().map(|&r| r as usize).sum();
        let pairs = (0..COLUMNS)
            .map(|i| {
                let pairs = self.columns.col(i).windows(2);
                pairs.filter(|w| builds_down(w[0], w[1])).count()
            })
            .sum();
        (up, pairs, self.empty_columns())
    }
}

struct Weights {
    in_play: usize,
    buried: usize,
    out_of_order: usize,
    breaks: usize,
    cells: usize,
    empty: usize,
    /// Cost of each move made so far.
    depth: usize,
}

/// Tuned on Microsoft deals with `freecell_hint::tests::measure_solver`.
const WEIGHTS: Weights = Weights {
    in_play: 4,
    buried: 2,
    out_of_order: 3,
    breaks: 2,
    cells: 3,
    empty: 4,
    depth: 3,
};

struct Node {
    board: Board,
    parent: u32,
    step: Option<Step>,
    depth: u16,
}

#[derive(Default)]
struct Search {
    nodes: Vec<Node>,
    seen: KeySet,
    /// Open boards by estimated cost. Within one cost the newest goes
    /// first, which keeps the search running down one line.
    open: Vec<Vec<u32>>,
    cheapest: usize,
    won: Option<u32>,
    take_backs: bool,
}

impl Search {
    fn add(&mut self, mut board: Board, parent: u32, step: Option<Step>, depth: u16) {
        board.play_done(self.take_backs, |_| {});
        if !self.seen.insert(board.key()) {
            return;
        }
        let cost = board.distance() + WEIGHTS.depth * depth as usize;
        if self.open.len() <= cost {
            self.open.resize_with(cost + 1, Vec::new);
        }
        let id = self.nodes.len() as u32;
        self.open[cost].push(id);
        self.cheapest = self.cheapest.min(cost);
        if board.is_won() {
            self.won.get_or_insert(id);
        }
        self.nodes.push(Node {
            board,
            parent,
            step,
            depth,
        });
    }

    fn next(&mut self) -> Option<u32> {
        while self.open.get(self.cheapest)?.is_empty() {
            self.cheapest += 1;
        }
        self.open[self.cheapest].pop()
    }
}

/// Look for a line of play from `start` to the win.
///
/// Lines that take cards back off the foundations are tried only when there
/// is no other: they are rare, and looking for them costs time.
pub(super) fn solve(start: &Board, budget: Budget) -> Outcome {
    let deadline = Instant::now() + budget.time;
    match solve_with(start, deadline, budget.boards, false) {
        Outcome::Lost => match solve_with(start, deadline, budget.boards, true) {
            Outcome::OutOfBudget => Outcome::LostWithoutTakeBacks,
            outcome => outcome,
        },
        outcome => outcome,
    }
}

fn solve_with(start: &Board, deadline: Instant, boards: usize, take_backs: bool) -> Outcome {
    let mut search = Search {
        take_backs,
        ..Search::default()
    };
    search.add(*start, 0, None, 0);
    let mut expanded = 0u32;
    let last = loop {
        if let Some(id) = search.won {
            break id;
        }
        expanded += 1;
        let late = expanded.is_multiple_of(256) && Instant::now() >= deadline;
        if late || search.nodes.len() >= boards {
            return Outcome::OutOfBudget;
        }
        let Some(id) = search.next() else {
            return Outcome::Lost;
        };
        let Node { board, depth, .. } = search.nodes[id as usize];
        board.moves(take_backs, |step, next| {
            search.add(next, id, Some(step), depth + 1)
        });
    };
    let nodes = search.nodes;

    let mut chosen = Vec::new();
    let mut at = last;
    while let Some(step) = nodes[at as usize].step {
        chosen.push(step);
        at = nodes[at as usize].parent;
    }
    chosen.reverse();
    let mut line = Vec::new();
    let mut board = *start;
    board.play_done(take_backs, |s| line.push(s));
    for step in chosen {
        line.push(step);
        let Some(next) = board.after(step) else {
            debug_assert!(false, "the search made an illegal move");
            return Outcome::OutOfBudget;
        };
        board = next;
        board.play_done(take_backs, |s| line.push(s));
    }
    Outcome::Won(without_detours(start, line, take_backs))
}

/// The boards along `line`, starting with `start`; `None` if a step is
/// illegal.
pub(super) fn boards_along(start: &Board, line: &[Step]) -> Option<Vec<Board>> {
    let mut boards = vec![*start];
    for &step in line {
        boards.push(boards[boards.len() - 1].after(step)?);
    }
    Some(boards)
}

/// Drop every step the line can win without, so that no hint is for a move
/// with no purpose. The search takes the first line it finds, which often
/// parks a card and puts it straight back.
fn without_detours(start: &Board, mut line: Vec<Step>, take_backs: bool) -> Vec<Step> {
    loop {
        let before = line.len();
        let Some(boards) = boards_along(start, &line) else {
            return line;
        };
        let mut at = 0;
        let mut board = *start;
        while at < line.len() {
            // Straight to the furthest later board one move away.
            let keys: Vec<u64> = boards[at + 1..].iter().map(Board::key).collect();
            let mut jump: Option<(usize, Step)> = None;
            if boards[at].key() == board.key() {
                board.moves(take_backs, |step, next| {
                    let key = next.key();
                    if let Some(ahead) = keys.iter().rposition(|&k| k == key) {
                        if ahead > jump.map_or(0, |(a, _)| a) {
                            jump = Some((ahead, step));
                        }
                    }
                });
            }
            if let Some((ahead, step)) = jump {
                line.splice(at..=at + ahead, [step]);
                break;
            }
            // Or without this step at all.
            let wins = |rest: &[Step]| {
                let mut b = board;
                rest.iter().all(|&s| match b.after(s) {
                    Some(next) => {
                        b = next;
                        true
                    }
                    None => false,
                }) && b.is_won()
            };
            if wins(&line[at + 1..]) {
                line.remove(at);
                break;
            }
            let Some(next) = board.after(line[at]) else {
                return line;
            };
            board = next;
            at += 1;
        }
        if line.len() == before {
            return line;
        }
    }
}

/// When there was no time to solve the board: the fewest moves that put a
/// card up, or put the columns in better order without filling a cell.
/// None of them leads to a board in `avoid`.
pub(super) fn towards_order(start: &Board, cap: usize, avoid: &KeySet) -> Option<Vec<Step>> {
    let order = start.order();
    let free = start.free_cells();
    let found = nearest(
        *start,
        cap,
        Board::key,
        |_| false,
        |board, edges| {
            board.moves(false, |step, next| {
                if avoid.contains(&next.key()) {
                    return;
                }
                let now = next.order();
                edges.push(Edge {
                    mv: step,
                    board: next,
                    goal: now.0 > order.0 || now > order && next.free_cells() >= free,
                });
            });
        },
    );
    match found {
        Found::Path(path) => Some(path),
        _ => None,
    }
}

/// `step` as pile ids on the live board: from, index of the first card, to.
pub(super) fn locate(piles: &PileSet, step: Step) -> Option<(PileId, usize, PileId)> {
    let at = |p: &Pile| p.cards.iter().position(|c| code(c) == step.card);
    let from = piles.iter().find(|p| at(p).is_some())?;
    let (from, start_idx) = (from.id, at(from)?);
    let first = |kind: PileKind, fits: &dyn Fn(Option<u8>) -> bool| {
        let mut piles = piles.iter().filter(|p| p.kind == kind);
        piles.find(|p| fits(p.top().map(code))).map(|p| p.id)
    };
    let to = match step.to {
        To::Foundation => first(PileKind::Foundation, &|top| {
            top.map_or(rank(step.card) == 1, |t| t + 1 == step.card)
        }),
        To::Cell => first(PileKind::Cell, &|top| top.is_none()),
        To::EmptyColumn => first(PileKind::Tableau, &|top| top.is_none()),
        To::Onto(card) => first(PileKind::Tableau, &|top| top == Some(card)),
    }?;
    Some((from, start_idx, to))
}
