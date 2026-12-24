# debug-tools

Tools that show what the simulation is doing. Behaviour and what is built are in the spec: [debug-tools](../spec/debug-tools.md).

## Files

- `game/crates/sim/src/test_scenes.rs`: `TestScene`, and `TEST_SCENES`, the small maps that each ask one question
- `game/crates/sim/src/test_scenes/tests.rs`: its tests

The Period key's printout has no file of its own. Its flag is in [data](data.md)'s `debug.rs`.

## How it works

`test_scenes::get` finds a `TestScene` by name. `TestScene::scene` makes a `Scene` from its rows of characters, and `Instance::in_test_scene` ([world](world.md)) puts a new player at its start. A test that needs only the map calls `TestScene::map`.

To add a scene: an entry in `TEST_SCENES`, a test in `game/crates/sim/src/movement/tests.rs` that answers its question, its name in `a_scene_is_found_by_its_name`, and a row in [the spec's table](../spec/debug-tools.md#test-scenes).

## Config / tunables

None. The maps are sized from the player's body and [movement](movement.md#config--tunables)'s numbers.

## Tests

- `test_scenes/tests.rs`: every map is a full rectangle that fills the view, names are unique, and the player starts clear of solid tiles, on the ground except in `corner`.
- [movement](movement.md#tests)'s tests answer each scene's question.

## Changes

- 2026-12-23: created, with the test scenes. The tests of [movement](movement.md#tests) run in them.

## Gotchas

- Look at the scenes again when `gravity`, `walk_speed`, `jump_force` or the player's size changes: a shorter jump could miss the far side of `gap` or not reach the roof in `ceiling`.
