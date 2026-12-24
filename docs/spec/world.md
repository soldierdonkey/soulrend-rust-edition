# world

## Summary

The world is the hierarchy from an instance down to its tiles, and the generator that fills a scene. Only one scene is loaded at once.

## Decisions

- The World row in [decisions](../decisions.md#decisions).
- The Generation row in [decisions](../decisions.md#decisions).
- The Fluids row in [decisions](../decisions.md#decisions).

## Model

- **`Instance`** (`sim`): one playthrough: `player: Player`, `environment: Environment`, and `tick`, how many [ticks](main-loop.md#the-tick) it has been stepped. It holds everything the simulation changes, and nothing that is only for drawing.
- **`Environment`** (`sim`): an instance's `worlds`.
- **`World`** (`sim`): a dimension: `name`, `description`, `scenes`.
- **`Scene`** (`sim`): `scene_id`, `name`, `description`, `starts` (unused), `tiles: SceneMap`.
- **`SceneMap`** (`sim`): `width`, `height` and `tiles[y][x]`.
- **`Tile`** (`sim`): `tile_type`, a key into the tiles registry, and `TileData`: `bounds` in canvas pixels, and `is_solid`.
- **`TileType`** (`data`): `Empty`, `Solid(<sprite key>)` or `Fluid`. Only `Solid` is solid, and `Fluid` has no behaviour yet.

## Behaviour

### Generation

`Scene::new` fills its map with `generate_hills(width, height, seed)`: a line of ground heights from four octaves of OpenSimplex noise, with `test:grass` below it and `utility:air` above. The seed is fixed at 3, so every scene of one size is the same. `HillType` has a second set of numbers, `Hills`, that nothing selects.

### A new instance

`Instance::new` makes one world with one 100 x 50 scene. The player starts at `player.start`, which is on its ground, with a `test:iron_axe` in the head slot. `Instance::with_scene` makes the same from any scene, and `Instance::in_test_scene` from a [test scene](debug-tools.md#test-scenes), with the player at its start. Each is given [the params](data.md#the-params-file). They aren't part of the instance: every tick is given them again, and they stay the same for a whole run. The instance creator uses `Instance::new`, and so does anything else that runs the game, so they all start the same.

## Interfaces

- **Reads:** the tiles registry, so `data::assets::init` must have run.
- **Read by:** [movement](movement.md) for solidity, [rendering](rendering.md) for tile types.

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| `player.start` | [the params file](data.md#the-params-file) | Where the top-left corner of a new player's hitbox is | blocks |
| `frequency`, `amplitude`, `base_height` | literals in `generate_hills` | The width, height and mean level of the hills | per block, blocks, blocks |

## Edge cases

- **A tile key that isn't registered** panics with suggestions.
- **A map smaller than the view** is drawn from its top-left corner.

## Deferred

None.

## Rationale

None.
