//! Menu rows of the More Games screen, where the game on the table comes
//! from the collection instead of `AppModel::session`.
use agg_gui::widgets::menu::{MenuEntry, MenuItem};

use crate::ui::app_model::{AppModel, CollectionDeal};
use crate::ui::collection::Board;

const VARIANT: &str = "collection-variant-";

/// What the rows below show; a change rebuilds the menu.
#[derive(Clone, PartialEq, Eq)]
pub(super) struct Snapshot {
    title: &'static str,
    deal: String,
    variant: Option<usize>,
    can_undo: bool,
}

impl Snapshot {
    pub fn from(model: &AppModel) -> Option<Self> {
        let board = model.collection_board()?;
        Some(Self {
            title: board.title,
            deal: board.seed.clone(),
            variant: board.choices.iter().position(|&(_, chosen)| chosen),
            can_undo: board.undo > 0,
        })
    }
}

pub(super) fn game_items(board: &Board) -> Vec<MenuEntry> {
    let mut undo = MenuItem::action("Undo", "undo").shortcut("U / Ctrl+Z");
    if board.undo == 0 {
        undo = undo.disabled();
    }
    vec![
        undo.into(),
        MenuEntry::Separator,
        MenuItem::action("New Deal", "new-deal").into(),
        MenuItem::action(format!("Deal {}", board.seed), "deal-info")
            .disabled()
            .into(),
        MenuItem::action("Play Deal Number\u{2026}", "play-deal-number").into(),
        MenuItem::action("Restart this Deal", "restart").into(),
        MenuEntry::Separator,
        MenuItem::action("Back to More Games", "collection-list").into(),
        MenuItem::action("Back to Main Menu", "title").into(),
    ]
}

/// The game's variant choices under a row naming what they are about.
pub(super) fn option_items(board: &Board) -> Vec<MenuEntry> {
    if board.choices.is_empty() {
        return vec![];
    }
    let mut items = vec![MenuItem::action(board.option, "variant-info")
        .disabled()
        .into()];
    for (i, &(name, chosen)) in board.choices.iter().enumerate() {
        items.push(
            MenuItem::action(name, format!("{VARIANT}{i}"))
                .radio(chosen)
                .keep_open()
                .into(),
        );
    }
    items.push(MenuEntry::Separator);
    items
}

/// Handle a row only this menu has. Undo, New Deal and the rest share the
/// main games' actions.
pub(super) fn handle_action(model: &mut AppModel, action: &str) {
    if action == "collection-list" {
        model.open_collection();
    } else if let Some(i) = action.strip_prefix(VARIANT).and_then(|i| i.parse().ok()) {
        model.request_collection_deal(CollectionDeal::Variant(i));
    }
}

#[cfg(test)]
mod tests {
    use super::super::{build_menus, handle_action, MenuSnapshot};
    use super::*;
    use crate::ui::app_model::{ConfirmAction, HelpKind, Screen};
    use crate::ui::collection::Command;

    fn playing(id: &str) -> AppModel {
        let mut m = AppModel::new();
        m.open_collection();
        let games = &m.collection.as_ref().unwrap().games;
        let index = games.iter().position(|g| g.0 == id).unwrap();
        m.open_collection_game(index);
        m
    }

    /// Rows of the submenu `title`, a chosen one marked with `*` and a
    /// disabled one with `-`.
    fn rows(m: &AppModel, title: &str) -> Vec<String> {
        let menus = build_menus(m);
        let items = |entries: &[MenuEntry]| -> Vec<MenuItem> {
            let item = |e: &MenuEntry| match e {
                MenuEntry::Item(item) => Some(item.clone()),
                _ => None,
            };
            entries.iter().filter_map(item).collect()
        };
        let Some(menu) = items(&menus[0].items)
            .into_iter()
            .find(|i| i.label == title)
        else {
            return vec![];
        };
        let radio = MenuItem::action("", "").radio(true).selection;
        items(&menu.submenu)
            .iter()
            .map(|i| {
                let mark = if !i.enabled {
                    "-"
                } else if i.selection == radio {
                    "*"
                } else {
                    ""
                };
                format!("{mark}{}", i.label)
            })
            .collect()
    }

    #[test]
    fn menu_of_a_collection_game() {
        let mut m = playing("pokersquares");
        let deal = m.collection_board().unwrap().seed.clone();
        assert_eq!(
            rows(&m, "Game"),
            [
                "-Undo".into(),
                "New Deal".into(),
                format!("-Deal {deal}"),
                "Play Deal Number\u{2026}".into(),
                "Restart this Deal".into(),
                "Back to More Games".into(),
                "Back to Main Menu".to_string(),
            ]
        );
        assert_eq!(
            rows(&m, "Options")[..3],
            ["-Scoring", "*American", "English"]
        );
        assert_eq!(
            rows(&m, "Help"),
            ["About Poker Squares\u{2026}", "About\u{2026}"]
        );
        handle_action(&mut m, "help-about");
        assert_eq!(m.help, Some(HelpKind::Collection));

        handle_action(&mut m, "collection-list");
        assert!(rows(&m, "Game").is_empty(), "the list has no game");
        assert_eq!(rows(&m, "Help"), ["About\u{2026}"]);
        handle_action(&mut m, "title");
        assert_eq!(m.screen, Screen::Title);
    }

    #[test]
    fn a_game_without_variants_has_only_the_shared_options() {
        let m = playing("clock");
        assert_eq!(rows(&m, "Options"), rows(&AppModel::new(), "Options"));
    }

    #[test]
    fn menu_follows_the_deal_the_variant_and_undo() {
        let mut m = playing("spider");
        let before = MenuSnapshot::from(&m);
        assert!(before == MenuSnapshot::from(&m));

        handle_action(&mut m, "collection-variant-1");
        let two_suits = MenuSnapshot::from(&m);
        assert!(before != two_suits);
        assert_eq!(rows(&m, "Options")[2], "*2 suits");

        m.send_collection(Command::Button(0));
        assert!(two_suits != MenuSnapshot::from(&m));
        assert_eq!(rows(&m, "Game")[0], "Undo");
        handle_action(&mut m, "collection-variant-0");
        let asked = ConfirmAction::Collection(CollectionDeal::Variant(0));
        assert_eq!(m.confirm, Some(asked));
        assert_eq!(rows(&m, "Options")[2], "*2 suits", "not until confirmed");
        m.confirm_pending_action();
        assert_eq!(rows(&m, "Options")[1], "*4 suits");

        handle_action(&mut m, "new-deal");
        assert!(
            before != MenuSnapshot::from(&m),
            "a new deal has a new code"
        );
    }
}
