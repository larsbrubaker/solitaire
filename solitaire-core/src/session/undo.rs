//! Undo stack — last-in-first-out history of applied moves.
//!
//! Each entry tracks whether the move was player-initiated or generated
//! by a rules-engine hook or a shuffle. `try_undo` can
//! unwind any chain of auto follow-ups in a single click.

use super::moves::Move;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct UndoStack {
    // Opening foundation moves belong to the deal, outside player Undo.
    #[serde(default)]
    pub(crate) opening: Vec<Move>,
    history: Vec<(Move, Origin)>,
    shuffles: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Origin {
    Player,
    Shuffle,
    FollowUp,
}

impl UndoStack {
    pub fn push_user(&mut self, m: Move) {
        self.history.push((m, Origin::Player));
    }

    pub fn push_auto(&mut self, m: Move) {
        self.history.push((m, Origin::FollowUp));
    }

    pub(super) fn push_shuffle(&mut self, first: Move) {
        self.history.push((first, Origin::Shuffle));
        self.shuffles += 1;
    }

    pub fn shuffle_count(&self) -> u32 {
        self.shuffles
    }

    pub fn pop(&mut self) -> Option<(Move, bool)> {
        let (m, origin) = self.history.pop()?;
        if origin == Origin::Shuffle {
            self.shuffles -= 1;
        }
        Some((m, origin == Origin::FollowUp))
    }

    pub fn len(&self) -> usize {
        self.history.len()
    }

    pub fn is_empty(&self) -> bool {
        self.history.is_empty()
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

impl UndoStack {
    /// Reconstruct the board from the original deal. Never apply an incomplete log.
    pub(crate) fn replay(&self, piles: &mut crate::piles::PileSet) -> bool {
        let mut next = piles.clone();
        let mut shuffles = 0;
        for (m, origin) in self
            .opening
            .iter()
            .copied()
            .map(|m| (m, Origin::FollowUp))
            .chain(self.history.iter().copied())
        {
            if m.from == m.to
                || m.from as usize >= next.len()
                || m.to as usize >= next.len()
                || m.take == 0
                || next.get(m.from).len() < (m.take as usize)
                || (m.swap_with_top && (m.take != 1 || next.get(m.to).is_empty()))
            {
                return false;
            }
            shuffles += u32::from(origin == Origin::Shuffle);
            super::apply_move(&mut next, &m);
        }
        if shuffles != self.shuffles {
            return false;
        }
        *piles = next;
        true
    }
}
