# debug-tools-test-scenes

Small maps built to ask one question each. The only scene today is a hill from noise, where the ground's height at any column is an accident.

- **Feature:** `debug-tools` (no doc yet: this todo's last step creates it from [the template](../_template.md), or adds to it)
- **Added:** 2026-12-22
- **Progress:** 0/7 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** `--test-scene NAME` starts any of the scenes, headless or in a window, and the movement tests use the same ones.

## Steps

- [ ] Add `sim::test_scenes`: a name, a map and a starting position. Write the maps as rows of characters, so they can be read in the code.
- [ ] The first scenes: `flat`, `wall`, `step` (one block up), `gap` (a jump across), `ceiling` (a low roof over a jump), `corner` (falling along a wall) and `edge` (the map's end).
- [ ] Move the arena in `game/crates/sim/src/movement/tests.rs` to these, and add a test for each question the scenes ask.
- [ ] Add `--test-scene NAME` to the command line for both kinds of run. An unknown name lists the ones there are and exits 2.
- [ ] In a window, `--test-scene` skips the menus.
- [ ] Mark it built in [the debug-tools spec](../spec/debug-tools.md#test-scenes).
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `game/crates/sim/src/test_scenes.rs` (new)
- `game/crates/sim/src/movement/tests.rs`
- `game/crates/game/src/args.rs`, `game/crates/game/src/headless.rs`, `game/crates/game/src/main.rs`, `game/crates/game/src/app.rs`

## Notes

- 2026-12-22: after `headless-render-sim-run` (done, [headless-render](../features/headless-render.md)). The first three steps need nothing and can be done before.
