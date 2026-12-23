# kinematics

A creature's body as segments and joints. Partway through a rework: types only. Behaviour is in the spec: [kinematics](../spec/kinematics.md).

## Files

- `game/crates/data/src/kinematics.rs`: the registry types
- `game/crates/sim/src/kinematics.rs`: the per-creature state
- `game/crates/sim/src/kinematics.rs.disabled`: the version before the rework, commented out and not compiled
- `game/assets/soulrend/kinematics/`, `game/assets/soulrend/pose/`, `game/assets/test/demo/`, `game/assets/test/limbs/`: bodies, poses and limb textures

## How it works

Only `width` and `height` are read, by `Movement::new`. What is left to do is in [kinematics-rework](../todo/kinematics-rework.md).

## Config / tunables

None.

## Tests

None yet.

## Changes

- 2026-12-22: the rework's types split between `data` (registry) and `sim` (state), with their fields made public. Nothing was finished or fixed.

## Gotchas

- `soulrend:test` is in the old format, so creating an instance panics. It did before the restructure too.
