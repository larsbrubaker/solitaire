//! What a click on Klondike's stock looks like: a draw deals its cards into
//! the waste one by one, and only the recycle flips the whole deck.

use agg_gui::geometry::Rect;

use crate::games::klondike::{KLONDIKE_STOCK, KLONDIKE_WASTE};
use crate::games::GameKind;

use super::win_report_tests::widget;

#[test]
fn a_draw_of_three_flies_each_card_to_its_own_place() {
    let (mut widget, model) = widget();
    {
        let mut m = model.borrow_mut();
        m.klondike_draw_count = 3;
        m.start_game_with_seed(GameKind::Klondike, 5);
        let session = m.session.as_mut().unwrap();
        session.relayout(Rect::new(0.0, 0.0, 1200.0, 800.0));
    }
    let (x, y, stock) = {
        let m = model.borrow();
        let p = m.session.as_ref().unwrap().piles().get(KLONDIKE_STOCK);
        let centre = (p.origin_x + p.card_w / 2.0, p.origin_y + p.card_h / 2.0);
        (centre.0, centre.1, p.cards.clone())
    };
    assert!(widget.try_pile_click(x, y));
    assert!(widget.deck_animations.is_empty(), "a draw is no recycle");
    {
        let m = model.borrow();
        let waste = m.session.as_ref().unwrap().piles().get(KLONDIKE_WASTE);
        assert_eq!(widget.animations.len(), 3);
        for (i, anim) in widget.animations.iter().enumerate() {
            let dealt = stock[stock.len() - 1 - i].face_up();
            assert_eq!(anim.card, dealt, "card {i} off the stock flies {i}th");
            assert_eq!(anim.card, waste.cards[i], "and lies there afterwards");
            assert_eq!((anim.dst_x, anim.dst_y), waste.position_for(i));
            assert_eq!(anim.dst_hide_from, i, "hidden until it lands");
            assert!(anim.flip, "back first, then its face");
        }
        for pair in widget.animations.windows(2) {
            assert!(pair[0].start_at + pair[0].duration <= pair[1].start_at);
        }
    }

    for _ in 1..stock.len() / 3 {
        assert!(widget.try_pile_click(x, y));
    }
    widget.animations.clear();
    assert!(widget.deck_animations.is_empty());
    assert!(widget.try_pile_click(x, y));
    assert_eq!(
        widget.deck_animations.len(),
        1,
        "the recycle flips the deck"
    );
    assert!(widget.animations.is_empty());
    let deck = &widget.deck_animations[0];
    assert_eq!(deck.card_count as usize, stock.len());
    assert_eq!(deck.top_card, stock[0].face_up());
}
