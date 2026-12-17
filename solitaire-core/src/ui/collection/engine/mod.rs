//! Native Rust rules shared by the desktop and WebAssembly shells.
#![forbid(unsafe_code)]
use serde::Deserialize;
#[derive(Deserialize, Default)]
pub(super) struct Board {
    pub title: String,
    pub rules: String,
    pub seed: String,
    pub options: Vec<String>,
    pub cards: Vec<(f64, f64, f64, i8, usize)>,
    pub rings: Vec<(f64, f64, f64, f64, f64, String)>,
    pub labels: Vec<(f64, f64, String, bool)>,
    pub size: [f64; 2],
    pub undo: usize,
    pub done: bool,
    pub message: String,
    pub counts: String,
    pub buttons: Vec<(String, bool)>,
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
use session::Hand;
pub(super) use session::{Command, Engine};
mod layout;
mod status;
