//! Klondike hints: a move that gets the player somewhere, or nothing.
//!
//! Progress is a card on a foundation, a face-down card turned up, or a
//! waste card put into play. A move that makes progress by itself is
//! hinted first. Otherwise a search looks for the fewest tableau moves
//! that lead to progress, and the hint is the first of them. The stock is
//! hinted only while drawing can still turn up a card with a place to go.
//! When all that fails, the search goes again with cards coming back off
//! the foundations.
//!
//! Following hints never goes in circles. Tableau moves on the way to
//! progress don't undo any, so each hint leaves a shorter way to go. Taking
//! a card back does undo some, so it has to pay with a card turned up or
//! played from the waste, which nothing can undo, and [`KlondikeHinter`]
//! remembers the whole way there: by itself the next board would only say
//! to put the card up again.

use crate::cards::Rank;
use crate::piles::{PileId, PileSet};
use crate::session::{apply_move, Move};

use super::compact::{self, builds_down, code, nearest, rank, suit, Columns, Edge, Found};
use super::hint::{Advice, Hint};
use super::klondike::{
    alt_color_descending, is_tableau, is_valid_run, same_suit_ascending, Klondike, FOUND_FIRST,
    FOUND_LAST, STOCK, TABLEAU_FIRST, TABLEAU_LAST, WASTE,
};

/// Tableau arrangements the search may remember. Real boards rarely have
/// more than a few hundred.
const MAX_BOARDS: usize = 20_000;

/// Boards to remember when cards may come back off the foundations. There
/// are too many to see them all; ten times as many found no more ways on.
const MAX_TAKE_BACK_BOARDS: usize = 20_000;

/// Finds hints, and remembers the way to go after a card was taken back.
#[derive(Default)]
pub struct KlondikeHinter {
    /// Each board on the way, by key, and what to do there.
    line: Vec<(u64, Hint)>,
    /// A board found to have no hint, and why. Looking ahead ends there
    /// again and again.
    dead_end: Option<(u64, Advice)>,
}

impl KlondikeHinter {
    /// The hint for the current board.
    ///
    /// A move that makes progress by itself wins, best first:
    /// 1. A card to its foundation, above all one that lies on a face-down
    ///    card.
    /// 2. A run whose move turns up a face-down card, Kings to an empty
    ///    column first, then longer runs.
    /// 3. The waste card to the tableau.
    ///
    /// See the module comment for what happens when there is no such move.
    pub fn hint(&mut self, rules: &Klondike, piles: &PileSet) -> Advice {
        let key = board_key(piles);
        if let Some(&(_, hint)) = self.line.iter().find(|&&(k, _)| k == key) {
            return Advice::Do(hint);
        }
        self.look_ahead(rules, piles)
    }

    /// If following the hints from here would run into a dead end and then
    /// take cards back to this very board, go on from it at once instead:
    /// putting a card up only to fetch it down again helps nobody.
    fn look_ahead(&mut self, rules: &Klondike, piles: &PileSet) -> Advice {
        let mut ahead = Self {
            dead_end: self.dead_end,
            ..Self::default()
        };
        let mut table = piles.clone();
        let first = ahead.next(rules, &table);
        let mut advice = first;
        while let Advice::Do(Hint::Move {
            from,
            start_idx,
            take,
            to,
        }) = advice
        {
            let turns_up = start_idx > 0 && !table.get(from).cards[start_idx - 1].face_up;
            if from == WASTE || turns_up || !ahead.line.is_empty() {
                break;
            }
            apply_move(&mut table, &Move::simple(from, take, to));
            advice = ahead.next(rules, &table);
        }
        self.dead_end = ahead.dead_end;
        let key = board_key(piles);
        match ahead.line.iter().find(|&&(k, _)| k == key) {
            Some(&(_, hint)) => {
                self.line = ahead.line;
                Advice::Do(hint)
            }
            None => first,
        }
    }

