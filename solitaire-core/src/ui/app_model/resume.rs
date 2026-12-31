//! Local Classic resume data. Rebuild from the deal and its grouped undo history.
use super::*;
use crate::{platform, session::UndoStack};
type Saved = (u64, String, UndoStack, bool);
fn key(kind: GameKind) -> String {
    format!("classic-v1-{}", kind.slug())
}
impl AppModel {
    fn variant(&self, kind: GameKind) -> String {
        match kind {
            GameKind::Klondike => self.klondike_draw_count.to_string(),
            GameKind::FreeCell => self.freecell_winnable_only.to_string(),
            GameKind::Spider => self.spider_suit_count.to_string(),
            GameKind::MomsSolitaire => String::new(),
        }
    }
    pub(in crate::ui) fn save_hand(&self) {
        let (Some(kind), Some(hand)) = (self.kind, &self.session) else {
            return;
        };
        let turn = (self.hand_epoch, hand.history().len());
        if self.saved_turn.get() == Some(turn) {
            return;
        }
        if let Ok(raw) = serde_json::to_string(&(
            hand.seed(),
            self.variant(kind),
            hand.history(),
            self.win_reported,
        )) {
            platform::storage_save(&key(kind), &raw);
            self.saved_turn.set(Some(turn));
        }
    }
    pub(in crate::ui) fn resume(&mut self, kind: GameKind) {
        self.opening_motion.clear();
        if let Some((hand, reported)) = self.parked.remove(&kind) {
            self.hand_epoch = self.hand_epoch.wrapping_add(1);
            self.win_reported = reported;
            self.session = Some(hand);
            self.kind = Some(kind);
            self.hinters = Default::default();
        } else if let Some((seed, _, history, reported)) = platform::storage_load(&key(kind))
            .and_then(|s| serde_json::from_str::<Saved>(&s).ok())
            .filter(|s| s.1 == self.variant(kind))
        {
            self.deal_session(kind, seed, Some((history, reported)));
        } else {
            self.start_game(kind);
        }
        self.screen = if self.session.as_ref().is_some_and(|s| s.is_won()) {
            Screen::Won
        } else {
            Screen::Game
        };
    }
}

impl AppModel {
    pub fn start_game_with_seed(&mut self, kind: GameKind, seed: u64) {
        self.deal_session(kind, seed, None);
    }

    // Restored hands replay the opening stored with their original deal.
    fn deal_session(&mut self, kind: GameKind, seed: u64, saved: Option<(UndoStack, bool)>) {
        self.opening_motion.clear();
        self.settle_auto_finish();
        self.toast = None;
        self.hinters = hints::Hinters::default();
        let mut session: Box<dyn DynGameSession> = match kind {
            GameKind::Klondike => Box::new(GameSession::new(
                Klondike::with_draw_count(self.klondike_draw_count),
                seed,
            )),
            GameKind::FreeCell => {
                // When the winnable-only toggle is on, `start_game`
                // hands us a Microsoft game number (1..1_000_000) cast
                // into a u64. Build the FreeCell rules with that
                // number so the deal reproduces Jim Horne's classic
                // layout. Restart-with-same-seed then re-deals the
                // exact same Microsoft game.
                let rules =
                    if self.freecell_winnable_only && seed > 0 && seed <= MS_FREECELL_MAX_U64 {
                        FreeCell::with_ms_game_number(seed as u32)
                    } else {
                        FreeCell::new()
                    };
                Box::new(GameSession::new(rules, seed))
            }
            GameKind::Spider => Box::new(GameSession::new(
                Spider {
                    suit_count: self.spider_suit_count,
                    one_suit: self.spider_one_suit,
                },
                seed,
            )),
            GameKind::MomsSolitaire => Box::new(GameSession::new(MomsSolitaire::new(), seed)),
        };
        self.hand_epoch = self.hand_epoch.wrapping_add(1);
        self.win_reported =
            saved.is_some_and(|(history, reported)| session.restore(history) && reported);
        if kind == GameKind::FreeCell {
            self.opening_motion = session.settle_opening();
        }
        self.session = Some(session);
        self.kind = Some(kind);
        self.screen = Screen::Game;
        self.confirm = None;
        // Dismiss transient controls and selections from the previous deal.
        self.moms_waiting_king_at = None;
        self.overflow.clear();
        self.spider_hint = None;
    }
}
