# world

Instances, worlds, scenes and tiles, and the hills generator. Behaviour is in the spec: [world](../spec/world.md).

## Files

- `game/crates/sim/src/environment.rs`, `game/crates/sim/src/world.rs`: `Environment` and `World`
- `game/crates/sim/src/scene.rs`: `Scene` and `SceneMap`, with collision for any box ([movement](movement.md))
- `game/crates/sim/src/tile.rs`: `Tile` and `TileData`
- `game/crates/sim/src/terrain.rs`, `game/crates/sim/src/terrain/hills.rs`: `generate_hills`
- `game/crates/data/src/tiles.rs`: `TileType` and `TileRegistryData`
- `game/assets/test/tiles/`, `game/assets/utility/tiles/`: the tiles

## How it works

The instance creator ([menus](menus.md)) makes the world and its scene. A tile looks its solidity up in the registry when it is made or changed, so collision reads a `bool`.

## Config / tunables

| Key | File | Default | Effect |
| --- | --- | --- | --- |
| `frequency` | `game/crates/sim/src/terrain/hills.rs` | 0.09 | Lower is wider hills |
| `amplitude` | `game/crates/sim/src/terrain/hills.rs` | 10 blocks | Hill height |
| `base_height` | `game/crates/sim/src/terrain/hills.rs` | 10 blocks | Mean ground level, from the top |

## Tests

None of its own; [movement](movement.md)'s tests build a `SceneMap`.

## Changes

- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged.

## Gotchas

None yet.
