//! The collection screen driven through the whole app: real pointer and key
//! events, with the menu, HUD and dialogs it shares with the main games.
use super::*;
use crate::ui::app_model::{CollectionDeal, ConfirmAction, HelpKind};
use crate::ui::build_solitaire_app;
use agg_gui::{
    event::{Key, Modifiers},
    framebuffer::Framebuffer,
    App, GfxCtx,
};

struct Harness {
    app: App,
    model: SharedModel,
    size: Size,
    fb: Framebuffer,
}

impl Harness {
    fn new(width: u32, height: u32) -> Self {
        let (app, model) = build_solitaire_app();
        let mut harness = Self {
            app,
            model,
            size: Size::new(width.into(), height.into()),
            fb: Framebuffer::new(width, height),
        };
        harness.frame();
        harness
    }

    /// Start in the game with this id, reached through the list's model.
    fn playing(width: u32, height: u32, id: &str) -> Self {
        let mut harness = Self::new(width, height);
        harness.model.borrow_mut().open_collection();
        harness.open(id);
        harness
    }

    fn open(&mut self, id: &str) {
        let mut model = self.model.borrow_mut();
        let games = &model.collection.as_ref().unwrap().games;
        let index = games.iter().position(|g| g.0 == id).unwrap();
        model.open_collection_game(index);
        // One known deal, so that what the tests tap is always there.
        model.send_collection(Command::Deal(Some(43120)));
        drop(model);
        self.frame();
    }

    fn frame(&mut self) {
        self.app.layout(self.size);
        self.app.paint(&mut GfxCtx::new(&mut self.fb));
    }

    /// Press and release at a Y-up point, with a frame between the two.
    fn tap(&mut self, x: f64, y: f64) {
        let y = self.size.height - y;
        self.app
            .on_mouse_down(x, y, MouseButton::Left, Modifiers::default());
        self.frame();
        self.app
            .on_mouse_up(x, y, MouseButton::Left, Modifiers::default());
        self.frame();
    }

    fn tap_rect(&mut self, r: Rect) {
        self.tap(r.x + r.width / 2., r.y + r.height / 2.);
    }

    /// Labels and bounds of the buttons in the window: the HUD's, or an
    /// open dialog's.
    fn buttons(&self) -> Vec<(String, Rect)> {
        let window = Rect::new(0., 0., self.size.width, self.size.height);
        self.app
            .collect_inspector_nodes()
            .iter()
            .filter(|n| n.type_name == "Button" && n.screen_bounds.width > 0.)
            .filter(|n| window.contains(Point::new(n.screen_bounds.x, n.screen_bounds.y)))
            .map(|n| {
                let label = n.properties.iter().find(|p| p.0 == "label").unwrap();
                (label.1.clone(), n.screen_bounds)
            })
            .collect()
    }

    /// Tap a HUD button, through More when it has no room in the strip.
    fn tap_button(&mut self, label: &str) {
        let find = |h: &Self| {
            let buttons = h.buttons();
            buttons.iter().find(|b| b.0 == label).map(|b| b.1)
        };
        if find(self).is_none() {
            let index = self
                .model
                .borrow()
                .overflow
                .iter()
                .position(|a| a.label() == label)
                .unwrap_or_else(|| panic!("missing {label}"));
            crate::ui::menu_widget::handle_action(
                &mut self.model.borrow_mut(),
                &format!("toolbar-{index}"),
            );
            self.frame();
            return;
        }
        let rect = find(self).unwrap_or_else(|| panic!("no {label} button"));
        self.tap_rect(rect);
    }

    fn undo_count(&self) -> usize {
        self.model.borrow().collection_board().unwrap().undo
    }

    fn deal(&self) -> String {
        self.model.borrow().collection_board().unwrap().seed.clone()
    }

    fn table_center(&self) -> Point {
        Point::new(self.size.width / 2., self.size.height * 0.45)
    }

    fn type_keys(&mut self, text: &str) {
        for c in text.chars() {
            self.app.on_key_down(Key::Char(c), Modifiers::default());
        }
        self.frame();
    }
}

const WINDOWS: [(u32, u32); 3] = [(844, 390), (390, 844), (1024, 768)];

