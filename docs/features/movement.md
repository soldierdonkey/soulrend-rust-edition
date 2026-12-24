# movement

Walking, jumping, falling and stopping at solid tiles. Behaviour is in the spec: [movement](../spec/movement.md).

## Files

- `game/crates/sim/src/movement.rs`: `Movement`: a step and its collisions
- `game/crates/sim/src/movement/tests.rs`: its tests
- `game/crates/sim/src/rect.rs`: `Rect`
- `game/crates/sim/src/rect/tests.rs`: its tests
- `game/crates/sim/src/creature.rs`: `Creature`: movement, kinematics, facing and place
- `game/crates/sim/src/creature/tests.rs`: its tests, which are about [kinematics](kinematics.md#tests)
- `game/crates/sim/src/player.rs`, `game/crates/sim/src/player/actions.rs`, `game/crates/sim/src/player/attributes.rs`, `game/crates/sim/src/player/stats.rs`: `Player`, its `Actions`, `Attributes` and `Stats`
- `game/crates/sim/src/player/tests.rs`: its tests
- `game/crates/sim/src/helper.rs`, `game/crates/sim/src/helper/approach.rs`, `game/crates/sim/src/helper/direction.rs`: `Vec2` for serde, `approach`, `Direction`

## How it works

`sim::step` ([main-loop](main-loop.md)) puts the tick's `Actions` in `Player::actions`, then calls `Player::move_player`, which calls `Creature::update`. That calls `Movement::update`, then poses the limbs ([kinematics](kinematics.md#how-it-works)).

## Config / tunables

| Key | File | Default | Effect |
| --- | --- | --- | --- |
| `gravity` | `game/crates/sim/src/movement.rs` | 22 blocks/s² | How fast a body falls |
| `walk_speed` | `game/crates/sim/src/movement.rs` | 7 blocks/s | Walk speed |
| `jump_force` | `game/crates/sim/src/movement.rs` | -11 blocks/s | Jump speed, upward |
| `friction` | `game/crates/sim/src/movement.rs` | 25 blocks/s² | How fast a walk stops |
| `skin` | `game/crates/sim/src/movement.rs`, `game/crates/sim/src/scene.rs` | 0.02 blocks | The collision inset |

## Tests

- `falls_and_lands_on_the_ground`, `walks_into_a_wall_and_stops`, `jumps_only_from_the_ground`, `a_body_as_wide_as_a_gap_falls_through_it`, `a_body_as_wide_as_a_gap_walks_over_it`, on a small map at 60 steps a second. They build `Movement` by hand, so a change to a body's file doesn't move them.
- `a_new_player_is_one_block_wide_and_two_tall`: `Player::new` works.
- `a_new_player_starts_on_the_ground_and_not_in_it`: in the instance creator's scene, with no key, D and A.
- `moving_the_player_moves_only_as_movement_does`: `Player::move_player` moves exactly as `Movement::update` does alone, so posing the limbs changes nothing here.
- `rect/tests.rs`: which edges and corners `Rect::contains` counts as inside, and that boxes that only touch overlap.

## Changes

- 2026-12-23: in play every step is a 60th of a second, whatever the frame rate ([main-loop](main-loop.md)). Added `Actions::clear_presses`. No movement value changed.
- 2026-12-23: removed `deserialize_vec2_array` from `helper.rs`. Only the [old kinematics](../spec/kinematics.md#the-version-before-the-rework) used it.
- 2026-12-23: the player is 1 x 2 blocks ([kinematics](kinematics.md)), and starts at (4, 9), was (4, 10). Its feet stay where they were; from the old place the taller body started inside the ground, and was thrown out of it.
- 2026-12-23: `Player::move_player` goes through `Creature::update`, which also poses the limbs. Movement is unchanged.
- 2026-12-23: `Creature::new` builds the creature's limbs from the same body as its hitbox ([kinematics](kinematics.md)). Movement is unchanged.
- 2026-12-22: added `Rect::contains`, which the menus use for the mouse ([menus](menus.md)). `overlaps` is unchanged.
- 2026-12-22: `Movement::new` takes the size in blocks from the body's file, without dividing by `TILE_SIZE` ([kinematics](kinematics.md)).
- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged. `sim` has its own `Rect` in place of macroquad's. Added the first tests.

## Gotchas

- The collision code exists twice, in `Movement::handle_collisions` and `SceneMap::handle_collisions`. Change both, or make one call the other.
- `Stats::update` (stamina regeneration) is never called.
