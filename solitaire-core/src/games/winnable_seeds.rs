//! Bundled lists of solver-verified winnable seeds, plus the
//! tiny pickers the deal pipeline uses when the player has
//! "Winnable deals only" turned on for a given variant.
//!
//! - FreeCell uses Microsoft's classic Jim Horne deal numbering
//!   (1..1_000_000 except eight known unwinnable ones). No solver
//!   run is needed — the published results are the source.
//! - Spider + Klondike use `.bin` files of little-endian `u64`s
//!   found by our own solvers (see `docs/winnable-seeds.md`). Klondike
//!   has a list per draw count, Spider one per suit count.

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// Microsoft FreeCell game numbers known to be unwinnable. Don
/// Woods' 1994 sweep validated all of the original 32,000 except
/// #11982; the remaining seven are the additional unwinnables
/// found inside Microsoft Solitaire Collection's 1..1,000,000
/// range — i.e. **eight unwinnable games out of a million**, every
/// other deal solves.
pub const MS_FREECELL_UNWINNABLE_LIST: &[u32] = &[
    11_982, 146_692, 186_216, 455_889, 495_505, 512_118, 517_776, 781_948,
];

/// Legacy alias: the single unwinnable in the classic 32k set.
pub const MS_FREECELL_UNWINNABLE: u32 = 11_982;

/// Highest Microsoft FreeCell game number we hand out from the
/// winnable pool. Microsoft Solitaire Collection's range
/// (1..1,000,000) is the wide pool — only eight deals in that
/// range fail, and we blocklist every one of them.
pub const MS_FREECELL_MAX: u32 = 1_000_000;

/// Raw little-endian `u64`s, eight bytes per seed.
const SPIDER_1SUIT_SEEDS_BIN: &[u8] =
    include_bytes!("../../assets/spider_1suit_winnable_seeds.bin");
const SPIDER_2SUIT_SEEDS_BIN: &[u8] =
    include_bytes!("../../assets/spider_2suit_winnable_seeds.bin");
const SPIDER_4SUIT_SEEDS_BIN: &[u8] =
    include_bytes!("../../assets/spider_4suit_winnable_seeds.bin");
/// Klondike deals that can be won drawing one card at a time.
const KLONDIKE_SEEDS_BIN: &[u8] = include_bytes!("../../assets/klondike_winnable_seeds.bin");
/// Klondike deals that can be won drawing three. A deal on the other
/// list may not be: a draw of three reaches fewer cards.
const KLONDIKE_DRAW3_SEEDS_BIN: &[u8] =
    include_bytes!("../../assets/klondike_draw3_winnable_seeds.bin");

pub fn spider_seeds(suit_count: u8) -> Vec<u64> {
    decode_seeds(spider_bin(suit_count))
}

/// As in `Spider`, any other count plays with four suits. One suit is the
/// same deal whichever suit it is.
fn spider_bin(suit_count: u8) -> &'static [u8] {
    match suit_count {
        1 => SPIDER_1SUIT_SEEDS_BIN,
        2 => SPIDER_2SUIT_SEEDS_BIN,
        _ => SPIDER_4SUIT_SEEDS_BIN,
    }
}

pub fn klondike_seeds(draw_count: u8) -> Vec<u64> {
    decode_seeds(klondike_bin(draw_count))
}

fn klondike_bin(draw_count: u8) -> &'static [u8] {
    if draw_count == 1 {
        KLONDIKE_SEEDS_BIN
    } else {
        KLONDIKE_DRAW3_SEEDS_BIN
    }
}

pub(super) fn decode_seeds(bytes: &[u8]) -> Vec<u64> {
    bytes
        .as_chunks::<8>()
        .0
        .iter()
        .map(|c| u64::from_le_bytes(*c))
        .collect()
}

/// Pick a Spider seed that can be won with this suit count.
pub fn pick_spider_winnable(suit_count: u8, fallback_seed: u64) -> u64 {
    pick_from(spider_bin(suit_count), fallback_seed)
}

/// Pick a Klondike seed that can be won with this draw count.
pub fn pick_klondike_winnable(draw_count: u8, fallback_seed: u64) -> u64 {
    pick_from(klondike_bin(draw_count), fallback_seed)
}

fn pick_from(bytes: &[u8], fallback_seed: u64) -> u64 {
    let seeds = decode_seeds(bytes);
    if seeds.is_empty() {
        return fallback_seed;
    }
    let mut rng = StdRng::seed_from_u64(fallback_seed);
    seeds[rng.gen_range(0..seeds.len())]
}

/// Pick a Microsoft FreeCell game number in `[1, MS_FREECELL_MAX]`
/// excluding every known-unwinnable from
/// `MS_FREECELL_UNWINNABLE_LIST`. Uses `fallback_seed` as RNG state
/// so the pick is reproducible.
pub fn pick_ms_freecell_winnable(fallback_seed: u64) -> u32 {
    let mut rng = StdRng::seed_from_u64(fallback_seed);
    loop {
        let n = rng.gen_range(1..=MS_FREECELL_MAX);
        if !MS_FREECELL_UNWINNABLE_LIST.contains(&n) {
            return n;
        }
    }
}

/// Returns true if `n` is in the published list of unwinnable
/// Microsoft FreeCell deals.
pub fn is_ms_freecell_unwinnable(n: u32) -> bool {
    MS_FREECELL_UNWINNABLE_LIST.contains(&n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_seed_lists_are_well_formed() {
        // Every entry must be a full eight bytes; partial trailing
        // bytes would mean a corrupt build artifact.
        for (name, bytes, at_least) in [
            ("Klondike, draw 1", klondike_bin(1), 100),
            ("Klondike, draw 3", klondike_bin(3), 500),
            ("Spider, 1 suit", spider_bin(1), 900),
            ("Spider, 2 suits", spider_bin(2), 500),
            ("Spider, 4 suits", spider_bin(4), 500),
        ] {
            assert_eq!(bytes.len() % 8, 0, "{name}");
            let seeds = decode_seeds(bytes);
            assert!(seeds.len() >= at_least, "{name}: {}", seeds.len());
            let unique: std::collections::HashSet<_> = seeds.iter().collect();
            assert_eq!(unique.len(), seeds.len(), "{name}: no repeats");
        }
    }

    #[test]
    fn klondike_picker_uses_the_list_for_the_draw_count() {
        for draw_count in [1, 3] {
            let seeds = klondike_seeds(draw_count);
            for trial in 0..200 {
                assert!(seeds.contains(&pick_klondike_winnable(draw_count, trial)));
            }
        }
    }

    #[test]
    fn spider_picker_uses_the_list_for_the_suit_count() {
        for suit_count in [1, 2, 4] {
            let seeds = spider_seeds(suit_count);
            for trial in 0..200 {
                assert!(seeds.contains(&pick_spider_winnable(suit_count, trial)));
            }
        }
    }

    #[test]
    fn ms_freecell_picker_skips_known_unwinnable() {
        for trial in 0..200 {
            let n = pick_ms_freecell_winnable(trial);
            assert!(!MS_FREECELL_UNWINNABLE_LIST.contains(&n));
            assert!((1..=MS_FREECELL_MAX).contains(&n));
        }
    }

    #[test]
    fn ms_freecell_unwinnable_list_contains_known_examples() {
        // The classic 32k set's lone unwinnable.
        assert!(is_ms_freecell_unwinnable(11_982));
        // One from the extended 1M-deal Microsoft Solitaire Collection.
        assert!(is_ms_freecell_unwinnable(781_948));
        // Known-winnable Game #1 should NOT be on the blocklist.
        assert!(!is_ms_freecell_unwinnable(1));
    }
}
