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
- **`Movement`** (`sim`): `position` (the box's top-left corner, in blocks), `velocity` (blocks per second), `size`, `is_grounded`, `friction`, `kinematics_id`, and for how many ticks a [jump](#a-jump) can still come of a press (`press_left`) and of a ledge it left (`ledge_left`), and whether Up has been held since a climb (`up_climbed`).
- **`Hold`** (`sim`): the [ledge](#a-ledge) that a creature holds: its `edge`, the corner that the hand is on, on which `side` it is, the `Climb` under way, if there is one, and what is left of the light hits it took there: their `push`, and for how many ticks they still `shake` it. It is `Creature::hold`.
- **`Actions`** (`sim`): what a creature is asked for in one [tick](main-loop.md#the-tick): `direction` and `vertical` (`Up` jumps, `Down` [ducks](kinematics.md#the-duck)), and `grab` ([a ledge](#a-ledge)), which are held, and `jump`, `dash`, `strike`, `parry` and `pick`, which are presses and count for one tick. `strike` and `parry` ask for a [move](combat.md#moves). `pick` is a hotbar slot, counted from 0, and does something only for the player ([items](items.md#the-weapon-in-hand)). A [replay](debug-tools.md#replays) stores them by these names.
- **`Creature`** (`sim`): what every creature has: its `name`, the `actions` it is asked for this tick, `hp` and `max_hp`, `stamina` and `max_stamina`, a `Movement`, its `KinematicsData`, which way it is `facing` ([kinematics](kinematics.md#facing)), the move it is in ([combat](combat.md#moves)), its [balance](combat.md#push), its body while it is [down](combat.md#falls), and which `world` and `scene` it is in. **`Player`** holds one, with what only the player has: `Inventory`, `Attributes` and `Stats`.
- **`Rect`** (`sim`): an axis-aligned box. Touching edges count as overlapping. A point on the left or top edge is inside; one on the right or bottom edge isn't.

## Behaviour

### A step

`Movement::update(actions, scene_map, dt, params, walk, push)`, where `dt` is always `TICK_TIME` in play, `params` is the `movement` group of [the params](data.md#the-params-file), and `walk` is a `Walk`: `Free` with `duck_walk` in [a duck](kinematics.md#the-duck) and otherwise 1, or `InMove` with what the move's phase leaves, and 0 in a [stumble](combat.md#the-states). `push` is the speed at which a [push](combat.md#push) moves the body in this step, and 0 without one.

1. The horizontal velocity:
   - `Free`: with left or right held it goes towards `walk_speed` times what is left, by `walk_change` on the ground and `air_change` in the air. With the first values that is 6 ticks from rest to full speed, and 12 to turn round. With neither held, `friction` brings it to zero.
   - `InMove`, if grounded as the step begins: it goes towards the same speed by `friction`, slower or faster, and towards zero with neither.
   - `InMove` in the air: it stays as it is, whatever is held.
2. A [jump](#a-jump), if one starts, sets the vertical velocity to `jump_speed`.
3. `gravity` adds to the vertical velocity.
4. Move on x, by the velocity and `push` together, and resolve collisions, going up a [one-block step](#one-block-steps) in the way. Then move on y and resolve them, or go down one.

The step gives the side of the wall that stopped the body on x, if one did, so that its caller can tell what becomes of the push. It also gives how far it went up or down steps, for [the drawn body](kinematics.md#over-a-step).

A creature that has [fallen](combat.md#falls) makes no such step until it is up. Its hitbox follows its body, and doesn't collide.

A and D together stand still. `dash` is read from the keyboard and does nothing yet.

### A jump

A jump starts only while the creature is `Free`, in the tick that asks for it:

- **On the ground,** by `jump` or a held Up. A held Up jumps again on each landing.
- **Just before landing:** a `jump` pressed in the air counts if the creature lands at most `jump_early` ticks later. It jumps in the tick after the landing, whether or not the key is still down.
- **Just after leaving a ledge:** a `jump` pressed at most `jump_late` ticks after the tick in which it left the ground without a jump. A held Up doesn't, since it would have jumped before.

A press makes one jump at most. One during a move, a stumble or a fall is dropped, and so is one that was waiting for the landing as a move starts.

### One-block steps

A creature on the ground goes up and down a step of one block by itself, however it moves: in a free walk, in a move and when pushed. It is on the ground in every tick of it. So it can jump and duck on a slope, and a push dies away there.

- **Up:** a tile that stops it on x is a step if the hitbox has room one block higher, both where it is and over the step. The hitbox goes up at once and on along x by the rest of the tick's move. If the next step of a stair is in that too, it goes up that as well. It is at least twice `skin` over the step then, so that the step holds it.
- **Down:** if nothing is under it after the tick's move, and the ground is exactly one block lower, the hitbox goes down onto it at once.
- **Not a step:** a rise of two blocks or more, or one with too low a roof over it, is a wall, for a push too. A drop of two or more, and a jump, take it into the air. In the air it goes up no step.

### A ledge

A creature in the air catches a ledge while `grab` is held, hangs from it, and climbs it when W is pressed. Only a body whose file has a `hang` pose can.

- **What a ledge is:** the top corner of a solid tile with no solid tile right above it, on the side that the creature faces.
- **Catching.** The hands are `hang` below the top of the hitbox. The creature catches a ledge whose top they pass in a tick, rising or falling, if its side is at most `grab_reach` away and there is room to hang there. It stops at once, and goes on to the wall at the walk's speed if it isn't beside it yet.
- **Not then:** in a [move](combat.md#moves), with a [push](combat.md#push), in a stumble or a fall. The hands aren't free.
- **Hanging.** It stays for as long as `grab` is held. Let go, it falls from rest in that tick, and can steer and strike again.
- **Climbing.** A press of W (`jump`) begins it. A W that is still held from the jump doesn't. It takes `climb` ticks: in the first two thirds the hitbox goes up beside the ledge, and in the rest over it. It goes to its end by itself, whatever is held or let go. Then the creature stands on top, and can act in the next tick. A W held through the climb doesn't jump there until it is let go.
- **The jump away.** A press of W with the direction away from the wall held, while it hangs, is a jump off the wall: `ledge_jump_speed` up and `ledge_jump_away` away from it, from that tick on. It has let go, so it faces the way it goes, steers and can strike as in any jump, and with `grab` still held it catches the next [ledge](#a-ledge) that its hands pass. It is past the one it left, and catches that again only on its way down. During a climb it is nothing, and neither is the direction alone.
- **Room.** A climb ends a whole width over the ledge, or one block where there is no more room, as on a slope that goes on up. If a tile is in the way of either, or of the way up, it doesn't start, and the creature hangs on.
- **Nothing else.** On a ledge it doesn't walk, turn, strike, parry or change its weapon, and what is pressed is dropped.
- **A light hit** takes `hp` and only shakes it, hanging or climbing. The hits of a tick are added up as any [push](combat.md#push) is, with what is left of those that it held on through before (`Hold::push`), which dies away as a push does on the ground. Under `hold_push`, either way, the hit is light. The creature stays where it is, and its [balance](combat.md#the-states) isn't touched. A climb waits for `shake` ticks, and then goes on. It can let go, or jump away, meanwhile. What is left of the push is gone once it is off the ledge by itself.
- **A heavy hit,** of `hold_push` or more, makes it let go and fly with that push, as any [hit in the air](combat.md#the-states). So does one that leaves a dummy with no `hp`. It catches no ledge after that until `grab` is let go and held again, or it has landed.

With the first values a jump reaches a ledge of 8 blocks and not one of 9. A jump away is as high as one from the ground and carries as far, about 7 blocks at the same height. Steered back at once, it lands on top of the ledge it left, if there is room. How the body looks is in [kinematics](kinematics.md#on-a-ledge).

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
| `movement.walk_change`, `movement.air_change` | same | How fast a free walk gets to its speed, on the ground and in the air | blocks/s² |
| `movement.jump_speed` | same | Vertical speed at a jump, negative | blocks/s |
| `movement.jump_early`, `movement.jump_late` | same | How long before a landing and after leaving a ledge a press still jumps | ticks |
| `movement.friction` | same | How fast a walk stops, and changes during a move | blocks/s² |
| `movement.skin` | same | The inset | blocks |
| `movement.duck_walk` | same | How much of the walk speed is left in [a duck](kinematics.md#the-duck) | fraction |
| `movement.hang` | same | How far below the top of the hitbox the hands [catch a ledge](#a-ledge). With the height of a jump, it sets the highest one | blocks |
| `movement.grab_reach` | same | How far away the side of a ledge can be. Only the nearest column of tiles counts, so more than 1 does no more | blocks |
| `movement.climb` | same | How long a climb takes. 0 counts as 1 | ticks |
| `movement.ledge_jump_speed` | same | Vertical speed at [a jump away](#a-ledge) from a ledge, negative | blocks/s |
| `movement.ledge_jump_away` | same | How fast that goes away from the wall, at least 0. With a direction held, it goes towards the walk's speed by `air_change` | blocks/s |
| `movement.hold_push` | same | The push that throws a creature off [a ledge](#a-ledge). On the player the sword's hit is 4.0 and the axe's 9.9. At 0 every hit does | blocks/s |
| `movement.shake` | same | How long a lighter hit shakes it, and a climb waits | ticks |
| `movement.shake_lean` | same | How far the body [leans](kinematics.md#on-a-ledge) in a shake, for each block per second of push | radians |
| `movement.step_rise` | same | How fast the drawn body follows its hitbox [over a step](kinematics.md#over-a-step) | blocks/s |
| `player.attributes`, `player.stats` | same | A new player's `hp` and `stamina`, and the `max_hp` and `max_stamina` of every creature ([hits](combat.md#hits), [stamina](combat.md#stamina)). `mp` and `max_mp` aren't used yet | points, points/s, ticks |

## Edge cases

- **The map's edge isn't solid:** a body walks off it and falls.
- **A body that starts inside solid tiles** is moved out of them in its first step: upwards, or sideways if it is walking. Inside by `skin` or more, it is on neither side of the tile, so its velocity decides: one that starts out rising is moved down instead, and if there is ground below it comes up over the next steps.
- **A body wider or taller than a tile, or a stack of tiles:** each tile is resolved alone, by the same rules. In a corridor just as high as the body, it touches the roof and the floor in one step and walks on.
- **A drop faster than a stair:** a creature that passes two steps down in one tick, which takes more than 60 blocks/s, goes into the air.
- **A gap as wide as the body:** at 60 steps a second, a body two blocks wide walks over a gap two blocks wide. A step can end in line with the gap, but the body then drops by less than `skin`, so the next step carries it on and puts it back on top. The drop in one step is `gravity` × the step's length squared. With today's values that is 0.0197 blocks at 60 steps a second, just under `skin`, and more than it below 60, where the body could fall in. Play always steps 60 times a second. Dropped in line with the gap, it falls through.
- **A body that moves further in one step than its own size and a tile's together** can pass through the tile. For the player, whose size is in its body's file, that is 300 blocks/s down or 180 sideways.

## Deferred

The owner played the first fight on 2026-12-26, and may change these later. What isn't in a row isn't decided:

- **The height of a jump** changed with the new scale, and may be tweaked. `movement.jump_speed` and `movement.gravity` set it.
- **How creatures collide with each other** may be tweaked. Today they pass through each other (the Physics row in [decisions](../decisions.md#decisions)).

## Rationale

A walk that speeds up in a few ticks has weight without delay, and a jump can still be steered. Walking up steps is needed on fine ground, which would otherwise ask for a jump every few blocks. More is in [scale-and-movement](../notes/scale-and-movement.md).
