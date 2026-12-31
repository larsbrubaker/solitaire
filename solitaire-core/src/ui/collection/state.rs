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
    pub celebrate: bool,
    /// Page of the game list.
    pub page: usize,
}

impl CollectionState {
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
            celebrate: false,
            page: 0,
        }
    }

    /// Put game `index` on the table: the hand left there earlier, or a
    /// first deal.
    pub fn open(&mut self, index: usize) -> Result<(), String> {
        let id = self.games.get(index).ok_or("Unknown game")?.0.clone();
        self.send(Command::Open(id, new_seed()))
    }

    pub fn send(&mut self, command: Command) -> Result<(), String> {
        let variant = matches!(command, Command::Variant(_));
        let opened = matches!(command, Command::Open(..));
        let was_won = self.board.as_ref().is_some_and(|b| b.won);
        let board = self.engine.send(command)?;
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
