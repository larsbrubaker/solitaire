//! Marlin table and touch interaction. The library is shared with Classic.
mod engine;

mod motion;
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
    event::{Event, EventResult, Key, Modifiers, MouseButton},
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
    cursor: super::cursor::Cursor,
    atlas: Option<CardSpriteAtlas>,
    press: Option<Point>,
    drag: Option<(Vec<usize>, Point)>,

    celebration: Celebration,
}

impl Collection {
    pub fn new(model: SharedModel, font: Arc<Font>) -> Self {
        Self {
            model,
            font,
            bounds: Rect::default(),
            cursor: Default::default(),
            children: vec![],
            atlas: None,
            press: None,
            drag: None,

            celebration: Celebration::default(),
        }
    }

    fn chrome(&self) -> layout::ChromeLayout {
        layout::compute(Size::new(self.bounds.width, self.bounds.height))
    }

    fn click(&self, p: Point) {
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
        if self.bounds != bounds {
            self.press = None;
            self.drag = None;
        }
        if self.bounds != bounds || self.model.borrow().screen != Screen::Collection {
            self.cursor.clear();
        }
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
        let portrait = self.bounds.height > self.bounds.width;
        let mut m = self.model.borrow_mut();
        m.tick_toast();
        if m.collection_board().is_some_and(|b| b.portrait != portrait) {
            m.send_collection(Command::Orient(portrait));
        }
        drop(m);
        self.draw(ctx);
        self.cursor.paint(ctx);
    }
    fn on_event(&mut self, event: &Event) -> EventResult {
        // The press ended without a release. This also comes when the screen
        // changed under it, so before asking whether this one shows.
        if matches!(event, Event::MouseCaptureLost) {
            self.press = None;
            self.drag = None;
            agg_gui::animation::request_draw();
            return EventResult::Ignored;
        }
        if !self.is_visible() {
            return EventResult::Ignored;
        }
        match event {
            Event::MouseDown {
                pos,
                button: MouseButton::Left,
                ..
            } => {
                self.drag = None;
                self.cursor.clear();
                self.press = Some(*pos);
                EventResult::Consumed
            }
            Event::MouseMove { pos } if self.press.is_some() => {
                let start = self.press.unwrap();
                let delta = Point::new(pos.x - start.x, pos.y - start.y);
                if delta.x.hypot(delta.y) >= 8. && self.drag.is_none() {
                    let model = self.model.borrow();
                    if let Some(state) = &model.collection {
                        if let Some(place) = state
                            .board
                            .as_ref()
                            .and_then(|b| paint::TablePlace::new(b, self.chrome().strip_rect))
                        {
                            self.drag = Some((state.drag_ids(place.to_table(start)), delta));
                        }
                    }
                }
                if let Some((_, d)) = &mut self.drag {
                    *d = delta;
                    agg_gui::animation::request_draw();
                }
                EventResult::Consumed
            }
            Event::MouseUp {
                pos,
                button: MouseButton::Left,
                ..
            } => {
                let drag = self.drag.take();
                let Some(start) = self.press.take() else {
                    return EventResult::Ignored;
                };
                if (start.x - pos.x).hypot(start.y - pos.y) < 8. {
                    self.click(*pos);
                } else {
                    let strip = self.chrome().strip_rect;
                    let place = self
                        .model
                        .borrow()
                        .collection_board()
                        .and_then(|b| paint::TablePlace::new(b, strip));
                    if let Some(place) = place {
                        let mut model = self.model.borrow_mut();
                        model.send_collection(Command::Drag(
                            place.to_table(start),
                            place.to_table(*pos),
                        ));
                        if let Some((ids, delta)) = drag {
                            if let Some(state) = &mut model.collection {
                                if let (Some(b), Some(motion)) = (&state.board, &mut state.motion) {
                                    motion.release(
                                        b,
                                        &ids,
                                        delta.x / place.scale,
                                        -delta.y / place.scale,
                                    );
                                }
                            }
                        }
                    }
                }

                agg_gui::animation::request_draw();
                EventResult::Consumed
            }
            _ => EventResult::Ignored,
        }
    }
    fn on_unconsumed_key(&mut self, key: &Key, _: Modifiers) -> EventResult {
        let m = self.model.borrow();
        if m.help.is_some() || m.confirm.is_some() || m.play_deal_dialog_open {
            return EventResult::Ignored;
        }
        let Some(b) = m.collection_board() else {
            self.cursor.clear();
            return EventResult::Ignored;
        };
        let Some(place) = paint::TablePlace::new(b, self.chrome().strip_rect) else {
            return EventResult::Ignored;
        };
        if self
            .cursor
            .navigate(key, b.targets.iter().map(|&(x, y)| place.target(x, y)))
        {
            agg_gui::animation::request_draw();
            return EventResult::Consumed;
        }
        drop(m);
        if let (Key::Enter, Some(p)) = (key, self.cursor.current()) {
            self.click(p);
            agg_gui::animation::request_draw();
            return EventResult::Consumed;
        }
        EventResult::Ignored
    }
    fn needs_draw(&self) -> bool {
        // As in `GameWidget`: a burst left behind on another screen must
        // not keep the app drawing.
        let model = self.model.borrow();
        self.is_visible()
            && !model.reduced_motion
            && (self.celebration.is_active()
                || model
                    .collection
                    .as_ref()
                    .and_then(|s| s.motion.as_ref())
                    .is_some_and(motion::Motion::active))
    }
    fn next_draw_deadline(&self) -> Option<web_time::Instant> {
        self.model
            .borrow()
            .toast
            .as_ref()
            .map(|(_, started)| *started + TOAST_LIFETIME)
    }
}