    /// The hint for a board that isn't on the line.
    fn next(&mut self, rules: &Klondike, piles: &PileSet) -> Advice {
        if let Some(hint) = direct_progress(piles) {
            return Advice::Do(hint);
        }
        let Some(search) = Search::new(rules, piles) else {
            return Advice::NotFound;
        };
        let draw = Advice::Do(Hint::StockDeal { stock: STOCK });
        match search.run(false) {
            (Found::Path(path), _) => return Advice::Do(search.hints(piles, &path)[0].1),
            (_, true) => return draw,
            // Not known to be hopeless, so keep the player going.
            (Found::Capped, _) if !search.drawable.is_empty() => return draw,
            _ => {}
        }
        let key = board_key(piles);
        if let Some((_, advice)) = self.dead_end.filter(|&(k, _)| k == key) {
            return advice;
        }
        match search.run(true) {
            (Found::Path(path), _) => {
                self.line = search.hints(piles, &path);
                Advice::Do(self.line[0].1)
            }
            (Found::Stopped, _) => draw,
            (found, _) => {
                let advice = match found {
                    Found::Exhausted => Advice::NothingLeft,
                    _ => Advice::NotFound,
                };
                self.dead_end = Some((key, advice));
                advice
            }
        }
    }
}

/// The first hint for a board, for callers that don't follow it up.
pub fn best_klondike_hint(rules: &Klondike, piles: &PileSet) -> Option<Hint> {
    KlondikeHinter::default().hint(rules, piles).hint()
}

/// A key for the whole table, face-down cards and stock included.
fn board_key(piles: &PileSet) -> u64 {
    piles.iter().fold(0, |key: u64, pile| {
        let cards: Vec<u8> = pile.cards.iter().map(code).collect();
        key.rotate_left(9) ^ compact::hash(&cards)
    })
}

/// The best single move that makes progress.
fn direct_progress(piles: &PileSet) -> Option<Hint> {
    let mut best: Option<(i64, Hint)> = None;
    let consider = |score: i64, hint: Hint, best: &mut Option<(i64, Hint)>| {
        let beats = match best {
            None => true,
            Some((s, _)) => score > *s,
        };
        if beats {
            *best = Some((score, hint));
        }
    };

    // 1. Tableau top → foundation, or waste top → foundation.
    for src in (TABLEAU_FIRST..=TABLEAU_LAST).chain(std::iter::once(WASTE)) {
        let pile = piles.get(src);
        let Some(top) = pile.top() else { continue };
        if !top.face_up {
            continue;
        }
        for fid in FOUND_FIRST..=FOUND_LAST {
            let f = piles.get(fid);
            let ok = match f.top() {
                None => top.rank == Rank::Ace,
                Some(ftop) => same_suit_ascending(ftop, top),
            };
            if !ok {
                continue;
            }
            // Score 10000 baseline; +1000 if move exposes a
            // face-down underneath (sending a tableau top home AND
            // revealing a card is a double-win).
            let exposes = is_tableau(src)
                && pile.cards.len() > 1
                && !pile.cards[pile.cards.len() - 2].face_up;
            let mut score = 10_000i64;
            if exposes {
                score += 1_000;
            }
            // Stable tie-break by ascending source pile id so the
            // ranker doesn't oscillate between equally-good moves.
            score -= src as i64;
            consider(
                score,
                Hint::Move {
                    from: src,
                    start_idx: pile.cards.len() - 1,
                    take: 1,
                    to: fid,
                },
                &mut best,
            );
        }
    }

    // 2. Tableau face-up runs → tableau, where that turns a card up.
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
            if start_idx == 0 || src.cards[start_idx - 1].face_up {
                continue;
            }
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
                let mut score = 5_000i64;
                if dst.is_empty() && head.rank == Rank::King {
                    score += 1_500;
                }
                // Encourage longer-tail moves (more cards into a
                // tidy run).
                score += take as i64 * 50;
                score -= src_id as i64;
                score -= dst_id as i64;
                let m = Hint::Move {
                    from: src_id,
                    start_idx,
                    take: take as u8,
                    to: dst_id,
                };
                consider(score, m, &mut best);
            }
        }
    }

    // 3. Waste → tableau.
    {
        let waste = piles.get(WASTE);
        if let Some(top) = waste.top() {
            for dst_id in TABLEAU_FIRST..=TABLEAU_LAST {
                let dst = piles.get(dst_id);
                let legal = match dst.top() {
                    None => top.rank == Rank::King,
                    Some(dt) => dt.face_up && alt_color_descending(dt, top),
                };
                if !legal {
                    continue;
                }
                let mut score = 800i64;
                if dst.is_empty() && top.rank == Rank::King {
                    score += 500;
                }
                score -= dst_id as i64;
                consider(
                    score,
                    Hint::Move {
                        from: WASTE,
                        start_idx: waste.cards.len() - 1,
                        take: 1,
                        to: dst_id,
                    },
                    &mut best,
                );
            }
        }
    }

    best.map(|(_, hint)| hint)
}

