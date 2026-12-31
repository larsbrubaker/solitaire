//! FreeCell hints: the next move of a line that wins the game.
//!
//! [`FreeCellHinter`] solves the board once and keeps the line, so while
//! the player follows it every further hint is instant and leads to the
//! same win. When the solver runs out of time the line is only a short one
//! towards a better ordered board, and the next hint tries again from there.

use web_time::Duration;

use crate::piles::PileSet;

use super::compact::KeySet;
use super::freecell_solver::{
    boards_along, locate, solve, towards_order, Board, Budget, Outcome, Step,
};
use super::hint::{Advice, Hint};

/// The search runs between two frames, in the browser too, so it has to end
/// before the player takes the game for stuck.
const BUDGET: Budget = Budget {
    time: Duration::from_millis(700),
    boards: 400_000,
};

/// Boards the fallback may look at.
const FALLBACK_BOARDS: usize = 20_000;

/// Remembers the line of play the hints follow.
#[derive(Default)]
pub struct FreeCellHinter {
    /// Each board on the line, by key, and the move to make there.
    line: Vec<(u64, Step)>,
    /// Boards the player was led through without a win in sight, so that
    /// the next such line doesn't lead back to them.
    led_through: KeySet,
    /// A board without a line, and what was found out about it.
    settled: Option<(u64, Advice)>,
}

impl FreeCellHinter {
    pub fn hint(&mut self, piles: &PileSet) -> Advice {
        self.hint_within(piles, BUDGET)
    }

    fn hint_within(&mut self, piles: &PileSet, budget: Budget) -> Advice {
        let Some(board) = Board::new(piles) else {
            return Advice::NothingLeft;
        };
        if board.is_won() {
            return Advice::NothingLeft;
        }
        let key = board.key();
        if let Some((_, advice)) = self.settled.filter(|&(k, _)| k == key) {
            return advice;
        }
        if !self.line.iter().any(|&(k, _)| k == key) {
            let line = match solve(&board, budget) {
                Outcome::Won(line) => line,
                Outcome::Lost => return self.settle(key, Advice::Unwinnable),
                // Moves towards better order would only lead further into it.
                Outcome::LostWithoutTakeBacks => return self.settle(key, Advice::NotFound),
                Outcome::OutOfBudget => self.towards_order(&board),
            };
            let boards = boards_along(&board, &line).unwrap_or_default();
            self.line = boards.iter().map(Board::key).zip(line).collect();
        }
        let step = self.line.iter().find(|&&(k, _)| k == key).map(|s| s.1);
        let Some(step) = step else {
            return Advice::NotFound;
        };
        match locate(piles, step) {
            Some((from, start_idx, to)) => Advice::Do(Hint::Move {
                from,
                start_idx,
                take: step.take,
                to,
            }),
            None => Advice::NotFound,
        }
    }

    fn settle(&mut self, key: u64, advice: Advice) -> Advice {
        self.settled = Some((key, advice));
        advice
    }

    /// The fallback line, clear of the boards of earlier ones if possible.
    /// After an Undo it may not be. Each line ends in better order than it
    /// began, so even then they can't go on for ever.
    fn towards_order(&mut self, board: &Board) -> Vec<Step> {
        let mut line = towards_order(board, FALLBACK_BOARDS, &self.led_through);
        if line.is_none() && !self.led_through.is_empty() {
            self.led_through.clear();
            line = towards_order(board, FALLBACK_BOARDS, &self.led_through);
        }
        let line = line.unwrap_or_default();
        let boards = boards_along(board, &line).unwrap_or_default();
        self.led_through.extend(boards.iter().map(Board::key));
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::{Card, Rank, Suit};
    use crate::games::freecell::FreeCell;
    use crate::games::GameRules;
    use crate::piles::PileKind;
    use crate::session::{apply_move, GameSession, Move};
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};
    use std::collections::HashSet;
    use Suit::{Clubs, Diamonds, Hearts, Spades};

