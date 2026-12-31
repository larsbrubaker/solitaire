//! The More Games screen: Marlin Eller's Solitaire Workbench, 55 games
//! with their own rules engine. This widget draws the game list and the
//! table, and handles taps on them. The felt, top strip, menu, HUD and
//! dialogs are the ones the main games use; they drive [`CollectionState`]
//! through the shared model.
mod engine;
mod list;
mod paint;
mod state;
mod status_text;
#[cfg(test)]
mod tests;

use super::app_model::{Screen, SharedModel, TOAST_LIFETIME};
use super::game_widget::celebrate::Celebration;
use super::layout;
use crate::render::CardSpriteAtlas;
use agg_gui::{
    draw_ctx::DrawCtx,
    event::{Event, EventResult, MouseButton},
    geometry::{Point, Rect, Size},
    text::Font,
    widget::Widget,
};
use std::sync::Arc;

pub(super) use engine::{parse_id, Board, Command};
pub(super) use state::{new_seed, CollectionState};

pub(super) struct Collection {
    model: SharedModel,
    font: Arc<Font>,
    children: Vec<Box<dyn Widget>>,
    bounds: Rect,
    atlas: Option<CardSpriteAtlas>,
    hover: Option<list::Hit>,
    celebration: Celebration,
}

impl Collection {
    pub fn new(model: SharedModel, font: Arc<Font>) -> Self {
        Self {
            model,
            font,
            bounds: Rect::default(),
            children: vec![],
            atlas: None,
            hover: None,
            celebration: Celebration::default(),
        }
    }

    fn chrome(&self) -> layout::ChromeLayout {
        layout::compute(Size::new(self.bounds.width, self.bounds.height))
    }

    /// The game list as laid out now, or `None` while a game is showing.
    fn list(&self) -> Option<list::ListLayout> {
        let model = self.model.borrow();
        let state = model.collection.as_ref()?;
        if state.board.is_some() {
            return None;
        }
        Some(list::ListLayout::new(
            self.chrome().playfield_rect,
            state.games.len(),
            state.page,
        ))
    }

    fn click(&self, p: Point) {
        if let Some(list) = self.list() {
            let mut model = self.model.borrow_mut();
            let page = match list.hit(p) {
                Some(list::Hit::Game(i)) => return model.open_collection_game(i),
                Some(list::Hit::Previous) => list.page_after(list.pages - 1),
                Some(list::Hit::Next) => list.page_after(1),
                None => return,
            };
            if let Some(state) = model.collection.as_mut() {
                state.page = page;
            }
            return;
        }
        let strip = self.chrome().strip_rect;
        let place = self
            .model
            .borrow()
            .collection_board()
            .and_then(|b| paint::TablePlace::new(b, strip));
        if let Some(place) = place {
            let (x, y) = place.to_table(p);
            self.model
                .borrow_mut()
                .send_collection(Command::Click(x, y));
        }
    }
}

impl Widget for Collection {
    fn type_name(&self) -> &'static str {
        "Collection"
    }
    fn bounds(&self) -> Rect {
        self.bounds
    }
    fn set_bounds(&mut self, bounds: Rect) {
        self.bounds = bounds;
    }
    fn children(&self) -> &[Box<dyn Widget>] {
        &self.children
    }
    fn children_mut(&mut self) -> &mut Vec<Box<dyn Widget>> {
        &mut self.children
    }
    fn layout(&mut self, size: Size) -> Size {
        size
    }
    fn is_visible(&self) -> bool {
        self.model.borrow().screen == Screen::Collection
    }
    /// Everything below the top strip, which belongs to the menu and HUD.
    fn hit_test(&self, p: Point) -> bool {
        p.x >= 0. && p.x <= self.bounds.width && p.y >= 0. && p.y < self.chrome().strip_rect.y
    }
    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        self.model.borrow_mut().tick_toast();
        self.draw(ctx);
    }
    fn on_event(&mut self, event: &Event) -> EventResult {
        if !self.is_visible() {
            return EventResult::Ignored;
        }
        match event {
            Event::MouseDown {
                pos,
                button: MouseButton::Left,
                ..
            } => {
                self.click(*pos);
                self.hover = None;
                agg_gui::animation::request_draw();
                EventResult::Consumed
            }
            Event::MouseMove { pos } => {
                let hover = self.list().and_then(|l| l.hit(*pos));
                if hover != self.hover {
                    self.hover = hover;
                    agg_gui::animation::request_draw();
                }
                EventResult::Ignored
            }
            _ => EventResult::Ignored,
        }
    }
    fn needs_draw(&self) -> bool {
        // As in `GameWidget`: a burst left behind on another screen must
        // not keep the app drawing.
        self.is_visible() && self.celebration.is_active()
    }
    fn next_draw_deadline(&self) -> Option<web_time::Instant> {
        self.model
            .borrow()
            .toast
            .as_ref()
            .map(|(_, started)| *started + TOAST_LIFETIME)
    }
}
