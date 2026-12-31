//! Bundled lists of solver-verified winnable seeds, plus the
//! tiny pickers the deal pipeline uses when the player has
//! "Winnable deals only" turned on for a given variant.
//!
//! - FreeCell uses Microsoft's classic Jim Horne deal numbering
//!   (1..32_000 verified except #11982). No solver run is needed —
//!   the historical Microsoft set is the authoritative source.
//! - Spider + Klondike use `.bin` files of little-endian `u64`s
//!   found by our own solvers (see `docs/winnable-seeds.md`). Klondike
//!   has a list per draw count. The Spider file is still empty; the
//!   picker falls through to the random seed it was given in that case.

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
const SPIDER_SEEDS_BIN: &[u8] = include_bytes!("../../assets/spider_winnable_seeds.bin");
/// Klondike deals that can be won drawing one card at a time.
const KLONDIKE_SEEDS_BIN: &[u8] = include_bytes!("../../assets/klondike_winnable_seeds.bin");
/// Klondike deals that can be won drawing three. A deal on the other list may not
/// be: a draw of three reaches fewer cards.
const KLONDIKE_DRAW3_SEEDS_BIN: &[u8] =
    include_bytes!("../../assets/klondike_draw3_winnable_seeds.bin");

pub fn spider_seeds() -> Vec<u64> {
    decode_seeds(SPIDER_SEEDS_BIN)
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

/// Pick a Spider seed at random from the bundled list.
/// Falls back to the seed it was given when the list is empty so the
/// feature can ship with an unpopulated file (the offline pipeline
/// can grow it without blocking the rest of the integration).
pub fn pick_spider_winnable(fallback_seed: u64) -> u64 {
    pick_from(SPIDER_SEEDS_BIN, fallback_seed)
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
        assert_eq!(SPIDER_SEEDS_BIN.len() % 8, 0);
        for draw_count in [1, 3] {
            assert_eq!(klondike_bin(draw_count).len() % 8, 0);
            let seeds = klondike_seeds(draw_count);
            assert!(seeds.len() >= 100, "draw {draw_count}: {}", seeds.len());
            let unique: std::collections::HashSet<_> = seeds.iter().collect();
            assert_eq!(unique.len(), seeds.len(), "draw {draw_count}: no repeats");
        }
        assert!(klondike_seeds(3).len() >= 500);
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
    fn picker_returns_a_listed_seed_when_list_nonempty() {
        let seeds = spider_seeds();
        if seeds.is_empty() {
            return; // CI sanity: skip when the list hasn't been populated yet.
        }
        let picked = pick_spider_winnable(12345);
        assert!(seeds.contains(&picked));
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
