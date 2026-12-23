# kinematics

## Summary

Kinematics describe a creature's body as segments and joints, so it can be posed and drawn by inverse kinematics. The system is partway through a rework: each creature's limbs are built from its body's files and posed every update, with legs that step along with its walk, and nothing draws them yet.

## Decisions

- The Kinematics format row in [decisions](../decisions.md#decisions).
- The Body sizes row in [decisions](../decisions.md#decisions).
- The Held weapon row in [decisions](../decisions.md#decisions).

## Model

In `data`, what a body is made of. Each refers to the next by key:

- **`KinematicsRegistryData`**: `width` and `height` of the hitbox, `torso`, an optional `head`, `leg_set`, `arm_pairs`, `other_limbs`.
- **`TorsoRegistryData`**, **`HeadRegistryData`** (`width`, `height`, `weight`, `sprite`), **`LegSetRegistryData`** (`legs`, and the numbers of [the walk](#the-walk): `walk_speed`, `friction`, `stride`, `step_height`, `pace_change`), **`ArmPairRegistryData`**.
- **`LimbRegistryData`**: an `upper` and a `lower` segment, a `bend` joint (elbow or knee) and a `connection` joint (hand or foot). Joints are drawn over segments.
- **`SegmentRegistryData`**, **`JointRegistryData`** with `JointBalance`: `Flat` as a foot, `Midpoint` between its segments, or `Controlled` for a hand locked to a weapon.

In `sim`, one creature's state: **`KinematicsData`**, `LegSet`, `ArmPair`, `Limb`, `Segment` and `Joint`. `ArmPair` also has its `weapon`, an optional `HeldWeapon`. They hold:

- keys: `LegSet`, `Limb`, `Segment` and `Joint` each have the key of their registry entry in `registry_data`. The body's own key is `Movement::kinematics_id`;
- the `angle` of each segment and joint ([angles](#angles));
- [the walk](#the-walk), in `LegSet`: `current_leg` is the leg that landed last, `time_until_next_leg` is the seconds until the next leg lands, and `pace` is the walk the feet follow, in blocks per second, positive to the right.

Positions aren't stored. They follow from the angles, the connection points and the registry data.

**`Bend`** (`Left` or `Right`) is the side a limb's knee or elbow goes ([bending a limb](#bending-a-limb)). It isn't part of the state.

**`Facing`** (`Left` or `Right`) is which way a creature [faces](#facing). It is in `Creature::facing`.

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

A new creature hangs straight down until its first update: every angle is 0, `current_leg` is 0, `time_until_next_leg` is the leg set's `walk_speed`, `pace` is 0, and its arms hold no weapon.

When a limb is posed, each joint's angle follows its `JointBalance`: `Flat` is 0, `Midpoint` is the mean of the angles of the limb's two segments, and `Controlled` is left as it was.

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

### Facing

A creature faces the way it was last asked to go, by `Actions::direction`. So it can turn in the air or against a wall, and it keeps facing the same way while it slides to a stop. A new creature faces right.

Knees bend forward and elbows back: facing right, `Facing::knee` is `Bend::Right` and `Facing::elbow` is `Bend::Left`; facing left, the other way round. The bend swaps at once on a turn.

### The walk

Each update works out where every foot is, measured from its own hip, and [bends the leg](#bending-a-limb) to reach it. No foot's place in the world is stored.

**At rest**, a foot is straight below its hip with its sole on the bottom of the hitbox. The limb ends at the middle of the foot, so that end is `(1 - connection_point.1) * height - length / 2` below the hip, with the hitbox's `height` and the foot joint's `length`.

**`pace`** moves towards the creature's horizontal velocity on the ground, and towards 0 in the air, by at most `pace_change * dt`. Starting, stopping, turning and jumping all go through it, so no foot jumps.

**The cycle.** One leg lands every `walk_speed` seconds, in the order of `legs`, so with `n` legs each leg's cycle is `n * walk_speed`. A leg's `age` is the time since it last landed. When both `pace` and the velocity are 0 the cycle goes back to its start, so every walk starts the same way: leg 0 goes forward, and the next leg lifts.

**A foot's place**, from where it rests. `back = |pace| * friction` is how fast the ground carries the foot back past the body.

- It is on the ground for `contact = min(cycle / 2, stride / back)`, and covers `half = back * contact / 2` on each side of its hip.
- On the ground (`age < contact`): `half - back * age` forward, with no lift.
- In the air: with `s = (age - contact) / (cycle - contact)`, it is `-half + 2 * half * s² * (3 - 2 * s)` forward, and lifted by `step_height * (2 * half / stride) * sin(π * s)`.

Forward is the way `pace` points. `half` shrinks with `pace`, so a slow walk takes small, low steps.

At the player's 7 blocks per second a foot crosses its `stride` in 0.086 s, less than half of `walk_speed`. It then lifts, and both feet are off the ground until the next landing: a run. At 3 blocks per second or less, one foot is always down.

| Situation | Feet |
| --- | --- |
| Standing | Below their hips, with the knees bent |
| Turning | They gather below the hips, then step the other way |
| Stopping | The steps shrink as the velocity does |
| Pushing a wall | At rest, since the wall stops the velocity |
| In the air | They gather below the hips, at the bottom of the hitbox |

**`friction`** is how well a foot grips the ground, one number per leg. With the player's numbers, at 7 blocks per second:

| `friction` | On the ground for | Slides over the ground at | Reach each side |
| --- | --- | --- | --- |
| 1 | 0.086 s | 0 | 0.3 blocks |
| 0.5 | 0.171 s | 3.5 blocks/s | 0.3 blocks |
| 0.2 | 0.2 s | 5.6 blocks/s | 0.14 blocks |
| 0 | always | 7 blocks/s | 0: it glides below its hip |

What the walk should look like is still open: the choices above are the recommended answers to the [open questions in kinematics-rework](../todo/kinematics-rework.md#open-questions).

### Arms and other limbs

Arms and `other_limbs` hang straight down, and bend as elbows do.

### What is used today


`Movement::new` takes the body's size from `width` and `height`. `KinematicsData::new` reads the keys of the leg set, the arm pairs, the limbs and their parts, and `walk_speed`. `KinematicsData::update` reads the leg set's numbers, the legs' `connection_point`, the `length` of segments and feet, and `balance`. Widths, weights and `sprite` are still unused, as are the torso and the head. They are for [kinematics-rework](../todo/kinematics-rework.md), part 2.

The version before the rework, with a planted foot and a sliding foot, is kept as comments in `game/crates/sim/src/kinematics.rs.disabled`. It isn't compiled.

## Interfaces

- **Reads:** the registries ([data](data.md)), in `KinematicsData::new`, which `Creature::new` calls, and in `KinematicsData::update`.
- **Each update:** `Creature::update` moves the creature, sets `facing`, then calls `KinematicsData::update` with the horizontal velocity (0 in the air), the hitbox's height, `facing` and the time step. Nothing here changes [movement](movement.md).
- **Read by:** [movement](movement.md) for the size. `render::player::draw_player` works out the player's place on the canvas and draws nothing.

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| `walk_speed` | the leg set | Time between one foot landing and the next | s |
| `friction` | the leg set, one per leg | How well a foot grips the ground | 0 to 1 |
| `stride` | the leg set | The most ground a foot covers in one step | blocks |
| `step_height` | the leg set | How high a foot lifts in a full stride | blocks |
| `pace_change` | the leg set | How fast the feet take up a new speed | blocks/s² |

The player's leg set is `game/assets/soulrend/legs/test.ron`. The body's sizes are in the files beside it ([the files](#the-files)).

## Edge cases

- **A leg set with no legs** is left alone by the update.
- **`friction` shorter than `legs`:** the legs left out grip, as at 1. Extra values are ignored.
- **`walk_speed`, `stride` and `pace_change` must be more than 0.** At a `walk_speed` of 0 the update would never end. The game doesn't check; a test does, for every leg set in `game/assets/`.
- **A `stride` longer than the leg reaches** leaves the leg straight towards the foot's place.
- **A long frame** can pass several landings in one update.
- **A body whose key isn't registered** makes `Movement::new` panic, with suggestions. A leg set, arm pair, limb, segment or joint that isn't registered makes `Creature::new` panic, also with suggestions. A torso, head or sprite that isn't registered goes unnoticed, since nothing reads it yet.
- **`game/assets/test/demo/kinematics/main.json`** is never loaded: its type folder is `demo`. It would not parse either: it has no `other_limbs`.
- **`game/assets/soulrend/pose/`** holds poses for the old version. No registry reads them.

## Deferred

None.

## Rationale

The player covers 1.4 blocks in one `walk_speed`, and a leg reaches only about 0.4 blocks to each side. So a foot can't stay planted until the next one lands: it has to slide, step much faster, or leave the ground early. Leaving early keeps both the player's speed and `walk_speed`, and a gripping foot never slides.
