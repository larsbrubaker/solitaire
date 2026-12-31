//! What the tests that make and prove the winnable lists share. See
//! `docs/winnable-seeds.md`.

use std::collections::HashSet;
use std::io::Write;
use std::path::PathBuf;

use rand::rngs::StdRng;
use rand::{RngCore, SeedableRng};
use web_time::{Duration, Instant};

use super::klondike_solver::SolveResult;
use super::winnable_seeds::decode_seeds;

/// A list to make, from random seeds that always start the same.
pub(super) struct Recipe {
    /// `assets/{name}_winnable_seeds.bin`.
    pub(super) name: &'static str,
    pub(super) start: u64,
    pub(super) target: usize,
    /// Stop after this long.
    pub(super) run: Duration,
}

/// The random deals tried so far and what came of them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Progress {
    tried: usize,
    lost: usize,
    unknown: usize,
}

/// Add the seeds that `prove` says are `Won` to a list, going on from where
/// the last run stopped. Delete the list and its progress file in `target`
/// to start over.
pub(super) fn make(recipe: &Recipe, mut prove: impl FnMut(u64) -> SolveResult) {
    let name = recipe.name;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let list = root.join(format!("assets/{name}_winnable_seeds.bin"));
    let notes = root.join(format!("../target/{name}_progress.txt"));

    let bytes = std::fs::read(&list).unwrap_or_default();
    let mut found: HashSet<u64> = decode_seeds(&bytes).into_iter().collect();
    let mut progress = Progress::default();
    if let Ok(text) = std::fs::read_to_string(&notes) {
        let n: Vec<usize> = text.split_whitespace().flat_map(str::parse).collect();
        assert_eq!(n.len(), 3, "{notes:?} is damaged");
        progress = Progress {
            tried: n[0],
            lost: n[1],
            unknown: n[2],
        };
    } else {
        assert!(
            found.is_empty(),
            "a finished list; delete it to make another"
        );
    }
    let mut rng = StdRng::seed_from_u64(recipe.start);
    for _ in 0..progress.tried {
        rng.next_u64();
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&list)
        .unwrap();
    let started = Instant::now();
    while found.len() < recipe.target && started.elapsed() < recipe.run {
        let seed = rng.next_u64();
        match prove(seed) {
            // Stopped between the two files, the last seed is there already.
            SolveResult::Won => {
                if found.insert(seed) {
                    file.write_all(&seed.to_le_bytes()).unwrap();
                }
            }
            SolveResult::Exhausted => progress.lost += 1,
            SolveResult::Timeout => progress.unknown += 1,
        }
        progress.tried += 1;
        let Progress {
            tried,
            lost,
            unknown,
        } = progress;
        std::fs::write(&notes, format!("{tried} {lost} {unknown}\n")).unwrap();
        if tried % 200 == 0 {
            println!("{} won, {progress:?}, {:?}", found.len(), started.elapsed());
        }
    }
    println!(
        "{name}: {} won, {progress:?}, {:?}",
        found.len(),
        started.elapsed()
    );
}

/// Prove seeds again and return those that can't be.
pub(super) fn unproven(what: &str, seeds: &[u64], mut prove: impl FnMut(u64) -> bool) -> Vec<u64> {
    let started = Instant::now();
    let mut slowest = Duration::ZERO;
    let mut unproven = Vec::new();
    for &seed in seeds {
        let one = Instant::now();
        if !prove(seed) {
            unproven.push(seed);
        }
        slowest = slowest.max(one.elapsed());
    }
    println!(
        "{what}: {} of {} proven in {:?}, slowest {slowest:?}, unproven {unproven:?}",
        seeds.len() - unproven.len(),
        seeds.len(),
        started.elapsed()
    );
    unproven
}
