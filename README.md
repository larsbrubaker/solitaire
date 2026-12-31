# Solitaire

[![Solitaire — play in your browser](readme_hero.png)](https://larsbrubaker.github.io/solitaire/)

## Support the Project

Solitaire is open-source and free to use, maintained in spare time as a labor of love. Friends James Smith and Dan Ruskin help out from time to time too.

If you find it useful, here are a few ways to help keep development going:

- **Star the repo:** Costs nothing and helps others find the project.
- **Report issues:** [Open an issue](https://github.com/larsbrubaker/solitaire/issues) for bugs or feature ideas.
- **Contribute:** PRs welcome — open an issue first to discuss larger changes.

> **▶︎ [Play it in your browser](https://larsbrubaker.github.io/solitaire/)**

Solitaire runs on desktop and in the browser with a shared Rust interface built on [agg-gui](https://github.com/larsbrubaker/agg-gui). Start with Klondike, FreeCell, Spider or Mom's Solitaire, or select **More Games** for Marlin Eller's Solitaire Workbench collection.

## Marlin Eller's games

The collection includes 55 games and 67 rule configurations. It adds 51 distinct titles and keeps Marlin's versions of the four home-screen games separately selectable.

- Tap a card and its destination. Some games play a card immediately. **Menu → Help → About** shows the rules, this deal and your record for the current game.
- Pick variants under **Menu → Options**. For Oh Hell, choose Canfield and set Foundations to Start at aces.
- To play the same deal as a friend, select the same game and options, then choose **Menu → Game → Play Deal Number…** and enter the case-sensitive code.
- **More Games** goes back to the list and leaves your table and undo history available until you close or reload the app. Statistics and variant preferences are saved locally, separately from the original games.

Desktop and web share the [Rust rules engine](solitaire-core/src/ui/collection/engine). Marlin’s original Workbench provided the game definitions, deal algorithm and reference results. The catalog contains layout data, button labels, options and instructions. All deals, move checks, automatic moves, scoring and undo run in Rust.

Run `cargo test -p solitaire-core --lib collection` to exercise the collection. The reference test replays three deals per configuration with seeds 1001 through 1003. Each trace compares card locations, face-up state, generator state, turn counts, completion, legal moves and enabled buttons before the next action. The reference data is compiled only for tests.

## Quick start

```bash
# Native
cp .env.example .env          # fill in SUPABASE_ANON_KEY
cargo run -p solitaire-native
cargo dev                     # cargo-watch hot-reload (cargo install cargo-watch first)

# WebAssembly
wasm-pack build solitaire-wasm --target web --out-dir ../demo/public/pkg --no-typescript
cd demo && bun install && bun run dev
```

## Controls

- **Drag** any face-up card (or a valid descending tail) to a legal pile.
- **Double-click** a face-up card to send it straight to a foundation when there's a legal target — the standard solitaire shortcut.
- **Click** the stock pile to deal (1 card in Klondike, 3 in Classic, 10-card broadcast in Spider). When the stock is empty in Klondike/Classic, clicking it recycles the waste back face-down.
- **Undo** / **New Deal** / **Main Menu** in the strip across the top.
- **Hint** (or `H`) in Klondike, FreeCell and Spider shows a move that gets you somewhere. FreeCell hints follow a winning line.
- **Auto-finish** plays out a FreeCell hand once every remaining card can go up. Turn it off under **Menu → Options**.

## Workspace layout

```
solitaire-core/    # game logic, widgets, Supabase REST client (target-agnostic)
solitaire-native/  # winit + wgpu shell
solitaire-wasm/    # cdylib wasm-bindgen shell
demo/              # TypeScript bundling shell for the WASM build
reference/         # AvaloniaUI + DualBrain reference repos (read-only; gitignored)
```

`solitaire-core` is `wasm32`-clean — no `tokio`, no `dotenvy`. Both shells inject `Storage` impls.

Card faces are **drawn procedurally** through agg-gui's `DrawCtx` and pre-rasterised once into 53 sprites at the current physical-pixel scale; the wgpu backend keys textures by `Arc::as_ptr` so duplicate sprites share one GPU texture.

## Database

Schema is shared with [Antidote](https://github.com/larsbrubaker/antidote): `games`, `user_scores (user_id, game_id) PK`, `user_progress`, `user_settings`. Same Supabase project; new rows in `games` for slugs `klondike`, `freecell`, `spider`, `classic`.

Auth: Supabase email/password via REST. Tokens cached in a JSON file on native, `localStorage` in the browser. RLS enforces `auth.uid() = user_id` on user-scoped tables.

## Status

| Phase | Description | State |
|-------|-------------|-------|
| 0 | Repo scaffold + CI + Pages deploy | done |
| 1 | Card framework (cards, piles, session, render) | done |
| 2 | Klondike | done |
| 3 | FreeCell | done |
| 4 | Spider | done |
| 5 | Classic | done |
| 6 | Persistence + leaderboard | pending |

## License

MIT — see [LICENSE](LICENSE).

---

Part of the [rust-apps](https://github.com/larsbrubaker/rust-apps) suite — a collection of Rust graphics and geometry libraries by Lars Brubaker.
