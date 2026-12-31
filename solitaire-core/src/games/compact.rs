//! Byte-sized boards and a breadth-first search, shared by the hint code.
//!
//! A hint has to look at thousands of boards while the player waits, so
//! the searches work on small `Copy` values instead of cloning `PileSet`s.
//! A card is one byte: the suit in bits 4-5, the rank (1-13) below it and
//! [`FACE_DOWN`] on top when its face doesn't show.

use std::collections::HashSet;
use std::hash::{BuildHasherDefault, Hasher};

use crate::cards::Card;

pub(super) const FACE_DOWN: u8 = 0x80;

pub(super) fn code(card: &Card) -> u8 {
    let face = if card.face_up { 0 } else { FACE_DOWN };
    face | (card.suit as u8) << 4 | card.rank.as_u8()
}

pub(super) fn rank(card: u8) -> u8 {
    card & 0x0f
}

pub(super) fn suit(card: u8) -> usize {
    (card >> 4 & 3) as usize
}

/// Hearts and Diamonds sit between the two black suits in `Suit`.
pub(super) fn is_red(card: u8) -> bool {
    matches!(suit(card), 1 | 2)
}

/// `card` may lie on `on` in a column built down in alternating colors.
pub(super) fn builds_down(on: u8, card: u8) -> bool {
    rank(card) + 1 == rank(on) && is_red(card) != is_red(on)
}

/// `COLS` columns holding at most `CARDS` cards between them, stored end
/// to end. `end[i]` is where column `i` stops.
#[derive(Clone, Copy)]
pub(super) struct Columns<const COLS: usize, const CARDS: usize> {
    cards: [u8; CARDS],
    end: [u8; COLS],
}

impl<const COLS: usize, const CARDS: usize> Columns<COLS, CARDS> {
    /// `None` when the cards don't fit.
    pub(super) fn new<'a>(columns: impl Iterator<Item = &'a [Card]>) -> Option<Self> {
        let mut out = Self {
            cards: [0; CARDS],
            end: [0; COLS],
        };
        let mut n = 0;
        for (i, column) in columns.enumerate() {
            for card in column {
                *out.cards.get_mut(n)? = code(card);
                n += 1;
            }
            *out.end.get_mut(i)? = n as u8;
        }
        Some(out)
    }

    fn start(&self, i: usize) -> usize {
        if i == 0 {
            0
        } else {
            self.end[i - 1] as usize
        }
    }

    pub(super) fn col(&self, i: usize) -> &[u8] {
        &self.cards[self.start(i)..self.end[i] as usize]
    }

    pub(super) fn top(&self, i: usize) -> Option<u8> {
        self.col(i).last().copied()
    }

    pub(super) fn first_empty(&self) -> Option<usize> {
        (0..COLS).find(|&i| self.col(i).is_empty())
    }

    pub(super) fn move_tail(&mut self, from: usize, take: usize, to: usize) {
        let (from_end, to_end) = (self.end[from] as usize, self.end[to] as usize);
        if from < to {
            self.cards[from_end - take..to_end].rotate_left(take);
            for end in &mut self.end[from..to] {
                *end -= take as u8;
            }
        } else {
            self.cards[to_end..from_end].rotate_right(take);
            for end in &mut self.end[to..from] {
                *end += take as u8;
            }
        }
    }

    pub(super) fn pop(&mut self, i: usize) -> Option<u8> {
        let card = self.top(i)?;
        self.cards.copy_within(
            self.end[i] as usize..self.end[COLS - 1] as usize,
            self.end[i] as usize - 1,
        );
        for end in &mut self.end[i..] {
            *end -= 1;
        }
        Some(card)
    }

    pub(super) fn push(&mut self, i: usize, card: u8) {
        let at = self.end[i] as usize;
        self.cards
            .copy_within(at..self.end[COLS - 1] as usize, at + 1);
        self.cards[at] = card;
        for end in &mut self.end[i..] {
            *end += 1;
        }
    }

    /// A key that ignores the order of the columns.
    pub(super) fn key(&self) -> u64 {
        (0..COLS).fold(0u64, |sum, i| sum.wrapping_add(hash(self.col(i))))
    }
}

