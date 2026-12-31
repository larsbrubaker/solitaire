//! Golf and Tri Peaks reward consecutive plays before drawing again.
use super::*;

impl Table {
    /// Count up to four consecutive visible plays, including the candidate.
    /// Do not settle the board here. Newly uncovered peaks stay face down,
    /// so neither their ranks nor the stock can influence a suggestion.
    fn streak_length(&self, m: Move, depth: u8) -> u8 {
        if depth == 1 {
            return 1;
        }
        let mut next = self.clone();
        next.shift(m.from, m.to, m.n);
        let mut best = 1;
        for follow in next.legal() {
            best = best.max(1 + next.streak_length(follow, depth - 1));
            if best == depth {
                break;
            }
        }
        best
    }

    pub(super) fn rank_streaks(&self, moves: &mut [Move]) {
        if moves.len() > 1 && matches!(self.id(), "golf" | "tripeaks") {
            moves.sort_by_cached_key(|&m| std::cmp::Reverse(self.streak_length(m, 4)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hint_prefers_a_visible_run_over_a_dead_end() {
        for (id, kind, target) in [
            ("golf", "pile", "foundation0"),
            ("tripeaks", "peak", "waste"),
        ] {
            let g = GAMES.iter().find(|g| g.id == id).unwrap();
            let mut hand = Hand::new(g, 42, 0);
            let t = &mut hand.t;
            let dest = t.at(target);
            t.cards[dest].last_mut().unwrap().r = 6;
            let sources: Vec<_> = t
                .group(kind)
                .into_iter()
                .filter(|&i| t.top(i).unwrap().up)
                .collect();
            for (i, &p) in sources.iter().enumerate() {
                for c in &mut t.cards[p] {
                    c.r = 12;
                }
                t.cards[p].last_mut().unwrap().r = [5, 7, 8, 9, 10].get(i).copied().unwrap_or(12);
            }
            let before = t.cards.clone();
            let mut marks = vec![];
            hand.suggestion(0, &mut marks);
            assert_eq!(marks[0].0, sources[1]);
            assert_eq!(hand.t.cards, before);
            hand.suggestion(1, &mut marks);
            assert_eq!(marks[0].0, sources[0]);
        }
    }
}

/// Compare the former first-legal hint with visible streaks on identical deals.
#[test]
#[ignore = "plays 2,000 deals to compare hint policies"]
fn compare_streak_hints() {
    for id in ["golf", "tripeaks"] {
        let g = GAMES.iter().find(|g| g.id == id).unwrap();
        for lookahead in [false, true] {
            let mut wins = 0;
            let mut left = 0;
            for seed in 1..=500 {
                let mut t = Table::new(g, seed, 0);
                while !t.done() {
                    let mut moves = t.legal();
                    if lookahead {
                        t.rank_streaks(&mut moves);
                    }
                    if let Some(&m) = moves.first() {
                        t.play(m);
                    } else {
                        assert!(t.enabled(0));
                        t.button(0);
                    }
                }
                wins += usize::from(t.won());
                left += t.total(if id == "golf" { "pile" } else { "peak" });
            }
            println!("{id} lookahead={lookahead} wins={wins}/500 remaining={left}");
        }
    }
}
