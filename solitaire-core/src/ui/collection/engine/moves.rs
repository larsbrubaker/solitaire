use super::*;
use std::collections::{BTreeMap, HashSet};
impl Table {
    pub fn unique(&self, c: Card) -> bool {
        self.group("foundation").iter().all(|&p| {
            self.cards[p]
                .first()
                .is_none_or(|r| c.r != r.r || c.s != r.s)
        })
    }
    pub fn beaten(&self, c: Card, from: usize) -> bool {
        let high = |x: Card| if x.r == 1 { 14 } else { x.r };
        self.group("pile")
            .iter()
            .any(|&q| q != from && self.top(q).is_some_and(|r| r.s == c.s && high(r) > high(c)))
    }
    pub fn beside_jack(&self, to: usize, c: Card) -> bool {
        self.group("foundation").iter().any(|&i| {
            let p = &self.g.places[i];
            p.row == Some(1)
                && p.col == self.g.places[to].col
                && self.cards[i].first().is_some_and(|b| b.s == c.s)
        })
    }
    pub fn foundation_index(&self, to: usize) -> usize {
        to - self.at("foundation0")
    }
    pub fn built_above(&self, to: usize, c: Card) -> bool {
        self.foundation_index(to) == 0 || self.cards[to - 1].iter().any(|x| x.r == c.r)
    }
    pub fn leftmost(&self, to: usize, c: Card) -> bool {
        self.group("pile")
            .into_iter()
            .find(|&p| self.top(p).is_some_and(|x| x.r == c.r))
            == Some(to)
    }
    pub fn kept(&self) -> Vec<usize> {
        let mut kept = vec![];
        for row in self.group("cell").chunks(13) {
            for (i, &p) in row.iter().take(12).enumerate() {
                let rank = if self.id() == "gaps" { 2 + i } else { 13 - i };
                if self
                    .top(p)
                    .is_none_or(|c| c.r != rank || c.s != self.top(row[0]).unwrap().s)
                {
                    break;
                }
                kept.push(p);
            }
        }
        kept
    }
    fn runs(&self) -> Vec<(usize, usize)> {
        let mut runs = vec![];
        for &(kind, access) in self
            .access()
            .iter()
            .chain(self.macros().then_some(&("pile", "macro")))
        {
            for p in self.group(kind) {
                let Some(c) = self.top(p) else {
                    continue;
                };
                let n = self.len(p);
                match access {
                    "whole" => runs.push((p, n)),
                    "face-up" => {
                        for (i, x) in self.cards[p].iter().enumerate() {
                            if x.up {
                                runs.push((p, n - i));
                            }
                        }
                    }
                    "builds" | "macro" => {
                        for i in (0..n).rev() {
                            let x = self.cards[p][i];
                            if !x.up {
                                break;
                            }
                            if access != "macro" || i + 1 < n {
                                runs.push((p, n - i));
                            }
                            if i > 0 && !self.builds(x, self.cards[p][i - 1]) {
                                break;
                            }
                        }
                    }
                    "gap"
                        if self.g.places[p].col == Some(0)
                            && c.r == if self.id() == "gaps" { 2 } else { 13 } => {}
                    "free" if !self.free(p) => {}
                    "uncovered" if !self.uncovered(p) => {}
                    "top-not-bottom" if n <= 1 => {}
                    _ if c.up => runs.push((p, 1)),
                    _ => {}
                }
            }
        }
        runs
    }
    fn destinations(&self) -> Vec<usize> {
        let f = self.group("foundation");
        let p = self.group("pile");
        let mut dest = match self.id() {
            "gaps" | "moms" => {
                return self
                    .group("cell")
                    .into_iter()
                    .filter(|&i| self.empty(i))
                    .collect()
            }
            "accordion" => return p.into_iter().filter(|&i| !self.empty(i)).collect(),
            "pyramid" => {
                return std::iter::once(self.at("discard"))
                    .chain(self.runs().into_iter().map(|(i, _)| i))
                    .collect()
            }
            "freecell" => [f, p, self.group("cell")].concat(),
            "canfield" | "forty" | "klondike" | "yukon" => [f, p].concat(),
            "calculation" | "lucie" => return [f, p].concat(),
            "crazyquilt" => return [f, self.group("waste")].concat(),
            _ => (0..self.cards.len())
                .filter(|&i| self.targets().contains(&self.kind(i)))
                .collect(),
        };
        let mut seen = HashSet::new();
        dest.retain(|&i| {
            self.kind(i) == "foundation"
                || !self.empty(i)
                || seen.insert((self.kind(i), self.g.places[i].row))
        });
        dest
    }
    pub fn first(&self, m: Move) -> Card {
        self.cards[m.from][self.len(m.from) - m.n]
    }
    pub fn legal(&self) -> Vec<Move> {
        let targets = self.destinations();
        let mut moves = vec![];
        for (from, n) in self.runs() {
            for &to in &targets {
                let m = Move { from, n, to };
                if from == to {
                    continue;
                }
                let kind = self.kind(to);
                if self.id() == "pyramid" {
                    let r = self.first(m).r;
                    if if kind == "discard" {
                        r == 13
                    } else {
                        r + self.top(to).unwrap().r == 13
                    } {
                        moves.push(m);
                    }
                    continue;
                }
                if n > 1 {
                    if kind == "cell" || kind == "foundation" && self.single() {
                        continue;
                    }
                    if kind == "pile" && matches!(self.id(), "freecell" | "hardcell" | "forty") {
                        let empty = |k| {
                            self.group(k)
                                .iter()
                                .filter(|&&i| i != to && self.empty(i))
                                .count()
                        };
                        if n > ((1 + empty("cell")) << empty("pile")) {
                            continue;
                        }
                    }
                }
                let c = if self.id() == "accordion" {
                    self.top(from).unwrap()
                } else {
                    self.first(m)
                };
                if self.accepts_card(from, to, c)
                    && (!self.macros() || n == 1 || kind != "pile" || self.macro_possible(m))
                {
                    moves.push(m);
                }
            }
        }
        moves
    }
    // A multi-card shortcut is legal only if single-card moves can carry it.
    // Match Workbench's bounded best-first search and deterministic tie order.
    fn macro_possible(&self, m: Move) -> bool {
        if m.n > 8 {
            return false;
        }
        let ps: Vec<_> = (0..self.cards.len())
            .filter(|&i| {
                self.kind(i) != "foundation"
                    && self.targets().contains(&self.kind(i))
                    && (i == m.from || i == m.to || self.top(i).is_none_or(|c| c.up))
            })
            .collect();
        let src = ps.iter().position(|&i| i == m.from).unwrap();
        let dest = ps.iter().position(|&i| i == m.to).unwrap();
        let mut work = self.clone();
        let run = work.cards[m.from].split_off(self.len(m.from) - m.n);
        let base: Vec<_> = ps.iter().map(|&p| work.len(p)).collect();
        let mut initial = vec![vec![]; ps.len()];
        initial[src] = (0..m.n).collect();
        let mut seen = HashSet::from([initial.clone()]);
        let mut queue = BTreeMap::from([(0, vec![(initial, 0usize)])]);
        for _ in 0..600 {
            let Some(mut bucket) = queue.first_entry() else {
                break;
            };
            let (st, depth) = bucket.get_mut().pop().unwrap();
            if bucket.get().is_empty() {
                bucket.remove();
            }
            for (i, &p) in ps.iter().enumerate() {
                work.cards[p].truncate(base[i]);
                work.cards[p].extend(st[i].iter().map(|&j| run[j]));
            }
            for (i, &p) in ps.iter().enumerate() {
                let Some(&k) = st[i].last() else {
                    continue;
                };
                for (j, &q) in ps.iter().enumerate() {
                    if i == j || !work.accepts_card(p, q, run[k]) {
                        continue;
                    }
                    let mut next = st.clone();
                    next[i].pop();
                    next[j].push(k);
                    if !seen.insert(next.clone()) {
                        continue;
                    }
                    let correct = next[dest]
                        .iter()
                        .enumerate()
                        .take_while(|(i, v)| *i == **v)
                        .count();
                    if correct == m.n {
                        return true;
                    }
                    queue
                        .entry(depth + 1 + 2 * (m.n - correct))
                        .or_default()
                        .push((next, depth + 1));
                }
            }
        }
        false
    }
    pub fn play(&mut self, m: Move) {
        match self.id() {
            "montecarlo" | "pyramid" => {
                let dest = if self.id() == "pyramid" {
                    self.at("discard")
                } else {
                    self.at("foundation0")
                };
                self.shift(m.from, dest, 1);
                if m.to != dest {
                    self.shift(m.to, dest, 1);
                }
                if self.id() == "pyramid" {
                    self.show();
                }
            }
            "tripeaks" => {
                self.shift(m.from, m.to, 1);
                self.streak += 1;
                self.score += self.streak;
                if self.g.places[m.from].row == Some(0) {
                    self.score += if self.group("peak")[..3].iter().all(|&i| self.empty(i)) {
                        30
                    } else {
                        15
                    };
                }
            }
            _ => self.shift(m.from, m.to, m.n),
        }
        self.plays += 1;
        if self.opening()
            || matches!(
                self.id(),
                "accordion" | "calculation" | "tripeaks" | "spider"
            )
        {
            self.settle();
        }
    }
}
