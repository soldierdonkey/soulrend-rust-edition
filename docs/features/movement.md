# movement

Walking, jumping, falling and stopping at solid tiles. Behaviour is in the spec: [movement](../spec/movement.md).

## Files

- `game/crates/sim/src/movement.rs`: `Movement`: a step and its collisions
- `game/crates/sim/src/movement/tests.rs`: its tests
- `game/crates/sim/src/rect.rs`: `Rect`
- `game/crates/sim/src/creature.rs`: `Creature`: movement, kinematics and place
- `game/crates/sim/src/player.rs`, `game/crates/sim/src/player/actions.rs`, `game/crates/sim/src/player/attributes.rs`, `game/crates/sim/src/player/stats.rs`: `Player`, its `Actions`, `Attributes` and `Stats`
- `game/crates/sim/src/helper.rs`, `game/crates/sim/src/helper/approach.rs`, `game/crates/sim/src/helper/direction.rs`: `Vec2` for serde, `approach`, `Direction`

## How it works

`game` fills `Player::actions`, then calls `Player::move_player`, which calls `Movement::update`.

## Config / tunables

| Key | File | Default | Effect |
| --- | --- | --- | --- |
| `gravity` | `game/crates/sim/src/movement.rs` | 22 blocks/s² | How fast a body falls |
| `walk_speed` | `game/crates/sim/src/movement.rs` | 7 blocks/s | Walk speed |
| `jump_force` | `game/crates/sim/src/movement.rs` | -11 blocks/s | Jump speed, upward |
| `friction` | `game/crates/sim/src/movement.rs` | 25 blocks/s² | How fast a walk stops |
| `skin` | `game/crates/sim/src/movement.rs`, `game/crates/sim/src/scene.rs` | 0.02 blocks | The collision inset |

## Tests

- `falls_and_lands_on_the_ground`, `walks_into_a_wall_and_stops`, `jumps_only_from_the_ground`, on a small map at 60 steps a second. They build `Movement` by hand, since `Movement::new` can't run until [kinematics-rework](../todo/kinematics-rework.md) lands.

## Changes

- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged. `sim` has its own `Rect` in place of macroquad's. Added the first tests.

## Gotchas

- The collision code exists twice, in `Movement::handle_collisions` and `SceneMap::handle_collisions`. Change both, or make one call the other.
- `Stats::update` (stamina regeneration) is never called.
