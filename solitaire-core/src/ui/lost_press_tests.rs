//! A press that ends without a release: the window loses the keyboard, or
//! the screen changes, while the button is down. agg-gui then sends
//! `MouseCaptureLost`, and what was begun is called off. Also the keyboard
//! after a shell's sheet is answered.

use super::app_model::{Screen, SharedModel};
use super::{build_solitaire_app_with, load_default_font};
use crate::games::GameKind;
use crate::piles::{Pile, PileKind};
use agg_gui::event::{Key, Modifiers, MouseButton};
use agg_gui::{App, Button, Framebuffer, GfxCtx, ModalSheet, Size, Widget};
use std::cell::Cell;
use std::rc::Rc;

const WINDOW: Size = Size {
    width: 1024.0,
    height: 768.0,
};

struct Table {
    app: App,
    model: SharedModel,
}

impl Table {
    fn new(sheets: Vec<Box<dyn Widget>>) -> Self {
        let (app, model) = build_solitaire_app_with(sheets);
        let mut table = Self { app, model };
        table.frame();
        table
    }

    fn freecell() -> Self {
        let mut table = Self::new(Vec::new());
        let mut model = table.model.borrow_mut();
        model.reduced_motion = true;
        model.start_game_with_seed(GameKind::FreeCell, 5);
        drop(model);
        table.frame();
        table
    }

    fn frame(&mut self) {
        self.app.layout(WINDOW);
        let mut fb = Framebuffer::new(WINDOW.width as u32, WINDOW.height as u32);
        self.app.paint(&mut GfxCtx::new(&mut fb));
    }

    // Points are Y-up, as the piles are; the app takes them Y-down.
    fn down(&mut self, (x, y): (f64, f64)) {
        let y = WINDOW.height - y;
        self.app
            .on_mouse_down(x, y, MouseButton::Left, Modifiers::default());
        self.frame();
    }

    fn drag_to(&mut self, (x, y): (f64, f64)) {
        self.app.on_mouse_move(x, WINDOW.height - y);
        self.frame();
    }

    fn up(&mut self, (x, y): (f64, f64)) {
        let y = WINDOW.height - y;
        self.app
            .on_mouse_up(x, y, MouseButton::Left, Modifiers::default());
        self.frame();
    }

    fn switch_window_and_back(&mut self) {
        self.app.on_window_deactivated();
        self.frame();
        self.app.on_window_activated();
        self.frame();
    }

    fn pile<T>(&self, kind: PileKind, read: impl Fn(&Pile) -> T) -> T {
        let model = self.model.borrow();
        let piles = model.session.as_ref().unwrap().piles();
        let pile = piles.iter().find(|p| p.kind == kind).unwrap();
        read(pile)
    }

    fn centre(&self, kind: PileKind) -> (f64, f64) {
        self.pile(kind, |p| {
            let (x, y, w, h) = p.card_rect(p.len().saturating_sub(1));
            (x + w / 2.0, y + h / 2.0)
        })
    }

    fn in_cell(&self) -> usize {
        self.pile(PileKind::Cell, |p| p.len())
    }
}

#[test]
fn a_card_dragged_to_a_cell_lands_there() {
    let mut t = Table::freecell();
    let (card, cell) = (t.centre(PileKind::Tableau), t.centre(PileKind::Cell));
    t.down(card);
    t.drag_to(cell);
    t.up(cell);
    assert_eq!(t.in_cell(), 1);
}

#[test]
fn a_drag_is_called_off_when_the_window_is_left() {
    let mut t = Table::freecell();
    let (card, cell) = (t.centre(PileKind::Tableau), t.centre(PileKind::Cell));
    t.down(card);
    t.drag_to(cell);
    t.switch_window_and_back();
    t.up(cell);
    assert_eq!(t.in_cell(), 0, "the button's release moved the card");
    t.down(cell);
    t.up(cell);
    assert_eq!(t.in_cell(), 0, "a later click moved the card");
}

#[test]
fn a_drag_is_called_off_when_the_screen_changes() {
    let mut t = Table::freecell();
    let (card, cell) = (t.centre(PileKind::Tableau), t.centre(PileKind::Cell));
    t.down(card);
    t.drag_to(cell);
    t.model.borrow_mut().back_to_title();
    t.frame();
    t.up(cell);
    t.model.borrow_mut().resume(GameKind::FreeCell);
    t.frame();
    t.down(cell);
    t.up(cell);
    assert_eq!(t.in_cell(), 0);
}

#[test]
fn a_game_pressed_in_the_library_does_not_open_after_the_window_is_left() {
    let mut t = Table::new(Vec::new());
    let area = super::title_widget::area(WINDOW);
    let first = super::title_widget::list::ListLayout::new(area, 55, 0).games[0].0;
    let game = (first.x + first.width / 2.0, first.y + first.height / 2.0);
    t.down(game);
    t.switch_window_and_back();
    t.up(game);
    assert_eq!(t.model.borrow().screen, Screen::Title);
    t.down(game);
    t.up(game);
    assert_ne!(t.model.borrow().screen, Screen::Title, "a click opens it");
}

/// Solitaire takes its keys from `on_unconsumed_key`, which needs no focus,
/// and uses no key's release. So it hears them whoever had the focus last.
#[test]
fn keys_work_after_a_sheet_is_answered_by_key_or_mouse() {
    for by_key in [true, false] {
        let visible = Rc::new(Cell::new(true));
        let close = || {
            let visible = Rc::clone(&visible);
            move || visible.set(false)
        };
        let button = Button::new("Send", load_default_font())
            .on_click(close())
            .with_default_action();
        let sheet = ModalSheet::new(Rc::clone(&visible), Box::new(button))
            .with_panel_size(Size::new(400.0, 200.0))
            .with_cancel_action(close());
        let mut t = Table::new(vec![Box::new(sheet)]);
        if by_key {
            t.app.on_key_down(Key::Enter, Modifiers::default());
            t.app.on_key_up(Key::Enter, Modifiers::default());
        } else {
            let mut points = (0..38).flat_map(|y| (0..25).map(move |x| (x * 40, y * 20)));
            while visible.get() {
                let (x, y) = points.next().expect("a click answers the sheet");
                let (x, y) = (f64::from(x), f64::from(y));
                t.app
                    .on_mouse_down(x, y, MouseButton::Left, Modifiers::default());
                t.app
                    .on_mouse_up(x, y, MouseButton::Left, Modifiers::default());
            }
        }
        assert!(!visible.get());
        t.frame();
        assert_eq!(t.model.borrow().screen, Screen::Title);
        t.app.on_key_down(Key::Enter, Modifiers::default());
        t.frame();
        assert_ne!(t.model.borrow().screen, Screen::Title, "by key: {by_key}");
    }
}