/// The part of the table that moves before there is progress: the face-up
/// cards of the seven columns, and the highest rank on each foundation.
#[derive(Clone, Copy)]
struct Board {
    columns: Columns<7, 52>,
    foundations: [u8; 4],
}

impl Board {
    fn goes_up(&self, card: u8) -> bool {
        rank(card) == self.foundations[suit(card)] + 1
    }

    /// Which cards lie face down where matters, so columns don't swap.
    fn key(&self) -> u64 {
        (0..7).fold(compact::hash(&self.foundations), |key, i| {
            key.rotate_left(9) ^ compact::hash(self.columns.col(i))
        })
    }
}

/// One move on the tableau or between it and the foundations. Columns
/// count from 0; a suit stands for its foundation.
#[derive(Clone, Copy)]
enum Play {
    Shift { from: usize, take: usize, to: usize },
    Up { from: usize },
    Back { suit: usize, to: usize },
}

/// Looks past boards where no single move makes progress.
struct Search {
    root: Board,
    face_down: [usize; 7],
    waste: Option<u8>,
    drawable: Vec<u8>,
}

impl Search {
    /// `None` if this can't be a Klondike table.
    fn new(rules: &Klondike, piles: &PileSet) -> Option<Self> {
        let column = |i: usize| &piles.get(TABLEAU_FIRST + i as PileId).cards;
        let face_down = std::array::from_fn(|i| column(i).iter().filter(|c| !c.face_up).count());
        let mut foundations = [0u8; 4];
        for top in (FOUND_FIRST..=FOUND_LAST).filter_map(|id| piles.get(id).top()) {
            foundations[suit(code(top))] = rank(code(top));
        }
        Some(Self {
            root: Board {
                columns: Columns::new((0..7).map(|i| &column(i)[face_down[i]..]))?,
                foundations,
            },
            face_down,
            waste: piles.get(WASTE).top().map(|c| code(&c.face_up())),
            drawable: drawable_cards(rules, piles),
        })
    }

    /// Whether a card alone, from the waste or a foundation, may lie on
    /// column `to`.
    fn lands(&self, board: &Board, card: u8, to: usize) -> bool {
        match board.columns.top(to) {
            Some(top) => builds_down(top, card),
            None => rank(card) == 13 && self.face_down[to] == 0,
        }
    }

    fn fits(&self, board: &Board, card: u8) -> bool {
        board.goes_up(card) || (0..7).any(|to| self.lands(board, card, to))
    }

    /// The shortest way to progress with the waste as it is, and whether
    /// drawing would help on any board seen.
    ///
    /// Drawing doesn't touch the tableau and tableau moves don't touch the
    /// stock, so the two need no common search. When both are needed the
    /// drawing comes first: the player sees the card before making room.
    ///
    /// With `take_backs`, cards also move up and back between the columns
    /// and the foundations, and one going up is no goal any more. That makes
    /// many more boards, so the search stops at the first where drawing
    /// helps. Once that card is drawn, the way to it is the shortest.
    fn run(&self, take_backs: bool) -> (Found<Play>, bool) {
        let mut drawing_helps = false;
        let cap = if take_backs {
            MAX_TAKE_BACK_BOARDS
        } else {
            MAX_BOARDS
        };
        let found = nearest(
            self.root,
            cap,
            Board::key,
            |board| {
                drawing_helps = drawing_helps || self.drawable.iter().any(|&c| self.fits(board, c));
                take_backs && drawing_helps
            },
            |board, edges| {
                let mut add = |mv: Play, board: Board, from: Option<usize>| {
                    let progress = from.is_some_and(|i| {
                        let top = board.columns.top(i);
                        top.is_none() && self.face_down[i] > 0
                            || !take_backs && top.is_some_and(|card| board.goes_up(card))
                    });
                    let goal = progress || self.waste.is_some_and(|c| self.fits(&board, c));
                    edges.push(Edge { mv, board, goal });
                };
                shifts(&board.columns, &self.face_down, |from, take, to| {
                    let mut next = *board;
                    next.columns.move_tail(from, take, to);
                    add(Play::Shift { from, take, to }, next, Some(from));
                });
                if !take_backs {
                    return;
                }
                for from in 0..7 {
                    if let Some(card) = board.columns.top(from).filter(|&c| board.goes_up(c)) {
                        let mut next = *board;
                        next.columns.pop(from);
                        next.foundations[suit(card)] += 1;
                        add(Play::Up { from }, next, Some(from));
                    }
                }
                for suit in 0..4 {
                    let card = (suit as u8) << 4 | board.foundations[suit];
                    if rank(card) == 0 {
                        continue;
                    }
                    for to in (0..7).filter(|&to| self.lands(board, card, to)) {
                        let mut next = *board;
                        next.foundations[suit] -= 1;
                        next.columns.push(to, card);
                        add(Play::Back { suit, to }, next, None);
                    }
                }
            },
        );
        (found, drawing_helps)
    }

