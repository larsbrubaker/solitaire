//! Automatic moves and stock actions. Their ordering is part of each game.
use super::*;
use rules::After;
impl Table {
    fn close_gap(&mut self) -> bool {
        let mut gap = None;
        for i in self.group("pile") {
            if self.empty(i) {
                gap.get_or_insert(i);
            } else if let Some(j) = gap {
                self.shift(i, j, self.len(i));
                return true;
            }
        }
        false
    }
    fn automatic(&mut self, action: After) -> bool {
        use After::*;
        match action {
            EmptyPilesCloseUp => return self.close_gap(),
            ExposedTurnOver | UncoveredTurnOver => {
                let places = if matches!(action, ExposedTurnOver) {
                    let mut p = self.group("pile");
                    p.extend(self.g.places.iter().position(|q| q.name == "reserve"));
                    p
                } else {
                    (1..self.cards.len())
                        .filter(|&i| self.uncovered(i))
                        .collect()
                };
                if let Some(i) = places
                    .into_iter()
                    .find(|&i| self.top(i).is_some_and(|c| !c.up))
                {
                    self.expose(i);
                    return true;
                }
            }
            EmptyPilesFillFromStock | EmptyPilesFillFromWaste | EmptyPilesFillFromReserve => {
                let from = match action {
                    EmptyPilesFillFromWaste => self.at("waste"),
                    EmptyPilesFillFromReserve => self.at("reserve"),
                    _ => 0,
                };
                if self.empty(from) {
                    return false;
                }
                if let Some(i) = self.group("pile").into_iter().find(|&i| self.empty(i)) {
                    if from == 0 {
                        self.give(i, true);
                    } else {
                        self.shift(from, i, 1);
                        self.expose(i);
                    }
                    return true;
                }
            }
            FourAlikeGoUp | FullSuitsGoUp => {
                let n = if matches!(action, FourAlikeGoUp) {
                    4
                } else {
                    13
                };
                for i in self.group("pile") {
                    if self.len(i) < n {
                        continue;
                    }
                    let tail = &self.cards[i][self.len(i) - n..];
                    if tail.iter().enumerate().all(|(k, c)| {
                        if n == 4 {
                            c.r == tail[0].r
                        } else {
                            c.up && c.s == tail[0].s && c.r == 13 - k
                        }
                    }) {
                        let dst = self
                            .group("foundation")
                            .into_iter()
                            .find(|&i| n == 4 || self.empty(i))
                            .unwrap();
                        self.shift(i, dst, n);
                        return true;
                    }
                }
            }
            _ => {
                for m in self.legal() {
                    let c = self.first(m);
                    let ok = if matches!(action, IndicatorsPileUp) {
                        self.kind(m.to) == "indicator"
                    } else {
                        self.kind(m.to) == "foundation"
                            && match action {
                                AcesGoUp => c.r == 1,
                                JacksGoUp => c.r == 11 && m.n == 1,
                                StartersGoUp => self.empty(m.to) && m.n == 1,
                                UnneededGoUp => {
                                    m.n == 1
                                        && self.cards.iter().enumerate().all(|(i, cs)| {
                                            self.kind(i) == "foundation"
                                                || cs.iter().all(|&x| !self.builds(x, c))
                                        })
                                }
                                _ => false,
                            }
                    };
                    if ok {
                        self.shift(m.from, m.to, m.n);
                        return true;
                    }
                }
            }
        }
        false
    }
    pub fn settle(&mut self) {
        if self.id() == "calculation" {
            self.show();
        }
        while self.after().iter().any(|&a| self.automatic(a)) {}
        if matches!(self.id(), "lucie" | "accordion" | "tripeaks")
            || !self.empty(0)
            || self.won()
            || self
                .cards
                .iter()
                .enumerate()
                .any(|(i, c)| self.kind(i) != "foundation" && c.iter().any(|x| !x.up))
        {
            return;
        }
        // Only apply the finishing sequence when it completes the deal.
        let mut trial = self.clone();
        for _ in 0..self.count {
            let Some(m) = trial
                .legal()
                .into_iter()
                .find(|m| trial.kind(m.from) != "foundation" && trial.kind(m.to) == "foundation")
            else {
                break;
            };
            trial.shift(m.from, m.to, m.n);
            if trial.won() {
                *self = trial;
                break;
            }
        }
    }
    pub fn can_turn(&self) -> bool {
        let any_empty = || self.group("pile").iter().any(|&i| self.empty(i));
        match self.id() {
            "moms" | "gaps" => !self.won() && self.legal().is_empty(),
            "lucie" => self.total("pile") > 0,
            "montecarlo" => any_empty() && (!self.empty(0) || self.clone().close_gap()),
            "spider" | "babyspiderette" => !self.empty(0) && !any_empty(),
            "stacks" | "alternative" | "perpetual" | "sthelena" => {
                !self.empty(0) || self.total("pile") > 0
            }
            "babette" => !self.empty(0) || self.total("reserve") > 0,
            "abovebelow" => !self.empty(0) || self.total("pile") + self.total("waste") > 0,
            "klondike" | "canfield" | "pyramid" | "crazyquilt" | "acme" | "alhambra"
            | "backbone" | "half" | "idleaces" | "osmosis" | "peek" => {
                !self.empty(0) || self.total("waste") > 0
            }
            _ => !self.empty(0),
        }
    }
    pub fn turn(&mut self) {
        if !self.can_turn() {
            return;
        }
        let id = self.id();
        let mut p = self.group("pile");
        if matches!(id, "gaps" | "moms") {
            self.gap_deal();
            return;
        }
        let flip = self.empty(0);
        if flip {
            self.redeals += 1;
        }
        match id {
            "montecarlo" => {
                while self.close_gap() {}
                if !flip {
                    for i in p {
                        if self.empty(i) {
                            self.give(i, true);
                        }
                    }
                }
            }
            "perpetual" if flip => self.gather(&p, false),
            "adela" | "agnes" | "babyspiderette" | "blockade" | "spider" | "acesup"
            | "perpetual" => self.around(&p, p.len(), true),
            "algerian" => {
                if self.len(0) <= 8 {
                    self.around(&p, p.len(), true);
                } else {
                    let r: Vec<_> = self
                        .group("reserve")
                        .into_iter()
                        .filter(|&i| !self.empty(i))
                        .collect();
                    self.around(&r, 2 * r.len(), true);
                }
            }
            "alternative" | "stacks" | "lucie" => {
                self.gather(&p, id == "lucie");
                let up = id != "stacks";
                self.chunks(&p, if up { 3 } else { 4 }, up);
            }
            "sthelena" => {
                p.reverse();
                self.gather(&p, false);
                p.reverse();
                self.around(&p, self.count, true);
            }
            "babette" => {
                let r = self.group("reserve");
                if flip {
                    self.gather(&r, false);
                    self.row = 0;
                } else {
                    self.around(&r[self.row * 8..], 8, true);
                    self.row += 1;
                }
            }
            "abovebelow" if flip => {
                p.push(self.at("waste"));
                self.gather(&p, true);
            }
            "scorpion" => self.around(&p, 3, true),
            "golf" => self.give(self.at("foundation0"), true),
            "tripeaks" => {
                self.give(self.at("waste"), true);
                self.score -= 5;
                self.streak = 0;
            }
            _ => {
                let w = self.at("waste");
                if flip {
                    self.gather(&[w], false);
                } else {
                    let n = if matches!(id, "canfield" | "klondike" | "osmosis" | "peek") {
                        3
                    } else {
                        1
                    };
                    self.around(&[w], n, true);
                }
                if id == "pyramid" {
                    self.show();
                }
            }
        }
        self.plays += 1;
        if self.opening() || id == "spider" {
            self.settle();
        }
    }
    pub fn limit(&self) -> usize {
        match self.id() {
            "abovebelow" | "acme" | "alternative" | "babette" | "backbone" | "idleaces"
            | "crazyquilt" => 1,
            "alhambra" | "half" | "sthelena" | "lucie" | "klondike" | "pyramid" | "gaps" => 2,
            "moms" => 3,
            _ => usize::MAX,
        }
    }
}