#[test]
fn title_to_list_to_game_and_back() {
    for (w, h) in WINDOWS {
        let mut t = Harness::new(w, h);
        let area = crate::ui::title_widget::area(t.size);
        t.tap_rect(crate::ui::title_widget::search(area));
        t.type_keys("Clock");
        let rect = crate::ui::title_widget::list::ListLayout::new(area, 1, 0).games[0].0;
        t.tap_rect(rect);
        assert_eq!(t.model.borrow().collection_board().unwrap().title, "Clock");

        // Play, leave for the list, and find the hand as it was.
        let p = t.table_center();
        t.tap(p.x, p.y);
        assert_eq!(t.undo_count(), 1, "{w}x{h}");
        let deal = t.deal();
        t.tap_button("Library");
        assert_eq!(t.model.borrow().confirm, None);
        t.tap_rect(rect);
        assert_eq!((t.undo_count(), t.deal()), (1, deal));
        t.tap_button("Library");
        assert_eq!(t.model.borrow().screen, Screen::Title);
    }
}

#[test]
fn main_menu_from_a_game_keeps_the_hand() {
    let mut t = Harness::playing(1024, 768, "clock");
    let p = t.table_center();
    t.tap(p.x, p.y);
    let deal = t.deal();
    t.tap_button("Library");
    assert_eq!(t.model.borrow().screen, Screen::Title);
    assert_eq!(t.model.borrow().confirm, None);
    t.model.borrow_mut().open_collection();
    let index = {
        let model = t.model.borrow();
        let games = &model.collection.as_ref().unwrap().games;
        games.iter().position(|g| g.0 == "clock").unwrap()
    };
    t.model.borrow_mut().open_collection_game(index);
    assert_eq!((t.undo_count(), t.deal()), (1, deal));
}

#[test]
fn hud_plays_and_undoes() {
    for (w, h) in WINDOWS {
        let mut t = Harness::playing(w, h, "clock");
        t.tap_button("Undo");
        assert_eq!(t.undo_count(), 0, "nothing to undo yet");
        t.tap_button("Turn next card");
        assert_eq!(t.undo_count(), 1, "{w}x{h}");
        t.tap_button("Undo");
        assert_eq!(t.undo_count(), 0, "{w}x{h}");

        t.tap_button("Turn next card");
        t.type_keys("u");
        assert_eq!(t.undo_count(), 0);
        t.tap_button("Turn next card");
        let command = Modifiers {
            meta: true,
            ..Modifiers::default()
        };
        t.app.on_key_down(Key::Char('z'), command);
        assert_eq!(t.undo_count(), 0);
    }
}

/// The game's own buttons are part of every turn, so they come before the
/// other actions when the strip is short of room.
#[test]
fn hud_keeps_the_games_buttons_out_of_more_on_a_desktop() {
    let t = Harness::playing(1024, 768, "spider");
    let labels: Vec<_> = t.buttons().into_iter().map(|b| b.0).collect();
    for label in ["Undo", "Deal a row", "New Deal"] {
        assert!(labels.iter().any(|l| l == label), "{label} in {labels:?}");
    }
}

#[test]
fn hud_buttons_survive_relayout_and_change_with_the_game() {
    let addresses = |t: &Harness| -> Vec<usize> {
        let mut layers = t.app.root().children().iter();
        let hud = layers.find(|w| w.type_name() == "HudWidget").unwrap();
        let address = |w: &dyn Widget| w as *const dyn Widget as *const () as usize;
        hud.children().iter().map(|w| address(w.as_ref())).collect()
    };
    let mut t = Harness::playing(844, 390, "clock");
    let before = addresses(&t);
    t.frame();
    let p = t.table_center();
    t.tap(p.x, p.y);
    assert_eq!(addresses(&t), before, "a move only changes what is enabled");

    // Same number of buttons, other labels.
    t.open("alibaba");
    let labels: Vec<_> = t.buttons().into_iter().map(|b| b.0).collect();
    assert!(!labels.iter().any(|l| l == "Turn next card"));
    t.tap_button("Turn a card");
    assert_eq!(t.undo_count(), 1);
}

