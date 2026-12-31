//! Native Rust rules shared by the desktop and WebAssembly shells.
#![forbid(unsafe_code)]
use serde::Deserialize;
#[derive(Default)]
pub(in crate::ui) struct Board {
    pub portrait: bool,
    pub title: &'static str,
    pub rules: &'static str,
    /// The deal code [`parse_id`] reads back.
    pub seed: String,
    /// What the variant choices are about ("Suits"), or empty.
    pub option: &'static str,
    /// The variant choices, and whether each is the one being played.
    pub choices: Vec<(&'static str, bool)>,
    /// Physical ID for each card, including obscured stock cards. None denotes a slot.
    pub targets: Vec<(f64, f64)>,
    pub ids: Vec<Option<usize>>,
    pub cards: Vec<(f64, f64, f64, i8, usize)>,
    pub rings: Vec<(f64, f64, f64, f64, f64, String)>,
    pub labels: Vec<(f64, f64, String, bool)>,
    pub size: [f64; 2],
    pub undo: usize,
    pub done: bool,
    /// Finished with a real win, not out of moves or past a redeal limit.
    pub won: bool,
    /// What to do next, or how the hand ended. May be empty.
    pub message: String,
    /// Score, foundation counts and stock left in this hand.
    pub progress: String,
    /// `progress` plus the record kept for this game and variant.
    pub counts: String,
    pub buttons: Vec<(&'static str, bool)>,
}

use serde_json::Value;
mod model;
use model::*;
mod deal;
mod moves;
#[cfg(test)]
mod parity;
mod rules;
mod session;
mod special;
mod stock;
mod streak;
pub(in crate::ui) use model::parse_id;
pub(in crate::ui) use session::Command;
pub(super) use session::Engine;
use session::Hand;
mod layout;
mod status;