    /// `path` as hints, each with the key of the board it is for. If the
    /// path doesn't turn a card up it makes room for the waste card, and
    /// then playing that is the last hint.
    fn hints(&self, piles: &PileSet, path: &[Play]) -> Vec<(u64, Hint)> {
        let mut piles = piles.clone();
        let mut out = Vec::new();
        let mut turned_up = false;
        let mut play = |piles: &mut PileSet, from: PileId, take: usize, to: PileId| {
            let cards = &piles.get(from).cards;
            let start_idx = cards.len() - take;
            let hint = Hint::Move {
                from,
                start_idx,
                take: take as u8,
                to,
            };
            out.push((board_key(piles), hint));
            let turned_up = start_idx > 0 && !cards[start_idx - 1].face_up;
            let mut m = Move::simple(from, take as u8, to);
            if turned_up {
                m = m.with_flip_source();
            }
            apply_move(piles, &m);
            turned_up
        };
        let column = |i: usize| TABLEAU_FIRST + i as PileId;
        // An empty foundation takes any suit, so an Ace goes to the first.
        let foundation = |piles: &PileSet, takes: &dyn Fn(Option<u8>) -> bool| {
            (FOUND_FIRST..=FOUND_LAST).find(|&id| takes(piles.get(id).top().map(code)))
        };
        let under =
            |card: u8| move |top: Option<u8>| top.map_or(rank(card) == 1, |top| top + 1 == card);
        for &step in path {
            let (from, take, to) = match step {
                Play::Shift { from, take, to } => (Some(column(from)), take, Some(column(to))),
                Play::Up { from } => {
                    let card = piles.get(column(from)).top().map_or(0, code);
                    (Some(column(from)), 1, foundation(&piles, &under(card)))
                }
                Play::Back { suit: s, to } => {
                    let from = foundation(&piles, &|top| top.is_some_and(|top| suit(top) == s));
                    (from, 1, Some(column(to)))
                }
            };
            if let (Some(from), Some(to)) = (from, to) {
                turned_up = play(&mut piles, from, take, to);
            }
        }
        if let Some(card) = self.waste.filter(|_| !turned_up) {
            let to = foundation(&piles, &under(card)).or_else(|| {
                (TABLEAU_FIRST..=TABLEAU_LAST).find(|&id| match piles.get(id).top() {
                    Some(top) => builds_down(code(top), card),
                    None => rank(card) == 13,
                })
            });
            if let Some(to) = to {
                play(&mut piles, WASTE, 1, to);
            }
        }
        out
    }
}

/// Every legal tableau move except a King changing one empty column for
/// another, as (from, take, to).
fn shifts(
    board: &Columns<7, 52>,
    face_down: &[usize; 7],
    mut each: impl FnMut(usize, usize, usize),
) {
    for from in 0..7 {
        let col = board.col(from);
        for take in 1..=col.len() {
            let start = col.len() - take;
            if take > 1 && !builds_down(col[start], col[start + 1]) {
                break;
            }
            let head = col[start];
            for to in (0..7).filter(|&to| to != from) {
                let legal = match board.top(to) {
                    Some(top) => builds_down(top, head),
                    None => {
                        rank(head) == 13 && face_down[to] == 0 && (start > 0 || face_down[from] > 0)
                    }
                };
                if legal {
                    each(from, take, to);
                }
            }
        }
    }
}

