# Winnable-only seed pipeline

This doc covers how the **Options → Winnable deals only** toggles are
wired and how to regenerate the bundled seed lists.

## Variant by variant

| Variant | Seed source | Validation | Bundle file |
| --- | --- | --- | --- |
| **FreeCell** | Microsoft Jim Horne LCG, game numbers 1..1 000 000 | Published results — all solved except eight, #11982 among them | (none — algorithm reproduces Microsoft's deal directly) |
| **Spider, 1 suit** | Our `StdRng::seed_from_u64`, random seeds | `games/spider_solver.rs`, every solution replayed as a game | `solitaire-core/assets/spider_1suit_winnable_seeds.bin` (1,000) |
| **Spider, 2 suits** | same | same | `solitaire-core/assets/spider_2suit_winnable_seeds.bin` (1,000) |
| **Spider, 4 suits** | same | same | `solitaire-core/assets/spider_4suit_winnable_seeds.bin` (1,000) |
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

## Making a list

The tests in
[`games/spider_seed_tests.rs`](../solitaire-core/src/games/spider_seed_tests.rs)
and
[`games/klondike_seed_tests.rs`](../solitaire-core/src/games/klondike_seed_tests.rs)
make the lists. They try random seeds from a fixed starting point. A seed
is kept only if the solver finds a win and those moves, played through
`GameSession` with its rules checking each one, win the game.

They use one thread and stop after ten minutes per list; run them again to
go on from there. The budget per deal is a number of boards or moves, not
a time, so every machine makes the same list. How far they got is in
`target/<list>_progress.txt`. To start over, delete that and the `.bin`
file, then `touch` the `.bin` file so that the crate builds.

## The Spider lists

There is one list per suit count, as each deals other cards for the same
seed. A 1-suit deal is the same whichever suit the player chose, so one
list serves all four. `pick_spider_winnable` takes the suit count.
Changing it with "Winnable deals only" on deals a new game; with it off,
the same seed is dealt again.

```
cargo test --release -p solitaire-core make_spider -- --ignored --nocapture
```

| Suits | Deals tried | Won | Time |
| --- | --- | --- | --- |
| 1 | 1,000 | 1,000 (100 %) | 50 s |
| 2 | 1,008 | 1,000 (99 %) | 69 s |
| 4 | 1,268 | 1,000 (79 %) | 8 min 21 s |

The solver looks for wins only, so the other deals are not proven
unwinnable. [The spec](../solitaire-core/src/games/SPEC_SPIDER_SOLVER.md)
tells how it works. As in this game's rules, its lines may deal from the
stock while a column is empty, which some Spider games forbid.

To prove every shipped seed again:

```
cargo test --release -p solitaire-core every_shipped_spider -- --ignored --nocapture --test-threads=1
```

## The Klondike lists

Klondike has one list per draw count, because a deal that can be won
drawing one card may not be winnable drawing three.
`pick_klondike_winnable` takes the draw count and picks from its list.
For the same reason, changing the draw count with "Winnable deals only"
on deals a new game; with it off, the same cards are dealt again.

### Draw 3

```
cargo test --release -p solitaire-core make_klondike -- --ignored --nocapture
```

The shipped list took about 15 minutes: 1,713 deals tried, 955 (56 %)
won. The rest are not proven unwinnable: the solver gave up on them, or
found no win without taking cards back off the foundations.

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
`n`. The toggle picks an `n` in 1..1 000 000 that isn't one of the
eight known unwinnable games and stores it
in the session's `seed` field as a `u64`, so the player can recall
the same Microsoft game later by typing the same number.
