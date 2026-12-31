//! Rewind card positions by the same grouped moves as Undo. Track slots so
//! two identical Spider cards never exchange identities.
use crate::{piles::PileSet, session::UndoStack, ui::animation::CardAnim};
use std::time::Duration;
use web_time::Instant;

pub(in crate::ui) fn rewind(
    before: &PileSet,
    after: &PileSet,
    mut undo: UndoStack,
) -> Vec<CardAnim> {
    let mut slots: Vec<Vec<_>> = before
        .iter()
        .map(|p| (0..p.len()).map(|i| (p.id, i)).collect())
        .collect();
    while let Some((m, follow)) = undo.pop() {
        let (from, to) = (m.from as usize, m.to as usize);
        if m.swap_with_top {
            let a = slots[from].pop().unwrap();
            let b = slots[to].pop().unwrap();
            slots[from].push(b);
            slots[to].push(a);
        } else {
            let split = slots[to].len() - m.take as usize;
            let mut moving = slots[to].split_off(split);
            if m.reverse_order {
                moving.reverse();
            }
            slots[from].extend(moving);
        }
        if !follow {
            break;
        }
    }
    let mut flights = Vec::new();
    let start_at = Instant::now();
    for p in after.iter() {
        for (i, &card) in p.cards.iter().enumerate() {
            let (id, j) = slots[p.id as usize][i];
            let source = before.get(id);
            let (src_x, src_y) = source.position_for(j);
            let (dst_x, dst_y) = p.position_for(i);
            let flip = source.cards[j].face_up != card.face_up;
            if src_x == dst_x && src_y == dst_y && !flip {
                continue;
            }
            flights.push(CardAnim {
                card,
                src_x,
                src_y,
                dst_x,
                dst_y,
                card_w: p.card_w,
                card_h: p.card_h,
                start_at,
                duration: Duration::from_millis(210),
                dst_pile: p.id,
                dst_hide_from: i,
                flip,
                hold_before_start: false,
                late_appear_at: None,
            });
        }
    }
    flights
}
