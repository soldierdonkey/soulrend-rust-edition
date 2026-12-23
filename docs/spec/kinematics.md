# kinematics

## Summary

Kinematics describe a creature's body as segments and joints, so it can be posed and drawn by inverse kinematics. The system is partway through a rework: the types exist and nothing poses or draws them.

## Decisions

- The Kinematics format row in [decisions](../decisions.md#decisions).
- The Body sizes row in [decisions](../decisions.md#decisions).
- The Held weapon row in [decisions](../decisions.md#decisions).

## Model

In `data`, what a body is made of. Each refers to the next by key:

- **`KinematicsRegistryData`**: `width` and `height` of the hitbox, `torso`, an optional `head`, `leg_set`, `arm_pairs`, `other_limbs`.
- **`TorsoRegistryData`**, **`HeadRegistryData`** (`width`, `height`, `weight`, `sprite`), **`LegSetRegistryData`** (`walk_speed` is seconds per leg switch), **`ArmPairRegistryData`**.
- **`LimbRegistryData`**: an `upper` and a `lower` segment, a `bend` joint (elbow or knee) and a `connection` joint (hand or foot). Joints are drawn over segments.
- **`SegmentRegistryData`**, **`JointRegistryData`** with `JointBalance`: `Flat` as a foot, `Midpoint` between its segments, or `Controlled` for a hand locked to a weapon.

In `sim`, one creature's state: **`KinematicsData`**, `LegSet`, `ArmPair`, `Limb`, `Segment` and `Joint`. `ArmPair` also has its `weapon`, an optional `HeldWeapon`. They hold angles only; positions follow from the angles, the connection points and the registry data.

## Behaviour

### The files

Each registry type in the [model](#model) is its own file, in its own type folder (`kinematics/`, `torso/`, `limbs/` and so on; the accepted spellings are in `declare_registries!`). A file names the parts it uses by key, so creatures can share parts. A part can't be written inline in another's file. New files are RON ([data](data.md#from-json-to-ron)).

A creature with no head leaves `head` out of its body.

Sizes and lengths are in blocks, except those the types give as a fraction of the hitbox.

What each arm pair holds is the creature's own state, not in its body's files, so creatures can share a body and carry different weapons.

The player's body is `soulrend:test`. Its torso, head, leg set and arm pair have the same key, each in its own type folder. Its limbs, segments and joints are under `soulrend:test/`, such as `soulrend:test/arm_left`; both arms share their segments and joints, and so do both legs.

### What is used today

Only the hitbox is used: `Movement::new` takes the body's size from `width` and `height`. The rest is for [kinematics-rework](../todo/kinematics-rework.md), part 2.

The version before the rework, with a planted foot and a sliding foot, is kept as comments in `game/crates/sim/src/kinematics.rs.disabled`. It isn't compiled.

## Interfaces

- **Read by:** [movement](movement.md) for the size. `render::player::draw_player` works out the player's place on the canvas and draws nothing.

## Tunables

None.

## Edge cases

- **A body whose key isn't registered** makes `Movement::new` panic, with suggestions. A part or sprite that isn't registered goes unnoticed, since nothing reads it yet.
- **`game/assets/test/demo/kinematics/main.json`** is never loaded: its type folder is `demo`. It would not parse either: it has no `other_limbs`.
- **`game/assets/soulrend/pose/`** holds poses for the old version. No registry reads them.

## Deferred

None.

## Rationale

None.
