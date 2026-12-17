//! Marlin Eller's build and access rules. "ohhell" selects Canfield without a starter.
use super::*;
#[derive(Clone, Copy)]
pub enum After {
    ExposedTurnOver,
    UncoveredTurnOver,
    EmptyPilesCloseUp,
    AcesGoUp,
    JacksGoUp,
    EmptyPilesFillFromStock,
    EmptyPilesFillFromWaste,
    FourAlikeGoUp,
    IndicatorsPileUp,
    UnneededGoUp,
    FullSuitsGoUp,
    StartersGoUp,
    EmptyPilesFillFromReserve,
}
impl Table {
    pub fn rule(&self) -> &'static str {
        if self.id() == "canfield" && self.opt == 1 {
            "ohhell"
        } else {
            self.id()
        }
    }
    pub fn opening(&self) -> bool {
        matches!(
            self.rule(),
            "abovebelow"
                | "acme"
                | "adela"
                | "agnes"
                | "algerian"
                | "alhambra"
                | "alibaba"
                | "alternations"
                | "alternative"
                | "babette"
                | "babyspiderette"
                | "backbone"
                | "bakers"
                | "blockade"
                | "canfield"
                | "castle"
                | "faeriequeen"
                | "fan"
                | "forty"
                | "freecell"
                | "gloucestershire"
                | "half"
                | "hardcell"
                | "idleaces"
                | "intrigue"
                | "klondike"
                | "lucie"
                | "montecarlo"
                | "osmosis"
                | "peek"
                | "perpetual"
                | "russian"
                | "scorpion"
                | "squadron"
                | "square"
                | "squaredaway"
                | "stacks"
                | "sthelena"
                | "yukon"
                | "ohhell"
        )
    }
    pub fn macros(&self) -> bool {
        matches!(
            self.rule(),
            "acme"
                | "algerian"
                | "alternative"
                | "backbone"
                | "bakers"
                | "blockade"
                | "castle"
                | "faeriequeen"
                | "fan"
                | "squadron"
                | "stacks"
                | "sthelena"
        )
    }
    pub fn single(&self) -> bool {
        matches!(
            self.rule(),
            "abovebelow"
                | "adela"
                | "agnes"
                | "algerian"
                | "alhambra"
                | "alibaba"
                | "alternations"
                | "alternative"
                | "babette"
                | "backbone"
                | "canfield"
                | "ohhell"
                | "crazyquilt"
                | "faeriequeen"
                | "forty"
                | "freecell"
                | "gloucestershire"
                | "hardcell"
                | "idleaces"
                | "intrigue"
                | "klondike"
                | "osmosis"
                | "peek"
                | "russian"
                | "squadron"
                | "square"
                | "sthelena"
                | "yukon"
        )
    }
    pub fn access(&self) -> &'static [(&'static str, &'static str)] {
        match self.rule() {
            "abovebelow" => &[("waste", "top"), ("pile", "top"), ("indicator", "top")],
            "accordion" => &[("pile", "whole")],
            "acesup" | "alternative" | "bakers" | "blockade" | "castle" | "faeriequeen" | "fan"
            | "golf" | "intrigue" | "lucie" | "montecarlo" | "squaredaway" | "stacks"
            | "sthelena" => &[("pile", "top")],
            "acme" => &[("waste", "top"), ("reserve", "top"), ("pile", "top")],
            "adela" | "agnes" | "babyspiderette" | "perpetual" | "spider" => &[("pile", "builds")],
            "algerian" => &[("pile", "top"), ("reserve", "top")],
            "alhambra" | "half" => &[("reserve", "top"), ("waste", "top")],
            "alibaba" | "alternations" | "forty" | "square" => {
                &[("waste", "top"), ("pile", "builds")]
            }
            "babette" => &[("reserve", "free"), ("foundation", "top-not-bottom")],
            "backbone" => &[("waste", "top"), ("pile", "top"), ("reserve", "uncovered")],
            "calculation" => &[("stock", "top"), ("pile", "top")],
            "canfield" | "ohhell" => &[("reserve", "top"), ("waste", "top"), ("pile", "face-up")],
            "crazyquilt" => &[("quilt", "free"), ("waste", "top")],
            "freecell" => &[("cell", "top"), ("pile", "builds")],
            "gaps" | "moms" => &[("cell", "gap")],
            "gloucestershire" => &[("pile", "builds"), ("reserve", "top")],
            "hardcell" => &[("pile", "builds"), ("cell", "top")],
            "idleaces" => &[("waste", "top"), ("foundation", "top-not-bottom")],
            "klondike" => &[("waste", "top"), ("pile", "face-up")],
            "osmosis" | "peek" => &[("waste", "top"), ("pile", "top")],
            "pyramid" => &[("pyramid", "uncovered"), ("stock", "top"), ("waste", "top")],
            "russian" | "scorpion" | "yukon" => &[("pile", "face-up")],
            "squadron" => &[("waste", "top"), ("cell", "top"), ("pile", "top")],
            "tripeaks" => &[("peak", "uncovered")],
            _ => &[],
        }
    }
    pub fn after(&self) -> &'static [After] {
        match self.rule() {
            "abovebelow" => &[After::IndicatorsPileUp],
            "accordion" => &[After::EmptyPilesCloseUp],
            "acme" => &[After::ExposedTurnOver, After::EmptyPilesFillFromReserve],
            "adela" => &[After::JacksGoUp, After::EmptyPilesFillFromStock],
            "agnes" | "algerian" | "babette" | "half" | "intrigue" | "peek" => {
                &[After::StartersGoUp]
            }
            "alibaba" | "castle" => &[After::UnneededGoUp],
            "alternations" | "russian" | "stacks" => &[After::ExposedTurnOver, After::AcesGoUp],
            "babyspiderette" | "scorpion" | "spider" => {
                &[After::ExposedTurnOver, After::FullSuitsGoUp]
            }
            "backbone" | "faeriequeen" | "fan" | "gloucestershire" | "lucie" | "squadron" => {
                &[After::AcesGoUp]
            }
            "bakers" | "forty" | "freecell" => &[After::AcesGoUp, After::UnneededGoUp],
            "blockade" => &[After::AcesGoUp, After::EmptyPilesFillFromStock],
            "canfield" => &[
                After::ExposedTurnOver,
                After::StartersGoUp,
                After::EmptyPilesFillFromReserve,
            ],
            "ohhell" => &[
                After::ExposedTurnOver,
                After::AcesGoUp,
                After::EmptyPilesFillFromReserve,
            ],
            "hardcell" | "klondike" | "yukon" => {
                &[After::ExposedTurnOver, After::AcesGoUp, After::UnneededGoUp]
            }
            "osmosis" => &[After::ExposedTurnOver, After::StartersGoUp],
            "perpetual" => &[After::FourAlikeGoUp],
            "square" => &[
                After::StartersGoUp,
                After::EmptyPilesFillFromWaste,
                After::EmptyPilesFillFromStock,
                After::UnneededGoUp,
            ],
            "tripeaks" => &[After::UncoveredTurnOver],
            _ => &[],
        }
    }
    pub fn targets(&self) -> &'static [&'static str] {
        match self.rule() {
            "abovebelow" => &["foundation", "indicator", "pile"],
            "accordion" | "babyspiderette" | "montecarlo" | "perpetual" | "scorpion" | "spider" => {
                &["pile"]
            }
            "acesup" => &["discard", "pile"],
            "acme" | "adela" | "agnes" | "algerian" | "alibaba" | "alternations"
            | "alternative" | "backbone" | "bakers" | "blockade" | "calculation" | "canfield"
            | "ohhell" | "castle" | "faeriequeen" | "fan" | "forty" | "gloucestershire"
            | "intrigue" | "klondike" | "lucie" | "russian" | "square" | "stacks" | "sthelena"
            | "yukon" => &["foundation", "pile"],
            "alhambra" | "crazyquilt" => &["foundation", "waste"],
            "babette" | "golf" | "half" | "idleaces" | "osmosis" | "peek" | "squaredaway" => {
                &["foundation"]
            }
            "freecell" | "hardcell" => &["cell", "foundation", "pile"],
            "gaps" | "moms" => &["gap"],
            "squadron" => &["foundation", "cell", "pile"],
            "tripeaks" => &["waste"],
            _ => &[],
        }
    }
    pub fn builds(&self, c: Card, r: Card) -> bool {
        match self.rule() {
            "accordion" => r.s == c.s || r.r == c.r,
            "acme" | "alibaba" | "backbone" | "blockade" | "fan" | "forty" | "lucie"
            | "russian" | "scorpion" | "spider" | "squadron" | "stacks" => {
                c.r + 1 == r.r && c.s == r.s
            }
            "adela" => c.r == r.r + 1 && c.s == r.s,
            "agnes" => c.r + 1 == r.r && c.red() == r.red(),
            "algerian" | "alternative" => (c.r == r.r + 1 || c.r + 1 == r.r) && c.s == r.s,
            "alternations" | "babyspiderette" | "bakers" | "castle" | "faeriequeen" => {
                c.r + 1 == r.r
            }
            "canfield" | "ohhell" | "freecell" | "hardcell" | "klondike" | "yukon" => {
                c.r + 1 == r.r && c.red() != r.red()
            }
            "gloucestershire" => (c.r + 13 - r.r) % 13 == 12 && c.red() != r.red(),
            "montecarlo" | "perpetual" => c.r == r.r,
            "square" => (c.r + 13 - r.r) % 13 == 12 && c.s == r.s,
            "sthelena" => c.r == r.r + 1 || c.r + 1 == r.r,
            _ => false,
        }
    }
    pub fn accepts_card(&self, from: usize, to: usize, c: Card) -> bool {
        let p = &self.g.places[to];
        let src = &self.g.places[from];
        let kind = p.kind.as_str();
        let top = self.top(to);
        let bottom = self.cards[to].first();
        let size = self.len(to);
        match self.rule() {
            "abovebelow" => {
                (kind == "foundation"
                    && top.is_none()
                    && p.row == Some(0)
                    && c.r == (self.base + 11) % 13 + 1
                    && self.unique(c))
                    || (kind == "foundation"
                        && top.is_none()
                        && p.row == Some(1)
                        && c.r == self.base % 13 + 1
                        && self.unique(c))
                    || (kind == "foundation"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && (c.r + 13 - r.r) % 13 == 12 && c.s == r.s)
                        && bottom.is_some_and(|b| b.r == (self.base + 11) % 13 + 1)
                        && size < 12)
                    || (kind == "foundation"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && (c.r + 13 - r.r) % 13 == 1 && c.s == r.s)
                        && bottom.is_some_and(|b| b.r == self.base % 13 + 1)
                        && size < 12)
                    || (kind == "foundation"
                        && top.is_some()
                        && size == 12
                        && c.r == self.base
                        && bottom.is_some_and(|b| b.s == c.s))
                    || (kind == "indicator" && top.is_some() && c.r == self.base)
                    || (kind == "pile" && src.name == "waste")
            }
            "accordion" => {
                kind == "pile"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && (r.s == c.s || r.r == c.r))
                    && matches!(from.checked_sub(to), Some(1 | 3))
            }
            "acesup" => {
                (kind == "discard" && self.beaten(c, from)) || (kind == "pile" && top.is_none())
            }
            "acme" | "alibaba" => {
                (kind == "foundation"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r == r.r + 1 && c.s == r.s))
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r && c.s == r.s))
                    || (kind == "pile" && top.is_none())
            }
            "adela" => {
                (kind == "foundation" && top.is_none() && p.row == Some(1) && c.r == 11)
                    || (kind == "foundation"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r && c.s == r.s)
                        && p.row == Some(1))
                    || (kind == "foundation"
                        && top.is_none()
                        && p.row == Some(0)
                        && c.r == 13
                        && self.beside_jack(to, c))
                    || (kind == "foundation"
                        && top.is_none()
                        && p.row == Some(2)
                        && c.r == 12
                        && self.beside_jack(to, c))
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r == r.r + 1 && c.s == r.s))
            }
            "agnes" => {
                (kind == "foundation"
                    && top.is_some()
                    && top
                        .is_some_and(|r| r.up && (c.r + 13 - r.r) % 13 == 1 && c.red() == r.red()))
                    || (kind == "foundation" && top.is_none() && c.r == self.base)
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r && c.red() == r.red()))
                    || (kind == "pile" && top.is_none())
            }
            "algerian" => {
                (kind == "foundation"
                    && top.is_none()
                    && c.r == 1
                    && self.unique(c)
                    && c.s == [0, 1, 3, 2][self.foundation_index(to) / 2]
                    && self.foundation_index(to).is_multiple_of(2))
                    || (kind == "foundation"
                        && top.is_none()
                        && c.r == 13
                        && self.unique(c)
                        && c.s == [0, 1, 3, 2][self.foundation_index(to) / 2]
                        && self.foundation_index(to) % 2 == 1)
                    || (kind == "foundation"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r == r.r + 1 && c.s == r.s)
                        && bottom.is_some_and(|b| b.r == 1))
                    || (kind == "foundation"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r && c.s == r.s)
                        && bottom.is_some_and(|b| b.r == 13))
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| {
                            r.up && (c.r == r.r + 1 || c.r + 1 == r.r) && c.s == r.s
                        }))
                    || (kind == "pile" && top.is_none())
            }
            "alhambra" => {
                (kind == "foundation"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r == r.r + 1 && c.s == r.s)
                    && bottom.is_some_and(|b| b.r == 1))
                    || (kind == "foundation"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r && c.s == r.s)
                        && bottom.is_some_and(|b| b.r == 13))
                    || (kind == "waste"
                        && top.is_some()
                        && top.is_some_and(|r| {
                            r.up && ((c.r + 13 - r.r) % 13 == 1 || (c.r + 13 - r.r) % 13 == 12)
                        }))
            }
            "alternations" => {
                (kind == "foundation"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r == r.r + 1 && c.s == r.s))
                    || (kind == "foundation" && top.is_none() && c.r == 1)
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r))
                    || (kind == "pile" && top.is_none())
            }
            "alternative" => {
                (kind == "foundation"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r == r.r + 1 && c.s == r.s)
                    && bottom.is_some_and(|b| b.r == 1))
                    || (kind == "foundation"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r && c.s == r.s)
                        && bottom.is_some_and(|b| b.r == 13))
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| {
                            r.up && (c.r == r.r + 1 || c.r + 1 == r.r) && c.s == r.s
                        }))
            }
            "babette" => {
                (kind == "foundation"
                    && top.is_none()
                    && p.row == Some(0)
                    && c.r == 1
                    && self.unique(c))
                    || (kind == "foundation"
                        && top.is_none()
                        && p.row == Some(1)
                        && c.r == 13
                        && self.unique(c))
                    || (kind == "foundation"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r == r.r + 1 && c.s == r.s)
                        && bottom.is_some_and(|b| b.r == 1))
                    || (kind == "foundation"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r && c.s == r.s)
                        && bottom.is_some_and(|b| b.r == 13))
            }
            "babyspiderette" | "spider" => {
                (kind == "pile" && top.is_some() && top.is_some_and(|r| r.up && c.r + 1 == r.r))
                    || (kind == "pile" && top.is_none())
            }
            "backbone" | "blockade" | "forty" => {
                (kind == "foundation"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r == r.r + 1 && c.s == r.s))
                    || (kind == "foundation" && top.is_none() && c.r == 1)
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r && c.s == r.s))
                    || (kind == "pile" && top.is_none())
            }
            "bakers" => {
                (kind == "foundation"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r == r.r + 1 && c.s == r.s))
                    || (kind == "foundation" && top.is_none() && c.r == 1)
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r))
            }
            "calculation" => {
                (kind == "foundation"
                    && top.is_some()
                    && size < 13
                    && c.r == (top.unwrap().r + bottom.unwrap().r - 1) % 13 + 1)
                    || (kind == "pile" && from == 0)
            }
            "canfield" => {
                (kind == "foundation"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && (c.r + 13 - r.r) % 13 == 1 && c.s == r.s))
                    || (kind == "foundation" && top.is_none() && c.r == self.base)
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r && c.red() != r.red()))
                    || (kind == "pile" && top.is_none())
            }
            "ohhell" => {
                (kind == "foundation"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r == r.r + 1 && c.s == r.s))
                    || (kind == "foundation" && top.is_none() && c.r == 1)
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r && c.red() != r.red()))
                    || (kind == "pile" && top.is_none())
            }
            "castle" => {
                (kind == "foundation"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r == r.r + 1 && c.s == r.s))
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r))
                    || (kind == "pile" && top.is_none())
            }
            "crazyquilt" => {
                (kind == "foundation"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r == r.r + 1 && c.s == r.s)
                    && bottom.is_some_and(|b| b.r == 1))
                    || (kind == "foundation"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r && c.s == r.s)
                        && bottom.is_some_and(|b| b.r == 13))
                    || (kind == "waste"
                        && top.is_some()
                        && top.is_some_and(|r| {
                            r.up && (c.r == r.r + 1 || c.r + 1 == r.r) && c.s == r.s
                        }))
            }
            "faeriequeen" => {
                (kind == "foundation"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r == r.r + 1)
                    && c.r < 13)
                    || (kind == "foundation" && top.is_none() && c.r == 1)
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r))
                    || (kind == "pile" && top.is_some() && top.is_some_and(|r| r.r == 13))
            }
            "fan" | "russian" => {
                (kind == "foundation"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r == r.r + 1 && c.s == r.s))
                    || (kind == "foundation" && top.is_none() && c.r == 1)
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r && c.s == r.s))
                    || (kind == "pile" && top.is_none() && c.r == 13)
            }
            "freecell" | "hardcell" => {
                (kind == "cell" && top.is_none())
                    || (kind == "foundation"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r == r.r + 1 && c.s == r.s))
                    || (kind == "foundation" && top.is_none() && c.r == 1)
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r && c.red() != r.red()))
                    || (kind == "pile" && top.is_none())
            }
            "gaps" => {
                (kind == "cell"
                    && p.col != Some(0)
                    && top.is_none()
                    && self
                        .top(to - 1)
                        .is_some_and(|r| r.up && c.r == r.r + 1 && c.s == r.s))
                    || (kind == "cell" && top.is_none() && p.col == Some(0) && c.r == 2)
            }
            "gloucestershire" => {
                (kind == "foundation" && top.is_none() && c.r == 1 && self.unique(c))
                    || (kind == "foundation"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && (c.r + 13 - r.r) % 13 == 1 && c.s == r.s)
                        && size < 26)
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| {
                            r.up && (c.r + 13 - r.r) % 13 == 12 && c.red() != r.red()
                        }))
                    || (kind == "pile" && top.is_none())
            }
            "golf" => {
                kind == "foundation"
                    && top.is_some()
                    && top.is_some_and(|r| {
                        r.up && ((c.r + 13 - r.r) % 13 == 1 || (c.r + 13 - r.r) % 13 == 12)
                    })
            }
            "half" => {
                (kind == "foundation"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r + 1 == r.r))
                    || (kind == "foundation" && top.is_none() && c.r == 13)
            }
            "idleaces" => {
                (kind == "foundation"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r == r.r + 1)
                    && bottom.is_some_and(|b| b.r == 2))
                    || (kind == "foundation"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r)
                        && bottom.is_some_and(|b| b.r == 13))
                    || (kind == "foundation" && top.is_none() && c.r == 1)
            }
            "intrigue" => {
                (kind == "foundation" && top.is_none() && p.row == Some(0) && c.r == 6)
                    || (kind == "foundation" && top.is_none() && p.row == Some(1) && c.r == 5)
                    || (kind == "foundation"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r == r.r + 1)
                        && p.row == Some(0)
                        && size < 6)
                    || (kind == "foundation"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && (c.r + 13 - r.r) % 13 == 12)
                        && p.row == Some(1)
                        && size < 6)
                    || (kind == "pile" && top.is_some() && top.is_some_and(|r| r.r == 12))
            }
            "klondike" | "yukon" => {
                (kind == "foundation"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r == r.r + 1 && c.s == r.s))
                    || (kind == "foundation" && top.is_none() && c.r == 1)
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r && c.red() != r.red()))
                    || (kind == "pile" && top.is_none() && c.r == 13)
            }
            "lucie" | "stacks" => {
                (kind == "foundation"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r == r.r + 1 && c.s == r.s))
                    || (kind == "foundation" && top.is_none() && c.r == 1)
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r && c.s == r.s))
            }
            "moms" => {
                (kind == "cell"
                    && p.col != Some(0)
                    && top.is_none()
                    && self
                        .top(to - 1)
                        .is_some_and(|r| r.up && c.r + 1 == r.r && c.s == r.s))
                    || (kind == "cell" && top.is_none() && p.col == Some(0) && c.r == 13)
            }
            "montecarlo" => {
                kind == "pile"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r == r.r)
                    && src.row.unwrap().abs_diff(p.row.unwrap()) <= 1
                    && src.col.unwrap().abs_diff(p.col.unwrap()) <= 1
            }
            "osmosis" | "peek" => {
                (kind == "foundation" && top.is_none() && c.r == self.base)
                    || (kind == "foundation"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.s == r.s)
                        && self.built_above(to, c))
            }
            "perpetual" => {
                kind == "pile"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r == r.r)
                    && self.leftmost(to, c)
            }
            "scorpion" => {
                (kind == "pile"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r + 1 == r.r && c.s == r.s))
                    || (kind == "pile" && top.is_none() && c.r == 13)
            }
            "squadron" => {
                (kind == "foundation"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r == r.r + 1 && c.s == r.s))
                    || (kind == "foundation" && top.is_none() && c.r == 1)
                    || (kind == "cell" && top.is_none())
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r && c.s == r.s))
            }
            "square" => {
                (kind == "foundation" && top.is_none() && c.r == 2)
                    || (kind == "foundation"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && (c.r + 13 - r.r) % 13 == 1 && c.s == r.s)
                        && size < 13)
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && (c.r + 13 - r.r) % 13 == 12 && c.s == r.s))
            }
            "squaredaway" => {
                (kind == "foundation" && top.is_none())
                    || (kind == "foundation"
                        && top.is_some()
                        && top.is_some_and(|r| {
                            r.up && ((c.r + 13 - r.r) % 13 == 1 || (c.r + 13 - r.r) % 13 == 12)
                        }))
            }
            "sthelena" => {
                (kind == "foundation"
                    && top.is_some()
                    && top.is_some_and(|r| r.up && c.r == r.r + 1 && c.s == r.s)
                    && bottom.is_some_and(|b| b.r == 1)
                    && (src.row != Some(1) || self.redeals > 0))
                    || (kind == "foundation"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && c.r + 1 == r.r && c.s == r.s)
                        && bottom.is_some_and(|b| b.r == 13)
                        && (src.row != Some(0) || self.redeals > 0))
                    || (kind == "pile"
                        && top.is_some()
                        && top.is_some_and(|r| r.up && (c.r == r.r + 1 || c.r + 1 == r.r)))
            }
            "tripeaks" => {
                kind == "waste"
                    && top.is_some()
                    && top.is_some_and(|r| {
                        r.up && ((c.r + 13 - r.r) % 13 == 1 || (c.r + 13 - r.r) % 13 == 12)
                    })
            }
            _ => false,
        }
    }
}
