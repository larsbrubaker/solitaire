use super::*;
// Reference traces from Marlin Eller's original Workbench. Each row records
// state and legal-list fingerprints followed by a move, button or spot click.
type Trace = (String, usize, i64, Vec<Vec<i64>>);
fn mix(h: &mut u32, n: usize) {
    *h = (*h ^ n as u32).wrapping_mul(16777619);
}
fn verify(t: &mut Table, trace: Vec<Vec<i64>>) -> Result<(), String> {
    for (step, row) in trace.into_iter().enumerate() {
        let mut state = 2166136261;
        for pile in &t.cards {
            mix(&mut state, 255);
            for c in pile {
                mix(&mut state, c.id * 2 + c.up as usize);
            }
        }
        for x in [
            t.rng as usize,
            t.plays,
            if t.id() == "hitormiss" { 0 } else { t.redeals },
            t.done() as usize,
        ] {
            mix(&mut state, x);
        }
        let mut hash = 2166136261;
        let moves = if t.done() { vec![] } else { t.legal() };
        for m in &moves {
            for n in [m.from, m.n, m.to] {
                mix(&mut hash, n);
            }
        }
        for i in 0..t.g.buttons.len() {
            mix(&mut hash, t.enabled(i) as usize);
        }
        if state as i64 != row[0] || hash as i64 != row[1] {
            return Err(format!(
                "{} {} {} step {step} state {state}/{} moves {hash}/{} {:?}",
                t.id(),
                t.opt,
                t.seed,
                row[0],
                row[1],
                &row[2..]
            ));
        }
        match row[2..] {
            [a, b, c] => t.play(Move {
                from: a as usize,
                n: b as usize,
                to: c as usize,
            }),
            [i] => t.button(i as usize),
            [p, k] => t.special_click(p as usize, usize::try_from(k).ok()),
            [] => break,
            _ => unreachable!(),
        }
    }
    Ok(())
}
#[test]
fn marlin_reference() {
    let traces: Vec<Trace> = serde_json::from_str(include_str!("reference.json")).unwrap();
    assert_eq!(traces.len(), 201);
    let mut failed = std::collections::BTreeMap::new();
    for (id, opt, seed, trace) in traces {
        let g = GAMES.iter().find(|g| g.id == id).unwrap();
        if let Err(err) = verify(&mut Table::new(g, seed, opt), trace) {
            failed.entry(id).or_insert(err);
        }
    }
    assert!(
        failed.is_empty(),
        "{}",
        failed.values().cloned().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn all_variants_deal_replay_and_undo() {
    assert_eq!(GAMES.len(), 55);
    let mut configs = 0;
    for g in GAMES.iter() {
        let mut engine = Engine::new(serde_json::json!({}));
        let mut board = engine.send(Command::Open(g.id.clone(), 43120)).unwrap();
        assert!(g.options.len() <= 1);
        for index in 0..g.options.first().map_or(1, |o| o.choices.len()) {
            configs += 1;
            if !g.options.is_empty() {
                board = engine.send(Command::Variant(index)).unwrap();
                assert!(board.choices[index].1);
            }
            let seed = parse_id(&board.seed);
            assert!(seed.is_some());
            let initial = engine.send(Command::Deal(seed)).unwrap();
            assert_eq!(initial.cards, board.cards, "{}", g.id);
            assert!(!initial.cards.is_empty());
            for (i, (_, enabled)) in initial.buttons.iter().enumerate() {
                if !enabled {
                    continue;
                }
                let mut played = engine.send(Command::Button(i)).unwrap();
                while played.undo != 0 {
                    played = engine.send(Command::Undo).unwrap();
                }
                assert_eq!(initial.cards, played.cards, "{} button {i}", g.id);
            }
            for &(x, y, _, r, s) in &initial.cards {
                assert!((-1..=13).contains(&r) && s < 4);
                let played = engine.send(Command::Click(x, y)).unwrap();
                if played.undo != 0 {
                    let restored = engine.send(Command::Undo).unwrap();
                    assert_eq!(restored.cards, initial.cards, "{} tap {x} {y}", g.id);
                    break;
                }
            }
        }
    }
    assert_eq!(configs, 67);
}
#[test]
fn stock_lies_square_and_turns_where_it_is_drawn() {
    for (id, stock) in [("spider", 50), ("golf", 16), ("hitormiss", 52)] {
        let g = GAMES.iter().find(|g| g.id == id).unwrap();
        let mut hand = Hand::new(g, 43120, 0);
        assert_eq!(hand.t.len(0), stock);
        let at = g.layout.iter().find(|l| l.i == 0).unwrap();
        let backs = hand.board(&serde_json::json!({})).cards;
        let backs = backs.iter().filter(|c| c.3 == -1 && c.1 == at.y);
        assert_eq!(
            backs.map(|c| c.0).collect::<Vec<_>>(),
            vec![at.x; stock],
            "{id}"
        );
        hand.click(at.x, at.y);
        assert!(hand.t.len(0) < stock, "{id}");
    }
}
#[test]
fn code_round_trip() {
    for n in [
        -50123,
        -1,
        0,
        1,
        9,
        10,
        477,
        478,
        24813,
        24814,
        1_200_000,
        i32::MAX as i64,
    ] {
        assert_eq!(parse_id(&deal_id(n)), Some(n));
    }
    for invalid in ["", "A", "9!", "0ABCDEFZ", "1B2"] {
        assert!(parse_id(invalid).is_none());
    }
}
#[test]
fn score_poker_and_keep_history_per_variant() {
    let mut engine = Engine::new(serde_json::json!({}));
    engine
        .send(Command::Open("pokersquares".into(), 62122))
        .unwrap();
    for i in 0..25 {
        let b = engine
            .send(Command::Click(
                (56 + i % 5 * 64) as f64,
                (56 + i / 5 * 84) as f64,
            ))
            .unwrap();
        assert_eq!(b.done, i == 24);
    }
    assert_eq!(engine.history["pokersquares/american/stats"]["best"], 13);
    engine.send(Command::Undo).unwrap();
    engine.send(Command::Click(312., 392.)).unwrap();
    assert_eq!(engine.history["pokersquares/american/stats"]["played"], 1);
    engine.send(Command::Variant(1)).unwrap();
    let mut reload = Engine::new(engine.history);
    let b = reload
        .send(Command::Open("pokersquares".into(), 62122))
        .unwrap();
    assert_eq!(b.choices, [("American", false), ("English", true)]);
}

#[test]
fn every_configuration_has_opt_in_guidance_and_survives_rotation() {
    let mut engine = Engine::new(serde_json::json!({}));
    let mut count = 0;
    for g in GAMES.iter() {
        engine.send(Command::Open(g.id.clone(), 43120)).unwrap();
        for opt in 0..g.options.first().map_or(1, |o| o.choices.len()) {
            if !g.options.is_empty() {
                engine.send(Command::Variant(opt)).unwrap();
            }
            count += 1;
            for portrait in [false, true] {
                engine.send(Command::Orient(portrait)).unwrap();
                let before = engine.send(Command::Deal(Some(43120))).unwrap();
                assert!(before.rings.iter().all(|r| r.5 == "m-placed"), "{}", g.id);
                assert!(!before.rules.is_empty());
                for &(x, y, angle, rank, _) in &before.cards {
                    let (s, c) = angle.to_radians().sin_cos();
                    let (w, h) = (25. * c.abs() + 35. * s.abs(), 35. * c.abs() + 25. * s.abs());
                    if portrait
                        && matches!(
                            g.id.as_str(),
                            "moms"
                                | "gaps"
                                | "klondike"
                                | "freecell"
                                | "accordion"
                                | "concentration"
                                | "crazyquilt"
                                | "yukon"
                                | "russian"
                                | "hardcell"
                        )
                    {
                        assert!(
                            x >= w && y >= h && x + w <= before.size[0] && y + h <= before.size[1],
                            "{} {x} {y} {rank} {:?}",
                            g.id,
                            before.size
                        );
                    }
                }
                let hint = engine.send(Command::Hint).unwrap();
                assert_eq!(before.cards, hint.cards);
                assert_eq!(before.undo, hint.undo);
                assert_eq!(before.counts, hint.counts);
                assert!(!hint.message.is_empty(), "{}", g.id);
                let after = engine.send(Command::Open(g.id.clone(), 123)).unwrap();
                assert_eq!(before.rings, after.rings);
                assert_eq!(before.message, after.message);
            }
        }
    }
    assert_eq!(count, 67);
}