/// Hash of a run of bytes, mixed well enough to be added to others.
pub(super) fn hash(bytes: &[u8]) -> u64 {
    let mut h = 0x9E37_79B9_7F4A_7C15u64;
    for &b in bytes {
        h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01B3);
        h ^= h >> 29;
    }
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^ (h >> 31)
}

/// Board keys are hashes already; hashing them again only costs time.
#[derive(Default)]
pub(super) struct KeyHasher(u64);

impl Hasher for KeyHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        self.0 ^= hash(bytes);
    }
    fn write_u64(&mut self, key: u64) {
        self.0 = key;
    }
}

pub(super) type KeySet = HashSet<u64, BuildHasherDefault<KeyHasher>>;

/// One move out of a board, as an `expand` callback reports it.
pub(super) struct Edge<B, M> {
    pub(super) mv: M,
    pub(super) board: B,
    pub(super) goal: bool,
}

pub(super) enum Found<M> {
    /// The moves of a shortest path to a goal, first move first.
    Path(Vec<M>),
    /// Every board that can be reached was seen and none is a goal.
    Exhausted,
    /// `visit` asked to stop before a goal was found.
    Stopped,
    /// Too many boards to see them all.
    Capped,
}

/// Breadth-first search from `root` for the nearest goal, remembering at
/// most `cap` boards. `visit` sees each board before it is expanded and
/// returns whether to stop there; every goal as near as that board has been
/// ruled out by then.
pub(super) fn nearest<B: Copy, M: Copy>(
    root: B,
    cap: usize,
    key: impl Fn(&B) -> u64,
    mut visit: impl FnMut(&B) -> bool,
    mut expand: impl FnMut(&B, &mut Vec<Edge<B, M>>),
) -> Found<M> {
    let mut nodes: Vec<(B, Option<(u32, M)>)> = vec![(root, None)];
    let mut seen = KeySet::default();
    seen.insert(key(&root));
    let mut edges = Vec::new();
    let mut capped = false;
    let mut at = 0;
    while at < nodes.len() {
        let board = nodes[at].0;
        if visit(&board) {
            return Found::Stopped;
        }
        expand(&board, &mut edges);
        for edge in edges.drain(..) {
            if edge.goal {
                let mut path = vec![edge.mv];
                let mut from = at;
                while let Some((parent, mv)) = nodes[from].1 {
                    path.push(mv);
                    from = parent as usize;
                }
                path.reverse();
                return Found::Path(path);
            }
            if nodes.len() >= cap {
                capped = true;
            } else if seen.insert(key(&edge.board)) {
                nodes.push((edge.board, Some((at as u32, edge.mv))));
            }
        }
        at += 1;
    }
    if capped {
        Found::Capped
    } else {
        Found::Exhausted
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::{Rank, Suit};

    #[test]
    fn moving_popping_and_pushing_match_plain_vectors() {
        let card = |r: u8| Card::new(Suit::Hearts, Rank::from_u8(r).unwrap()).face_up();
        let mut plain: Vec<Vec<Card>> = vec![
            vec![card(1), card(2), card(3)],
            vec![],
            vec![card(4), card(5)],
            vec![card(6)],
        ];
        let mut flat = Columns::<4, 6>::new(plain.iter().map(Vec::as_slice)).unwrap();
        for (from, take, to) in [(0, 2, 2), (2, 3, 1), (3, 1, 0), (1, 1, 3), (2, 1, 0)] {
            let at = plain[from].len() - take;
            let tail = plain[from].split_off(at);
            plain[to].extend(tail);
            flat.move_tail(from, take, to);
            let popped = plain[to].pop().unwrap();
            assert_eq!(flat.pop(to), Some(code(&popped)));
            plain[from].push(popped);
            flat.push(from, code(&popped));
            for (i, column) in plain.iter().enumerate() {
                let want: Vec<u8> = column.iter().map(code).collect();
                assert_eq!(flat.col(i), want, "column {i}");
            }
        }
    }
}
