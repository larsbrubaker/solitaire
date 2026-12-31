//! Win-celebration trigger latch.
//!
//! `GameWidget` fires a one-shot [`agg_gui::confetti::ConfettiSystem`]
//! burst when the board first enters its won state. `WinLatch` turns the
//! per-frame "are we won?" query into a single not-won -> won *edge* so
//! the burst fires exactly once per win, and it tells the widget when to
//! drop a live burst so a stale one can never linger.
//!
//! The latch re-arms whenever the board leaves the won state. In
//! practice the app only leaves `Screen::Won` via a new deal, restart,
//! or game switch (all of which reset back to `Screen::Game`, or to
//! `Screen::Title` where the session is gone entirely — both report
//! not-won), so a fresh win after any of those celebrates again.

use agg_gui::confetti::ConfettiSystem;
use agg_gui::draw_ctx::DrawCtx;
use agg_gui::geometry::Rect;
use web_time::Instant;

use crate::render::{CONFETTI_COUNT, CONFETTI_PALETTE};

/// The confetti burst over a won board, for `GameWidget` and the More Games
/// table. Paint-only: input keeps working while it plays.
#[derive(Default)]
pub(in crate::ui) struct Celebration {
    latch: WinLatch,
    /// The burst now playing, dropped once every flake has expired.
    confetti: Option<ConfettiSystem>,
    /// Wall-clock of the previous tick, for the `dt` the simulation
    /// advances by. `None` on the first frame of a burst (dt = 0).
    last_tick: Option<Instant>,
}

impl Celebration {
    /// Whether a burst is playing and needs more frames.
    pub fn is_active(&self) -> bool {
        self.confetti.is_some()
    }

    /// Call every frame, last. Fires a burst over `area` when `won` first
    /// turns true, then advances and paints it; any not-won frame (normal
    /// play, a new deal, another game) drops it so a stale one can't
    /// linger. `deal_seed` varies the burst without OS randomness.
    pub fn paint(&mut self, ctx: &mut dyn DrawCtx, won: bool, area: Rect, deal_seed: u64) {
        match self.latch.observe(won) {
            CelebrationAction::Fire => {
                self.confetti = Some(ConfettiSystem::burst(
                    area,
                    CONFETTI_COUNT,
                    CONFETTI_PALETTE,
                    // Salted so it doesn't mirror the deal's own RNG stream.
                    deal_seed ^ 0x57E2_D0FF_C0FF_EE01,
                ));
                self.last_tick = None;
            }
            CelebrationAction::Drop => {
                self.confetti = None;
                self.last_tick = None;
            }
            CelebrationAction::Keep => {}
        }
        if let Some(confetti) = self.confetti.as_mut() {
            let now = Instant::now();
            let dt = self
                .last_tick
                .map(|prev| now.duration_since(prev).as_secs_f64())
                .unwrap_or(0.0);
            self.last_tick = Some(now);
            if confetti.tick(dt) {
                confetti.paint(ctx);
            } else {
                self.confetti = None;
                self.last_tick = None;
            }
        }
    }
}

/// What the widget should do with its confetti this frame, decided from
/// the current won state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CelebrationAction {
    /// Leave the current confetti (if any) alone — a burst that is
    /// already playing keeps animating.
    Keep,
    /// Spawn a fresh burst: this frame is the not-won -> won edge.
    Fire,
    /// Drop any live burst and reset its timing — the board is no
    /// longer in a won state (normal play, a new deal, or we left the
    /// playfield entirely), so nothing should be celebrating.
    Drop,
}

/// Edge detector for the win celebration.
#[derive(Default)]
pub(super) struct WinLatch {
    /// Whether we've already fired for the current won episode.
    fired: bool,
}

impl WinLatch {
    /// Decide this frame's confetti action from the current won state.
    ///
    /// * not won -> [`CelebrationAction::Drop`] and re-arm, so any burst
    ///   from a previous win is cleared and the next win fires again.
    /// * first won frame -> [`CelebrationAction::Fire`].
    /// * still won after firing -> [`CelebrationAction::Keep`].
    pub fn observe(&mut self, won: bool) -> CelebrationAction {
        if !won {
            self.fired = false;
            return CelebrationAction::Drop;
        }
        if self.fired {
            return CelebrationAction::Keep;
        }
        self.fired = true;
        CelebrationAction::Fire
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fires_once_on_transition() {
        let mut latch = WinLatch::default();
        // Not won yet: no burst, nothing to keep.
        assert_eq!(latch.observe(false), CelebrationAction::Drop);
        // First won frame: fire.
        assert_eq!(latch.observe(true), CelebrationAction::Fire);
    }

    #[test]
    fn keeps_while_still_won() {
        let mut latch = WinLatch::default();
        assert_eq!(latch.observe(true), CelebrationAction::Fire);
        // Subsequent won frames keep the running burst, never re-fire.
        assert_eq!(latch.observe(true), CelebrationAction::Keep);
        assert_eq!(latch.observe(true), CelebrationAction::Keep);
    }

    #[test]
    fn drops_and_rearms_after_leaving_won_state() {
        let mut latch = WinLatch::default();
        assert_eq!(latch.observe(true), CelebrationAction::Fire);
        assert_eq!(latch.observe(true), CelebrationAction::Keep);
        // Leaving the won state (new deal / restart / switch / Home)
        // drops any live burst and re-arms.
        assert_eq!(latch.observe(false), CelebrationAction::Drop);
        // Winning again fires a fresh celebration.
        assert_eq!(latch.observe(true), CelebrationAction::Fire);
    }

    #[test]
    fn stays_dropped_while_never_won() {
        let mut latch = WinLatch::default();
        for _ in 0..5 {
            assert_eq!(latch.observe(false), CelebrationAction::Drop);
        }
    }
}
