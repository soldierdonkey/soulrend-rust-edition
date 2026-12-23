# kinematics

A creature's body as segments and joints. Partway through a rework: a creature's limbs are built from its body's files, and nothing poses or draws them. Behaviour is in the spec: [kinematics](../spec/kinematics.md).

## Files

- `game/crates/data/src/kinematics.rs`: the registry types
- `game/crates/data/src/kinematics/tests.rs`: their tests
- `game/crates/sim/src/kinematics.rs`: the per-creature state
- `game/crates/sim/src/kinematics/tests.rs`: its tests
- `game/crates/sim/src/kinematics.rs.disabled`: the version before the rework, commented out and not compiled
- `game/assets/soulrend/kinematics/`: the player's body, `soulrend:test`
- `game/assets/soulrend/torso/`, `game/assets/soulrend/head/`, `game/assets/soulrend/legs/`, `game/assets/soulrend/arms/`, `game/assets/soulrend/limbs/`, `game/assets/soulrend/segments/`, `game/assets/soulrend/joints/`: its parts
- `game/assets/soulrend/pose/`, `game/assets/test/demo/`, `game/assets/test/limbs/`: old poses, an unloaded body, and limb textures

## How it works

`Creature::new` makes a `Movement`, which reads the hitbox's `width` and `height`, then passes its `kinematics_id` to `KinematicsData::new`. From there each type's `new` looks up its own key and makes the parts that entry names, down to the segments and joints. They keep the key and an angle, not the sizes.

`solve_limb` works out the angles of a limb's two segments from where its end should be ([bending a limb](../spec/kinematics.md#bending-a-limb)). It is a pure function: its caller passes the lengths, and stores the angles.

Nothing calls it yet, and nothing changes the state after `Creature::new`. What is left to do is in [kinematics-rework](../todo/kinematics-rework.md).

## Config / tunables

The player's body, in `game/assets/soulrend/`. Only the hitbox has an effect yet.

| Key | File | Default | Effect |
| --- | --- | --- | --- |
| `width`, `height` | `kinematics/test.ron` | 0.5, 1 blocks | The hitbox |
| `width`, `height`, `vertical_offset` | `torso/test.ron` | 0.84375, 0.46875, 0 of the hitbox | The torso's size and place |
| `width`, `height`, `weight` | `head/test.ron` | 0.25, 0.25 blocks, 5 | The head |
| `walk_speed` | `legs/test.ron` | 0.2 s | Time per leg switch |
| `friction` | `legs/test.ron` | 1 per leg | Leg drag in the walk |
| `connection_point` | `limbs/test/*.ron` | per limb, of the hitbox | Shoulders and hips |
| `length`, `width`, `weight` | `segments/test/*.ron`, `joints/test/*.ron` | per part, blocks | Half limbs, and the joints over them |

## Tests

- `every_key_the_players_body_names_is_registered`: every part and sprite, from the body down to the joints.
- `a_new_player_is_half_a_block_wide_and_one_tall` (`game/crates/sim/src/player/tests.rs`): `Player::new` works, and takes its size from the body.
- `a_new_creature_has_the_limbs_its_body_names`: the keys in a new creature's state are those in the body's files. The player's limbs use one key for both `upper` and `lower`, so it wouldn't notice those two swapped.
- `a_new_creature_is_at_rest`: the angles and the walk's starting state.
- `a_limb_that_isnt_registered_panics`, `a_segment_that_isnt_registered_panics`.
- `a_limb_reaches_its_target_with_its_knee_on_the_side_it_bends`: `solve_limb` against angles worked out by hand, with equal and unequal lengths.
- `a_target_too_far_away_leaves_the_limb_straight_towards_it`, `a_target_too_close_folds_the_limb_flat`, `a_target_at_the_hip_still_gives_angles`: the targets it can't reach, and the one with no direction.
- `the_end_is_always_as_near_the_target_as_the_limb_reaches`: a sweep all the way round, from the hip to past full reach. Also checks that the two angles are at most π apart.

## Changes

- 2026-12-23: added `solve_limb` and `Bend`. Nothing calls them yet, so nothing was checked in the running game.
- 2026-12-23: `Creature::new` builds `KinematicsData` from the body's files, at rest, in place of an empty one. `LegSet` and `Limb` keep their registry key, and the state types have no `Default`. Nothing a player sees changed, so it wasn't checked in the running game.
- 2026-12-22: the player's body is in RON, in the new format, so creating an instance works. Added `HeadRegistryData`; sizes are in blocks; the held weapon moved from `ArmPairRegistryData` to `ArmPair`. By hand, in a windowed scratch copy with scripted keys and a fixed 60 Hz step: creating an instance, walking both ways, a jump and its landing, and leaving.
- 2026-12-22: the rework's types split between `data` (registry) and `sim` (state), with their fields made public. Nothing was finished or fixed.

## Gotchas

- The parts of a body share its key, so search by type folder as well as key.
- The torso has no weight: its type has no field for the old body's 20.
