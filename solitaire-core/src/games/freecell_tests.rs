use super::*;
use crate::cards::Suit;
use crate::session::GameSession;

#[test]
fn deal_distributes_52_cards_across_8_cascades() {
    let s = GameSession::new(FreeCell::new(), 1);
    let total: usize = (CASCADE_FIRST..=CASCADE_LAST)
        .map(|id| s.piles.get(id).len())
        .sum();
    assert_eq!(total, 52);
    for id in CASCADE_FIRST..=CASCADE_FIRST + 3 {
        assert_eq!(s.piles.get(id).len(), 7);
    }
    for id in CASCADE_FIRST + 4..=CASCADE_LAST {
        assert_eq!(s.piles.get(id).len(), 6);
    }
    // All cards face-up.
    for id in CASCADE_FIRST..=CASCADE_LAST {
        assert!(s.piles.get(id).cards.iter().all(|c| c.face_up));
    }
}

#[test]
fn cell_accepts_single_card() {
    let rules = FreeCell::new();
    let mut piles = PileSet::from_slots(&rules.pile_layout(crate::session::DEFAULT_PLAYFIELD_RECT));
    piles
        .get_mut(CASCADE_FIRST)
        .cards
        .push(Card::new(Suit::Hearts, Rank::Two).face_up());
    let m = Move::simple(CASCADE_FIRST, 1, CELL_FIRST);
    assert!(rules.legal_move(&piles, &m));
}

#[test]
fn cell_rejects_when_full() {
    let rules = FreeCell::new();
    let mut piles = PileSet::from_slots(&rules.pile_layout(crate::session::DEFAULT_PLAYFIELD_RECT));
    piles
        .get_mut(CELL_FIRST)
        .cards
        .push(Card::new(Suit::Hearts, Rank::King).face_up());
    piles
        .get_mut(CASCADE_FIRST)
        .cards
        .push(Card::new(Suit::Hearts, Rank::Two).face_up());
    let m = Move::simple(CASCADE_FIRST, 1, CELL_FIRST);
    assert!(!rules.legal_move(&piles, &m));
}

#[test]
fn single_click_top_card_prefers_foundation() {
    let rules = FreeCell::new();
    let mut piles = PileSet::from_slots(&rules.pile_layout(crate::session::DEFAULT_PLAYFIELD_RECT));
    piles
        .get_mut(CASCADE_FIRST)
        .cards
        .push(Card::new(Suit::Hearts, Rank::Ace).face_up());
    piles
        .get_mut(CASCADE_FIRST + 1)
        .cards
        .push(Card::new(Suit::Spades, Rank::Two).face_up());

    let m = rules
        .single_click_move(&piles, CASCADE_FIRST, 0)
        .expect("ace can move to foundation");
    assert_eq!(m.from, CASCADE_FIRST);
    assert_eq!(m.to, FOUND_FIRST);
    assert_eq!(m.take, 1);
}

#[test]
fn single_click_run_moves_to_leftmost_legal_cascade() {
    let rules = FreeCell::new();
    let mut piles = PileSet::from_slots(&rules.pile_layout(crate::session::DEFAULT_PLAYFIELD_RECT));
    let src = CASCADE_FIRST + 4;
    for id in CASCADE_FIRST..=CASCADE_LAST {
        if id == src {
            continue;
        }
        piles
            .get_mut(id)
            .cards
            .push(Card::new(Suit::Spades, Rank::Two).face_up());
    }
    piles
        .get_mut(src)
        .cards
        .push(Card::new(Suit::Clubs, Rank::Ten).face_up());
    piles
        .get_mut(src)
        .cards
        .push(Card::new(Suit::Hearts, Rank::Nine).face_up());

    let left_dst = CASCADE_FIRST + 1;
    let right_dst = CASCADE_FIRST + 3;
    for dst in [left_dst, right_dst] {
        piles.get_mut(dst).cards.clear();
        piles
            .get_mut(dst)
            .cards
            .push(Card::new(Suit::Diamonds, Rank::Jack).face_up());
    }

    let m = rules
        .single_click_move(&piles, src, 0)
        .expect("10-9 run can move onto either jack");
    assert_eq!(m.from, src);
    assert_eq!(m.to, left_dst);
    assert_eq!(m.take, 2);
}

