//! Undo stack — last-in-first-out history of applied moves.
//!
//! Each entry tracks whether the move was player-initiated or generated
//! by a rules-engine hook or a shuffle. `try_undo` can
//! unwind any chain of auto follow-ups in a single click.

use super::moves::Move;

#[derive(Clone, Debug, Default)]
pub struct UndoStack {
    history: Vec<(Move, Origin)>,
    shuffles: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
