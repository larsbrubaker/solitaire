# Winnable-only seed pipeline

This doc covers how the **Options → Winnable deals only** toggles are
wired and how to regenerate the bundled seed lists.

## Variant by variant

| Variant | Seed source | Validation | Bundle file |
| --- | --- | --- | --- |
| **FreeCell** | Microsoft Jim Horne LCG, game numbers 1..32 000 | Don Woods' 1994 sweep — all 32 000 solved except #11982 | (none — algorithm reproduces Microsoft's deal directly) |
| **Spider** | Our `StdRng::seed_from_u64`, validated offline against the 4-suit deck | [Solvitaire](https://github.com/thecharlieblake/Solvitaire) DFS solver, GPL-2.0 | `solitaire-core/assets/spider_winnable_seeds.bin` |
| **Klondike, draw 1** | Our `StdRng::seed_from_u64`, seeds 0..255 | `games/klondike_solver.rs`, through the Debug window | `solitaire-core/assets/klondike_winnable_seeds.bin` (150) |
| **Klondike, draw 3** | Our `StdRng::seed_from_u64`, random seeds | `games/klondike_solver.rs`, every solution replayed as a game | `solitaire-core/assets/klondike_draw3_winnable_seeds.bin` (955) |
| **Mom's Solitaire** | n/a — every deal is winnable by the shuffle mechanic | n/a | n/a |

Each `.bin` file is a flat array of **little-endian `u64` seeds** —
eight bytes per entry, no header, no padding. `solitaire-core` reads
them via `include_bytes!` so growing the bundle is just a matter of
overwriting the file and rebuilding.

A failing test in
[`games/deal_stability_tests.rs`](../solitaire-core/src/games/deal_stability_tests.rs)
catches any drift in the (seed → deal) mapping: if the shuffle ever
changes, the existing bundled seeds stop matching what the engine
actually deals, and the lists need regenerating. Run `cargo test
deal_stability` after any change to a deal function.

## Regenerating the Spider list

1. Install Solvitaire (the published reference is the Docker image
   from the JAIR paper — see `github.com/thecharlieblake/Solvitaire`).
2. Walk seeds `N = 0, 1, 2, …` in Rust:
   ```
   let session = GameSession::new(Spider::four_suit(), N);
   let board_repr = spider_pile_set_to_solvitaire_board(&session.piles);
   ```
   Solvitaire reads a board layout on stdin in its own text format
   (`solitaire --type spider --solvability` with the board piped in).
3. For each seed whose board solves under a wall-clock budget, append
   `N.to_le_bytes()` (8 bytes) to `spider_winnable_seeds.bin`.
4. Re-run `cargo test` — the deal-stability test and the winnable
   loader checks should both pass.

The runtime picker [`games::winnable_seeds::pick_spider_winnable`]
draws uniformly from whatever is in the bundle. The bundle ships
empty; the picker falls through to the wallclock seed in that case,
so the toggle is effectively a no-op until the list is populated.

## The Klondike lists

Klondike has one list per draw count, because a deal that can be won
drawing one card may not be winnable drawing three.
`pick_klondike_winnable` takes the draw count and picks from its list.
For the same reason, changing the draw count with "Winnable deals only"
on deals a new game; with it off, the same cards are dealt again.

### Draw 3

[`games/klondike_seed_tests.rs`](../solitaire-core/src/games/klondike_seed_tests.rs)
makes the list. It tries random seeds from a fixed starting point. A seed
is kept only if the solver finds a win and those moves, played through
`GameSession` with its rules checking each one, win the game.

```
rm solitaire-core/assets/klondike_draw3_winnable_seeds.bin target/klondike_draw3_progress.txt
touch solitaire-core/assets/klondike_draw3_winnable_seeds.bin
cargo test --release -p solitaire-core make_klondike -- --ignored --nocapture
```

It uses one thread and stops after ten minutes; run the last command
again to go on. The budget per deal is a number of moves, not a time, so
every machine makes the same list. The shipped list
took about 15 minutes: 1,713 deals tried, 955 (56 %) won.
The rest are not proven unwinnable: the solver gave up on them, or found
no win without taking cards back off the foundations.

To prove every shipped seed again:

```
cargo test --release -p solitaire-core every_shipped_draw3 -- --ignored --nocapture --test-threads=1
```

### Draw 1

Debug → Generate Seed Games sweeps seeds from 0 with the same solver and
a budget of 30 seconds or 10 million moves per deal, and appends to the
file. To check the shipped list, run the `report_the_shipped_draw1_seeds`
test the same way as above. All 150 are proven.

### No Microsoft numbering

We deliberately don't ship a Microsoft Klondike numbering — modern
Microsoft Solitaire Collection daily challenges aren't a public
enumerable list, and the original Win 3.1..Win 7 Klondike never
exposed game numbers. Players reproduce a specific deal by sharing
the raw `u64` seed (visible via `GameSession::seed()`).

## FreeCell: no solver needed

`solitaire-core::games::ms_freecell::deal_columns(n)` reproduces the
exact deal Jim Horne's Windows FreeCell produces for game number
`n`. The toggle picks an `n ∈ [1, 32_000] \ {11982}` and stores it
in the session's `seed` field as a `u64`, so the player can recall
the same Microsoft game later by typing the same number.

Microsoft Solitaire Collection later extended the range to
1..1 000 000 with the same algorithm; we cap at 32 000 because
that's where comprehensive third-party winnability data ends.
