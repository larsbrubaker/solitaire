//! Deterministic Workbench tables. Indices identify places in catalog order.
//! Card identity is stable across moves, including duplicate decks.
use super::*;
#[derive(Deserialize)]
pub struct Game {
    pub id: String,
    pub title: String,
    pub rules: String,
    pub size: [f64; 2],
    pub options: Vec<Choice>,
    pub buttons: Vec<String>,
    pub places: Vec<Place>,
    pub layout: Vec<Layout>,
    pub labels: Vec<Label>,
}
pub type Label = (f64, f64, String, bool);
#[derive(Deserialize)]
pub struct Choice {
    pub id: String,
    pub label: String,
    pub choices: Vec<(String, Value)>,
    pub value: Value,
}
#[derive(Deserialize)]
pub struct Place {
    pub name: String,
    pub kind: String,
    pub row: Option<usize>,
    pub col: Option<usize>,
    #[serde(default)]
    pub cover: Vec<usize>,
    pub ends: Option<Vec<Vec<usize>>>,
}
#[derive(Default, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Layout {
    pub i: usize,
    pub x: f64,
    pub y: f64,
    pub dx: f64,
    pub dy: f64,
    pub fit: Option<f64>,
    pub fit_x: Option<f64>,
    pub dy_down: Option<f64>,
    pub fan_last: Option<usize>,
    pub turned: bool,
    pub scatter: bool,
    pub no_slot: bool,
    pub flow: Option<String>,
    pub gap: Option<f64>,
}
pub static GAMES: std::sync::LazyLock<Vec<Game>> = std::sync::LazyLock::new(|| {
    serde_json::from_str(include_str!("catalog.json")).expect("Workbench catalog")
});
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
    pub id: usize,
    pub r: usize,
    pub s: usize,
    pub up: bool,
}
pub fn rank(r: usize) -> &'static str {
    [
        "", "A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K",
    ][r]
}
impl Card {
    pub fn red(self) -> bool {
        matches!(self.s, 1 | 2)
    }
    pub fn label(self) -> String {
        format!(
            "{} of {}",
            rank(self.r),
            ["spades", "hearts", "diamonds", "clubs"][self.s]
        )
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Move {
    pub from: usize,
    pub n: usize,
    pub to: usize,
}
#[derive(Clone)]
pub struct Table {
    pub portrait: bool,
    pub g: &'static Game,
    pub seed: i64,
    pub rng: u32,
    pub opt: usize,
    pub cards: Vec<Vec<Card>>,
    pub shuffled: bool,
    pub base: usize,
    pub count: usize,
    pub redeals: usize,
    pub plays: usize,
    pub moves: usize,
    pub row: usize,
    pub spots: Vec<(f64, f64, f64)>,
    pub score: i32,
    pub streak: i32,
    pub dry: usize,
    pub hit: bool,
    pub over: bool,
    pub note: String,
}
impl Table {
    pub fn new(g: &'static Game, seed: i64, opt: usize) -> Self {
        let mut t = Self {
            portrait: false,
            g,
            seed,
            opt,
            rng: seed as u32,
            cards: vec![vec![]; g.places.len()],
            shuffled: true,
            base: 1,
            count: 52,
            redeals: 0,
            plays: 0,
            moves: 0,
            row: 0,
            spots: vec![],
            score: 0,
            streak: 0,
            dry: 0,
            hit: false,
            over: false,
            note: String::new(),
        };
        t.deal();
        t
    }
    pub fn id(&self) -> &'static str {
        &self.g.id
    }
    pub fn random(&mut self, n: usize) -> usize {
        self.rng = self.rng.wrapping_add(0x6D2B79F5);
        let mut t = (self.rng ^ (self.rng >> 15)).wrapping_mul(self.rng | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        (((t ^ (t >> 14)) as u64 * n as u64) >> 32) as usize
    }
    pub fn at(&self, name: &str) -> usize {
        self.g
            .places
            .iter()
            .position(|p| p.name == name)
            .unwrap_or_else(|| panic!("{} missing {name}", self.id()))
    }
    pub fn kind(&self, i: usize) -> &'static str {
        &self.g.places[i].kind
    }
    pub fn group(&self, k: &str) -> Vec<usize> {
        self.g
            .places
            .iter()
            .enumerate()
            .filter_map(|(i, p)| (p.kind == k).then_some(i))
            .collect()
    }
    pub fn len(&self, i: usize) -> usize {
        self.cards[i].len()
    }
    pub fn empty(&self, i: usize) -> bool {
        self.cards[i].is_empty()
    }
    pub fn top(&self, i: usize) -> Option<Card> {
        self.cards[i].last().copied()
    }
    pub fn total(&self, k: &str) -> usize {
        self.group(k).iter().map(|&p| self.len(p)).sum()
    }
    pub fn shift(&mut self, from: usize, to: usize, n: usize) {
        let pos = self.len(from) - n;
        let mut run = self.cards[from].split_off(pos);
        if to == 0 && self.shuffled {
            for c in &mut run {
                c.up = false;
            }
        }
        self.cards[to].append(&mut run);
        self.moves += 1;
    }
    pub fn expose(&mut self, p: usize) {
        if let Some(c) = self.cards[p].last_mut() {
            c.up = true;
        }
    }
    pub fn draw(&mut self) {
        if self.shuffled && self.top(0).is_some_and(|c| !c.up) {
            let n = self.len(0);
            let i = self.random(n);
            self.cards[0].swap(i, n - 1);
        }
    }
    pub fn show(&mut self) {
        self.draw();
        self.expose(0);
    }
    pub fn give(&mut self, to: usize, up: bool) {
        if !self.empty(0) {
            self.draw();
            self.shift(0, to, 1);
            if up {
                self.expose(to);
            }
        }
    }
    pub fn around(&mut self, ps: &[usize], n: usize, up: bool) {
        for &p in ps.iter().cycle().take(n.min(self.len(0))) {
            self.give(p, up);
        }
    }
    pub fn chunks(&mut self, ps: &[usize], n: usize, up: bool) {
        for &p in ps {
            for _ in 0..n {
                self.give(p, up);
            }
            self.expose(p);
        }
    }
    pub fn gather(&mut self, ps: &[usize], shuffle: bool) {
        self.shuffled = shuffle;
        for &p in ps {
            while !self.empty(p) {
                self.shift(p, 0, 1);
                self.cards[0].last_mut().unwrap().up = false;
            }
        }
    }
    pub fn uncovered(&self, p: usize) -> bool {
        self.g.places[p].cover.iter().all(|&i| self.empty(i))
    }
    pub fn free(&self, p: usize) -> bool {
        self.g.places[p]
            .ends
            .as_ref()
            .is_some_and(|es| es.iter().any(|e| e.iter().all(|&i| self.empty(i))))
    }
    pub fn value(&self) -> Option<&Value> {
        self.g.options.first().map(|o| &o.choices[self.opt].1)
    }
}
pub fn deal_id(seed: i64) -> String {
    let mut n = seed.unsigned_abs();
    let mut factor = 1;
    let mut k = 0;
    let mut width = 10;
    if seed < 0 {
        n -= 1;
        width = 52;
        factor = 52;
        k = 1;
    }
    while n >= width {
        n -= width;
        k += 1;
        factor *= 52;
        width = if seed < 0 { factor } else { factor * 9 };
    }
    let first = if seed < 0 {
        0
    } else {
        n / factor + u64::from(k > 0)
    };
    let mut out = first.to_string();
    for _ in 0..k {
        factor /= 52;
        let v = ((n / factor) % 52) as u8;
        out.push(if v < 26 { b'A' + v } else { b'a' + v - 26 } as char);
    }
    out
}
pub fn parse_id(s: &str) -> Option<i64> {
    let mut it = s.bytes();
    let first = it.next()?;
    if !first.is_ascii_digit() || s.len() > 7 {
        return None;
    }
    let mut n = (first - b'0') as i64;
    for c in it {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            _ => return None,
        };
        n = if first == b'0' {
            n * 52 - 1 - v as i64
        } else {
            (n - 1) * 52 + 10 + v as i64
        };
    }
    Some(n)
}
