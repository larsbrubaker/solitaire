//! FreeCell plays itself out once every card left can go straight up.
//!
//! A player's move that sorts the board arms the finish
//! ([`AppModel::player_moved`]). `GameWidget` starts it when that move's
//! animation is over ([`AppModel::begin_auto_finish`]): the cards all go up
//! in the session at once, as one Undo step, and then fly there one after
//! another. The win is only announced when the last has landed
//! ([`AppModel::tick_auto_finish`]).
//!
//! The state is kept here and not in the widget because Undo, a new deal
//! and the main menu can all interrupt it without the widget being asked.

use super::*;
use crate::games::GameRules;
use crate::session::{apply_move, AppliedMoveRecord, Move};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AutoFinish {
    #[default]
    Idle,
    /// The board is sorted; start when nothing is moving any more.
    Armed,
    /// The board is won and the cards are in flight until `lands_at`.
    Playing { lands_at: Instant },
}

impl AppModel {
    /// The player has made a move by hand. Every FreeCell move comes here,
    /// as only that may set off the finish; an Undo must not.
    pub fn player_moved(&mut self) {
        self.auto_finish = if self.freecell_auto_finish && !self.finishing_moves().is_empty() {
            AutoFinish::Armed
        } else {
            AutoFinish::Idle
        };
    }

    /// Turn the finish on or off. Turning it on with a sorted board on the
    /// table starts it; turning it off lets cards in flight land.
    pub fn set_freecell_auto_finish(&mut self, on: bool) {
        self.freecell_auto_finish = on;
        self.save_settings();
        if !self.auto_finish_playing() {
            self.player_moved();
        }
    }

    pub fn auto_finish_playing(&self) -> bool {
        matches!(self.auto_finish, AutoFinish::Playing { .. })
    }

    /// Whether the finish still needs frames painted. It waits while a
    /// dialog is open.
    pub fn auto_finish_wants_draw(&self) -> bool {
        match self.auto_finish {
            AutoFinish::Idle => false,
            AutoFinish::Armed => !self.dialog_open(),
            AutoFinish::Playing { .. } => true,
        }
    }

    fn dialog_open(&self) -> bool {
        self.confirm.is_some() || self.help.is_some() || self.play_deal_dialog_open
    }

    /// Put every card up, if the finish is armed and nothing is in its way.
    /// The caller animates the records and says when they land.
    pub fn begin_auto_finish(&mut self) -> Option<Vec<AppliedMoveRecord>> {
        if self.auto_finish != AutoFinish::Armed || self.dialog_open() {
            return None;
        }
        self.auto_finish = AutoFinish::Idle;
        let moves = self.finishing_moves();
        let records = self.session.as_mut()?.try_apply_batch_recording(moves)?;
        self.clear_spider_hint();
        // Won already, in case nobody says when the cards land.
        self.auto_finish = AutoFinish::Playing {
            lands_at: Instant::now(),
        };
        Some(records)
    }

    pub fn set_auto_finish_landing(&mut self, lands_at: Instant) {
        if self.auto_finish_playing() {
            self.auto_finish = AutoFinish::Playing { lands_at };
        }
    }

    /// Announce the win once the last card has landed.
    pub fn tick_auto_finish(&mut self) {
        if let AutoFinish::Playing { lands_at } = self.auto_finish {
            if Instant::now() >= lands_at {
                self.settle_auto_finish();
            }
        }
    }

    /// End the finish now. The board was won when it began, so a hand left
    /// while the cards are in flight still counts.
    pub(super) fn settle_auto_finish(&mut self) {
        if self.auto_finish_playing() {
            self.mark_won();
        }
        self.auto_finish = AutoFinish::Idle;
    }

    /// The moves that win the FreeCell board by only playing cards up, or
    /// none when it isn't that far yet.
    fn finishing_moves(&self) -> Vec<Move> {
        let (Some(GameKind::FreeCell), Some(session)) = (self.kind, self.session.as_ref()) else {
            return Vec::new();
        };
        let rules = FreeCell::new();
        let mut piles = session.piles().clone();
        let mut moves = Vec::new();
        while let Some(m) = rules.auto_complete_step(&piles) {
            apply_move(&mut piles, &m);
            moves.push(m);
        }
        if rules.is_won(&piles) {
            moves
        } else {
            Vec::new()
        }
    }
}