#[test]
fn all_eight_top_slots_stay_visible_above_their_cascades() {
    for (width, height) in [
        (1488., 750.),
        (1600., 700.),
        (2000., 500.),
        (820., 310.),
        (390., 800.),
    ] {
        let rect = Rect::new(12., 12., width, height);
        let slots = FreeCell::new().pile_layout(rect);
        assert_eq!(slots.len(), 16);
        for (i, slot) in slots.iter().enumerate() {
            assert_eq!(slot.id as usize, i);
        }
        for i in 0..N_CASCADES {
            let slot = &slots[i];
            let cascade = &slots[CASCADE_FIRST as usize + i];
            assert_eq!(
                slot.kind,
                if i < 4 {
                    PileKind::Cell
                } else {
                    PileKind::Foundation
                }
            );
            assert!(slot.show_empty_slot);
            assert_eq!(slot.origin_y, slots[0].origin_y);
            if i > 0 {
                assert!(slot.origin_x > slots[i - 1].origin_x + slots[i - 1].card_w);
            }
            if i == 0 || i == 7 {
                assert_eq!(cascade.origin_x, slot.origin_x);
            }
            if i == 4 {
                let gap = slot.origin_x - slots[3].origin_x - slot.card_w;
                let gutter = cascade.origin_x - slots[11].origin_x - cascade.card_w;
                assert!(gap > 2.0 * gutter);
            }
            assert!(cascade.origin_y + cascade.card_h < slot.origin_y);
        }
    }
}

#[test]
fn tall_rect_keeps_top_row_layout() {
    let rules = FreeCell::new();
    let slots = rules.pile_layout(Rect::new(0.0, 0.0, 390.0, 800.0));
    let eq = |a: f64, b: f64| (a - b).abs() < 1e-6;
    // Portrait boards use four-pixel gutters to maximize card width.
    let card_w = (390.0 - 7.0 * 4.0) / 8.0;
    let card_h = card_w * crate::games::CARD_ASPECT;
    let col_pitch = card_w + 4.0;
    assert!(eq(slots[CELL_FIRST as usize].card_h, card_h));
    // Cells in columns 0..=3, foundations in columns 4..=7, all in
    // the top row; cascades one row-pitch below at column 0.
    assert!(eq(slots[CELL_FIRST as usize].origin_x, 0.0));
    assert!(eq(slots[CELL_FIRST as usize].origin_y, 800.0 - card_h));
    assert!(eq(
        slots[FOUND_FIRST as usize].origin_x,
        4.0 * col_pitch + 4.8
    ));
    assert!(eq(slots[FOUND_FIRST as usize].origin_y, 800.0 - card_h));
    assert!(eq(slots[CASCADE_FIRST as usize].origin_x, 0.0));
    assert!(eq(
        slots[CASCADE_FIRST as usize].origin_y,
        800.0 - card_h - (card_h + 12.0)
    ));
}

#[test]
fn portrait_rect_scales_cascade_fans() {
    let rules = FreeCell::new();
    let rect = Rect::new(0.0, 0.0, 390.0, 800.0);
    let slots = rules.pile_layout(rect);
    let scale = slots[CASCADE_FIRST as usize].fan_scale;
    assert!(scale > 1.0, "portrait rect must stretch cascade fans");
    let step = scale * slots[CASCADE_FIRST as usize].card_h * crate::piles::FAN_DOWN_FACE_UP;
    assert!(step >= 35.9, "phone tap target is only {step} high");
    for i in 0..N_CASCADES as u8 {
        assert_eq!(slots[(CASCADE_FIRST + i) as usize].fan_scale, scale);
    }
    // Only cascades stretch — cells and foundations keep 1.0.
    for i in 0..4u8 {
        assert_eq!(slots[(CELL_FIRST + i) as usize].fan_scale, 1.0);
        assert_eq!(slots[(FOUND_FIRST + i) as usize].fan_scale, 1.0);
    }
    // Worst-case cascade (19 face-up cards) must still fit above
    // the playfield bottom at this scale.
    let mut pile = crate::piles::Pile::from_slot(&slots[CASCADE_FIRST as usize]);
    for _ in 0..19 {
        pile.cards
            .push(Card::new(Suit::Spades, Rank::King).face_up());
    }
    let (_, y_bottom) = pile.position_for(pile.cards.len() - 1);
    assert!(
        y_bottom >= rect.y,
        "worst-case cascade bottom {y_bottom} overflows the playfield"
    );
}

#[test]
fn wide_desktop_keeps_corner_indices_visible() {
    let rules = FreeCell::new();
    let slots = rules.pile_layout(Rect::new(0.0, 0.0, 2000.0, 500.0));
    for i in 0..N_CASCADES as u8 {
        let s = slots[(CASCADE_FIRST + i) as usize].fan_scale;
        assert!(
            s * crate::piles::FAN_DOWN_FACE_UP >= 0.24,
            "the corner suit must remain visible"
        );
    }
}