#[test]
fn variant_change_asks_when_a_hand_is_being_played() {
    let mut t = Harness::playing(1024, 768, "spider");
    let chosen = |t: &Harness| {
        let model = t.model.borrow();
        let choices = &model.collection_board().unwrap().choices;
        choices.iter().position(|c| c.1).unwrap()
    };
    let (first, second) = (chosen(&t), (chosen(&t) + 1) % 3);
    t.tap_button("Deal a row");
    let ask = CollectionDeal::Variant(second);
    t.model.borrow_mut().request_collection_deal(ask);
    let question = Some(ConfirmAction::Collection(ask));
    assert_eq!(t.model.borrow().confirm, question);
    assert_eq!((chosen(&t), t.undo_count()), (first, 1), "only asked");

    // Cancel, then ask again and go ahead, in the dialog itself.
    t.frame();
    t.tap(1024. / 2. - 70., 768. / 2. - 64.);
    assert_eq!(t.model.borrow().confirm, None);
    assert_eq!((chosen(&t), t.undo_count()), (first, 1));
    t.model.borrow_mut().request_collection_deal(ask);
    t.frame();
    t.tap(1024. / 2. + 70., 768. / 2. - 64.);
    assert_eq!((chosen(&t), t.undo_count()), (second, 0));

    // A fresh hand has nothing to lose.
    let back = CollectionDeal::Variant(first);
    t.model.borrow_mut().request_collection_deal(back);
    assert_eq!(t.model.borrow().confirm, None);
    assert_eq!(chosen(&t), first);
}

#[test]
fn new_deal_and_restart_ask_when_a_hand_is_being_played() {
    let mut t = Harness::playing(1024, 768, "clock");
    let deal = t.deal();
    t.tap_button("Turn next card");
    t.tap_button("New Deal");
    let asked = t.model.borrow().confirm;
    assert_eq!(asked, Some(ConfirmAction::Collection(CollectionDeal::New)));
    t.model.borrow_mut().cancel_pending_action();
    t.model.borrow_mut().restart_current_deal();
    let asked = t.model.borrow().confirm;
    assert_eq!(
        asked,
        Some(ConfirmAction::Collection(CollectionDeal::Restart))
    );
    t.model.borrow_mut().confirm_pending_action();
    assert_eq!((t.undo_count(), t.deal()), (0, deal));
}

#[test]
fn deal_code_is_typed_in_the_dialog() {
    let mut t = Harness::playing(390, 844, "golf");
    t.model.borrow_mut().open_play_deal_dialog();
    t.frame();
    t.type_keys("3Kd-Q");
    t.tap_button("Play");
    assert!(!t.model.borrow().play_deal_dialog_open);
    assert_eq!(t.deal(), "3KdQ", "letters keep their case");

    // Bad codes keep the dialog open and the deal on the table.
    for bad in ["", "K3", "12", "3KdQabcd"] {
        t.model.borrow_mut().open_play_deal_dialog();
        let result = t.model.borrow_mut().commit_play_deal_dialog(bad);
        assert!(result.is_err(), "{bad:?}");
        assert!(t.model.borrow().play_deal_dialog_open);
    }
    t.model.borrow_mut().cancel_play_deal_dialog();
    assert_eq!(t.deal(), "3KdQ");

    // A hand being played is asked about first.
    t.model.borrow_mut().send_collection(Command::Button(0));
    t.model.borrow_mut().open_play_deal_dialog();
    t.model
        .borrow_mut()
        .commit_play_deal_dialog("5abC")
        .unwrap();
    assert_eq!(t.deal(), "3KdQ");
    t.model.borrow_mut().confirm_pending_action();
    assert_eq!(t.deal(), "5abC");
}

#[test]
fn help_shows_the_games_rules_and_record() {
    let mut t = Harness::playing(1024, 768, "clock");
    let (title, body) = t.model.borrow().collection_help();
    assert_eq!(title, "Clock — Rules");
    assert!(
        body.contains("fourth king") && body.contains("0 won"),
        "{body}"
    );
    t.model.borrow_mut().help = Some(HelpKind::Collection);
    t.frame();
    let nodes = t.app.collect_inspector_nodes();
    assert!(nodes.iter().any(|n| n.type_name == "MarkdownView"));
}

