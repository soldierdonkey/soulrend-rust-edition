# kinematics

## Summary

Kinematics describe a creature's body as segments and joints, so it can be posed and drawn by inverse kinematics. The system is partway through a rework: the types exist and nothing poses or draws them.

## Decisions

- The Kinematics format row in [decisions](../decisions.md#decisions).
- The Body sizes row in [decisions](../decisions.md#decisions).
- The Held weapon row in [decisions](../decisions.md#decisions).

## Model

In `data`, what a body is made of. Each refers to the next by key:

- **`KinematicsRegistryData`**: `width` and `height` of the hitbox, `torso`, `leg_set`, `arm_pairs`, `other_limbs`.
- **`TorsoRegistryData`**, **`LegSetRegistryData`** (`walk_speed` is seconds per leg switch), **`ArmPairRegistryData`** (with its `HeldWeapon`).
- **`LimbRegistryData`**: an `upper` and a `lower` segment, a `bend` joint (elbow or knee) and a `connection` joint (hand or foot). Joints are drawn over segments.
- **`SegmentRegistryData`**, **`JointRegistryData`** with `JointBalance`: `Flat` as a foot, `Midpoint` between its segments, or `Controlled` for a hand locked to a weapon.

In `sim`, one creature's state: **`KinematicsData`**, `LegSet`, `ArmPair`, `Limb`, `Segment` and `Joint`. They hold angles only; positions follow from the angles, the connection points and the registry data.

## Behaviour

### The files

Each registry type in the [model](#model) is its own file, in its own type folder (`kinematics/`, `torso/`, `limbs/` and so on; the accepted spellings are in `declare_registries!`). A file names the parts it uses by key, so creatures can share parts. A part can't be written inline in another's file. New files are RON ([data](data.md#from-json-to-ron-planned)).

The parts marked planned are in [kinematics-rework](../todo/kinematics-rework.md).

A body will name an optional `head` (planned): its own type and file, with a size, a weight and a sprite. A creature with no head leaves it out.

Sizes and lengths will be in blocks (planned), except those the types give as a fraction of the hitbox. `Movement::new` will stop dividing by `TILE_SIZE`.

`ArmPairRegistryData` will lose its `weapon` (planned). What each arm pair holds is the creature's own state, so creatures can share a body and carry different weapons.

### What is used today

Only the hitbox is used: `Movement::new` divides `width` and `height` by `TILE_SIZE` to get the body's size in blocks, so they are in canvas pixels.

The version before the rework, with a planted foot and a sliding foot, is kept as comments in `game/crates/sim/src/kinematics.rs.disabled`. It isn't compiled.

## Interfaces

- **Read by:** [movement](movement.md) for the size. `render::player::draw_player` works out the player's place on the canvas and draws nothing.

## Tunables

None.

## Edge cases

- **`soulrend:test`,** the player's body, is in the format from before the rework and doesn't parse, so `Movement::new` panics.
- **`game/assets/test/demo/kinematics/main.json`** is never loaded: its type folder is `demo`. Its `width` of 1 looks like blocks, where the code expects canvas pixels.
- **`game/assets/soulrend/pose/`** holds poses for the old version. No registry reads them.

## Deferred

None.

## Rationale

None.
