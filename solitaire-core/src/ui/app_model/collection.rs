//! The More Games collection as the HUD, menu and dialogs see it. The same
//! controls drive the four main games through `session`; on the collection
//! screen they come here.

use super::{AppModel, ConfirmAction, Screen};
use crate::ui::collection::{new_seed, parse_id, Board, CollectionState, Command};

/// Something that deals a collection game again, and so asks first when
/// that would abandon a hand being played.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollectionDeal {
    New,
    Restart,
    /// A deal the player chose by its code.
    Code(i64),
    /// The current deal under another variant choice.
    Variant(usize),
}

impl AppModel {
    /// Show the list of collection games. A hand on the table stays in the
    /// engine and comes back when its game is opened again.
    pub(in crate::ui) fn open_collection(&mut self) {
        if self.session.is_some() {
            self.back_to_title();
        }
        self.collection
            .get_or_insert_with(CollectionState::new)
            .board = None;
        self.screen = Screen::Collection;
        self.confirm = None;
        self.overflow.clear();
    }

    /// The collection game on the table, if that is what the screen shows.
    pub(in crate::ui) fn collection_board(&self) -> Option<&Board> {
        if self.screen != Screen::Collection {
            return None;
        }
        self.collection.as_ref()?.board.as_ref()
    }

    pub(in crate::ui) fn open_collection_game(&mut self, index: usize) {
        self.open_collection();
        if let Some(Err(error)) = self.collection.as_mut().map(|c| c.open(index)) {
            self.show_toast(error);
        }
        self.overflow.clear();
    }

    pub(in crate::ui) fn send_collection(&mut self, command: Command) {
        if let Some(Err(error)) = self.collection.as_mut().map(|c| c.send(command)) {
            self.show_toast(error);
        }
    }

    /// Deal again, after asking when a hand is being played.
    pub(in crate::ui) fn request_collection_deal(&mut self, deal: CollectionDeal) {
        let Some(board) = self.collection_board() else {
            return;
        };
        if let CollectionDeal::Variant(i) = deal {
            if board.choices.get(i).is_none_or(|&(_, chosen)| chosen) {
                return;
            }
        }
        if self.collection.as_ref().is_some_and(|c| c.in_progress()) {
            self.confirm = Some(ConfirmAction::Collection(deal));
        } else {
            self.deal_collection(deal);
        }
    }

    pub(super) fn deal_collection(&mut self, deal: CollectionDeal) {
        self.send_collection(match deal {
            CollectionDeal::New => Command::Deal(Some(new_seed().into())),
            CollectionDeal::Restart => Command::Deal(None),
            CollectionDeal::Code(seed) => Command::Deal(Some(seed)),
            CollectionDeal::Variant(i) => Command::Variant(i),
        });
    }

    /// Read a deal code typed in the Play Deal dialog.
    pub(super) fn commit_collection_code(&mut self, input: &str) -> Result<(), &'static str> {
        let code = input.trim();
        if code.is_empty() {
            return Err("Enter a deal code");
        }
        if code.len() > 7 {
            return Err("A deal code has at most 7 characters");
        }
        let seed = parse_id(code).ok_or("A code is one digit, then letters")?;
        self.play_deal_dialog_open = false;
        self.request_collection_deal(CollectionDeal::Code(seed));
        Ok(())
    }

    /// Title and markdown of the current game's Help dialog.
    pub(in crate::ui) fn collection_help(&self) -> (String, String) {
        let Some(b) = self.collection_board() else {
            return Default::default();
        };
        let record = b
            .counts
            .strip_prefix(&b.progress)
            .unwrap_or(&b.counts)
            .trim_start_matches(" · ");
        let record = if record.is_empty() {
            "No finished games yet"
        } else {
            record
        };
        let variant = b
            .choices
            .iter()
            .find(|(_, chosen)| *chosen)
            .map_or(String::new(), |(name, _)| format!("**{name}**\n\n"));
        let controls=match b.title{
            "Clock"|"Spoilt"|"Hit or Miss"=>"Tap the table to advance one turn.",
            "Concentration"=>"Tap two cards to reveal them. A mismatch stays visible until your next turn.",
            "52 Pickup"=>"Tap an exposed card to collect it.",
            "Poker Squares"=>"Tap an empty square to place the next card.",
            "Mom’s Solitaire"|"Gaps" if b.portrait=>"Read each run from top to bottom. Tap a card or a gap to play.",
            "Accordion" if b.portrait=>"Count across each row and continue at the start of the next.",
            _=>"Tap a card to play. If several moves are available, select a destination. Drag to choose a specific pile.",
        };
        let (intro, rest) = b.rules.split_once(". ").unwrap_or((b.rules, ""));
        let body = format!(
            "{variant}{intro}.

{rest}

## Controls

{controls} Choose **Hint** for a suggestion without playing a move.

## This deal

Deal {} · {}

## Your record

{record}.",
            b.seed, b.progress
        );
        (format!("{} — Rules", b.title), body)
    }
}
