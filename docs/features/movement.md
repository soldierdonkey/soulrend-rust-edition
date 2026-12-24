# movement

Walking, jumping, falling and stopping at solid tiles. Behaviour is in the spec: [movement](../spec/movement.md).

## Files

- `game/crates/sim/src/movement.rs`: `Movement`: a step and its collisions
- `game/crates/sim/src/movement/tests.rs`: its tests
- `game/crates/sim/src/scene.rs`, `game/crates/sim/src/scene/tests.rs`: `SceneMap::handle_collisions`, which finds the tiles and snaps the box to them, and its tests (`scene.rs` belongs to [world](world.md))
- `game/crates/sim/src/rect.rs`: `Rect`
- `game/crates/sim/src/rect/tests.rs`: its tests
- `game/crates/sim/src/creature.rs`: `Creature`: movement, kinematics, facing and place
- `game/crates/sim/src/creature/tests.rs`: its tests, which are about [kinematics](kinematics.md#tests)
- `game/crates/sim/src/player.rs`, `game/crates/sim/src/player/actions.rs`, `game/crates/sim/src/player/attributes.rs`, `game/crates/sim/src/player/stats.rs`: `Player`, its `Actions`, `Attributes` and `Stats`
- `game/crates/sim/src/player/tests.rs`: its tests
- `game/crates/sim/src/helper.rs`, `game/crates/sim/src/helper/approach.rs`, `game/crates/sim/src/helper/direction.rs`: `Vec2` for serde, `approach`, `Direction`

## How it works

`sim::step` ([main-loop](main-loop.md)) puts the tick's `Actions` in `Player::actions`, then calls `Player::move_player`, which calls `Creature::update`. That calls `Movement::update`, then poses the limbs ([kinematics](kinematics.md#how-it-works)).

`Movement::update` moves its `hitbox` on one axis at a time, and gives it to `SceneMap::handle_collisions` after each. That compares it with the tiles from `solid_tiles_near`, one after the other, by row.

## Config / tunables

| Key | File | Default | Effect |
| --- | --- | --- | --- |
| `gravity` | `game/crates/sim/src/movement.rs` | 22 blocks/s² | How fast a body falls |
| `walk_speed` | `game/crates/sim/src/movement.rs` | 7 blocks/s | Walk speed |
| `jump_force` | `game/crates/sim/src/movement.rs` | -11 blocks/s | Jump speed, upward |
| `friction` | `game/crates/sim/src/movement.rs` | 25 blocks/s² | How fast a walk stops |
| `skin` | `game/crates/sim/src/scene.rs`, in `inset` | 0.02 blocks | The collision inset |

## Tests

`movement/tests.rs` runs in the [test scenes](../spec/debug-tools.md#test-scenes) at 60 steps a second. It builds `Movement` by hand, so a change to a body's file doesn't move it.

- `falls_and_lands_on_the_ground`, `jumps_only_from_the_ground`, `a_jump_press_jumps_whatever_is_held_and_only_from_the_ground` (`flat`) and `walks_into_a_wall_and_stops` (`wall`), with a small body.
- `a_body_as_wide_as_a_gap_falls_through_it` and `a_body_as_wide_as_a_gap_walks_over_it`, in `flat` and `wall` with columns changed by the test.
- `flat`: `a_body_with_no_input_stays_put`, `a_jump_rises_over_two_and_a_half_blocks`, `a_jump_carries_a_walk_almost_seven_blocks`. The scenes are sized from the last two.
- `wall`: `a_body_of_the_players_size_stops_at_a_wall`.
- `step`: `a_step_stops_a_walk_and_a_jump_gets_onto_it`.
- `gap`: `a_walk_falls_into_a_gap`, `a_jump_clears_a_gap`.
- `ceiling`: `a_low_roof_cuts_a_jump_short`, `a_low_roof_doesnt_slow_a_walk`.
- `corner`: `a_wall_neither_slows_a_fall_nor_grounds_it`.
- `edge`: `a_body_walks_off_either_end_of_the_map`.

The other tests:

- `a_new_player_is_one_block_wide_and_two_tall`: `Player::new` works.
- `a_new_player_starts_on_the_ground_and_not_in_it`: in the instance creator's scene, with no key, D and A.
- `moving_the_player_moves_only_as_movement_does`: `Player::move_player` moves exactly as `Movement::update` does alone, so posing the limbs changes nothing here.
- `scene/tests.rs`: which tiles each pass looks at, beside the ground, a little into the next column, and at and past the map's edges.
- `rect/tests.rs`: which edges and corners `Rect::contains` counts as inside, and that boxes that only touch overlap.

## Changes

- 2026-12-23: the collision code is in one place. `Movement` calls `SceneMap::handle_collisions`, which was a second copy, and its search for tiles is `SceneMap::solid_tiles_near`. Nothing moves differently: 74 headless runs with a line for each tick (every test scene, held directions and random input) had the same digests before and after, in a debug and a release build.
- 2026-12-23: `Actions` can be written to a file, and one read from a file may leave fields out, for [replays](debug-tools.md#replays). Movement is unchanged.
- 2026-12-23: added `Actions::jump`, the press of the jump key, which jumps as a held Up does ([main-loop](main-loop.md)). No movement value changed.
- 2026-12-23: the tests run in the [test scenes](debug-tools.md), and there is one for each question a scene asks. No movement value changed.
- 2026-12-23: in play every step is a 60th of a second, whatever the frame rate ([main-loop](main-loop.md)). Added `Actions::clear_presses`. No movement value changed.
- 2026-12-23: removed `deserialize_vec2_array` from `helper.rs`. Only the [old kinematics](../spec/kinematics.md#the-version-before-the-rework) used it.
- 2026-12-23: the player is 1 x 2 blocks ([kinematics](kinematics.md)), and starts at (4, 9), was (4, 10). Its feet stay where they were; from the old place the taller body started inside the ground, and was thrown out of it.
- 2026-12-23: `Player::move_player` goes through `Creature::update`, which also poses the limbs. Movement is unchanged.
- 2026-12-23: `Creature::new` builds the creature's limbs from the same body as its hitbox ([kinematics](kinematics.md)). Movement is unchanged.
- 2026-12-22: added `Rect::contains`, which the menus use for the mouse ([menus](menus.md)). `overlaps` is unchanged.
- 2026-12-22: `Movement::new` takes the size in blocks from the body's file, without dividing by `TILE_SIZE` ([kinematics](kinematics.md)).
- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged. `sim` has its own `Rect` in place of macroquad's. Added the first tests.

## Gotchas

- **A fault that play doesn't reach today.** A body moving slowly up or down (under about 1.2 blocks/s) can enter a tile's column while it overlaps the tile by less than `skin`, since the x move ignores that much of its top and bottom. The y move then finds the overlap and snaps the body to the tile's far side, up to 3 blocks away. It needs the top of a jump to be within `skin` of a tile's edge. A jump from standing rises 2.66 blocks, so it isn't, but a change to `gravity` or `jump_force` could make it so. Seen by placing a body by hand: from y = 5.015 beside the ledge in `step`, rising at 0.6 blocks/s and walking into it, it went down to y = 8, and from y = 4.985 beside the roof in `ceiling`, falling from rest, it went up to y = 2. No test covers it ([movement-snap-to-far-side](../todo/movement-snap-to-far-side.md)).
- `Stats::update` (stamina regeneration) is never called.