    /// Deal `deal` and make `moves` clicks on random cards.
    fn random_play(deal: u32, moves: usize, rng: &mut StdRng) -> GameSession<FreeCell> {
        let mut s = GameSession::new(FreeCell::with_ms_game_number(deal), 0);
        for _ in 0..moves {
            let clicks = s.piles.iter().flat_map(|p| {
                (0..p.cards.len()).filter_map(|i| s.rules.single_click_move(&s.piles, p.id, i))
            });
            let clicks: Vec<Move> = clicks.collect();
            if !clicks.is_empty() {
                s.try_apply(clicks[rng.gen_range(0..clicks.len())]);
            }
        }
        s
    }

    /// Solve rate and time, from the deal and from boards some way into a
    /// game played at random. Run alone, in release:
    /// `cargo test --release -p solitaire-core measure_solver -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn measure_solver() {
        let mut rng = StdRng::seed_from_u64(1);
        for random_moves in [0, 8, 20] {
            let mut times = Vec::new();
            let (mut solved, mut lost, mut unproven) = (0, 0, 0);
            let (mut steps, mut slowest) = (0, Duration::ZERO);
            let deals = if random_moves == 0 { 200 } else { 100 };
            for n in 0..deals {
                let deal = 1 + n * 4_999;
                let s = random_play(deal, random_moves, &mut rng);
                let board = Board::new(&s.piles).unwrap();
                let started = web_time::Instant::now();
                let outcome = solve(&board, BUDGET);
                let took = started.elapsed();
                match outcome {
                    Outcome::Won(line) => {
                        solved += 1;
                        steps += line.len();
                        times.push(took);
                    }
                    Outcome::Lost => lost += 1,
                    Outcome::LostWithoutTakeBacks => unproven += 1,
                    Outcome::OutOfBudget => println!("  unsolved: #{deal} in {took:?}"),
                }
                slowest = slowest.max(took);
            }
            times.sort();
            println!(
                "{random_moves} random moves: {solved} solved, {lost} lost, {unproven} unproven of {deals}; \
                 median {:?}, 95% {:?}, slowest {slowest:?}, {} steps on average",
                times[times.len() / 2],
                times[times.len() * 95 / 100],
                steps / solved.max(1),
            );
        }
    }

    fn board(columns: &[&[(Suit, u8)]], cells: &[(Suit, u8)]) -> PileSet {
        let rules = FreeCell::new();
        let mut piles =
            PileSet::from_slots(&rules.pile_layout(crate::session::DEFAULT_PLAYFIELD_RECT));
        let card = |&(s, r): &(Suit, u8)| Card::new(s, Rank::from_u8(r).unwrap()).face_up();
        for (i, column) in columns.iter().enumerate() {
            piles.get_mut(8 + i as u8).cards = column.iter().map(card).collect();
        }
        for (i, cell) in cells.iter().enumerate() {
            piles.get_mut(i as u8).cards = vec![card(cell)];
        }
        // Whatever isn't on the table is on its foundation.
        for (i, suit) in Suit::ALL.into_iter().enumerate() {
            let in_play = columns.iter().flat_map(|c| c.iter()).chain(cells);
            let lowest = in_play.filter(|c| c.0 == suit).map(|c| c.1).min();
            piles.get_mut(4 + i as u8).cards = (1..lowest.unwrap_or(14))
                .map(|r| card(&(suit, r)))
                .collect();
        }
        piles
    }

    const NO_TIME: Budget = Budget {
        time: Duration::ZERO,
        boards: 1,
    };

    #[test]
    fn hint_is_a_legal_move_that_leads_to_the_win() {
        // The Queen of Spades is under the King of Hearts.
        let piles = board(&[&[(Spades, 12), (Hearts, 13)], &[(Spades, 13)]], &[]);
        let Advice::Do(Hint::Move { from, to, take, .. }) = FreeCellHinter::default().hint(&piles)
        else {
            panic!("the board can be won");
        };
        assert_eq!((from, to, take), (8, 5, 1), "King of Hearts goes up");
    }

    #[test]
    fn a_board_that_cannot_be_won_is_told_apart() {
        // Every cell holds a card that can't go anywhere, and every column
        // ends in a King with the Ace of its suit at the bottom.
        let columns: Vec<Vec<(Suit, u8)>> = (0..8)
            .map(|i| match i {
                0..=3 => vec![(Suit::ALL[i], 1), (Suit::ALL[i], 13)],
                _ => vec![(Suit::ALL[i - 4], 5), (Suit::ALL[i - 4], 9)],
            })
            .collect();
        let columns: Vec<&[(Suit, u8)]> = columns.iter().map(Vec::as_slice).collect();
        let cells = [(Spades, 7), (Hearts, 7), (Diamonds, 7), (Clubs, 7)];
        let mut hinter = FreeCellHinter::default();
        let piles = board(&columns, &cells);
        assert_eq!(hinter.hint(&piles), Advice::Unwinnable);
        assert_eq!(hinter.hint(&piles), Advice::Unwinnable, "remembered");
    }

    #[test]
    fn a_won_board_has_no_hint() {
        assert_eq!(
            FreeCellHinter::default().hint(&board(&[], &[])),
            Advice::NothingLeft
        );
    }

    #[test]
    fn hints_after_the_first_follow_the_remembered_line() {
        let mut s = GameSession::new(FreeCell::with_ms_game_number(1), 0);
        let mut hinter = FreeCellHinter::default();
        assert!(matches!(hinter.hint(&s.piles), Advice::Do(_)));
        while !s.is_won() {
            // With no time to solve again, only the line can lead on.
            let Advice::Do(Hint::Move { from, take, to, .. }) =
                hinter.hint_within(&s.piles, NO_TIME)
            else {
                panic!("the line ends before the win");
            };
            assert!(s.try_apply(Move::simple(from, take, to)));
        }
    }

    #[test]
    fn out_of_time_the_hints_still_put_the_board_in_order() {
        for deal in 1..=20 {
            let mut s = GameSession::new(FreeCell::with_ms_game_number(deal), 0);
            let mut hinter = FreeCellHinter::default();
            let mut seen = HashSet::new();
            let mut moves = 0;
            while let Advice::Do(Hint::Move { from, take, to, .. }) =
                hinter.hint_within(&s.piles, NO_TIME)
            {
                let cell = |id| s.piles.get(id).kind == PileKind::Cell;
                assert!(!(cell(from) && cell(to)), "#{deal}: cell to cell");
                let whole = s.piles.get(from).len() == take as usize;
                assert!(
                    cell(from) || !whole || to < 8 || !s.piles.get(to).is_empty(),
                    "#{deal}: a whole column to an empty one"
                );
                assert!(
                    seen.insert(Board::new(&s.piles).unwrap().key()),
                    "#{deal}: a circle"
                );
                assert!(
                    s.try_apply(Move::simple(from, take, to)),
                    "#{deal}: illegal"
                );
                moves += 1;
            }
            assert!(moves > 0, "#{deal}: something to suggest");
        }
    }

    /// Whether `piles` can be won, trying every legal move the rules allow;
    /// `None` when there are more than `cap` boards.
    fn plain_search(piles: &PileSet, cap: usize) -> Option<bool> {
        let rules = FreeCell::new();
        let mut open = vec![piles.clone()];
        let mut seen = HashSet::from([Board::new(piles).unwrap().key()]);
        while let Some(piles) = open.pop() {
            if rules.is_won(&piles) {
                return Some(true);
            }
            for from in 0..16u8 {
                for take in 1..=piles.get(from).len() as u8 {
                    for to in (0..16).filter(|&to| to != from) {
                        let m = Move::simple(from, take, to);
                        if !rules.legal_move(&piles, &m) {
                            continue;
                        }
                        let mut next = piles.clone();
                        apply_move(&mut next, &m);
                        if seen.insert(Board::new(&next).unwrap().key()) {
                            open.push(next);
                        }
                    }
                }
            }
            if seen.len() > cap {
                return None;
            }
        }
        Some(false)
    }

    /// "Can't be won" is a promise, so check it against a search that skips
    /// nothing and never plays a card by itself.
    #[test]
    fn boards_called_lost_are_lost_to_a_plain_search_too() {
        let mut rng = StdRng::seed_from_u64(1);
        let mut checked = 0;
        for deal in 1..=60 {
            let s = random_play(deal, 20, &mut rng);
            let Outcome::Lost = solve(&Board::new(&s.piles).unwrap(), BUDGET) else {
                continue;
            };
            if let Some(won) = plain_search(&s.piles, 6_000) {
                assert!(!won, "#{deal} can be won after all");
                checked += 1;
            }
        }
        assert!(
            checked >= 10,
            "only {checked} lost boards were small enough"
        );
    }

    /// Found in review: this was called lost, but the Five of Hearts can
    /// come back down and take the Four of Spades off the Three.
    #[test]
    fn a_board_that_only_a_take_back_saves_is_won_by_following_hints() {
        let columns: [&[(Suit, u8)]; 8] = [
            &[(Spades, 3), (Spades, 4)],
            &[(Hearts, 6), (Spades, 6)],
            &[(Diamonds, 5), (Spades, 5), (Clubs, 6), (Spades, 12)],
            &[(Hearts, 7), (Diamonds, 6), (Spades, 7), (Hearts, 12)],
            &[(Diamonds, 7), (Clubs, 7), (Hearts, 8), (Diamonds, 12)],
            &[(Spades, 8), (Diamonds, 8), (Clubs, 8), (Clubs, 12)],
            &[
                (Hearts, 9),
                (Diamonds, 9),
                (Hearts, 10),
                (Spades, 10),
                (Diamonds, 10),
                (Spades, 9),
            ],
            &[
                (Clubs, 10),
                (Hearts, 11),
                (Spades, 11),
                (Diamonds, 11),
                (Clubs, 11),
                (Clubs, 9),
            ],
        ];
        let mut s = GameSession::new(FreeCell::new(), 0);
        s.piles = board(&columns, &Suit::ALL.map(|s| (s, 13)));
        assert_eq!(s.piles.iter().map(|p| p.len()).sum::<usize>(), 52);
        let mut hinter = FreeCellHinter::default();
        let mut took_back = false;
        while !s.is_won() {
            let Advice::Do(Hint::Move { from, take, to, .. }) = hinter.hint(&s.piles) else {
                panic!("there is a way to win");
            };
            took_back |= s.piles.get(from).kind == PileKind::Foundation;
            assert!(s.try_apply(Move::simple(from, take, to)), "legal");
        }
        assert!(took_back);
    }

    /// Going back over a fallback line leaves only boards it led through.
    #[test]
    fn out_of_time_there_is_still_a_hint_after_undo() {
        for deal in 1..=20 {
            let mut s = GameSession::new(FreeCell::with_ms_game_number(deal), 0);
            let mut hinter = FreeCellHinter::default();
            let mut moves = 0;
            while let Advice::Do(Hint::Move { from, take, to, .. }) =
                hinter.hint_within(&s.piles, NO_TIME)
            {
                assert!(s.try_apply(Move::simple(from, take, to)));
                moves += 1;
            }
            let at_the_end = if s.is_won() {
                Advice::NothingLeft
            } else {
                Advice::NotFound
            };
            assert_eq!(hinter.hint_within(&s.piles, NO_TIME), at_the_end);
            for _ in 0..moves {
                s.try_undo();
                let advice = hinter.hint_within(&s.piles, NO_TIME);
                assert!(matches!(advice, Advice::Do(_)), "#{deal}: {advice:?}");
            }
        }
    }
}
