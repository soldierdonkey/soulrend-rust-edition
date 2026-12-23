# kinematics

## Summary

Kinematics describe a creature's body as segments and joints, so it can be posed and drawn by inverse kinematics. The system is partway through a rework: each creature's state is built from its body's files, and nothing poses or draws it yet.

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

In `sim`, one creature's state: **`KinematicsData`**, `LegSet`, `ArmPair`, `Limb`, `Segment` and `Joint`. `ArmPair` also has its `weapon`, an optional `HeldWeapon`. They hold:

- keys: `LegSet`, `Limb`, `Segment` and `Joint` each have the key of their registry entry in `registry_data`. The body's own key is `Movement::kinematics_id`;
- the `angle` of each segment and joint ([angles](#angles));
- the walk's `current_leg` and `time_until_next_leg` (in seconds), in `LegSet`.

Positions aren't stored. They follow from the angles, the connection points and the registry data.

**`Bend`** (`Left` or `Right`) is the side a limb's knee or elbow goes ([bending a limb](#bending-a-limb)). It isn't part of the state.

## Behaviour

### The files

Each registry type in the [model](#model) is its own file, in its own type folder (`kinematics/`, `torso/`, `limbs/` and so on; the accepted spellings are in `declare_registries!`). A file names the parts it uses by key, so creatures can share parts. A part can't be written inline in another's file. New files are RON ([data](data.md#from-json-to-ron)).

A creature with no head leaves `head` out of its body.

Sizes and lengths are in blocks, except those the types give as a fraction of the hitbox.

What each arm pair holds is the creature's own state, not in its body's files, so creatures can share a body and carry different weapons.

The player's body is `soulrend:test`. Its torso, head, leg set and arm pair have the same key, each in its own type folder. Its limbs, segments and joints are under `soulrend:test/`, such as `soulrend:test/arm_left`; both arms share their segments and joints, and so do both legs.

### Angles

The angle of a segment or joint is in radians, clockwise on screen, and measured from the world, not from the part above. At 0 a segment hangs straight down, and a joint's sprite is upright.

A segment of length `l` that starts at `p` ends at `p + l * (-sin(angle), cos(angle))`, since y grows downward.

A new creature is at rest: every angle is 0, `current_leg` is 0, `time_until_next_leg` is the leg set's `walk_speed`, and its arms hold no weapon.

### Bending a limb

`solve_limb` takes a hip or shoulder, a target for the limb's end, the lengths of the upper and lower segments, and a `Bend`. It returns the [angles](#angles) of the two segments, upper first. Both lengths must be more than 0.

`Bend` is the side of the knee or elbow as the limb hangs straight down, and it turns with the limb:

| `Bend` | Hanging down | Reaching right |
| --- | --- | --- |
| `Right` | Knee on the right | Knee above the line to the target |
| `Left` | Knee on the left | Knee below it |

A target the limb can't reach gets the nearest point it can:

- **Too far**, past the sum of the lengths: the limb is straight, towards the target.
- **Too close**, nearer than the difference of the lengths: the limb is folded flat, with its end towards the target. With equal lengths, nothing is too close.
- **At the hip or shoulder**, where there is no direction: it counts as straight below.

The two angles are never more than π apart, so their mean is the angle halfway between the segments. They aren't wrapped to a range: both jump by 2π together as the target passes straight above, which looks the same.

### What is used today

`Movement::new` takes the body's size from `width` and `height`. `KinematicsData::new` reads the keys of the leg set, the arm pairs, the limbs and their parts, and `walk_speed`. The sizes and weights of the parts, `sprite`, `connection_point`, `friction` and `balance` are still unused, as are the torso and the head. They are for [kinematics-rework](../todo/kinematics-rework.md), part 2. Nothing calls `solve_limb` yet.

The version before the rework, with a planted foot and a sliding foot, is kept as comments in `game/crates/sim/src/kinematics.rs.disabled`. It isn't compiled.

## Interfaces

- **Reads:** the registries ([data](data.md)), in `KinematicsData::new`, which `Creature::new` calls.
- **Read by:** [movement](movement.md) for the size. `render::player::draw_player` works out the player's place on the canvas and draws nothing.

## Tunables

None.

## Edge cases

- **A body whose key isn't registered** makes `Movement::new` panic, with suggestions. A leg set, arm pair, limb, segment or joint that isn't registered makes `Creature::new` panic, also with suggestions. A torso, head or sprite that isn't registered goes unnoticed, since nothing reads it yet.
- **`game/assets/test/demo/kinematics/main.json`** is never loaded: its type folder is `demo`. It would not parse either: it has no `other_limbs`.
- **`game/assets/soulrend/pose/`** holds poses for the old version. No registry reads them.

## Deferred

None.

## Rationale

None.