/// Only a real win is celebrated: a hand that ran out of moves or was
/// merely finished stays readable.
#[test]
fn only_a_win_counts_as_won() {
    let mut state = CollectionState::new();
    let index = |s: &CollectionState, id: &str| s.games.iter().position(|g| g.0 == id).unwrap();
    let clock = index(&state, "clock");
    state.open(clock).unwrap();
    let mut seen = [false; 2];
    for seed in 0..400 {
        state.send(Command::Deal(Some(seed))).unwrap();
        state.send(Command::Button(1)).unwrap();
        let b = state.board.as_ref().unwrap();
        assert!(b.done);
        assert_eq!(b.won, b.message == "Won!");
        seen[usize::from(b.won)] = true;
    }
    assert_eq!(seen, [true, true], "both endings turn up");
}

/// The confetti is for winning, not for looking at a hand won earlier.
#[test]
fn reopening_a_won_hand_does_not_celebrate_again() {
    let mut t = Harness::playing(844, 390, "clock");
    let celebrating = |t: &Harness| {
        let mut layers = t.app.root().children().iter();
        let table = layers.find(|w| w.type_name() == "Collection").unwrap();
        table.needs_draw()
    };
    let won = (0..400).any(|seed| {
        let mut model = t.model.borrow_mut();
        model.send_collection(Command::Deal(Some(seed)));
        model.send_collection(Command::Button(1));
        model.collection_board().unwrap().won
    });
    assert!(won);
    t.frame();
    assert!(celebrating(&t));

    let index = {
        let model = t.model.borrow();
        let games = &model.collection.as_ref().unwrap().games;
        games.iter().position(|g| g.0 == "clock").unwrap()
    };
    t.tap_button("Library");
    t.model.borrow_mut().open_collection_game(index);
    t.frame();
    assert!(t.model.borrow().collection_board().unwrap().won);
    assert!(!celebrating(&t));
    // Nor does a tap on the finished table.
    let p = t.table_center();
    t.tap(p.x, p.y);
    assert!(!celebrating(&t));

    // Taking back the last card and playing it again is a new win.
    t.tap_button("Undo");
    assert!(!t.model.borrow().collection.as_ref().unwrap().celebrate);
    t.tap_button("Turn next card");
    assert!(celebrating(&t));
}

/// Writes pictures of the screen to `$COLLECTION_PNGS`:
/// `COLLECTION_PNGS=dir cargo test -p solitaire-core render_pictures -- --ignored`
#[test]
#[ignore = "writes pictures for a person to look at"]
fn render_pictures() {
    use agg_gui::input_profile::{set_input_profile, InputProfile};
    let dir = std::path::PathBuf::from(std::env::var("COLLECTION_PNGS").unwrap());
    let save = |t: &mut Harness, name: &str| {
        t.frame();
        let (w, h) = (t.size.width as u32, t.size.height as u32);
        let png = agg_gui::screenshot::encode_png_rgba(&t.fb.pixels_flipped(), w, h).unwrap();
        std::fs::write(dir.join(format!("{name}-{w}x{h}.png")), png).unwrap();
    };
    for (w, h) in WINDOWS.into_iter().chain([(320, 568)]) {
        set_input_profile(if w == 1024 {
            InputProfile::Desktop
        } else {
            InputProfile::MobileIOS
        });
        let mut t = Harness::new(w, h);
        save(&mut t, "title");
        t.model
            .borrow_mut()
            .start_game_with_seed(crate::games::GameKind::Klondike, 42);
        save(&mut t, "klondike");
        t.model.borrow_mut().show_rules();
        save(&mut t, "rules");
        t.model.borrow_mut().help = None;
        t.model.borrow_mut().show_hint();
        save(&mut t, "hint");
        t.model.borrow_mut().request_main_menu();
        save(&mut t, "list");
        t.model
            .borrow_mut()
            .start_game_with_seed(crate::games::GameKind::FreeCell, 42);
        save(&mut t, "freecell");
        t.model.borrow_mut().request_main_menu();
        for id in [
            "clock",
            "golf",
            "spider",
            "pokersquares",
            "gaps",
            "concentration",
            "crazyquilt",
            "accordion",
        ] {
            t.open(id);
            save(&mut t, id);
        }
        // A long status: a card just sent to a foundation, with an
        // alternative offered, in a game that counts plays, redeals and stock.
        t.open("alhambra");
        let spots: Vec<_> = {
            let model = t.model.borrow();
            let cards = &model.collection_board().unwrap().cards;
            cards.iter().rev().map(|c| (c.0, c.1)).collect()
        };
        for (x, y) in spots {
            let mut model = t.model.borrow_mut();
            model.send_collection(Command::Click(x, y));
            if model
                .collection_board()
                .unwrap()
                .message
                .contains("highlighted")
            {
                break;
            }
        }
        save(&mut t, "alhambra");
        t.tap(28., h as f64 - 22.);
        save(&mut t, "menu");
        t.app.on_key_down(Key::Escape, Modifiers::default());
        t.model.borrow_mut().help = Some(HelpKind::Collection);
        save(&mut t, "help");
        t.model.borrow_mut().help = None;
        t.model.borrow_mut().open_play_deal_dialog();
        save(&mut t, "code");
        t.model.borrow_mut().cancel_play_deal_dialog();
        t.open("clock");
        let won = (0..400).any(|seed| {
            let mut model = t.model.borrow_mut();
            model.send_collection(Command::Deal(Some(seed)));
            model.send_collection(Command::Button(1));
            model.collection_board().unwrap().won
        });
        assert!(won);
        t.frame();
        std::thread::sleep(std::time::Duration::from_millis(300));
        save(&mut t, "won");
    }
    set_input_profile(InputProfile::Desktop);
}