#[test]
fn multi_card_move_limited_by_empty_cells() {
    let rules = FreeCell::new();
    let mut piles = PileSet::from_slots(&rules.pile_layout(crate::session::DEFAULT_PLAYFIELD_RECT));
    // Fill every cell so empty_cells = 0.
    for id in CELL_FIRST..=CELL_LAST {
        piles
            .get_mut(id)
            .cards
            .push(Card::new(Suit::Hearts, Rank::King).face_up());
    }
    // Source cascade run: Q♠ J♥ 10♠ (alt-color descending).
    let src = CASCADE_FIRST;
    piles
        .get_mut(src)
        .cards
        .push(Card::new(Suit::Spades, Rank::Queen).face_up());
    piles
        .get_mut(src)
        .cards
        .push(Card::new(Suit::Hearts, Rank::Jack).face_up());
    piles
        .get_mut(src)
        .cards
        .push(Card::new(Suit::Spades, Rank::Ten).face_up());
    // Fill every other cascade so empty_cascades = 0 too.
    for id in (CASCADE_FIRST + 1)..=CASCADE_LAST {
        piles
            .get_mut(id)
            .cards
            .push(Card::new(Suit::Spades, Rank::Two).face_up());
    }
    // Destination = CASCADE_FIRST + 1 (overwrite top so K♥ is on top).
    let dst = CASCADE_FIRST + 1;
    piles.get_mut(dst).cards.clear();
    piles
        .get_mut(dst)
        .cards
        .push(Card::new(Suit::Hearts, Rank::King).face_up());
    // Re-fill the remaining other cascades.
    for id in (CASCADE_FIRST + 2)..=CASCADE_LAST {
        // Already filled above; nothing to do.
        assert!(!piles.get(id).is_empty());
    }
    // With 0 empty cells AND 0 empty cascades, max_movable = 1
    // — moving 3 cards must fail.
    let m = Move::simple(src, 3, dst);
    assert!(!rules.legal_move(&piles, &m));
}

#[test]
fn initial_deal_fits_uncompressed_on_phone_rects() {
    // Deepest fresh cascade is 7 all-face-up cards: 1 + 6·0.176 =
    // 2.06 card-heights, under the 3-card cascade budget → no fan
    // compression on turn one, either orientation.
    for rect in [
        Rect::new(0.0, 0.0, 908.0, 358.0),
        Rect::new(0.0, 0.0, 351.0, 740.0),
    ] {
        let mut s = GameSession::new(FreeCell::new(), 1);
        s.relayout(rect);
        for id in CASCADE_FIRST..=CASCADE_LAST {
            let p = s.piles.get(id);
            let natural = p.layout.pile_height(p.card_h, p.fan_scale, &p.cards);
            assert!(
                natural <= p.max_fan_extent + 1e-6,
                "cascade {id} natural extent {natural} exceeds cap {} at {rect:?}",
                p.max_fan_extent
            );
        }
    }
}

#[test]
fn exposing_an_ace_promotes_a_waiting_two_as_one_turn() {
    let mut hand = GameSession::new(FreeCell::new(), 42);
    for p in hand.piles.iter_mut() {
        p.cards.clear();
    }
    let heart = |rank| Card::new(Suit::Hearts, rank).face_up();
    hand.piles.get_mut(CASCADE_FIRST).cards =
        vec![heart(Rank::Three), heart(Rank::Ace), heart(Rank::King)];
    hand.piles.get_mut(CELL_FIRST).cards.push(heart(Rank::Two));
    hand.piles
        .get_mut(CASCADE_LAST)
        .cards
        .push(Card::new(Suit::Spades, Rank::Two).face_up());
    assert!(hand.rules.after_move(&hand.piles).is_none());
    let before = hand.piles.clone();
    let records = hand
        .try_apply_recording(Move::simple(CASCADE_FIRST, 1, CELL_LAST))
        .unwrap();
    assert_eq!(records.len(), 3);
    assert!(records[1..].iter().all(|r| r.is_auto));
    assert_eq!(
        hand.piles.get(FOUND_FIRST).cards,
        [heart(Rank::Ace), heart(Rank::Two)]
    );
    assert_eq!(
        hand.piles.get(CASCADE_FIRST).top(),
        Some(&heart(Rank::Three))
    );
    assert!(hand.piles.get(CELL_FIRST).is_empty());
    assert_eq!(hand.piles.get(CASCADE_LAST).len(), 1);
    assert!(hand.try_undo());
    for p in before.iter() {
        assert_eq!(p.cards, hand.piles.get(p.id).cards);
    }
    assert!(!hand.try_undo());
}
