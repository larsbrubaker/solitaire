//! Scores, status text and labels that change during a deal.
use super::*;
fn number(stats: &Value, k: &str) -> i64 {
    stats[k].as_i64().unwrap_or_default()
}
impl Table {
    fn points(&self) -> i64 {
        match self.id() {
            "pokersquares" => self.poker(&mut vec![]) as i64,
            "tripeaks" => self.score as i64,
            "golf" if self.won() => -(self.len(0) as i64),
            "golf" => self.total("pile") as i64,
            "accordion" => self
                .group("pile")
                .iter()
                .filter(|&&i| !self.empty(i))
                .count() as i64,
            "calculation" => self.total("foundation") as i64,
            "concentration" => self.row as i64,
            "gaps" | "moms" => self.redeals as i64,
            _ => self.plays as i64,
        }
    }
    pub fn record(&self, stats: &mut Value) {
        let inc = |v: &mut Value, k: &str| v[k] = Value::from(number(v, k).saturating_add(1));
        inc(stats, "played");
        if self.id() == "pickup" {
            inc(stats, "done");
            return;
        }
        if self.redeals > self.limit() {
            inc(stats, "over");
            if !matches!(self.id(), "gaps" | "moms") {
                return;
            }
        } else if self.won() {
            inc(stats, "won");
        }
        if self.automatic_game() {
            return;
        }
        let score = self.points();
        if matches!(self.id(), "moms" | "gaps" | "pokersquares") {
            stats["total"] = Value::from(number(stats, "total").saturating_add(score));
        }
        let high = matches!(self.id(), "tripeaks" | "pokersquares" | "calculation");
        if stats["best"]
            .as_i64()
            .is_none_or(|v| if high { score > v } else { score < v })
        {
            stats["best"] = Value::from(score);
        }
    }
    fn labels(&self, b: &mut Board) {
        let l = &mut b.labels;
        match self.id() {
            "canfield" => l[1].2 = format!("STARTING AT {}", rank(self.base)),
            "agnes" => l[1].2 = format!("STARTING AT {}, UP IN COLOR", rank(self.base)),
            "abovebelow" => {
                l[0].2 = format!("FROM {} DOWN", rank((self.base + 11) % 13 + 1));
                l[1].2 = format!("FROM {} UP", rank(self.base % 13 + 1));
                l[2].2 = format!("INDICATOR {}", rank(self.base));
            }
            "hitormiss" => {
                l[3].2 = if self.over {
                    if self.won() {
                        "Won"
                    } else {
                        "Lost"
                    }
                } else {
                    rank(self.base)
                }
                .into();
                if self.over {
                    l.truncate(4);
                }
            }
            "lucie" if self.redeals > 0 => {
                l.push((19., 112., format!("RESHUFFLED {}×", self.redeals), true))
            }
            "sthelena" if self.redeals > 0 => l.truncate(3),
            "accordion" => {
                for (i, p) in self.group("pile").into_iter().enumerate() {
                    if self.len(p) > 1 {
                        l.push((
                            40. + (i % 13) as f64 * 56.,
                            104. + (i / 13) as f64 * 100.,
                            self.len(p).to_string(),
                            false,
                        ));
                    }
                }
            }
            "calculation" => {
                for (i, p) in self.group("foundation").into_iter().enumerate() {
                    let d = i + 1;
                    l[d].2 = if self.len(p) == 13 {
                        format!("+{d} · DONE")
                    } else {
                        format!(
                            "+{d} · NEXT {}",
                            rank((self.top(p).unwrap().r + i) % 13 + 1)
                        )
                    };
                }
            }
            "pokersquares" => {
                self.poker(l);
            }
            _ => {}
        }
    }
    fn progress(&self) -> String {
        match self.id() {
            "clock" => format!(
                "{} of 52 turned",
                self.cards.iter().flatten().filter(|c| c.up).count()
            ),
            "spoilt" => format!(
                "{} of 32 home",
                self.cards
                    .iter()
                    .flatten()
                    .filter(|&&c| c.up && self.top(self.home(c)) == Some(c))
                    .count()
            ),
            "hitormiss" => format!("{} hits · Pass {}", self.total("hits"), self.redeals + 1),
            "pickup" => format!("{} left", self.total("floor")),
            "concentration" => format!("{} pairs · {} turns", self.total("taken") / 2, self.row),
            "pokersquares" => format!("{} points · {} left", self.points(), 25 - self.plays),
            "tripeaks" => format!("Score ${} · {} left", self.score, self.total("peak")),
            "golf" => format!("Score {} · {} left", self.points(), self.total("pile")),
            "accordion" => format!("{} piles", self.points()),
            "gaps" | "moms" => format!("{} of 48 placed", self.kept().len()),
            "acesup" | "pyramid" => format!("{} discarded", self.total("discard")),
            _ => format!(
                "{} on foundations · {} plays",
                self.total("foundation"),
                self.plays
            ),
        }
    }
    fn prompt(&self) -> String {
        if !self.note.is_empty() {
            return self.note.clone();
        }
        match self.id() {
            "clock" | "hitormiss" | "spoilt" => "Tap to turn the next card.".into(),
            "pickup" if self.opt == 1 => format!("Pick up {}.", self.next_card().unwrap().label()),
            "pickup" => "Tap a card to pick it up.".into(),
            "pokersquares" => format!(
                "Place {} in an empty square.",
                self.top(self.at("next")).unwrap().label()
            ),
            "concentration" => "Match cards of the same rank and color.".into(),
            "gaps" | "moms" if self.legal().is_empty() => "No moves left. Redeal.".into(),
            "gaps" | "moms" => "Tap a card or a highlighted gap.".into(),
            "accordion" => "Move a highlighted pile one or three places left.".into(),
            "golf" | "tripeaks" => "Play one rank higher or lower, or turn a card.".into(),
            "pyramid" => "Pair exposed cards totaling 13. Kings go alone.".into(),
            "spider" | "babyspiderette" if !self.can_turn() && !self.empty(0) => {
                "Fill every empty pile before dealing.".into()
            }
            _ => String::new(),
        }
    }
}
impl Hand {
    pub fn describe(&self, b: &mut Board, s: &Value) {
        let t = &self.t;
        t.labels(b);
        let mut progress = t.progress();
        if t.limit() != usize::MAX {
            progress.push_str(&format!(" · {} of {} redeals", t.redeals, t.limit()));
        }
        if !t.empty(0) && t.kind(0) == "stock" {
            progress.push_str(&format!(" · {} in stock", t.len(0)));
        }
        let mut counts = progress.clone();
        if t.id() == "pickup" {
            counts.push_str(&format!(" · {} finished", number(s, "done")));
        } else if t.id() != "pokersquares" {
            counts.push_str(&format!(" · {} won", number(s, "won")));
        }
        if let Some(best) = s["best"].as_i64() {
            counts.push_str(&format!(" · Best {best}"));
        }
        if number(s, "over") > 0 {
            counts.push_str(&format!(" · {} past limit", number(s, "over")));
        }
        if matches!(t.id(), "pokersquares" | "gaps" | "moms") && number(s, "played") > 0 {
            counts.push_str(&format!(
                " · Average {:.1}",
                number(s, "total") as f64 / number(s, "played") as f64
            ));
        }
        b.counts = counts;
        b.won = b.done
            && t.won()
            && t.redeals <= t.limit()
            && !matches!(t.id(), "pokersquares" | "pickup");
        b.message = if b.done {
            if matches!(t.id(), "pokersquares" | "pickup") {
                "Finished"
            } else if !t.won() {
                "No moves left"
            } else if t.redeals > t.limit() {
                "Finished past the redeal limit"
            } else {
                "Won!"
            }
            .into()
        } else if let Some((anchor, moves)) = &self.selection {
            if moves[0].to == *anchor {
                "Choose a card to move here.".into()
            } else {
                format!("Choose where to play {}.", t.first(moves[0]).label())
            }
        } else if self.offer.is_some() {
            "Tap the highlighted foundation to choose another move.".into()
        } else {
            t.prompt()
        };
        b.progress = progress;
    }
}
