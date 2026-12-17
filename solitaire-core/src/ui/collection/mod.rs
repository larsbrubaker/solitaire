//! Shared browser and desktop front end to Marlin Eller's Solitaire Workbench.
mod engine;
mod paint;
use super::app_model::{Screen, SharedModel};
use crate::{platform, render::CardSpriteAtlas};
use agg_gui::{
    draw_ctx::DrawCtx,
    event::{Event, EventResult, MouseButton},
    geometry::{Rect, Size},
    text::Font,
    widget::Widget,
};
use engine::{Board, Engine};
use serde_json::{json, Value};
use std::sync::Arc;

const STORAGE: &str = "workbench-v1";
#[derive(Clone)]
enum Action {
    Code(String),
    Home,
    List,
    Page(usize),
    Rules,
    Back,
    Open(usize),
    Send(Value),
    Confirm(Value),
    Ignore,
}
struct CollectionState {
    engine: Engine,
    games: Vec<(String, String)>,
    board: Option<Board>,
    page: usize,
    code: Option<String>,
    rules: bool,
    confirm: Option<Value>,
}
impl CollectionState {
    fn new() -> Result<Self, String> {
        let engine = Engine::new()?;
        let saved = platform::storage_load(STORAGE)
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .filter(Value::is_object);
        let mut games: Vec<(String, String)> =
            serde_json::from_str(&engine.call(&json!(["list", saved]).to_string())?)
                .map_err(|e| e.to_string())?;
        games.sort_by_key(|g| g.1.to_lowercase());
        Ok(Self {
            engine,
            games,
            board: None,
            page: 0,
            code: None,
            rules: false,
            confirm: None,
        })
    }
    fn send(&mut self, msg: Value) -> Result<(), String> {
        let res = self.engine.call(&msg.to_string())?;
        let board: Board = serde_json::from_str(&res).map_err(|e| e.to_string())?;
        if board.done || msg[0] == "option" {
            platform::storage_save(STORAGE, &self.engine.call(r#"["save"]"#)?);
        }
        if msg[0] == "code" {
            self.rules = false;
            self.code = None;
        }
        self.board = Some(board);
        self.confirm = None;
        Ok(())
    }
    fn action(&mut self, a: Action) -> Result<(), String> {
        match a {
            Action::Open(i) => self.send(json!(["open", self.games[i].0, seed()]))?,
            Action::List => {
                self.board = None;
                self.rules = false;
                self.confirm = None;
            }
            Action::Code(s) => self.code = Some(s),
            Action::Rules => self.rules = true,
            Action::Page(i) => self.page = i,
            Action::Back => {
                if self.confirm.take().is_none() && self.code.take().is_none() {
                    self.rules = false;
                }
            }
            Action::Send(v) => self.send(v)?,
            Action::Confirm(v) => {
                if self.board.as_ref().is_some_and(|b| b.undo > 0 && !b.done) {
                    self.confirm = Some(v)
                } else {
                    self.send(v)?
                }
            }
            _ => {}
        }
        Ok(())
    }
}
fn seed() -> u32 {
    24814 + rand::random::<u32>() % (9 * 52_u32.pow(3))
}
pub(super) struct Collection {
    model: SharedModel,
    font: Arc<Font>,
    children: Vec<Box<dyn Widget>>,
    bounds: Rect,
    state: Option<CollectionState>,
    error: Option<String>,
    buttons: Vec<(Rect, Action)>,
    transform: Option<(f64, f64, f64)>,
    atlas: Option<CardSpriteAtlas>,
}
impl Collection {
    pub fn new(model: SharedModel, font: Arc<Font>) -> Self {
        Self {
            model,
            font,
            bounds: Rect::default(),
            children: vec![],
            state: None,
            error: None,
            buttons: vec![],
            transform: None,
            atlas: None,
        }
    }
    fn click(&mut self, p: agg_gui::geometry::Point) {
        let action = self
            .buttons
            .iter()
            .rev()
            .find(|(r, _)| r.contains(p))
            .map(|(_, a)| a.clone())
            .unwrap_or_else(|| {
                if let Some((x, y, s)) = self.transform {
                    Action::Send(json!(["click", (p.x - x) / s, (y - p.y) / s]))
                } else {
                    Action::Ignore
                }
            });
        if matches!(action, Action::Home) {
            self.model.borrow_mut().screen = Screen::Title;
            self.error = None;
        } else if let Some(state) = self.state.as_mut() {
            if let Err(e) = state.action(action) {
                self.error = Some(e);
                self.state = None;
            }
        }
        agg_gui::animation::request_draw();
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
    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        if self.state.is_none() && self.error.is_none() {
            match CollectionState::new() {
                Ok(s) => self.state = Some(s),
                Err(e) => self.error = Some(e),
            }
        }
        self.draw(ctx);
    }
    fn on_event(&mut self, event: &Event) -> EventResult {
        if self.is_visible() {
            if let Event::MouseDown {
                pos,
                button: MouseButton::Left,
                ..
            } = event
            {
                self.click(*pos);
                return EventResult::Consumed;
            }
        }
        EventResult::Ignored
    }
}

#[cfg(test)]
mod tests;
