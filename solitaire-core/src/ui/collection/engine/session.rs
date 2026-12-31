//! Collection navigation, click pairing, undo and per-variant records.
use super::*;
use std::collections::HashMap;
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(in crate::ui) enum Command {
    Open(String, u32),
    /// Deal this seed, or the current one again.
    Deal(Option<i64>),
    /// Deal the current seed under another of the game's variant choices.
    Variant(usize),
    Click(f64, f64),
    Button(usize),
    Undo,
    Hint,
    Orient(bool),
    Drag((f64, f64), (f64, f64)),
}
pub(crate) struct Engine {
    pub history: Value,
    hands: HashMap<&'static str, Hand>,
    active: &'static str,
}
pub struct Hand {
    pub t: Table,
    pub undo: Vec<Table>,
    pub selection: Option<(usize, Vec<Move>)>,
    pub offer: Option<(Move, Vec<Move>)>,
    recorded: bool,
    pub hint: Option<usize>,
    journal: Vec<(bool, Command)>,
}
impl Engine {
    pub fn new(history: Value) -> Self {
        Self {
            history,
            hands: HashMap::new(),
            active: "",
        }
    }
    pub fn drag_ids(&self, at: (f64, f64)) -> Vec<usize> {
        let Some(hand) = self.hands.get(self.active) else {
            return vec![];
        };
        let t = &hand.t;
        if t.done()
            || t.automatic_game()
            || matches!(t.id(), "pickup" | "pokersquares" | "concentration")
        {
            return vec![];
        }
        let Some((p, Some(i))) = t.hit_test(at.0, at.1) else {
            return vec![];
        };
        if !t.cards[p][i].up {
            return vec![];
        }
        if let Some(m) = t
            .legal()
            .iter()
            .find(|m| m.from == p && (t.id() == "accordion" || i + m.n == t.len(p)))
        {
            return t.cards[p][t.len(p) - m.n..].iter().map(|c| c.id).collect();
        }
        vec![]
    }
    pub fn has_hand(&self, id: &str) -> bool {
        self.hands.contains_key(id)
    }
    pub fn catalog(&self) -> Vec<(String, String)> {
        GAMES
            .iter()
            .map(|g| (g.id.clone(), g.title.clone()))
            .collect()
    }
    pub fn send(&mut self, msg: Command) -> Result<Board, String> {
        if let Command::Open(id, seed) = &msg {
            let g = GAMES.iter().find(|g| &g.id == id).ok_or("Unknown game")?;
            self.active = &g.id;
            let opt = g
                .options
                .first()
                .and_then(|o| {
                    o.choices
                        .iter()
                        .position(|(_, v)| *v == self.history[id][&o.id])
                        .or_else(|| o.choices.iter().position(|(_, v)| v == &o.value))
                })
                .unwrap_or(0);
            self.hands
                .entry(self.active)
                .or_insert_with(|| Hand::new(g, i64::from(*seed), opt));
        }
        let hand = self.hands.get_mut(self.active).ok_or("Open a game first")?;
        let portrait = hand.t.portrait;
        if !matches!(msg, Command::Hint | Command::Orient(_)) {
            hand.hint = None;
        }
        if matches!(
            msg,
            Command::Click(..) | Command::Drag(..) | Command::Undo | Command::Button(_)
        ) {
            hand.journal.push((portrait, msg.clone()));
        }
        let t = &hand.t;
        match msg {
            Command::Open(..) => {}
            Command::Deal(seed) => *hand = Hand::new(t.g, seed.unwrap_or(t.seed), t.opt),
            Command::Variant(next) => {
                let o = t.g.options.first().ok_or("No variants")?;
                self.history[t.id()][&o.id] =
                    o.choices.get(next).ok_or("No such variant")?.1.clone();
                *hand = Hand::new(t.g, t.seed, next);
            }
            Command::Orient(portrait) => hand.t.portrait = portrait,
            Command::Hint => {
                if !t.done() {
                    hand.hint = Some(hand.hint.map_or(0, |i| i.wrapping_add(1)));
                }
            }
            Command::Drag(start, end) => hand.drag(start, end),
            Command::Undo => hand.undo(),
            Command::Click(x, y) => hand.click(x, y),
            Command::Button(i) => hand.press(i),
        }
        if !matches!(msg, Command::Orient(_)) {
            hand.t.portrait = portrait;
        }
        let t = &hand.t;
        let mut key = t.id().to_owned();
        if let Some(v) = t.value() {
            key.push('/');
            key.push_str(&v.as_str().map_or_else(|| v.to_string(), String::from));
        }
        key.push_str("/stats");
        let stats = &mut self.history[key];
        if !stats.is_object() {
            *stats = serde_json::json!({});
        }
        if t.done() && !hand.recorded {
            t.record(stats);
            hand.recorded = true;
        }
        Ok(hand.board(stats))
    }
}
impl Hand {
    pub fn new(g: &'static Game, seed: i64, opt: usize) -> Self {
        Self {
            t: Table::new(g, seed, opt),
            undo: vec![],
            selection: None,
            offer: None,
            recorded: false,
            hint: None,
            journal: Vec::new(),
        }
    }
    fn undo(&mut self) {
        self.selection = None;
        self.offer = None;
        if let Some(t) = self.undo.pop() {
            self.t = t;
            self.t.note.clear();
        }
    }
    fn press(&mut self, i: usize) {
        self.selection = None;
        self.offer = None;
        self.t.note.clear();
        let repeat = matches!(
            self.t.g.buttons[i].as_str(),
            "All to foundations" | "Play to the end"
        );
        while self.t.enabled(i) {
            let before = self.t.clone();
            self.t.button(i);
            if before.moves == self.t.moves && before.over == self.t.over {
                break;
            }
            self.undo.push(before);
            if !repeat || self.t.done() {
                break;
            }
        }
    }
    pub fn click(&mut self, x: f64, y: f64) {
        let hit = self.t.hit_test(x, y);
        self.t.note.clear();
        if self.t.done() {
            return;
        }
        if self.t.automatic_game() {
            self.press(0);
            return;
        }
        let Some((p, k)) = hit else {
            return;
        };
        if let Some((m, alts)) = self.offer.take() {
            if p == m.to {
                self.undo();
                self.selection = Some((m.from, alts));
                return;
            }
        }
        let t = &mut self.t;
        if matches!(t.id(), "concentration" | "pickup" | "pokersquares") {
            let old = t.clone();
            t.special_click(p, k);
            if old.moves != t.moves || old.plays != t.plays {
                self.undo.push(old);
            }
            return;
        }
        if p == 0
            && t.id() != "calculation"
            && t.g.buttons.first().is_some_and(|s| {
                s != "All to foundations" && s != "Redeal" && s != "Reshuffle"
                    || t.id() == "sthelena"
            })
            && (t.id() != "pyramid"
                || self.selection.is_none() && t.top(p).is_none_or(|c| c.r != 13))
        {
            self.press(0);
            return;
        }
        if let Some((anchor, options)) = self.selection.take() {
            if let Some(m) = options.into_iter().find(|m| {
                if m.from == anchor {
                    m.to == p
                } else {
                    m.from == p && k.is_none_or(|i| i + m.n >= t.len(p))
                }
            }) {
                self.undo.push(t.clone());
                t.play(m);
                return;
            }
            if anchor == p {
                return;
            }
        }
        let all = t.legal();
        let mut choices: Vec<_> = all
            .iter()
            .copied()
            .filter(|m| m.from == p && (t.id() == "accordion" || k == Some(t.len(p) - m.n)))
            .collect();
        if choices.is_empty() && k.is_none_or(|i| i + 1 == t.len(p)) {
            choices = all.into_iter().filter(|m| m.to == p).collect();
        }
        let original = choices.clone();
        if choices.len() > 1 && choices[0].to != choices[1].to {
            let priority = choices.iter().map(|m| t.priority(*m)).min().unwrap();
            choices.retain(|m| t.priority(*m) == priority);
        }
        if choices.len() > 1 {
            let mut seen = vec![];
            choices.retain(|&m| {
                if t.kind(m.to) != "foundation" {
                    return true;
                }
                if seen.iter().any(|&prev| t.same_foundation(m, prev)) {
                    return false;
                }
                seen.push(m);
                true
            });
        }
        match choices.as_slice() {
            [] => t.note = "No move there. Try another card.".into(),
            &[m] => {
                self.undo.push(t.clone());
                if t.kind(m.to) == "foundation" {
                    let alts: Vec<_> = original
                        .into_iter()
                        .filter(|a| a.from == m.from && a.n == m.n && t.kind(a.to) != "foundation")
                        .collect();
                    if !alts.is_empty() {
                        self.offer = Some((m, alts));
                    }
                }
                t.play(m);
            }
            _ => self.selection = Some((p, choices)),
        }
    }
}
impl Table {
    fn priority(&self, m: Move) -> u8 {
        let k = self.kind(m.to);
        match self.id() {
            "yukon" | "klondike" | "canfield" | "accordion" | "pyramid" | "moms" | "gaps" => 0,
            "acesup" => u8::from(k != "discard"),
            "spider" => self
                .top(m.to)
                .map_or(2, |r| u8::from(r.s != self.first(m).s)),
            "freecell" if k == "cell" => 3,
            _ if k == "foundation" => 0,
            "calculation" | "crazyquilt" | "lucie" => 1,
            _ if self.empty(m.to) => 2,
            _ => 1,
        }
    }
    fn same_foundation(&self, a: Move, b: Move) -> bool {
        if a.from != b.from
            || a.n != b.n
            || self.len(a.to) != self.len(b.to)
            || self.g.places[a.to].row != self.g.places[b.to].row
            || self.top(a.to).map(|c| c.r) != self.top(b.to).map(|c| c.r)
        {
            return false;
        }
        let same = |t: &Self| {
            self.cards.iter().enumerate().all(|(i, cs)| {
                cs.iter()
                    .all(|&c| t.accepts_card(i, a.to, c) == t.accepts_card(i, b.to, c))
            })
        };
        if !same(self) {
            return false;
        }
        // Compare both possible next tops independently (paired foundations
        // can accept the same starter but build in opposite directions).
        let mut left = self.clone();
        let mut right = self.clone();
        left.shift(a.from, a.to, a.n);
        right.shift(b.from, b.to, b.n);
        self.cards.iter().enumerate().all(|(i, cs)| {
            cs.iter()
                .all(|&c| left.accepts_card(i, a.to, c) == right.accepts_card(i, b.to, c))
        })
    }
}

