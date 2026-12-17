//! Opening deals, including lazily shuffled stocks and seeded starter cards.
use super::*;
impl Table {
    fn take_at(&mut self, src: usize, index: usize, to: usize) {
        let mut c = if src == 0 && self.shuffled {
            self.cards[src].swap_remove(index)
        } else {
            self.cards[src].remove(index)
        };
        c.up = true;
        self.cards[to].push(c);
        self.moves += 1;
    }
    fn starters(&mut self, r: usize, targets: &[usize]) {
        let mut seen = [false; 4];
        let ids: Vec<_> = self.cards[0]
            .iter()
            .filter(|c| c.r == r && !std::mem::replace(&mut seen[c.s], true))
            .map(|c| c.id)
            .collect();
        for (&p, id) in targets.iter().zip(ids) {
            let i = self.cards[0].iter().position(|c| c.id == id).unwrap();
            self.take_at(0, i, p);
        }
    }
    fn staircase(&mut self, p: &[usize], up: bool) {
        for k in 0..p.len() {
            self.around(&p[k..], p.len() - k, up);
        }
        for &i in p {
            self.expose(i);
        }
    }
    fn ace_gaps(&mut self, cells: &[usize]) {
        for &p in cells {
            if self.top(p).is_some_and(|c| c.r == 1) {
                self.shift(p, self.at("discard"), 1);
            }
        }
    }
    pub fn deal(&mut self) {
        let id = self.id();
        self.count = match id {
            "abovebelow" | "adela" | "algerian" | "alhambra" | "alternations" | "babette"
            | "backbone" | "blockade" | "crazyquilt" | "faeriequeen" | "forty"
            | "gloucestershire" | "half" | "idleaces" | "intrigue" | "spider" | "squadron"
            | "square" | "sthelena" => 104,
            _ => 52,
        };
        let suits: &[usize] = match self.value().and_then(Value::as_u64) {
            Some(1) => &[0],
            Some(2) => &[0, 1],
            _ => &[3, 2, 1, 0],
        };
        for i in 0..self.count {
            self.cards[0].push(Card {
                id: i,
                r: i % 13 + 1,
                s: suits[(i / 13) % suits.len()],
                up: false,
            });
        }
        let p = self.group("pile");
        let f = self.group("foundation");
        let r = self.group("reserve");
        let cells = self.group("cell");
        match id {
            "abovebelow" => {
                let second = self.cards[0].split_off(52);
                let first = std::mem::take(&mut self.cards[0]);
                self.shuffled = false;
                for mut pack in [second, first] {
                    while !pack.is_empty() {
                        let k = self.random(pack.len());
                        self.cards[0].push(pack.swap_remove(k));
                    }
                }
                let indicator = self.at("indicator");
                self.give(indicator, true);
                self.base = self.top(indicator).unwrap().r;
            }
            "accordion" | "acesup" | "adela" | "blockade" | "perpetual" | "square" => {
                self.around(&p, p.len(), true)
            }
            "acme" | "canfield" => {
                if id == "acme" {
                    self.starters(1, &f);
                }
                self.around(&r, 13, false);
                self.expose(r[0]);
                self.around(&p, 4, true);
                if id == "canfield" && self.opt == 0 {
                    self.give(f[0], true);
                    self.base = self.top(f[0]).unwrap().r;
                }
            }
            "agnes" => {
                self.staircase(&p, true);
                self.give(f[0], true);
                self.base = self.top(f[0]).unwrap().r;
            }
            "algerian" => {
                self.around(&p, 8, true);
                self.around(&r, 24, true);
            }
            "alhambra" | "crazyquilt" | "sthelena" | "idleaces" => {
                self.starters(if id == "idleaces" { 2 } else { 1 }, &f[..4]);
                self.starters(13, &f[f.len() - 4..]);
                match id {
                    "alhambra" => self.around(&r, 32, true),
                    "crazyquilt" => self.around(&self.group("quilt"), 64, true),
                    "sthelena" => self.around(&p, 96, true),
                    _ => {}
                }
            }
            "alibaba" | "castle" => {
                self.starters(1, &f);
                self.around(&p, if id == "alibaba" { 40 } else { 48 }, true);
            }
            "alternations" => {
                self.around(&p, 49, true);
                for i in p {
                    for j in [0, 2, 4] {
                        self.cards[i][j].up = false;
                    }
                }
            }
            "alternative" => {
                for (&to, (rank, suit)) in f.iter().zip([(1, 1), (1, 2), (13, 0), (13, 3)]) {
                    let k = self.cards[0]
                        .iter()
                        .position(|c| (c.r, c.s) == (rank, suit))
                        .unwrap();
                    self.take_at(0, k, to);
                }
                self.chunks(&p, 3, true);
            }
            "babette" => {
                self.around(&r, 8, true);
                self.row = 1;
            }
            "babyspiderette" | "klondike" | "russian" | "yukon" => {
                self.staircase(&p, false);
                if matches!(id, "russian" | "yukon") {
                    self.around(&p[1..], 24, true);
                }
            }
            "backbone" => {
                self.around(&r[..2], 22, true);
                let tip = self.at("tip");
                loop {
                    self.give(tip, true);
                    if self.top(tip).unwrap().r != 13 {
                        break;
                    }
                    self.shift(tip, 0, 1);
                }
                self.around(&p, 8, true);
            }
            "bakers" => {
                self.around(&p, 52, true);
                for i in p {
                    self.cards[i].sort_by_key(|c| c.r != 13);
                }
            }
            "calculation" => {
                let mut ids = vec![];
                for k in 1..=4 {
                    ids.push(13 * self.random(4) + k - 1);
                }
                for (id, &to) in ids.into_iter().zip(&f) {
                    let i = self.cards[0].iter().position(|c| c.id == id).unwrap();
                    self.take_at(0, i, to);
                }
                self.show();
            }
            "clock" => self.around(&p, 52, false),
            "concentration" => self.around(&self.group("spot"), 52, false),
            "faeriequeen" | "intrigue" => {
                let start = if id == "intrigue" { 12 } else { 13 };
                let i = self.cards[0].iter().position(|c| c.r == start).unwrap();
                self.take_at(0, i, p[0]);
                let mut k = 0;
                while !self.empty(0) {
                    self.give(p[k], true);
                    if self.top(p[k]).unwrap().r == start && k + 1 < p.len() {
                        self.shift(p[k], p[k + 1], 1);
                        k += 1;
                    }
                }
            }
            "fan" | "lucie" => self.chunks(&p, 3, true),
            "forty" | "squadron" => {
                self.around(&p, 40, true);
                self.around(&cells, 3, true);
            }
            "freecell" => self.around(&p, 52, true),
            "gaps" | "moms" => {
                self.around(&cells, 52, true);
                self.ace_gaps(&cells);
            }
            "gloucestershire" => {
                self.staircase(&p, true);
                self.around(&p, 16, true);
                self.around(&r, 52, true);
            }
            "golf" => {
                self.around(&p, 35, true);
                self.give(f[0], true);
            }
            "half" => {
                self.around(&r, 52, true);
                let mut targets = f.iter();
                for i in r {
                    while let Some(k) = self.cards[i].iter().position(|c| c.r == 13) {
                        self.take_at(i, k, *targets.next().unwrap());
                    }
                }
            }
            "hardcell" => {
                self.around(&p, 52, false);
                for i in p {
                    for c in self.cards[i].iter_mut().rev().take(4) {
                        c.up = true;
                    }
                }
            }
            "hitormiss" => {}
            "montecarlo" => self.around(&p, 25, true),
            "osmosis" | "peek" => {
                self.around(&p, 16, id == "peek");
                for i in p {
                    self.expose(i);
                }
                self.give(f[0], true);
                self.base = self.top(f[0]).unwrap().r;
            }
            "pickup" => {
                self.spots = vec![(0., 0., 0.); 52];
                let floor = self.at("floor");
                while !self.empty(0) {
                    self.give(floor, true);
                    let k = self.top(floor).unwrap().id;
                    let pt = (
                        (50 + self.random(660)) as f64,
                        (55 + self.random(330)) as f64,
                        self.random(71) as f64 - 35.,
                    );
                    self.spots[k] = pt;
                }
            }
            "pokersquares" => self.give(self.at("next"), true),
            "pyramid" => {
                self.around(&self.group("pyramid"), 28, true);
                self.show();
            }
            "scorpion" => {
                self.around(&p[..4], 12, false);
                self.around(&p[4..], 9, true);
                self.around(&p, 28, true);
            }
            "spider" => {
                self.around(&p, 54, false);
                for i in p {
                    self.expose(i);
                }
            }
            "spoilt" => {
                let mut box_cards = vec![];
                self.cards[0].retain(|c| {
                    if (2..=6).contains(&c.r) {
                        box_cards.push(*c);
                        false
                    } else {
                        true
                    }
                });
                let b = self.at("box");
                self.cards[b] = box_cards;
                for row in 0..4 {
                    for col in 1..8 {
                        self.give(self.at(&format!("s{row}_{col}")), false);
                    }
                }
            }
            "squaredaway" => self.around(&p, 52, true),
            "stacks" => self.chunks(&p, 4, false),
            "tripeaks" => {
                let peaks = self.group("peak");
                self.around(&peaks, 28, false);
                for &i in &peaks[18..] {
                    self.expose(i);
                }
                self.give(self.at("waste"), true);
            }
            _ => unreachable!("{id}"),
        }
        if self.opening() {
            self.settle();
        }
    }
    pub fn gap_deal(&mut self) {
        let cells = self.group("cell");
        let kept = self.kept();
        for &p in &cells {
            if !self.empty(p) && !kept.contains(&p) {
                self.shift(p, 0, 1);
            }
        }
        if self.id() == "moms" {
            self.shift(self.at("discard"), 0, 4);
            for &i in &cells {
                if self.empty(i) {
                    self.give(i, true);
                }
            }
            self.ace_gaps(&cells);
        } else {
            for row in cells.chunks(13) {
                let mut skip = true;
                for &i in row {
                    if self.empty(i) {
                        if skip {
                            skip = false;
                        } else {
                            self.give(i, true);
                        }
                    }
                }
            }
        }
        self.redeals += 1;
    }
}
