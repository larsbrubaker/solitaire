//! The collection's rules engine and what the screen is showing: the game
//! list, or one game's board. Lives in [`AppModel`](crate::ui::app_model),
//! so the HUD, menu and dialogs work on the same hand as the table.
use super::engine::{Board, Command, Engine};
use crate::platform;
use serde_json::{json, Value};

/// Records and variant choices, in the format of the first release.
const STORAGE: &str = "workbench-v1";

pub(in crate::ui) struct CollectionState {
    engine: Engine,
    /// `(id, title)` of every game, sorted by title.
    pub games: Vec<(String, String)>,
    /// The game on the table; `None` while the list is showing. The engine
    /// keeps every hand, so leaving a game never loses it.
    pub board: Option<Board>,
    /// The hand on the table was won there, rather than opened already won.
    pub motion: Option<super::motion::Motion>,
    pub celebrate: bool,
}

impl CollectionState {
    pub fn drag_ids(&self, p: (f64, f64)) -> Vec<usize> {
        self.engine.drag_ids(p)
    }
    pub fn has_hand(&self, id: &str) -> bool {
        self.engine.has_hand(id)
    }
    pub fn new() -> Self {
        let saved = platform::storage_load(STORAGE)
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .filter(Value::is_object);
        let engine = Engine::new(saved.unwrap_or_else(|| json!({})));
        let mut games = engine.catalog();
        games.sort_by_key(|g| g.1.to_lowercase());
        Self {
            engine,
            games,
            board: None,
            motion: None,
            celebrate: false,
        }
    }

    /// Put game `index` on the table: the hand left there earlier, or a
    /// first deal.
    pub fn open(&mut self, index: usize) -> Result<(), String> {
        let id = self.games.get(index).ok_or("Unknown game")?.0.clone();
        if !self.engine.has_hand(&id) {
            if let Some(saved) = platform::storage_load(&format!("marlin-v1-{id}")) {
                self.engine.restore(&id, &saved);
            }
        }
        self.send(Command::Open(id, new_seed()))
    }

    pub fn send(&mut self, command: Command) -> Result<(), String> {
        let variant = matches!(command, Command::Variant(_));
        let opened = matches!(command, Command::Open(..));
        let was_won = self.board.as_ref().is_some_and(|b| b.won);
        let animate = matches!(
            command,
            Command::Click(..) | Command::Drag(..) | Command::Button(_) | Command::Undo
        );
        let persist = !matches!(command, Command::Hint | Command::Orient(_));
        let board = self.engine.send(command)?;
        if persist {
            if let Some((id, raw)) = self.engine.saved() {
                platform::storage_save(&format!("marlin-v1-{id}"), &raw);
            }
        }
        self.motion = self
            .board
            .as_ref()
            .filter(|_| animate)
            .and_then(|old| super::motion::Motion::between(old, &board));
        self.celebrate = board.won && !opened && (self.celebrate || !was_won);
        if board.done || variant {
            platform::storage_save(STORAGE, &self.engine.history.to_string());
        }
        self.board = Some(board);
        Ok(())
    }

    /// Whether dealing again would throw away a hand being played.
    pub fn in_progress(&self) -> bool {
        self.board.as_ref().is_some_and(|b| b.undo > 0 && !b.done)
    }
}

/// A random deal whose code is one digit and three letters.
pub(in crate::ui) fn new_seed() -> u32 {
    24814 + rand::random::<u32>() % (9 * 52_u32.pow(3))
}
