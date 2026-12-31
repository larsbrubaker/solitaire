//! Dyn-trait wrapper around `GameSession<R>` so the UI layer can store
//! any of the four variants behind a single `Box<dyn DynGameSession>`
//! without making `GameWidget` generic.

use agg_gui::geometry::Rect;

use crate::cards::Suit;
use crate::games::GameRules;
use crate::piles::{PileId, PileSet};
use crate::session::{AppliedMoveRecord, GameSession, Move};

pub trait DynGameSession {
    fn history(&self) -> &crate::session::UndoStack;
    fn restore(&mut self, history: crate::session::UndoStack) -> bool;
    /// Settle a fresh or restored FreeCell deal before the first player input.
    fn settle_opening(&mut self) -> Vec<AppliedMoveRecord>;
    fn try_apply(&mut self, m: Move) -> bool;
    fn try_apply_recording(&mut self, m: Move) -> Option<Vec<AppliedMoveRecord>>;
    /// Apply a batch of moves as a single undo unit. Used for stock
    /// dispenses where one click yields N moves but the player
    /// thinks of it as one action.
    fn try_apply_batch(&mut self, moves: Vec<Move>) -> bool;
    fn try_apply_batch_recording(&mut self, moves: Vec<Move>) -> Option<Vec<AppliedMoveRecord>>;
    /// Apply a move bypassing `legal_move`. Used by engine-initiated
    /// actions like Mom's Solitaire's Shuffle that intentionally fall
    /// outside the user-facing move grammar.
    fn apply_forced(&mut self, m: Move);
    fn apply_shuffle(&mut self, swaps: Vec<(PileId, PileId)>);
    fn shuffle_count(&self) -> u32;
    fn try_undo(&mut self) -> bool;
    fn legal_move(&self, m: &Move) -> bool;
    fn on_pile_click(&self, pile: PileId) -> Vec<Move>;
    fn single_click_move(&self, pile: PileId, card_idx: usize) -> Option<Move>;
    fn auto_complete_step(&self) -> Option<Move>;
    fn piles(&self) -> &PileSet;
    /// Mutable access to the live `PileSet` — used by tests that need
    /// to set up a specific board layout without running through the
    /// move engine. Not called by production UI code.
    #[cfg(test)]
    fn piles_mut(&mut self) -> &mut PileSet;
    fn is_won(&self) -> bool;
    fn game_slug(&self) -> &'static str;
    fn seed(&self) -> u64;
    fn has_moves(&self) -> bool;
    /// Rewrite the suit of EVERY card in every pile to `suit`, in
    /// place. Used by 1-suit Spider's active-suit swap, where every
    /// card already shares one suit so the change is purely cosmetic:
    /// pile shapes, ranks, face-up flags, and the undo history (which
    /// stores only pile ids + counts, never cards) all stay valid, so
    /// progress is preserved and undo keeps working.
    fn remap_all_suits(&mut self, suit: Suit);
    /// Re-run the active rules' `pile_layout` for `rect` and apply
    /// the resulting positions / sizes to the existing piles. Card
    /// stacks are preserved.
    fn relayout(&mut self, rect: Rect);
}

impl<R: GameRules> DynGameSession for GameSession<R> {
    fn history(&self) -> &crate::session::UndoStack {
        &self.undo
    }
    fn restore(&mut self, history: crate::session::UndoStack) -> bool {
        if !history.replay(&mut self.piles) {
            return false;
        }
        self.undo = history;
        true
    }
    fn settle_opening(&mut self) -> Vec<AppliedMoveRecord> {
        let mut records = Vec::new();
        while let Some(m) = self.rules.after_move(&self.piles) {
            let before = self.piles.clone();
            crate::session::apply_move(&mut self.piles, &m);
            if self.undo.is_empty() {
                self.undo.opening.push(m);
            } else {
                // An older hand may have stopped with a low card exposed.
                // Group its promotion with the last move already on file.
                self.undo.push_auto(m);
            }
            records.push(AppliedMoveRecord {
                m,
                before,
                after: self.piles.clone(),
                is_auto: true,
            });
        }
        records
    }
    fn try_apply(&mut self, m: Move) -> bool {
        GameSession::try_apply(self, m)
    }
    fn try_apply_recording(&mut self, m: Move) -> Option<Vec<AppliedMoveRecord>> {
        GameSession::try_apply_recording(self, m)
    }
    fn try_apply_batch(&mut self, moves: Vec<Move>) -> bool {
        GameSession::try_apply_batch(self, moves)
    }
    fn try_apply_batch_recording(&mut self, moves: Vec<Move>) -> Option<Vec<AppliedMoveRecord>> {
        GameSession::try_apply_batch_recording(self, moves)
    }
    fn apply_forced(&mut self, m: Move) {
        GameSession::apply_forced(self, m);
    }
    fn apply_shuffle(&mut self, swaps: Vec<(PileId, PileId)>) {
        GameSession::apply_shuffle(self, swaps);
    }
    fn shuffle_count(&self) -> u32 {
        self.undo.shuffle_count()
    }
    fn try_undo(&mut self) -> bool {
        GameSession::try_undo(self)
    }
    fn legal_move(&self, m: &Move) -> bool {
        self.rules.legal_move(&self.piles, m)
    }
    fn on_pile_click(&self, pile: PileId) -> Vec<Move> {
        self.rules.on_pile_click(&self.piles, pile)
    }
    fn single_click_move(&self, pile: PileId, card_idx: usize) -> Option<Move> {
        self.rules.single_click_move(&self.piles, pile, card_idx)
    }
    fn auto_complete_step(&self) -> Option<Move> {
        self.rules.auto_complete_step(&self.piles)
    }
    fn piles(&self) -> &PileSet {
        &self.piles
    }
    #[cfg(test)]
    fn piles_mut(&mut self) -> &mut PileSet {
        &mut self.piles
    }
    fn is_won(&self) -> bool {
        GameSession::is_won(self)
    }
    fn game_slug(&self) -> &'static str {
        self.rules.game_slug()
    }
    fn seed(&self) -> u64 {
        self.seed
    }
    fn has_moves(&self) -> bool {
        !self.undo.is_empty()
    }
    fn remap_all_suits(&mut self, suit: Suit) {
        // Guard the 1-suit-only contract: every card on the board must
        // already share a single suit, so rewriting them all is a pure
        // re-skin. Calling this on a mixed-suit session (e.g. 2- or
        // 4-suit Spider) would silently collapse distinct suits and
        // corrupt the game — catch that in debug builds. Release
        // behavior is unchanged.
        debug_assert!(
            {
                let mut seen: Option<Suit> = None;
                self.piles
                    .iter()
                    .flat_map(|p| p.cards.iter())
                    .all(|c| match seen {
                        Some(s) => c.suit == s,
                        None => {
                            seen = Some(c.suit);
                            true
                        }
                    })
            },
            "remap_all_suits called on a mixed-suit session"
        );
        for pile in self.piles.iter_mut() {
            for card in &mut pile.cards {
                card.suit = suit;
            }
        }
    }
    fn relayout(&mut self, rect: Rect) {
        GameSession::relayout(self, rect);
    }
}