/// The cards that will lie on top of the waste while the player keeps
/// clicking the stock. With a draw of three that is only every third card,
/// counted from where the waste is now and, once it has been turned over,
/// from the start.
fn drawable_cards(rules: &Klondike, piles: &PileSet) -> Vec<u8> {
    let waste = &piles.get(WASTE).cards;
    // Every card in the order it is drawn; a recycle keeps that order.
    let order: Vec<u8> = waste
        .iter()
        .chain(piles.get(STOCK).cards.iter().rev())
        .map(|c| code(&c.face_up()))
        .collect();
    let mut drawn = waste.len();
    let mut seen = vec![false; order.len() + 1];
    let mut out = Vec::new();
    loop {
        drawn = if drawn == order.len() {
            0
        } else {
            (drawn + usize::from(rules.draw_count.max(1))).min(order.len())
        };
        if std::mem::replace(&mut seen[drawn], true) {
            return out;
        }
        if drawn > 0 {
            out.push(order[drawn - 1]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::Card;
    use crate::cards::Suit::{self, Clubs, Diamonds, Hearts, Spades};
    use crate::games::GameRules;
    use crate::piles::PileSet;

    fn empty_klondike() -> (Klondike, PileSet) {
        let rules = Klondike::new();
        let piles = PileSet::from_slots(&rules.pile_layout(crate::session::DEFAULT_PLAYFIELD_RECT));
        (rules, piles)
    }

    #[test]
    fn hint_prefers_foundation_over_tableau_build() {
        let (rules, mut piles) = empty_klondike();
        // Ace on T1 — legal to foundation. Also a 10♣ on T2 and
        // J♥ on T3 so a tableau build is available too.
        piles
            .get_mut(TABLEAU_FIRST)
            .cards
            .push(Card::new(Suit::Hearts, Rank::Ace).face_up());
        piles
            .get_mut(TABLEAU_FIRST + 1)
            .cards
            .push(Card::new(Suit::Clubs, Rank::Ten).face_up());
        piles
            .get_mut(TABLEAU_FIRST + 2)
            .cards
            .push(Card::new(Suit::Hearts, Rank::Jack).face_up());
        let h = best_klondike_hint(&rules, &piles).expect("hint exists");
        match h {
            Hint::Move { from, to, take, .. } => {
                assert_eq!(from, TABLEAU_FIRST);
                assert!((FOUND_FIRST..=FOUND_LAST).contains(&to));
                assert_eq!(take, 1);
            }
            Hint::StockDeal { .. } => panic!("expected foundation move, got stock"),
        }
    }

    #[test]
    fn hint_prefers_exposing_move_over_plain_build() {
        let (rules, mut piles) = empty_klondike();
        // T1: [face-down X, 10♣ face-up] — moving 10♣ exposes X.
        piles
            .get_mut(TABLEAU_FIRST)
            .cards
            .push(Card::new(Suit::Diamonds, Rank::Two));
        piles
            .get_mut(TABLEAU_FIRST)
            .cards
            .push(Card::new(Suit::Clubs, Rank::Ten).face_up());
        // T2: [J♥ face-up] — landing spot for 10♣.
        piles
            .get_mut(TABLEAU_FIRST + 1)
            .cards
            .push(Card::new(Suit::Hearts, Rank::Jack).face_up());
        // T3: [J♦ face-up] — alternate, non-exposing target.
        piles
            .get_mut(TABLEAU_FIRST + 2)
            .cards
            .push(Card::new(Suit::Diamonds, Rank::Jack).face_up());
        // T4: [9♠ face-up] — sits on top of nothing, no exposure.
        piles
            .get_mut(TABLEAU_FIRST + 3)
            .cards
            .push(Card::new(Suit::Spades, Rank::Nine).face_up());
        let h = best_klondike_hint(&rules, &piles).expect("hint exists");
        match h {
            Hint::Move { from, .. } => assert_eq!(from, TABLEAU_FIRST),
            Hint::StockDeal { .. } => panic!("expected tableau move"),
        }
    }

    #[test]
    fn hint_falls_back_to_stock_when_no_moves() {
        let (rules, mut piles) = empty_klondike();
        // Just an Ace face-down in the stock, which a click brings into play.
        piles
            .get_mut(STOCK)
            .cards
            .push(Card::new(Suit::Spades, Rank::Ace));
        let h = best_klondike_hint(&rules, &piles).expect("hint exists");
        match h {
            Hint::StockDeal { stock } => assert_eq!(stock, STOCK),
            Hint::Move { .. } => panic!("expected stock fallback"),
        }
    }

    #[test]
    fn hint_returns_none_on_dead_board() {
        let (rules, piles) = empty_klondike();
        assert!(best_klondike_hint(&rules, &piles).is_none());
    }

    fn face_up(cards: &[(Suit, Rank)]) -> Vec<Card> {
        cards
            .iter()
            .map(|&(s, r)| Card::new(s, r).face_up())
            .collect()
    }

    fn face_down(cards: &[(Suit, Rank)]) -> Vec<Card> {
        cards.iter().map(|&(s, r)| Card::new(s, r)).collect()
    }

    /// User report: the hint kept sending a black Ten back and forth between
    /// two red Jacks.
    #[test]
    fn a_ten_is_not_shuffled_between_two_red_jacks() {
        let (rules, mut piles) = empty_klondike();
        piles.get_mut(TABLEAU_FIRST).cards = face_up(&[(Hearts, Rank::Jack), (Clubs, Rank::Ten)]);
        piles.get_mut(TABLEAU_FIRST + 1).cards = face_up(&[(Diamonds, Rank::Jack)]);
        assert_eq!(best_klondike_hint(&rules, &piles), None);
        // With a card to draw that fits somewhere, that is the hint.
        piles.get_mut(STOCK).cards = face_down(&[(Hearts, Rank::Nine)]);
        assert_eq!(
            best_klondike_hint(&rules, &piles),
            Some(Hint::StockDeal { stock: STOCK })
        );
    }

    #[test]
    fn a_stock_with_nothing_playable_is_not_hinted() {
        let (rules, mut piles) = empty_klondike();
        piles.get_mut(TABLEAU_FIRST).cards = face_up(&[(Spades, Rank::King)]);
        piles.get_mut(STOCK).cards = face_down(&[(Clubs, Rank::Five), (Hearts, Rank::Eight)]);
        piles.get_mut(WASTE).cards = face_up(&[(Diamonds, Rank::Three)]);
        assert_eq!(best_klondike_hint(&rules, &piles), None);
    }

    /// Draw three shows only the last of each three, so a card that fits
    /// doesn't help while it stays covered.
    #[test]
    fn a_card_the_draw_never_reaches_is_not_worth_drawing_for() {
        let (_, mut piles) = empty_klondike();
        // Top of the stock last: the Ace is the second card drawn.
        piles.get_mut(STOCK).cards = face_down(&[
            (Clubs, Rank::Five),
            (Spades, Rank::Ace),
            (Hearts, Rank::Eight),
        ]);
        let hint = |draws| best_klondike_hint(&Klondike::with_draw_count(draws), &piles);
        assert_eq!(hint(3), None);
        assert_eq!(hint(1), Some(Hint::StockDeal { stock: STOCK }));
    }

    /// What `drawable_cards` expects is what clicking the stock brings.
    #[test]
    fn drawable_cards_are_the_ones_the_stock_brings_up() {
        for draw_count in [1, 3] {
            for seed in 0..20 {
                let rules = Klondike::with_draw_count(draw_count);
                let mut s = crate::session::GameSession::new(rules, seed);
                // From part way through, with the count thrown off by a
                // card that has been played.
                for _ in 0..seed % 5 {
                    let clicks = s.rules.on_pile_click(&s.piles, STOCK);
                    assert!(s.try_apply_batch(clicks));
                }
                s.piles.get_mut(WASTE).cards.pop();
                let mut expected = drawable_cards(&s.rules, &s.piles);
                let mut shown = Vec::new();
                for _ in 0..500 {
                    let clicks = s.rules.on_pile_click(&s.piles, STOCK);
                    assert!(s.try_apply_batch(clicks));
                    shown.extend(s.piles.get(WASTE).top().map(code));
                }
                shown.sort();
                shown.dedup();
                expected.sort();
                assert_eq!(shown, expected, "draw {draw_count}, seed {seed}");
            }
        }
    }

    #[test]
    fn the_first_of_two_moves_that_help_is_hinted() {
        let (rules, mut piles) = empty_klondike();
        // The Ten covers the Jack of Hearts, which its foundation is waiting
        // for, and can move to the other Jack.
        piles.get_mut(TABLEAU_FIRST).cards = face_up(&[(Hearts, Rank::Jack), (Clubs, Rank::Ten)]);
        piles.get_mut(TABLEAU_FIRST + 1).cards = face_up(&[(Diamonds, Rank::Jack)]);
        piles.get_mut(FOUND_FIRST).cards = Rank::ALL[..10]
            .iter()
            .map(|&r| Card::new(Hearts, r).face_up())
            .collect();
        assert_eq!(
            best_klondike_hint(&rules, &piles),
            Some(Hint::Move {
                from: TABLEAU_FIRST,
                start_idx: 1,
                take: 1,
                to: TABLEAU_FIRST + 1,
            })
        );
    }
}
