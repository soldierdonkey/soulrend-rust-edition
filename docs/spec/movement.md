# movement

## Summary

Movement turns a creature's actions into velocity and position each step, and stops the body at solid tiles. It is kinematic: no forces between bodies.

## Decisions

- The Units row in [decisions](../decisions.md#decisions).
- The Physics row in [decisions](../decisions.md#decisions).
- The Player's speed row in [decisions](../decisions.md#decisions).
- The Ledge climb row in [decisions](../decisions.md#decisions).
- The Grabbing row in [decisions](../decisions.md#decisions).

## Model

- **`Walk`** (`sim`): what a creature's own feet can do in a tick: `Free`, or `InMove` during a [move](combat.md#moving-during-a-move) or a stumble. Each has how much of the walk speed is left.
- **`Movement`** (`sim`): `position` (the box's top-left corner, in blocks), `velocity` (blocks per second), `size`, `is_grounded`, `friction`, `kinematics_id`.
- **`Actions`** (`sim`): what a creature is asked for in one [tick](main-loop.md#the-tick): `direction` and `vertical` (`Up` jumps, `Down` [ducks](kinematics.md#the-duck)), which are held, and `jump`, `dash`, `strike`, `parry` and `pick`, which are presses and count for one tick. `strike` and `parry` ask for a [move](combat.md#moves). `pick` is a hotbar slot, counted from 0, and does something only for the player ([items](items.md#the-weapon-in-hand)). A [replay](debug-tools.md#replays) stores them by these names.
- **`Creature`** (`sim`): what every creature has: its `name`, the `actions` it is asked for this tick, `hp` and `max_hp`, a `Movement`, its `KinematicsData`, which way it is `facing` ([kinematics](kinematics.md#facing)), the move it is in ([combat](combat.md#moves)), its [balance](combat.md#push), its body while it is [down](combat.md#falls), and which `world` and `scene` it is in. **`Player`** holds one, with what only the player has: `Inventory`, `Attributes` and `Stats`.
- **`Rect`** (`sim`): an axis-aligned box. Touching edges count as overlapping. A point on the left or top edge is inside; one on the right or bottom edge isn't.

## Behaviour

### A step

`Movement::update(actions, scene_map, dt, params, walk, push)`, where `dt` is always `TICK_TIME` in play, `params` is the `movement` group of [the params](data.md#the-params-file), and `walk` is a `Walk`: `Free` with `duck_walk` in [a duck](kinematics.md#the-duck) and otherwise 1, or `InMove` with what the move's phase leaves, and 0 in a [stumble](combat.md#the-states). `push` is the speed at which a [push](combat.md#push) moves the body in this step, and 0 without one.

1. The horizontal velocity:
   - `Free`: left or right sets it to `walk_speed` times what is left, at once. With neither, `friction` brings it to zero.
   - `InMove`, if grounded as the step begins: it goes towards the same speed by `friction`, slower or faster, and towards zero with neither.
   - `InMove` in the air: it stays as it is, whatever is held.
2. Up or `jump` jumps, if grounded and `Free`: the vertical velocity is set to `jump_speed`.
3. `gravity` adds to the vertical velocity.
4. Move on x, by the velocity and `push` together, and resolve collisions. Then move on y and resolve them.

The step gives the side of the wall that stopped the body on x, if one did, so that its caller can tell what becomes of the push.

A creature that has [fallen](combat.md#falls) makes no such step until it is up. Its hitbox follows its body, and doesn't collide.

A and D together stand still. A held Up jumps again on each landing. A `jump` in the air does nothing, and isn't kept for the landing. `dash` is read from the keyboard and does nothing yet.

### Collision

Each axis is resolved alone. The box is inset by `skin` on the other axis, so a floor's seams don't stop a walk and a wall doesn't ground a fall. When the box overlaps a solid tile it snaps to that tile's face and its velocity on that axis becomes zero. Landing on a top face sets `is_grounded`, which is cleared at each y move.

The face is the one the velocity leads into, with one more rule for a small overlap. The inset lets the x move carry a body into a tile's column while it overlaps the tile's top or bottom by less than `skin`, and lets the y move carry it into a tile's row while it overlaps the tile's side by that much. Such a body goes back to the face it came from, never through the tile. On y:

| Before the y move | Moving | Snaps to | Velocity | `is_grounded` |
| --- | --- | --- | --- | --- |
| Above the tile, or in its top by less than `skin` | down | the top | zero | set |
| The same | up | the top | kept | not set |
| Below the tile, or in its bottom by less than `skin` | up | the bottom | zero | not set |
| The same | down | the bottom | kept | not set |

On x, which never sets `is_grounded`:

| Before the x move | Moving | Snaps to | Velocity |
| --- | --- | --- | --- |
| Left of the tile, or in its left side by less than `skin` | right | the left side | zero |
| The same | left | the left side | kept |
| Right of the tile, or in its right side by less than `skin` | left | the right side | zero |
| The same | right | the right side | kept |

**With a push,** x is resolved by the sum of the walk's velocity and the push. Where the table has zero, only what leads into the face becomes zero: the walk, the push, or both. What leads away stays, though the wall holds the body until the sum leads away too. If the sum is exactly 0, nothing stops the body, even one that touches the wall.

A velocity that is kept leads away from the face. So a rising body goes on up and lands a few ticks later, a falling one goes on down (a roof doesn't hold it up), and one drifting off a ledge's side goes on away from it. At a corner, a body that overlaps a tile by less than `skin` both ways is moved by neither pass.

## Interfaces

- **Reads:** `Actions`, `SceneMap`, the time step, `MovementParams`; `KinematicsRegistryData` for the size, in `Movement::new`.
- **Writes:** its own fields only. The push isn't one of them: it belongs to the creature's [balance](combat.md#push).
- `SceneMap::handle_collisions` resolves one axis for any box and velocity. It is given the box after that axis's move and `before` it. `Movement` calls it with its `hitbox`, and an entity that isn't a `Movement` can too.
- `SceneMap::solid_tiles_near` is the solid tiles that `handle_collisions` compares a box with on one axis: those in the box and up to a block around it.
- Both are given `skin`, the same one, so that they agree on which tiles count.

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| `movement.gravity` | [the params file](data.md#the-params-file) | Downward acceleration | blocks/s² |
| `movement.walk_speed` | same | Walk speed | blocks/s |
| `movement.jump_speed` | same | Vertical speed at a jump, negative | blocks/s |
| `movement.friction` | same | How fast a walk stops, and changes during a move | blocks/s² |
| `movement.skin` | same | The inset | blocks |
| `movement.duck_walk` | same | How much of the walk speed is left in [a duck](kinematics.md#the-duck) | fraction |
| `player.attributes`, `player.stats` | same | A new player's `hp`, its `Attributes` and `Stats`, and the `max_hp` of every creature. Only `hp` and `max_hp` are used yet ([combat](combat.md#hits)) | points, points/s |

## Edge cases

- **The map's edge isn't solid:** a body walks off it and falls.
- **A body that starts inside solid tiles** is moved out of them in its first step: upwards, or sideways if it is walking. Inside by `skin` or more, it is on neither side of the tile, so its velocity decides: one that starts out rising is moved down instead, and if there is ground below it comes up over the next steps.
- **A body wider or taller than a tile, or a stack of tiles:** each tile is resolved alone, by the same rules. In a corridor just as high as the body, it touches the roof and the floor in one step and walks on.
- **A gap as wide as the body:** at 60 steps a second, a body two blocks wide walks over a gap two blocks wide. A step can end in line with the gap, but the body then drops by less than `skin`, so the next step carries it on and puts it back on top. The drop in one step is `gravity` × the step's length squared. With today's values that is 0.012 blocks at 60 steps a second, and more than `skin` below about 47, where the body could fall in. Play always steps 60 times a second. Dropped in line with the gap, it falls through.
- **A body that moves further in one step than its own size and a tile's together** can pass through the tile. For the player, whose size is in its body's file, that is 300 blocks/s down or 180 sideways.

## Deferred

**(planned)** The player's new walk and jump, one-block steps walked up with no key, and a ledge climb with left Shift held. They are settled in the rows [above](#decisions), and the todo is [general-scale-and-movement](../todo/general-scale-and-movement.md). How they work, with steps down, the walk's change of speed, a forgiven jump press and what is left for after the todo, is in [its decisions](../todo/general-scale-and-movement.md#decisions). The first values, and what each height of terrain asks for, are in [scale-and-movement](../notes/scale-and-movement.md#scale).

The owner played the first fight on 2026-12-26, and may change these later. What isn't in a row isn't decided:

- **The height of a jump** will change with the new scale (the Player's speed row), and may be tweaked after. `movement.jump_speed` and `movement.gravity` set it.
- **How creatures collide with each other** may be tweaked. Today they pass through each other (the Physics row in [decisions](../decisions.md#decisions)).

## Rationale

None.
