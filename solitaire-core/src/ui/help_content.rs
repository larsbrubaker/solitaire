//! Per-game Help content (Rules + About) rendered through agg-gui's
//! `MarkdownView`. Kept separate from the dialog widget so future
//! edits to copy don't force a recompile of the rendering code. Each
//! game owns BOTH its rules and its about.

use crate::games::GameKind;

use super::app_model::{AppModel, HelpKind};

/// Title and markdown body of the Help dialog for `kind`.
pub fn content_for(kind: HelpKind, model: &AppModel) -> (String, String) {
    let (title, body) = match kind {
        HelpKind::Collection => return model.collection_help(),
        HelpKind::Rules(game) => {
            let (title, body) = rules_for(game);
            let current = match game {
                GameKind::Klondike => format!("Draw {}", model.klondike_draw_count),
                GameKind::Spider => {
                    if model.spider_suit_count == 1 {
                        "One suit".into()
                    } else {
                        format!("{} suits", model.spider_suit_count)
                    }
                }
                GameKind::FreeCell => {
                    if model.freecell_auto_finish {
                        "Auto-finish on".into()
                    } else {
                        "Auto-finish off".into()
                    }
                }
                GameKind::MomsSolitaire => format!(
                    "{} shuffles",
                    model.session.as_ref().map_or(0, |s| s.shuffle_count())
                ),
            };
            let deal = super::menu_widget::current_deal_label(model)
                .map_or(String::new(), |label| format!("\n\n{label}"));
            return (
                title.into(),
                format!(
                    "**{current}**

{}

## Controls

Choose **Hint** or press **H** for a suggestion. Use **Undo** or **U** to take back a turn.{deal}",
                    body.trim()
                ),
            );
        }
        HelpKind::About(game) => about_for(game),
        HelpKind::AboutSuite => ("About", SUITE_ABOUT),
    };
    (title.into(), body.into())
}

fn rules_for(game: GameKind) -> (&'static str, &'static str) {
    match game {
        GameKind::Klondike => ("Klondike — Rules", KLONDIKE_RULES),
        GameKind::FreeCell => ("FreeCell — Rules", FREECELL_RULES),
        GameKind::Spider => ("Spider — Rules", SPIDER_RULES),
        GameKind::MomsSolitaire => ("Mom's Solitaire — Rules", MOMS_RULES),
    }
}

fn about_for(game: GameKind) -> (&'static str, &'static str) {
    match game {
        GameKind::Klondike => ("About Klondike", KLONDIKE_ABOUT),
        GameKind::FreeCell => ("About FreeCell", FREECELL_ABOUT),
        GameKind::Spider => ("About Spider", SPIDER_ABOUT),
        GameKind::MomsSolitaire => ("About Mom's Solitaire", MOMS_ABOUT),
    }
}

// ────────────────────────────────────────────────────────────────────
// Rules
// ────────────────────────────────────────────────────────────────────

const KLONDIKE_RULES: &str = r#"
Move all 52 cards to the four foundations. Start each with an ace and build up to the king in the same suit.

## Moving cards

- Build down in alternating colors. A red 7 goes on a black 8.
- Tap a card to move it automatically or drag a card or run to choose a column.
- Only a king or a run starting with a king can fill an empty column.

## Drawing cards

Tap the stock to draw. Play the top card of the waste pile. When the stock runs out, tap it again to recycle the waste.
"#;

const FREECELL_RULES: &str = r#"
Build the four foundations at the **top right** from ace to king in each suit. Exposed aces move up automatically. A two follows as soon as its matching ace is in place.

## Moving cards

- Build down in alternating colors. A black 6 goes on a red 7.
- Each free cell at the **top left** holds one exposed card. Any card can start an empty column.
- Tap to move automatically or drag to choose a destination.

## Moving a run

You need enough empty cells and columns to move the cards one at a time. If a run won’t move, try freeing a cell first.
"#;

const SPIDER_RULES: &str = r#"
Complete eight runs from king down to ace. A full run of one suit leaves the table automatically.

## Moving cards

- Build down by one rank in any suit. A 9 goes on any 10.
- Only cards in sequence **of the same suit** move together.
- Tap to move automatically or drag to choose a column. Any card or movable run can fill an empty column.

## Dealing

Tap the stock to deal one card to each column, even if a column is empty.
"#;

const MOMS_RULES: &str = r#"
Build four runs from king down to 2 in the same suit, each ending in a gap. Read across on wide screens and down on tall screens.

## Filling gaps

- Tap a gap to bring in the next lower card of the same suit. A gap after the 6 of hearts takes the 5 of hearts.
- For a gap at the start, tap the gap and then any king.
- Nothing fits after a 2 or another gap.

## Shuffling

Shuffle rearranges cards that are out of order. Undo reverses the shuffle and restores the previous shuffle count.
"#;

// ────────────────────────────────────────────────────────────────────
// About — per-game.
// Shared engine credits live at the bottom of every variant's About.
// ────────────────────────────────────────────────────────────────────

const SHARED_CREDITS: &str = r#"
## About this implementation

- **agg-gui** — the Rust GUI library this app is built on.
- **CC0 SVG playing cards** — Loren Osborn's *English pattern playing
  cards deck PLUS CC0* on Wikimedia Commons (built on Dmitry Fomin's
  card faces, with extra contributions from Guy vandegrift). Released
  under CC0 1.0 Universal — no attribution required, but credited
  here gladly.