impl Hand {
    fn drag(&mut self, start: (f64, f64), end: (f64, f64)) {
        let t = &self.t;
        if t.done()
            || t.automatic_game()
            || matches!(t.id(), "pickup" | "concentration" | "pokersquares")
        {
            return;
        }
        let (Some((from, Some(i))), Some((to, _))) =
            (t.hit_test(start.0, start.1), t.hit_test(end.0, end.1))
        else {
            return;
        };
        if let Some(m) = t.legal().into_iter().find(|m| {
            m.from == from && m.to == to && (t.id() == "accordion" || i + m.n == t.len(from))
        }) {
            self.undo.push(t.clone());
            self.offer = None;
            self.selection = None;
            self.t.note.clear();
            self.t.play(m);
        } else {
            self.t.note = "That move isn't allowed.".into();
        }
    }

    /// Advice is read-only. Only refer to visible cards and enabled actions.
    pub fn suggestion(
        &self,
        index: usize,
        marks: &mut Vec<(usize, usize, &'static str)>,
    ) -> String {
        let t = &self.t;
        if t.automatic_game() || matches!(t.id(), "pickup" | "pokersquares" | "concentration") {
            return match t.id(){
                "concentration"=>"Turn over two cards of the same rank and color. Remember their positions.".into(),
                "pokersquares"=>"Place the next card in an empty square. Try to keep a row or column in one suit.".into(),
                "pickup" if t.opt==1=>format!("Pick up {}.",t.next_card().unwrap().label()),
                "pickup"=>"Tap any uncovered card to collect it.".into(),
                _=>"Tap the table to turn the next card.".into()
            };
        }
        let mut moves = self
            .selection
            .as_ref()
            .map_or_else(|| t.legal(), |(_, ms)| ms.clone());
        moves.sort_by_key(|m| {
            let reveal = t
                .len(m.from)
                .checked_sub(m.n + 1)
                .is_some_and(|i| !t.cards[m.from][i].up);
            (!reveal, t.kind(m.to) != "foundation", t.priority(*m))
        });
        if !moves.is_empty() {
            t.rank_streaks(&mut moves);
            let m = moves[index % moves.len()];
            marks.clear();
            marks.push((m.from, m.n, "m-chosen"));
            marks.push((m.to, 1, "m-option"));
            let card = t.first(m);
            let label = if card.up {
                card.label()
            } else {
                "the marked card".into()
            };
            return if t.id() == "pyramid" && card.r != 13 {
                format!("Pair {label} with the outlined card to make 13.")
            } else if t
                .len(m.from)
                .checked_sub(m.n + 1)
                .is_some_and(|i| !t.cards[m.from][i].up)
            {
                format!("Move {label} to the blue outline to uncover a card.")
            } else if t.kind(m.to) == "foundation" {
                format!("Move {label} to the outlined foundation.")
            } else if m.n > 1 {
                format!("Move the run starting at {label} to the blue outline.")
            } else {
                format!("Move {label} to the blue outline.")
            };
        }
        if let Some((_, label)) = t.g.buttons.iter().enumerate().find(|(i, _)| t.enabled(*i)) {
            return format!("Try {label}.");
        }
        "No useful hint found. Try Undo.".into()
    }
}

// Replay only player input against a fresh deal, never saved UI hints or statistics.
type Saved = (i64, usize, bool, Vec<(bool, Command)>);
impl Engine {
    pub fn saved(&self) -> Option<(&'static str, String)> {
        let h = self.hands.get(self.active)?;
        Some((
            self.active,
            serde_json::to_string(&(h.t.seed, h.t.opt, h.recorded, &h.journal)).ok()?,
        ))
    }
    pub fn restore(&mut self, id: &str, raw: &str) -> Option<()> {
        let g = GAMES.iter().find(|g| g.id == id)?;
        let (seed, opt, recorded, entries) = serde_json::from_str::<Saved>(raw).ok()?;
        if opt >= g.options.first().map_or(1, |o| o.choices.len()) || entries.len() > 20000 {
            return None;
        }
        let mut h = Hand::new(g, seed, opt);
        for &(portrait, ref action) in &entries {
            h.t.portrait = portrait;
            match *action {
                Command::Click(x, y) => h.click(x, y),
                Command::Button(i) if i < g.buttons.len() => h.press(i),
                Command::Drag(a, b) => h.drag(a, b),
                Command::Undo => h.undo(),
                _ => return None,
            }
        }
        h.journal = entries;
        h.recorded = recorded;
        self.hands.insert(&g.id, h);
        Some(())
    }
}
