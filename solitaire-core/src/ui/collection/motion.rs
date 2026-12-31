//! Snapshot the last committed pose, never the rules or hint state.
use super::Board;
use crate::ui::animation::ease_out_cubic;
use web_time::Instant;

pub type Frame = (Vec<Pose>, Vec<(Pose, f64)>);
pub type Pose = (f64, f64, f64, i8, usize);
struct Flight {
    index: usize,
    from: Pose,
    delay: f64,
}
pub struct Motion {
    start: Instant,
    flights: Vec<Flight>,
}

impl Motion {
    pub fn between(old: &Board, new: &Board) -> Option<Self> {
        let before: std::collections::HashMap<_, _> = old
            .ids
            .iter()
            .zip(&old.cards)
            .filter_map(|(id, &pose)| Some(((*id)?, pose)))
            .collect();
        let mut flights = Vec::new();
        for (index, (&id, &to)) in new.ids.iter().zip(&new.cards).enumerate() {
            let Some(from) = id.and_then(|id| before.get(&id).copied()) else {
                continue;
            };
            if from == to {
                continue;
            }
            let stationary = from.0 == to.0 && from.1 == to.1;
            let delay = if stationary && from.3 < 0 && to.3 > 0 {
                0.12
            } else if from.3 < 0 && to.3 > 0 {
                (flights.len().min(9) as f64) * 0.022
            } else {
                0.0
            };
            flights.push(Flight { index, from, delay });
        }
        // The card revealed underneath a moving run stays behind the run.
        flights.sort_by_key(|f| {
            let to = new.cards[f.index];
            f.from.0 != to.0 || f.from.1 != to.1
        });
        (!flights.is_empty()).then(|| Self {
            start: Instant::now(),
            flights,
        })
    }
    pub fn release(&mut self, b: &Board, ids: &[usize], dx: f64, dy: f64) {
        for f in &mut self.flights {
            if b.ids[f.index].is_some_and(|id| ids.contains(&id)) {
                f.from.0 += dx;
                f.from.1 += dy;
            }
        }
    }
    pub fn active(&self) -> bool {
        self.start.elapsed().as_secs_f64() < 0.41
    }
    pub fn frame(&self, b: &Board) -> (Vec<Pose>, Vec<(Pose, f64)>) {
        self.sample(b, self.start.elapsed().as_secs_f64())
    }
    fn sample(&self, b: &Board, elapsed: f64) -> (Vec<Pose>, Vec<(Pose, f64)>) {
        let mut flying = Vec::new();
        let mut hidden = vec![false; b.cards.len()];
        for flight in &self.flights {
            let from = flight.from;
            let to = b.cards[flight.index];
            let t = ((elapsed - flight.delay) / 0.20).clamp(0., 1.);
            if t >= 1. {
                continue;
            }
            hidden[flight.index] = true;
            let mix = |a: f64, z: f64| a + (z - a) * ease_out_cubic(t);
            let face = if t < 0.5 { from } else { to };
            let turn = if (from.3 < 0) != (to.3 < 0) { t } else { 0. };
            let lift = ((from.0 - to.0).hypot(from.1 - to.1) * 0.12).min(45.)
                * (std::f64::consts::PI * t).sin();
            let pose = (
                mix(from.0, to.0),
                mix(from.1, to.1) - lift,
                mix(from.2, to.2),
                face.3,
                face.4,
            );
            flying.push((pose, turn));
        }
        let still = b
            .cards
            .iter()
            .zip(hidden)
            .filter_map(|(&p, h)| (!h).then_some(p))
            .collect();
        (still, flying)
    }
}

#[test]
fn same_rank_cards_keep_their_identity_while_a_hidden_card_turns() {
    let mut a = Board {
        cards: vec![(0., 0., 0., -1, 1), (10., 0., 0., 7, 1)],
        ids: vec![Some(3), Some(43)],
        ..Board::default()
    };
    let b = Board {
        cards: vec![(10., 0., 0., 7, 1), (90., 0., 0., 7, 1)],
        ids: vec![Some(43), Some(3)],
        ..Board::default()
    };
    let m = Motion::between(&a, &b).unwrap();
    let (still, flying) = m.sample(&b, 0.05);
    assert_eq!(still, vec![a.cards[1]]);
    assert_eq!(flying.len(), 1);
    assert_eq!(flying[0].0 .3, -1);
    assert_eq!(m.sample(&b, 0.16).1[0].0 .3, 7);
    assert_eq!(m.sample(&b, 0.5).0, b.cards);
    a.cards[0].3 = 7;
    assert!(Motion::between(&a, &a).is_none());
}