- Source: [github.com/larsbrubaker/solitaire](https://github.com/larsbrubaker/solitaire).
"#;

const KLONDIKE_ABOUT: &str = const_concat::concat!(
    r#"
# About Klondike

Klondike is the solitaire most people just call "Solitaire." It
takes its name from the Klondike Gold Rush of 1896–99, where the
game became a popular pastime among prospectors. It belongs to the
broader **Patience** family of single-player card games that emerged
in northern Europe in the late 18th century, but Klondike's
particular layout — seven cascading columns and four foundations —
is the version that travelled with miners across the Yukon and
eventually showed up bundled with Microsoft Windows in 1990.

The 3-card-draw flavour shipped as the default in early Microsoft
Solitaire and is what most people remember from those office
afternoons; this app exposes both 1- and 3-card draw as a setting
under **Options → Draw 1 / Draw 3**.
"#,
    SHARED_CREDITS
);

const FREECELL_ABOUT: &str = const_concat::concat!(
    r#"
# About FreeCell

FreeCell as we know it was created by **Paul Alfille** in 1978 on
the **PLATO** computer system at the University of Illinois. Alfille
built on an older variant called *Eight Off* but added the eight
cascades and the rule that almost every deal is winnable — a sharp
break from Klondike, where roughly one deal in three is a dead end
from the start.

It went mainstream when Microsoft bundled it with **Windows 3.1's
Entertainment Pack** in 1991 and then with every copy of Windows
from 95 onward. Among the 32,000 numbered "Microsoft FreeCell"
deals, only one — game **#11982** — has been proven unwinnable.
"#,
    SHARED_CREDITS
);

const SPIDER_ABOUT: &str = const_concat::concat!(
    r#"
# About Spider

Spider is older than its modern reputation suggests — printed
references date it to at least the 1940s, and it was a fixture of
patience compendiums long before Microsoft's **Windows ME** and
**Windows XP Plus!** packs put it in front of millions of office
workers. Its name is usually traced to its eight foundations: four
pairs of legs.

The original game uses all **four suits** and is hard to win. The
1-suit and 2-suit games are common, easier versions; choose between
the three in **Options**.
"#,
    SHARED_CREDITS
);

const MOMS_ABOUT: &str = const_concat::concat!(
    r#"
# About Mom's Solitaire

This game began as a Mother’s Day gift in 1989, written in Forth on a Macintosh Plus.

The game is a **Montana / Gaps** variant — all 52 cards face-up in
a 13×4 grid, the four Aces as gaps, runs built same-suit K → 2 from
left to right. The rules in this Rust app are ported from a later
C# / agg-sharp re-implementation of the original Forth program
(under `MatterCAD/Submodules/agg-sharp/examples/MomsSolitaire/`).

See **Help → Rules** for how to play.
"#,
    SHARED_CREDITS
);

const SUITE_ABOUT: &str = const_concat::concat!(
    r#"
# About

This Solitaire suite is published by **OneAndDone.games** — a tiny
studio that builds polished, no-tracking, no-ads desktop and web
games for people who just want to play. One purchase, you own it,
done. Hence the name.

Choose from **55 games**. Each keeps its own deal and undo history on this device.

Search the library, star favorites, or open Recent. Use **Library** to switch tables. On small screens look under **Menu** for controls that do not fit.

**Hint** or **H** requests a suggestion. A hint never plays a card. **U**, **Ctrl+Z** or **Cmd+Z** undoes a turn. Choose **Menu → Options → Reduce motion** for instant card placement.

"#,
    SHARED_CREDITS
);

// Tiny compile-time string concat — the shared credits block is
// reused at the foot of every variant's About. Pulled into a private
// module so the trait import doesn't pollute the file's surface.
mod const_concat {
    /// `concat!` only takes literal expressions; this macro lets us
    /// glue together two `&'static str` constants at compile time.
    macro_rules! concat {
        ($a:expr, $b:expr) => {{
            const A: &str = $a;
            const B: &str = $b;
            const LEN: usize = A.len() + B.len();
            const fn build() -> [u8; LEN] {
                let mut out = [0u8; LEN];
                let a = A.as_bytes();
                let b = B.as_bytes();
                let mut i = 0;
                while i < a.len() {
                    out[i] = a[i];
                    i += 1;
                }
                let mut j = 0;
                while j < b.len() {
                    out[a.len() + j] = b[j];
                    j += 1;
                }
                out
            }
            const BYTES: &[u8] = &build();
            // SAFETY: BYTES is the concatenation of two valid &str
            // byte slices; the result is therefore valid UTF-8.
            const RESULT: &str = unsafe { std::str::from_utf8_unchecked(BYTES) };
            RESULT
        }};
    }

    pub(super) use concat;
}

#[test]
fn rules_follow_the_active_game() {
    let mut model = AppModel::new();
    for game in super::title_widget::FEATURED {
        model.start_game_with_seed(game, 42);
        model.show_rules();
        let (title, body) = content_for(model.help.take().unwrap(), &model);
        assert_eq!(title, format!("{} — Rules", game.display_name()));
        assert!(body.contains(&super::menu_widget::current_deal_label(&model).unwrap()));
        assert!(body.contains("**Hint**"));
    }
    let games = model.collection.as_ref().unwrap().games.clone();
    for (index, (id, name)) in games.iter().enumerate() {
        if super::title_widget::featured(id) {
            continue;
        }
        model.open_collection_game(index);
        model.show_rules();
        let (title, body) = content_for(model.help.take().unwrap(), &model);
        assert_eq!(title, format!("{name} — Rules"));
        assert!(body.contains("**Hint**"));
        assert!(body.contains(&model.collection_board().unwrap().seed.to_string()));
    }
}
