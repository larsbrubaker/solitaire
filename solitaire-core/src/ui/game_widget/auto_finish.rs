//! `GameWidget`'s side of FreeCell playing itself out: start it when the
//! table is still, and fly the cards up one after another. When it starts
//! and what it does to the hand is `AppModel`'s, in `app_model/auto_finish`.

use std::time::Duration;

use web_time::Instant;

use crate::session::AppliedMoveRecord;
use crate::ui::animation::CardAnim;

use super::GameWidget;

const FLIGHT: Duration = Duration::from_millis(280);
/// From the first card's start to the last one's, unless the cards are few
/// or many enough to reach the limits below.
const ALL_STARTS: Duration = Duration::from_millis(2_200);
const SHORTEST_GAP: Duration = Duration::from_millis(42);
const LONGEST_GAP: Duration = Duration::from_millis(170);

impl GameWidget {
    /// Run once a frame, after finished animations are dropped.
    pub(super) fn tick_auto_finish(&mut self) {
        let mut model = self.model.borrow_mut();
        model.tick_auto_finish();
        if self.auto_finishing && !model.auto_finish_playing() {
            // Landed, undone or left for another hand: whatever is still in
            // the air doesn't belong to the board any more.
            self.auto_finishing = false;
            self.animations.clear();
        }
        let still =
            self.drag.is_none() && self.animations.is_empty() && self.deck_animations.is_empty();
        if !still {
            return;
        }
        if let Some(records) = model.begin_auto_finish() {
            let lands_at = queue_finish(&mut self.animations, &records, Instant::now());
            model.set_auto_finish_landing(lands_at);
            self.auto_finishing = true;
            agg_gui::animation::request_draw();
        }
    }

    /// The board has a new size, so the flights lead to the wrong places.
    /// Let every card land at once.
    pub(super) fn land_auto_finish(&mut self) {
        if self.auto_finishing {
            self.animations.clear();
            self.model
                .borrow_mut()
                .set_auto_finish_landing(Instant::now());
            agg_gui::animation::request_draw();
        }
    }
}

/// Queue a flight for each record, one card each, and say when the last one
/// lands. The session has moved every card already, so each is drawn where
/// it lay until its turn.
pub(super) fn queue_finish(
    animations: &mut Vec<CardAnim>,
    records: &[AppliedMoveRecord],
    now: Instant,
) -> Instant {
    let gap = (ALL_STARTS / records.len().max(1) as u32).clamp(SHORTEST_GAP, LONGEST_GAP);
    let Some(table) = records.first().map(|r| &r.before) else {
        return now;
    };
    let mut lands_at = now;
    let mut flights = Vec::with_capacity(records.len());
    for (i, record) in records.iter().enumerate() {
        // Where the card lies now, before the ones above it have left: a
        // long column spreads out again as it gets shorter.
        let from = record.before.get(record.m.from);
        let to = record.after.get(record.m.to);
        let (Some(from_idx), Some(to_idx)) = (from.len().checked_sub(1), to.len().checked_sub(1))
        else {
            continue;
        };
        let (src_x, src_y) = table.get(record.m.from).position_for(from_idx);
        let (dst_x, dst_y) = to.position_for(to_idx);
        let start_at = now + gap * i as u32;
        lands_at = start_at + FLIGHT;
        flights.push(CardAnim {
            card: to.cards[to_idx],
            src_x,
            src_y,
            dst_x,
            dst_y,
            card_w: to.card_w,
            card_h: to.card_h,
            start_at,
            duration: FLIGHT,
            dst_pile: record.m.to,
            dst_hide_from: to_idx,
            flip: false,
            hold_before_start: true,
            late_appear_at: None,
        });
    }
    // Waiting cards are painted in this order, and the first to leave a
    // column lies on top of the rest.
    animations.extend(flights.into_iter().rev());
    lands_at
}
