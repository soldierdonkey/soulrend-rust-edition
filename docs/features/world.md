# world

Instances, worlds, scenes and tiles, and the hills generator. Behaviour is in the spec: [world](../spec/world.md).

## Files

- `crates/sim/src/environment.rs`, `crates/sim/src/world.rs`: `Environment` and `World`
- `crates/sim/src/scene.rs`: `Scene` and `SceneMap`, with collision for any box ([movement](movement.md))
- `crates/sim/src/tile.rs`: `Tile` and `TileData`
- `crates/sim/src/terrain.rs`, `crates/sim/src/terrain/hills.rs`: `generate_hills`
- `crates/data/src/tiles.rs`: `TileType` and `TileRegistryData`
- `assets/test/tiles/`, `assets/utility/tiles/`: the tiles

## How it works

The instance creator ([menus](menus.md)) makes the world and its scene. A tile looks its solidity up in the registry when it is made or changed, so collision reads a `bool`.

## Config / tunables

| Key | File | Default | Effect |
| --- | --- | --- | --- |
| `frequency` | `crates/sim/src/terrain/hills.rs` | 0.09 | Lower is wider hills |
| `amplitude` | `crates/sim/src/terrain/hills.rs` | 10 blocks | Hill height |
| `base_height` | `crates/sim/src/terrain/hills.rs` | 10 blocks | Mean ground level, from the top |

## Tests

None of its own; [movement](movement.md)'s tests build a `SceneMap`.

## Changes

- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged.

## Gotchas

None yet.
