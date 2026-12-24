# data-asset-check

A command that checks every asset and exits, so an agent that edits a data file learns at once whether it is sound. Today a bad file is one line on stderr, and a bad reference is a panic when something first draws it.

- **Feature:** `data` ([doc](../features/data.md))
- **Added:** 2026-12-22
- **Progress:** 6/8 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** `cargo run -- --check assets` lists every problem, exits 1 if there are any and 0 if not, and opens no window.

## Decisions

Proposed on 2026-12-22 when this was written. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| Arguments | Parsed by hand in `args.rs`, with no new dependency. It is shared by every headless todo |
| Exit codes | 0, 1 and 2, as in [the spec](../spec/headless-render.md#exit-codes) |

## Steps

- [x] Fix `levenshtein`, which can give two equal strings a distance above zero, and test it. The suggestions in the report depend on it.
- [x] Add `data::check::check_assets() -> Vec<AssetProblem>` with the parse errors from `init`.
- [x] Check references: a tile's sprite, an item's `sprite` and `palette`, a palette's colours, a modular sprite's bases and palettes, a screen's window and widget sprites (each of `normal`, `hover`, `pressed`), a palette's `background`, and the kinematics keys. Sprite keys come from `files_with_extension("png")` and the modular sprites, so no window is needed.
- [x] Report a data file (JSON or RON) in a type folder that no registry reads, two files with one key and kind, and two-part paths, which are ignored today.
- [x] Parse the command line before the window opens (below), and add `--check assets`. Print one line per problem: the key, the file, the problem, and the closest keys.
- [x] Fix `test:iron_axe` (its weapon needs a `sprite`) and `soulrend:basic` (it needs a `padding`), and take them off `KNOWN_BROKEN`. The owner decides about anything else it finds.
- [ ] Make the check a test, so `cargo test` fails on a new problem. Add the command to rule 7 of [AGENTS.md](../../AGENTS.md) and mark it built in [the status table](../spec/headless-render.md#status).
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `game/crates/data/src/check.rs` (new)
- `game/crates/data/src/assets.rs`, `game/crates/data/src/levenshtein.rs`
- `game/crates/game/src/args.rs` (new), `game/crates/game/src/main.rs`
- `game/assets/test/items/iron_axe.ron`, `game/assets/soulrend/window/basic/data.ron`

## Notes

- 2026-12-23: Inferred: the axe's weapon `sprite` is `test:iron_axe`, the item's own (mirrors `game/assets/test/items/iron_axe.png`, the only axe texture).
- 2026-12-23: Inferred: `soulrend:basic` has a `padding` of 20, equal to its `border_size` (mirrors `game/assets/soulrend/window/button/normal/data.json`; only `soulrend:dark`, the tooltips' window, has 40).
- 2026-12-23: Inferred: the problems go to stdout and their number to stderr (mirrors `docs/spec/headless-render.md#interfaces`).
- 2026-12-23: Inferred: the feature doc of `headless-render` is created here, since `--check assets` is its first part (mirrors the note under the index in `docs/README.md`).
- 2026-12-23: Inferred: a file whose name starts with a dot isn't reported, because macOS leaves `.DS_Store` files (mirrors `.gitignore`).
- 2026-12-23: Inferred: a slot's skin is checked for `normal` and `hover` only, because a slot has no pressed look (mirrors `docs/spec/menus.md#widgets`).
- 2026-12-23: Inferred: a weapon's `sprite` is checked like an item's, but its `moveset` isn't. `soulrend:movesets/axe` doesn't exist, and nothing reads movesets yet (mirrors `docs/spec/items.md#the-tooltip`, and is in `docs/spec/data.md#deferred`).
- 2026-12-23: `main` is a plain function, and the window opens in `app::run`. So `main` can parse the arguments first, and call `app::run` only for a windowed run.
- 2026-12-22: `soulrend:test` is off `KNOWN_BROKEN`. `AssetError` has the file's path, for the report.
