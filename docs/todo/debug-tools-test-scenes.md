# debug-tools-test-scenes

Small maps built to ask one question each. The only scene today is a hill from noise, where the ground's height at any column is an accident.

- **Feature:** `debug-tools` ([doc](../features/debug-tools.md))
- **Added:** 2026-12-22
- **Progress:** 6/7 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** `--test-scene NAME` starts any of the scenes, headless or in a window, and the movement tests use the same ones.

## Steps

- [x] Add `sim::test_scenes`: a name, a map and a starting position. Write the maps as rows of characters, so they can be read in the code.
- [x] The first scenes: `flat`, `wall`, `step` (one block up), `gap` (a jump across), `ceiling` (a low roof over a jump), `corner` (falling along a wall) and `edge` (the map's end).
- [x] Move the arena in `game/crates/sim/src/movement/tests.rs` to these, and add a test for each question the scenes ask.
- [x] Add `--test-scene NAME` to the command line for both kinds of run. An unknown name lists the ones there are and exits 2.
- [x] In a window, `--test-scene` skips the menus.
- [x] Mark it built in [the debug-tools spec](../spec/debug-tools.md#test-scenes).
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `game/crates/sim/src/test_scenes.rs` (new)
- `game/crates/sim/src/movement/tests.rs`
- `game/crates/game/src/args.rs`, `game/crates/game/src/headless.rs`, `game/crates/game/src/main.rs`, `game/crates/game/src/app.rs`

## Notes

- 2026-12-22: after `headless-render-sim-run` (done, [headless-render](../features/headless-render.md)). The first three steps need nothing and can be done before.
- Inferred: the maps are in Rust, not in `game/assets/`, though rule 9 puts content in data files (mirrors this todo's first step, and `arena()` in `game/crates/sim/src/movement/tests.rs`).
- Inferred: `#` is `test:grass`, ground starts at row 8, and maps are 20 x 10 (mirrors the same `arena()`). `gap` is 24 wide, so that a second jump has room to land.
- Inferred: `start` is the hitbox's top-left corner (mirrors `Movement::position`).
- Inferred: `gap` is 5 blocks wide and `ceiling` has one block of headroom (from the jump's length and height, about 6.9 and 2.66 blocks; no precedent, and each is a few characters to change).
- Inferred: `corner`'s wall is on the left (no other test has a collision while moving left).
- Inferred: a scene's `question` is also its description (mirrors `Scene::description`), and the rest of its instance is a new one's, the axe included (mirrors `Instance::with_scene`).
- Inferred: the creature and player tests use the scenes too (they held copies of the same maps).
- Inferred: names are looked up in the parser, so an unknown one exits 2 (mirrors `--check` in `game/crates/game/src/args.rs`).
- Inferred: Escape from a test scene goes to the instance manager, as from any instance (mirrors `game/crates/game/src/frame.rs`).
