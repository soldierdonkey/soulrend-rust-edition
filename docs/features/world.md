# world

Instances, worlds, scenes and tiles, and the hills generator. Behaviour is in the spec: [world](../spec/world.md).

## Files

- `game/crates/sim/src/instance.rs`: `Instance`, the simulation's whole state, and what a new one holds
- `game/crates/sim/src/instance/tests.rs`: its tests
- `game/crates/sim/src/environment.rs`, `game/crates/sim/src/world.rs`: `Environment` and `World`
- `game/crates/sim/src/scene.rs`: `Scene` and `SceneMap`, with collision for any box ([movement](movement.md))
- `game/crates/sim/src/scene/tests.rs`: its tests, which are about [movement](movement.md#tests)
- `game/crates/sim/src/tile.rs`: `Tile` and `TileData`
- `game/crates/sim/src/terrain.rs`, `game/crates/sim/src/terrain/hills.rs`: `generate_hills`
- `game/crates/sim/src/terrain/hills/tests.rs`: its tests
- `game/crates/data/src/tiles.rs`: `TileType` and `TileRegistryData`
- `game/assets/test/tiles/`, `game/assets/utility/tiles/`: the tiles

## How it works

`Instance::new` makes the world, its scene and the player; the instance creator ([menus](menus.md)) calls it. `Environment::scene_of` finds the scene a creature is in. `Instance::creatures` gives every creature, the player first, and always in the same order. Every type in an `Instance` derives `PartialEq`, so a test can compare two: write `assert!(a == b)`, since `assert_eq!` would print every tile. A tile looks its solidity up in the registry when it is made or changed, so collision reads a `bool`.

## Config / tunables

The values are in the file, and only there ([data](data.md#how-it-works)).

| Key | File | Effect |
| --- | --- | --- |
| `player.start` | `game/assets/config/params.ron` | Where a new player starts. It has to be clear of the terrain |
| `terrain.size` | `game/assets/config/params.ron` | A scene's width and height |
| `terrain.seed` | `game/assets/config/params.ron` | Which hills |
| `terrain.octaves` | `game/assets/config/params.ron` | Layers of detail |
| `terrain.frequency` | `game/assets/config/params.ron` | Lower is wider hills |
| `terrain.amplitude` | `game/assets/config/params.ron` | Higher is taller hills |
| `terrain.base_height` | `game/assets/config/params.ron` | Mean ground level, from the top |

## Tests

- `terrain/hills/tests.rs`: each terrain value changes the map, and where the ground is.
- `instance/tests.rs`: what a new instance holds, that its player is posed standing before its first step, and the order of its creatures.
- [movement](movement.md)'s tests build a `SceneMap`.

## Changes

- 2026-12-26: a new instance's map is 400 x 100 tiles, about seven views across and three high, where it was 100 x 50 larger tiles. Its hills go from row 34 to row 63, and the ground goes up and down by one block at a time everywhere. The player starts at (2, 47). The params for tests keep a smaller map. Looked at in headless pictures of four places along it. `player.start` has to be on flat ground: a test walks both ways from it.
- 2026-12-25: `Instance::creatures_mut` gives each creature with the map it is on, for the [bodies](combat.md#changes) that fall there, and `sim::step` updates every creature by it.
- 2026-12-25: added `SceneMap::is_clear`, whether a box is out of every solid tile ([combat](combat.md#changes)).
- 2026-12-25: added `Instance::creatures_mut`, for what changes every creature after all have acted, such as hits ([combat](combat.md#changes)).
- 2026-12-25: `Instance::in_test_scene` puts the scene's dummy in the instance ([debug-tools](debug-tools.md#changes)).
- 2026-12-25: `Instance` has `dummies`, and `creatures`, which gives every creature ([combat](combat.md#changes)).
- 2026-12-25: a new instance's player has the axe in the first hotbar slot, not the head slot ([items](items.md#changes)).
- 2026-12-24: the terrain's numbers are in [the params file](../spec/data.md#the-params-file), and `Scene::new` and `generate_hills` take them as `TerrainParams`. `HillType` is gone: nothing selected its second set, whose numbers are in a comment in the file. The hills are the same.
- 2026-12-24: whatever makes an `Instance` is given `Params`, and the player starts at `player.start` ([data](data.md)). It is the same place as before.
- 2026-12-23: added `SceneMap::solid_tiles_near`, and `Movement` uses `SceneMap::handle_collisions` ([movement](movement.md)).
- 2026-12-23: added `Instance::starting_in`, a test scene or a new instance ([debug-tools](debug-tools.md)).
- 2026-12-23: added `Instance::in_test_scene` ([debug-tools](debug-tools.md)).
- 2026-12-23: `generate_hills` prints its parameters to stderr, not stdout, which a headless run keeps for its result ([headless-render](headless-render.md)).
- 2026-12-23: added `Instance`, which holds the player and the environment, and makes a new one. The instance creator did that before. Nothing a player sees changed.
- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged.

## Gotchas

None yet.
