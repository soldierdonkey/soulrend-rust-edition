# movement

## Summary

Movement turns the player's actions into velocity and position each step, and stops the body at solid tiles. It is kinematic: no forces between bodies.

## Decisions

- The Units row in [decisions](../decisions.md#decisions).
- The Physics row in [decisions](../decisions.md#decisions).

## Model

- **`Movement`** (`sim`): `position` (the box's top-left corner, in blocks), `velocity` (blocks per second), `size`, `is_grounded`, `friction`, `acceleration` (unused), `kinematics_id`.
- **`Actions`** (`sim`): what the player asks for in one [tick](main-loop.md#the-tick): `direction` and `vertical`, which are held, and `jump` and `dash`, which are presses and count for one tick. A [replay](debug-tools.md#replays) stores them by these names.
- **`Creature`** (`sim`): a `Movement`, its `KinematicsData`, which way it is `facing` ([kinematics](kinematics.md#facing)), and which `world` and `scene` it is in. **`Player`** holds one.
- **`Rect`** (`sim`): an axis-aligned box. Touching edges count as overlapping. A point on the left or top edge is inside; one on the right or bottom edge isn't.

## Behaviour

### A step

`Movement::update(actions, scene_map, dt)`, where `dt` is always `TICK_TIME` in play:

1. Left or right sets the horizontal velocity to the walk speed at once. With neither, `friction` brings it to zero.
2. Up or `jump` jumps, if grounded: the vertical velocity is set to the jump speed.
3. Gravity adds to the vertical velocity.
4. Move on x and resolve collisions, then move on y and resolve them.

A and D together stand still. A held Up jumps again on each landing. A `jump` in the air does nothing, and isn't kept for the landing. `dash` is read from the keyboard and does nothing yet.

### Collision

Each axis is resolved alone. The box is inset by `skin` on the other axis, so a floor's seams don't stop a walk and a wall doesn't ground a fall. When the box overlaps a solid tile it snaps to that tile's face and its velocity on that axis becomes zero. Landing on a top face sets `is_grounded`, which is cleared at each y move.

On x, and for a body deep in a tile, the face is the one the velocity leads into. On y there is one more rule, since the inset lets the x move carry a body into a tile's column while it overlaps the tile's top or bottom by less than `skin`. Such a body goes back to the face it came from, never through the tile:

| Before the y move | Moving | Snaps to | Velocity | `is_grounded` |
| --- | --- | --- | --- | --- |
| Above the tile, or in its top by less than `skin` | down | the top | zero | set |
| The same | up | the top | kept | not set |
| Below the tile, or in its bottom by less than `skin` | up | the bottom | zero | not set |
| The same | down | the bottom | kept | not set |

A velocity that is kept leads away from the face. So a rising body goes on up and lands a few ticks later, and a falling one goes on down: a roof doesn't hold it up.

## Interfaces

- **Reads:** `Actions`, `SceneMap`, the time step; `KinematicsRegistryData` for the size, in `Movement::new`.
- **Writes:** its own fields only.
- `SceneMap::handle_collisions` resolves one axis for any box and velocity. It is given the box after that axis's move and `before` it. `Movement` calls it with its `hitbox`, and an entity that isn't a `Movement` can too.
- `SceneMap::solid_tiles_near` is the solid tiles that `handle_collisions` compares a box with on one axis: those in the box and up to a block around it.

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| `gravity` | literal in `Movement::update` | Downward acceleration | blocks/s² |
| `walk_speed` | same | Walk speed | blocks/s |
| `jump_force` | same | Vertical speed at a jump | blocks/s |
| `friction` | `Movement::new` | How fast a walk stops | blocks/s² |
| `skin` | literal in `inset`, in `scene.rs` | The inset | blocks |

They move to the params file ([data-params-file](../todo/data-params-file.md)).

## Edge cases

- **The map's edge isn't solid:** a body walks off it and falls.
- **A body that starts inside solid tiles** is moved out of them in its first step: upwards, or sideways if it is walking. Inside by `skin` or more, it is on neither side of the tile, so its velocity decides: one that starts out rising is moved down instead, and if there is ground below it comes up over the next steps.
- **A body wider or taller than a tile, or a stack of tiles:** each tile is resolved alone, by the same rules. In a corridor just as high as the body, it touches the roof and the floor in one step and walks on.
- **A gap as wide as the body:** at 60 steps a second, a body one block wide walks over a gap one block wide. A step can end in line with the gap, but the body then drops by less than `skin`, so the next step carries it on and puts it back on top. The drop in one step is `gravity` × the step's length squared: 0.006 blocks at 60 steps a second, and more than `skin` below about 33, where the body could fall in. Play always steps 60 times a second. Dropped in line with the gap, it falls through.
- **A body that moves further in one step than its own size and a tile's together** can pass through the tile. For the player that is 180 blocks/s down or 120 sideways.

## Deferred

None.

## Rationale

None.
