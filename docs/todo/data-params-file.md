# data-params-file

Move the tuning numbers to one RON file, so they are found, changed and tried in one place (rule 9 of [AGENTS.md](../../AGENTS.md)).

- **Feature:** `data` ([doc](../features/data.md))
- **Added:** 2026-12-22
- **Progress:** 2/7 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** no gameplay or size number is a literal in `sim`, `render` or `game`, and `--data DIR` tries edited values without a rebuild.

## Steps

- [x] Add `Params` in `data`, read from `game/assets/config/params.ron`: gravity, walk speed, jump speed, friction, the skin, the terrain's numbers, the start position, `Attributes` and `Stats`. A field that is missing or misspelt is an error that names it.
- [x] Pass `Params` to `sim::step` and the generator, rather than reading a global, so a test can use its own.
- [ ] Move the sizes in `consts.rs` that are choices. `TILE_SIZE` and the canvas size may stay constants; say why if they do.
- [ ] Add `--data DIR`, which reads `params.ron` from there over the embedded one.
- [ ] Tests: the embedded file parses, and today's values are unchanged.
- [ ] Rewrite rule 9 and the **Config / tunables** tables to point at the file.
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Decisions

All inferred, so the owner can reverse any of them.

| Question | Answer |
| --- | --- |
| Where the file is read | By its path, apart from `init`, and the check doesn't call it unread (mirrors `FONT_PATH` in `game/crates/data/src/assets.rs`) |
| A global | None: `main` reads it after `init`, `Runtime` holds it and everything else borrows it (step 2). It isn't in `Instance`, whose digest and `==` are about what a run did |
| Unknown fields | An error (mirrors `Replay` in `game/crates/game/src/replay.rs`) |
| A bad file at start | An error and exit code 1 (mirrors the font, in [rendering](../spec/rendering.md#edge-cases)) |
| `--data DIR` | Replaces the whole file, since a missing field is an error, and never falls back to the game's own values |
| `--data` with `--record` | An error: a replay doesn't say which values it was played with. With `--script` it is allowed, to play one input with other values |
| `TILE_SIZE` and the canvas | Stay constants. Textures, bodies and test scenes are made for 128 pixels a block, and every screen's coordinates for 1920x1080 ([decisions](../decisions.md#decisions), Canvas) |
| `TICK_TIME`, the numbers of slots, `MAX_TICKS`, colours, and what belongs to a tool | Stay in the code: settled in decisions, or not gameplay or a size of the game |
| `jump_force` | Is `movement.jump_speed`, as step 1 and the spec call it. Still -11 |
| `ITEM_SIZE` | Goes: a slot's skin takes the widget's `size`, as its item and its click do (mirrors `SpriteButton` in `game/crates/game/src/menu/widget.rs`). Every slot is 120x120 today |
| `Movement::acceleration`, `HillType` | Go: nothing uses them. `Hills`' numbers stay in a comment in the file |
| Rules and lines in rich text, the tooltip's width, the prompts' places | Move too, by "Done when": no size number is a literal in `render` or `game` |
| Values for tests | One fixed file for every crate's tests and for the end-to-end ones |
| "Today's values are unchanged" | A test compares the two files until the move is done. After that it would fail at the first tuning, so it goes |

## Files

- `game/crates/data/src/params.rs` (new), `game/crates/data/src/consts.rs`
- `game/assets/config/params.ron` (new)
- `game/crates/sim/src/movement.rs`, `game/crates/sim/src/scene.rs`, `game/crates/sim/src/terrain/hills.rs`, `game/crates/sim/src/player/`
- `AGENTS.md`

## Notes

- 2026-12-22: files in `game/assets/config/` are read by path, not by a registry, so `params.ron` needs its own line in `init`.
- 2026-12-22: after [main-loop-fixed-tick](main-loop-fixed-tick.md), which decides what `sim::step` takes.
