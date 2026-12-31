//! Hint computation and Mom's-shuffle helpers for [`AppModel`].
//!
//! Extracted from `app_model.rs` to keep that file under the 800-line
//! limit. These are all `&mut self` methods on `AppModel`; they reach
//! back into the parent module for the `fresh_seed` free function
//! and the shared game/hint types via `super`.

use super::*;
use crate::games::freecell_hint::FreeCellHinter;
use crate::games::hint::{Advice, Hint};
use crate::games::klondike_hint::KlondikeHinter;
use crate::games::spider_hint::spider_advice;

/// What the hints remember about the hand on the table.
#[derive(Default)]
pub(super) struct Hinters {
    klondike: KlondikeHinter,
    freecell: FreeCellHinter,
}

impl AppModel {
    /// Work out a hint for the board and show it: the HUD's Hint button,
    /// the 'h' hotkey and the Game menu's "Hint" all come here. Klondike,
    /// Spider and FreeCell have hints; on Mom's Solitaire and on a board
    /// already won this does nothing.
    ///
    /// The hint goes in `spider_hint` whatever the game. Only one game is
    /// ever on the table, and the code that draws it doesn't care which.
    pub fn show_hint(&mut self) {
        let Some(session) = self.session.as_ref().filter(|s| !s.is_won()) else {
            return;
        };
        let piles = session.piles();
        let advice = match self.kind {
            Some(GameKind::Spider) => spider_advice(piles),
            Some(GameKind::Klondike) => {
                let rules = Klondike::with_draw_count(self.klondike_draw_count);
                self.hinters.klondike.hint(&rules, piles)
            }
            Some(GameKind::FreeCell) => self.hinters.freecell.hint(piles),
            Some(GameKind::MomsSolitaire) | None => return,
        };
        let toast = match advice {
            // A move shows itself. A ring around the stock reads as "drop
            // here", so say what to do with it.
            Advice::Do(Hint::Move { .. }) => None,
            Advice::Do(Hint::StockDeal { .. }) if self.kind == Some(GameKind::Spider) => {
                Some("Deal more cards")
            }
            Advice::Do(Hint::StockDeal { .. }) => Some("Draw from stock"),
            // Without a hint, say so rather than leave the press unanswered.
            Advice::NothingLeft => Some("No useful moves left"),
            Advice::Unwinnable => Some("Can't be won from here - try Undo"),
            Advice::NotFound => Some("No hint found - try Undo"),
        };
        self.spider_hint = advice.hint();
        if self.spider_hint.is_some() {
            // Count up even when the hint is the same as before, so that
            // `GameWidget` plays its preview again.
            self.spider_hint_seq = self.spider_hint_seq.wrapping_add(1);
        }
        if let Some(toast) = toast {
            self.show_toast(toast);
        }
    }

    /// Drop any pending hint. Called by every move/undo path so
    /// the highlight never lingers past the board state it was computed
    /// for.
    pub fn clear_spider_hint(&mut self) {
        self.spider_hint = None;
    }

    /// Mom's Solitaire: shuffle the out-of-order cells in place,
    /// increment the on-screen shuffle counter, and clear any pending
    /// king-pickup. No-op on any other variant. Returns `true` if at
    /// least one swap was performed.
    pub fn try_moms_shuffle(&mut self) -> bool {
        if !matches!(self.kind, Some(GameKind::MomsSolitaire)) {
            return false;
        }
        let Some(session) = self.session.as_mut() else {
            return false;
        };
        let mut rng = StdRng::seed_from_u64(fresh_seed());
        let swaps = crate::games::moms::compute_shuffle_swaps(session.piles(), &mut rng);
        if swaps.is_empty() {
            return false;
        }
        // Shuffle swaps never satisfy Mom's user-facing `legal_move`
        // (which requires the destination to be an Ace gap matching
        // its left neighbour). Use the unchecked path; the swaps
        // still land on the undo stack.
        session.apply_shuffle(swaps);
        // A shuffle can put the last misplaced cards right. No gap takes
        // a card on a finished board, so this is the only place that win
        // can be noticed.
        let won = session.is_won();
        self.moms_waiting_king_at = None;
        if won {
            self.mark_won();
        }
        true
    }
}