#[test]
fn search_favorite_resume_and_manual_hint() {
    let mut h = Harness::new(390, 844);
    let a = crate::ui::title_widget::area(h.size);
    h.tap_rect(crate::ui::title_widget::search(a));
    h.type_keys("Aces Up");
    let list = crate::ui::title_widget::list::ListLayout::new(a, 1, 0);
    let game = list.games[0].0;
    h.tap(game.right() - 20., game.top() - 20.);
    assert_eq!(h.model.borrow().screen, Screen::Title);
    h.tap_rect(game);
    assert_eq!(
        h.model.borrow().collection_board().unwrap().title,
        "Aces Up"
    );
    assert!(h
        .model
        .borrow()
        .collection_board()
        .unwrap()
        .rings
        .is_empty());
    h.tap_button("Hint");
    assert!(!h
        .model
        .borrow()
        .collection_board()
        .unwrap()
        .message
        .is_empty());
    assert_eq!(h.undo_count(), 0);
    let deal = h.deal();
    h.tap_button("Library");
    h.tap(280., 820.);
    assert_eq!(h.deal(), deal);
    assert!(h
        .model
        .borrow()
        .collection_board()
        .unwrap()
        .rings
        .is_empty());
}

#[test]
fn marlin_card_motion_and_reduced_motion_leave_the_same_hand() {
    for reduced in [true, false] {
        let mut h = Harness::playing(390, 844, "klondike");
        h.model.borrow_mut().reduced_motion = reduced;
        let cards = h.model.borrow().collection_board().unwrap().cards.clone();
        h.model.borrow_mut().send_collection(Command::Button(0));
        h.frame();
        assert_eq!(h.undo_count(), 1);
        let table = h
            .app
            .root()
            .children()
            .iter()
            .find(|w| w.type_name() == "Collection")
            .unwrap();
        assert_eq!(table.needs_draw(), !reduced);
        h.tap_button("Undo");
        assert_eq!(h.model.borrow().collection_board().unwrap().cards, cards);
    }
}

#[test]
fn a_press_without_a_release_is_called_off() {
    let mut t = Harness::playing(1024, 768, "clock");
    let p = t.table_center();
    let y = t.size.height - p.y;
    t.app
        .on_mouse_down(p.x, y, MouseButton::Left, Modifiers::default());
    t.app.on_window_deactivated();
    t.app.on_window_activated();
    t.app
        .on_mouse_up(p.x, y, MouseButton::Left, Modifiers::default());
    assert_eq!(t.undo_count(), 0, "the release played a card");

    // Hidden while pressed, it hears of the loss when it is no longer
    // visible.
    let font = crate::ui::load_default_font();
    let mut table = Collection::new(t.model.clone(), font);
    table.press = Some(p);
    table.drag = Some((Vec::new(), p));
    t.model.borrow_mut().back_to_title();
    table.on_event(&Event::MouseCaptureLost);
    assert!(table.press.is_none() && table.drag.is_none());
}
