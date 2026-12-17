//! Games with forced turns, loose cards, matching and scoring.
use super::*;
impl Table {
    pub fn automatic_game(&self) -> bool {
        matches!(self.id(), "clock" | "spoilt" | "hitormiss")
    }
    pub fn home(&self, c: Card) -> usize {
        self.at("s0_0") + (3 - c.s) * 8 + if c.r == 1 { 7 } else { c.r - 7 }
    }
    pub fn next_card(&self) -> Option<Card> {
        self.cards[self.at("floor")]
            .iter()
            .min_by_key(|c| (c.s, c.r))
            .copied()
    }
    pub fn step(&mut self) {
        if self.over {
            return;
        }
        match self.id() {
            "clock" => {
                let hand = self.at("hand");
                let r = if let Some(c) = self.top(hand) {
                    self.shift(hand, self.at("done1") + c.r - 1, 1);
                    c.r
                } else {
                    13
                };
                let src = self.at("pile0") + r - 1;
                if self.empty(src) {
                    self.over = true;
                } else {
                    self.shift(src, hand, 1);
                    self.expose(hand);
                }
            }
            "spoilt" => {
                let hand = self.at("hand");
                if let Some(c) = self.top(hand) {
                    let dest = self.home(c);
                    let old = self.cards[dest].pop();
                    self.shift(hand, dest, 1);
                    if let Some(mut card) = old {
                        card.up = true;
                        self.cards[hand].push(card);
                    }
                } else if self.empty(0) {
                    self.over = true;
                    for i in self.at("s0_0")..self.cards.len() {
                        if self.top(i).is_some_and(|c| self.home(c) == i) {
                            self.expose(i);
                        }
                    }
                } else {
                    self.give(hand, true);
                }
                self.plays += 1;
            }
            "hitormiss" => {
                let w = self.at("waste");
                self.give(w, true);
                let c = self.top(w).unwrap();
                let hit = c.r == self.base;
                self.note = format!(
                    "{} on {}. {}.",
                    c.label(),
                    rank(self.base),
                    if hit { "Hit" } else { "Miss" }
                );
                if hit {
                    self.shift(w, self.at("hits"), 1);
                    self.hit = true;
                }
                self.base = self.base % 13 + 1;
                self.plays += 1;
                if self.total("hits") == 52 {
                    self.over = true;
                } else if self.empty(0) {
                    self.dry = if self.hit { 0 } else { self.dry + 1 };
                    self.hit = false;
                    if self.dry >= 2 {
                        self.over = true;
                    } else {
                        self.gather(&[w], false);
                        self.redeals += 1;
                    }
                }
            }
            _ => unreachable!(),
        }
    }
    pub fn special_click(&mut self, i: usize, k: Option<usize>) {
        match self.id() {
            "pickup" if self.kind(i) == "floor" => {
                if let Some(k) = k {
                    let c = self.cards[i][k];
                    if self.opt == 0 || Some(c) == self.next_card() {
                        let h = self.at("hand");
                        self.cards[i].remove(k);
                        self.cards[h].push(c);
                        self.moves += 1;
                    }
                }
            }
            "pokersquares" if self.kind(i) == "square" && self.empty(i) => {
                let next = self.at("next");
                if !self.empty(next) {
                    self.shift(next, i, 1);
                    self.plays += 1;
                    if self.plays < 25 {
                        self.give(next, true);
                    }
                }
            }
            "concentration" if self.kind(i) == "spot" && self.top(i).is_some_and(|c| !c.up) => {
                let up: Vec<_> = self
                    .group("spot")
                    .into_iter()
                    .filter(|&p| self.top(p).is_some_and(|c| c.up))
                    .collect();
                self.expose(i);
                self.plays += 1;
                if up.len() == 2 {
                    for p in up {
                        self.cards[p][0].up = false;
                    }
                } else if let Some(&j) = up.first() {
                    self.row += 1;
                    let c = self.top(i).unwrap();
                    let r = self.top(j).unwrap();
                    if c.r == r.r && c.red() == r.red() {
                        let to = self.at("taken");
                        self.shift(i.min(j), to, 1);
                        self.shift(i.max(j), to, 1);
                        self.note = "A pair!".into();
                    } else {
                        self.note = "No pair. Turn another card.".into();
                    }
                }
            }
            _ => {}
        }
    }
    pub fn won(&self) -> bool {
        match self.id() {
            "clock" => self.over && self.cards.iter().flatten().all(|c| c.up),
            "hitormiss" => self.total("hits") == 52,
            "spoilt" => {
                self.over
                    && (self.at("s0_0")..self.cards.len())
                        .all(|i| self.top(i).is_some_and(|c| self.home(c) == i && c.up))
            }
            "pickup" => self.empty(self.at("floor")),
            "concentration" => self.total("taken") == 52,
            "pokersquares" => false,
            "acesup" => {
                self.empty(0)
                    && self.total("pile") == 4
                    && self
                        .group("pile")
                        .iter()
                        .all(|&i| self.top(i).is_some_and(|c| c.r == 1))
            }
            "accordion" => {
                self.group("pile")
                    .iter()
                    .filter(|&&i| !self.empty(i))
                    .count()
                    == 1
            }
            "golf" => self.total("pile") == 0,
            "tripeaks" => self.total("peak") == 0,
            "pyramid" => self.total("discard") == 52,
            "gaps" | "moms" => self.kept().len() == 48,
            "faeriequeen" | "intrigue" => self.total("foundation") == 96,
            _ => self.total("foundation") == self.count,
        }
    }
    pub fn done(&self) -> bool {
        match self.id() {
            "clock" | "spoilt" | "hitormiss" => self.over,
            "pokersquares" => self.plays == 25,
            "accordion" | "calculation" => self.won() || self.legal().is_empty(),
            "golf" | "tripeaks" => self.won() || self.empty(0) && self.legal().is_empty(),
            _ => self.won(),
        }
    }
    pub fn enabled(&self, i: usize) -> bool {
        match self.g.buttons[i].as_str() {
            "All to foundations" => self.up_move().is_some(),
            _ if self.automatic_game() => !self.over,
            _ => self.can_turn(),
        }
    }
    pub fn up_move(&self) -> Option<Move> {
        self.legal()
            .into_iter()
            .find(|m| self.kind(m.to) == "foundation")
    }
    pub fn button(&mut self, i: usize) {
        if self.automatic_game() {
            self.step();
        } else if self.g.buttons[i] == "All to foundations" {
            if let Some(m) = self.up_move() {
                self.play(m);
            }
        } else {
            self.turn();
        }
    }
    pub fn poker(&self, labels: &mut Vec<Label>) -> i32 {
        let mut score = 0;
        for i in 0..5 {
            for across in [true, false] {
                let cs: Vec<_> = (0..5)
                    .filter_map(|j| {
                        self.top(self.at("square0") + if across { i * 5 + j } else { j * 5 + i })
                    })
                    .collect();
                if let Some(k) = hand(&cs) {
                    let pts = if self.opt == 0 {
                        [100, 75, 50, 25, 20, 15, 10, 5, 2]
                    } else {
                        [30, 30, 16, 10, 5, 12, 6, 3, 1]
                    }[k];
                    score += pts;
                    let name = [
                        "Royal flush",
                        "Straight flush",
                        "Four of a kind",
                        "Full house",
                        "Flush",
                        "Straight",
                        "Three of a kind",
                        "Two pairs",
                        "One pair",
                    ][k];
                    if across {
                        labels.push((450., 56. + i as f64 * 84., format!("{name} {pts}"), false));
                    } else {
                        let x = 56. + i as f64 * 64.;
                        labels.push((
                            x,
                            446.,
                            [
                                "Royal",
                                "St. flush",
                                "Four",
                                "Full",
                                "Flush",
                                "Straight",
                                "Three",
                                "2 pairs",
                                "Pair",
                            ][k]
                                .into(),
                            false,
                        ));
                        labels.push((x, 462., pts.to_string(), false));
                    }
                }
            }
        }
        score
    }
}
fn hand(cards: &[Card]) -> Option<usize> {
    let mut counts = [0; 14];
    for c in cards {
        counts[c.r] += 1;
    }
    let royal = counts[1] == 1 && counts[10..].iter().all(|&n| n == 1);
    let straight = royal || counts.windows(5).any(|w| w == [1; 5]);
    let flush = cards.len() == 5 && cards.iter().all(|c| c.s == cards[0].s);
    counts.sort_unstable();
    match (counts[13], counts[12]) {
        _ if flush && royal => Some(0),
        _ if flush && straight => Some(1),
        (4, _) => Some(2),
        (3, 2) => Some(3),
        _ if flush => Some(4),
        _ if straight => Some(5),
        (3, _) => Some(6),
        (2, 2) => Some(7),
        (2, _) => Some(8),
        _ => None,
    }
}
