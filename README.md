# Solitaire

[![Solitaire — play in your browser](readme_hero.png)](https://larsbrubaker.github.io/solitaire/)

## Support the Project

Solitaire is open-source and free to use, maintained in spare time as a labor of love. Friends James Smith and Dan Ruskin help out from time to time too.

If you find it useful, here are a few ways to help keep development going:

- **Star the repo:** Costs nothing and helps others find the project.
- **Report issues:** [Open an issue](https://github.com/larsbrubaker/solitaire/issues) for bugs or feature ideas.
- **Contribute:** PRs welcome — open an issue first to discuss larger changes.

> **▶︎ [Play it in your browser](https://larsbrubaker.github.io/solitaire/)**

Solitaire runs on desktop and in the browser with a shared Rust interface built on [agg-gui](https://github.com/larsbrubaker/agg-gui). Choose any of the 55 games and open **Rules** or **Menu → Help → How to play** for instructions at the table.

Search by name, click a star to save a favorite, or choose **Recent** to return to a table. **Library** preserves your hand. **Resume** opens the most recent game. Hands, undo history, preferences and favorites are stored locally when storage is available. Clearing app or browser data removes them.

## Playing a game

- Tap a card and its destination. Some games play a card immediately. **Rules** shows the rules, this deal and your record for the current game.
- Pick variants under **Menu → Options**. For Oh Hell, choose Canfield and set Foundations to Start at aces.
- To play the same deal as a friend, select the same game and options, then choose **Menu → Game → Play Deal Number…** and enter the case-sensitive code.
- Statistics and variant preferences are saved locally, for each game.

Desktop and web share the [Rust rules engine](solitaire-core/src/ui/collection/engine). Developer Marlin Eller contributed the Workbench implementation used to check the game definitions, deal algorithm and reference results. The catalog contains layout data, button labels, options and instructions. All deals, move checks, automatic moves, scoring and undo run in Rust.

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

- Tap a card to play or drag a run to a specific destination in placement games. Some games use pairs, gaps or a single tap anywhere on the table.
- Choose **Hint** or press **H** to ask for help. Klondike, Spider and FreeCell use their own advisers. Other games highlight a legal move or explain a relevant action. A suggestion never commits a turn.
- Choose **Undo**, **U**, **Ctrl+Z** or **Cmd+Z** to reverse a turn. The arrow keys move the keyboard cursor. **Enter** activates the indicated game or pile.
- Choose **Rules** for the current game. On small screens **Menu** holds controls that do not fit. Swipe horizontally in the library or use **Previous** and **Next**.
- **Menu → Options** contains game settings, **Reduce motion** and fullscreen. FreeCell also offers **Auto-finish**.
- **Menu → Game** includes restart and numbered deals. Use the same game and variant to reproduce a deal.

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

## License

MIT — see [LICENSE](LICENSE). Bundled typefaces include [Nunito](solitaire-core/assets/Nunito-LICENSE-OFL.txt), [Lobster](solitaire-core/assets/Lobster-LICENSE-OFL.txt), [Cascadia Code](solitaire-core/assets/CascadiaCode-LICENSE-OFL.txt) and [Font Awesome](solitaire-core/assets/FontAwesome-LICENSE-OFL.txt).

---

Part of the [rust-apps](https://github.com/larsbrubaker/rust-apps) suite — a collection of Rust graphics and geometry libraries by Lars Brubaker.
