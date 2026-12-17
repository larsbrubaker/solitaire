//! Exercise the same pointer path as the desktop and web shells. Keep profile
//! changes in a dedicated test binary because the input profile is global.
use agg_gui::{
    geometry::{Rect, Size},
    input_profile::{set_input_profile, InputProfile},
    App, Modifiers, MouseButton,
};
use solitaire_core::{
    games::{
        moms::{resolve_click, ClickResolution},
        GameKind,
    },
    ui::{app_model::SharedModel, build_solitaire_app},
};

fn tap(app: &mut App, size: Size, b: Rect) {
    let (x, y) = (b.x + b.width / 2., size.height - b.y - b.height / 2.);
    app.on_mouse_down(x, y, MouseButton::Left, Modifiers::default());
    app.on_mouse_up(x, y, MouseButton::Left, Modifiers::default());
    app.layout(size);
}

fn buttons(app: &App) -> Vec<Rect> {
    app.root()
        .children()
        .iter()
        .find(|w| w.type_name() == "HudWidget")
        .unwrap()
        .children()
        .iter()
        .map(|w| w.bounds())
        .collect()
}

fn board(model: &SharedModel) -> Vec<Vec<solitaire_core::cards::Card>> {
    model
        .borrow()
        .session
        .as_ref()
        .unwrap()
        .piles()
        .iter()
        .map(|p| p.cards.clone())
        .collect()
}

fn check_landscape_board(model: &SharedModel, size: Size, kind: GameKind) {
    let area = solitaire_core::ui::layout::compute(size).playfield_rect;
    let m = model.borrow();
    let session = m.session.as_ref().unwrap();
    for pile in session.piles().iter() {
        if size.width == 844. {
            let min_width = match kind {
                GameKind::Klondike => 89.,
                GameKind::FreeCell => 80.,
                GameKind::Spider => 72.,
                GameKind::MomsSolitaire => 58.,
            };
            assert!(pile.card_w >= min_width, "{kind:?} is too small");
        }
        for i in 0..pile.cards.len().max(1) {
            let (x, y, w, h) = pile.card_rect(i);
            assert!(
                x >= area.x - 0.01
                    && y >= area.y - 0.01
                    && x + w <= area.x + area.width + 0.01
                    && y + h <= area.y + area.height + 0.01,
                "{kind:?} pile {} card {i} outside {area:?} at {x}, {y}",
                pile.id
            );
        }
    }
}

fn play(app: &mut App, model: &SharedModel, size: Size, kind: GameKind, seed: u64) {
    model.borrow_mut().start_game_with_seed(kind, seed);
    app.layout(size);
    let mut moves = 0;
    let mut prior = board(model);
    for step in 0..20 {
        let choices = {
            let m = model.borrow();
            let s = m.session.as_ref().unwrap();
            let mut choices = Vec::new();
            for p in s.piles().iter() {
                let i = p.cards.len().saturating_sub(1);
                let playable = if kind == GameKind::MomsSolitaire {
                    !matches!(
                        resolve_click(s.piles(), p.id, m.moms_waiting_king_at),
                        ClickResolution::Ignored
                    )
                } else {
                    !s.on_pile_click(p.id).is_empty()
                        || (!p.cards.is_empty() && s.single_click_move(p.id, i).is_some())
                };
                if playable {
                    let (x, y) = p.position_for(i);
                    choices.push(Rect::new(x, y, p.card_w, p.card_h));
                }
            }
            choices
        };
        if choices.is_empty() {
            break;
        }
        let before = board(model);
        tap(
            app,
            size,
            choices[(step * 7 + seed as usize) % choices.len()],
        );
        if size.width > size.height && agg_gui::input_profile::touch_ui_active() {
            check_landscape_board(model, size, kind);
        }
        if board(model) != before {
            moves += 1;
            prior = before;
        }
    }
    let b = buttons(app);
    println!(
        "{kind:?} {seed} {}x{}: {moves} moves, compact={}",
        size.width,
        size.height,
        b.last().unwrap().width > 0.
    );
    assert!(
        moves >= 5,
        "{kind:?} seed {seed} at {size:?} completed only {moves} moves"
    );
    let more = *b.last().unwrap();
    if more.width > 0. {
        tap(app, size, more);
        assert!(model.borrow().hud_hamburger_open);
        for button in buttons(app) {
            assert!(
                button.width > 0.
                    && button.x >= 0.
                    && button.y >= 0.
                    && button.x + button.width <= size.width
                    && button.y + button.height <= size.height,
                "{button:?}"
            );
        }
        let unchanged = board(model);
        tap(app, size, Rect::new(15., size.height - 105., 10., 10.));
        assert!(!model.borrow().hud_hamburger_open);
        assert_eq!(board(model), unchanged);
    }
    press_action(app, size, 1);
    assert_eq!(board(model), prior, "Undo {kind:?} {seed}");
}

fn press_action(app: &mut App, size: Size, index: usize) {
    let b = buttons(app);
    if b[index].width == 0. {
        tap(app, size, *b.last().unwrap());
    }
    let action = buttons(app)[index];
    assert!(action.width > 0.);
    tap(app, size, action);
}

#[test]
fn play_and_undo() {
    let (mut app, model) = build_solitaire_app();
    for (profile, w, h) in [
        (InputProfile::Desktop, 1280., 800.),
        (InputProfile::MobileIOS, 390., 844.),
        (InputProfile::MobileIOS, 844., 390.),
        (InputProfile::MobileIOS, 320., 568.),
        (InputProfile::MobileIOS, 568., 320.),
        (InputProfile::MobileAndroid, 740., 360.),
        (InputProfile::MobileIOS, 932., 430.),
    ] {
        set_input_profile(profile);
        let size = Size::new(w, h);
        for (draw, suits) in [(3, 2), (1, 4)] {
            model.borrow_mut().klondike_draw_count = draw;
            model.borrow_mut().spider_suit_count = suits;
            play(&mut app, &model, size, GameKind::Klondike, 42);
            play(&mut app, &model, size, GameKind::Spider, 42);
        }
        model.borrow_mut().spider_suit_count = 1;
        for kind in [
            GameKind::Klondike,
            GameKind::Spider,
            GameKind::FreeCell,
            GameKind::MomsSolitaire,
        ] {
            for seed in [7, 42, 1337] {
                play(&mut app, &model, size, kind, seed);
            }
        }
        let before = board(&model);
        press_action(&mut app, size, 3); // Mom's Shuffle
        assert_eq!(model.borrow().session.as_ref().unwrap().shuffle_count(), 1);
        press_action(&mut app, size, 1); // Undo
        assert_eq!(board(&model), before);
        assert_eq!(model.borrow().session.as_ref().unwrap().shuffle_count(), 0);
    }
}
