# kinematics

## Summary

Kinematics describe a creature's body as segments and joints, so it can be posed and drawn by inverse kinematics. Each creature's limbs are built from its body's files and posed every update, with legs that step along with its walk. Every creature in the player's scene is drawn, in the order that [main-loop](main-loop.md#the-frame) says.

## Decisions

- The Kinematics format row in [decisions](../decisions.md#decisions).
- The Body sizes row in [decisions](../decisions.md#decisions).
- The Held weapon row in [decisions](../decisions.md#decisions).
- The Player's size row in [decisions](../decisions.md#decisions).
- The Duck row in [decisions](../decisions.md#decisions).
- The Turning row in [decisions](../decisions.md#decisions).
- The Giant's body row in [decisions](../decisions.md#decisions).

## Model

In `data`, what a body is made of. Each refers to the next by key:

- **`KinematicsRegistryData`**: `width` and `height` of the hitbox, `torso`, an optional `head`, `leg_set`, `arm_pairs`, `other_limbs`, and an optional `duck`, `stumble`, `get_up`, `hang` and `climb`, each a [pose](#poses).
- **`TorsoRegistryData`** (`width`, `height`, `vertical_offset`, `weight`, `sprite`), **`HeadRegistryData`** (`width`, `height`, `weight`, `sprite`), **`LegSetRegistryData`** (`legs`, and the numbers of [the walk](#the-walk): `walk_speed`, `friction`, `stride`, `step_height`, `pace_change`), **`ArmPairRegistryData`**.
- **`LimbRegistryData`**: an `upper` and a `lower` segment, a `bend` joint (elbow or knee) and a `connection` joint (hand or foot). A limb's joints are drawn over its segments ([drawing](#drawing)).
- **`SegmentRegistryData`**, **`JointRegistryData`** with `JointBalance`: `Flat` as a foot, `Midpoint` between its segments, or `Controlled` for a hand locked to a weapon.
- **`PoseRegistryData`**: a [pose](#poses). `hips` and `lean` are 0 if left out. `front_hand`, `back_hand`, `weapon`, `front_foot` and `back_foot` are optional.

In `sim`, one creature's state: **`KinematicsData`**, `LegSet`, `ArmPair`, `Limb`, `Segment` and `Joint`. `ArmPair` also has its `weapon`, an optional `HeldWeapon`. They hold:

- keys: `LegSet`, `Limb`, `Segment` and `Joint` each have the key of their registry entry in `registry_data`. The body's own key is `Movement::kinematics_id`;
- the `angle` of each segment and joint ([angles](#angles)), and how much of a segment's length is seen, `shows`: all of it, at 1, except in [a turn](#the-turn);
- `turn`, a `Turn`: how far each group of parts [has turned](#the-turn), its `Sides`, with the way it turns to and the ticks since it began. `is_down` says that [a fallen body's](#in-a-fall) points place it, or a pose that starts from them;
- `pose`, a `PoseBlend`: the [pose](#poses) the creature is in or on its way to, as if it faced right. `now` is a `Pose`: the hips' drop, the lean, the weapon's angle, and how far each hand and foot is held. `to` is the key of the pose it goes to, and `from`, `tick` and `ticks` are the change under way;
- `behind`, how far the body still has to go [over a step](#over-a-step);
- `flinch`, how far a [push](#under-a-push) leans the body, in radians and positive to the right, whichever way it faces;
- `LegSet::footing`, a `Footing`: the [steps](#under-a-push) that catch a push, if any are under way;
- [the walk](#the-walk), in `LegSet`: `current_leg` is the leg that landed last, `time_until_next_leg` is the seconds until the next leg lands, and `pace` is the walk the feet follow, in blocks per second, positive to the right.

Positions aren't stored. They follow from the angles, the pose, the connection points and the registry data.

**`Bend`** (`Left` or `Right`) is the side a limb's knee or elbow goes ([bending a limb](#bending-a-limb)). It isn't part of the state.

**`Facing`** (`Left` or `Right`) is which way a creature [faces](#facing). It is in `Creature::facing`.

## Behaviour

### The files

Each registry type in the [model](#model) is its own file, in its own type folder (`kinematics/`, `torso/`, `limbs/` and so on; the accepted spellings are in `declare_registries!`). A file names the parts it uses by key, so creatures can share parts. A part can't be written inline in another's file. New files are RON ([data](data.md#from-json-to-ron)).

A creature with no head leaves `head` out of its body, and one that can't duck leaves out `duck`. One that leaves out `stumble` keeps its [stance](#poses) while it [stumbles](combat.md#the-states), and one that leaves out `get_up` [gets up](combat.md#getting-up) into its stance.

A pose is a file too, in `poses/`. All its fields can be left out, so one with a wrong name is an error.

Sizes and lengths are in blocks, except those the types give as a fraction of the hitbox.

What each arm pair holds is the creature's own state, not in its body's files, so creatures can share a body and carry different weapons.

The player's body is `soulrend:test`. Its hitbox is 2 blocks wide and 4 tall, so the player doesn't fit under a ceiling three blocks high (the Player's size row in [decisions](../decisions.md#decisions)). The body's torso, head, leg set and arm pair have the same key, each in its own type folder. Its poses are `soulrend:duck`, `soulrend:stumble` and `soulrend:get_up`. Its limbs, segments and joints are under `soulrend:test/`, such as `soulrend:test/arm_left`; both arms share their segments and joints, and so do both legs.

### Angles

The angle of a segment or joint is in radians, clockwise on screen, and measured from the world, not from the part above. At 0 a segment hangs straight down, and a joint's sprite is upright.

A segment of length `l` that starts at `p` ends at `p + l * (-sin(angle), cos(angle))`, since y grows downward.

A new creature hangs straight down until its first update, or until `Creature::stand` poses it standing, in the [stance](#poses) of its weapon if that has one, as it does for a new instance's player. Until then every angle is 0, `current_leg` is 0, `time_until_next_leg` is the leg set's `walk_speed`, `pace` is 0, it is in no pose, and its arms hold no weapon.

When a limb is posed, each joint's angle follows its `JointBalance`: `Flat` is 0, `Midpoint` is the mean of the angles of the limb's two segments, and `Controlled` is the angle of the weapon that the hand holds, or 0 if it holds none. Only a hand of an arm pair can hold one: any other `Controlled` joint is left as it was.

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

A creature faces the way it was last asked to go, by `Actions::direction`, but it doesn't turn during a [move](combat.md#moves), a stumble or a [fall](combat.md#falls), except to [crawl](combat.md#getting-up). So it can turn in the air or against a wall, and it keeps facing the same way while it slides to a stop. A new creature faces right.

Facing changes in the tick of the press, and everything a creature does goes by it from then on: its walk, its strikes, and which way it [parries](combat.md#parries). The body follows ([the turn](#the-turn)).

Knees bend forward and elbows back: facing right, `Facing::knee` is `Bend::Right` and `Facing::elbow` is `Bend::Left`; facing left, the other way round.

### The turn

The body takes `poses.turn` ticks to turn to the way the creature faces, starting in the tick in which that changes. In a side view, a body that turns goes through facing the viewer.

- **Four groups turn, in this order:** the head; the torso, with the legs and `other_limbs`; the arms; the weapon. Each has a side, from 1, to the right, through 0 to -1, to the left. Each starts an eighth of the turn after the one before it, and takes five eighths of it, at an even speed. With 8 ticks that is one tick later each, and 5 ticks.
- **The side multiplies how far forward a group's parts are:** the shoulders from the middle of the hitbox, the hands from their shoulders, and the [lean](#poses). The torso is in the middle already. The head leans by its own side, and stays on its neck.
- **The weapon keeps its length.** Only its direction goes by its side, so one that points up goes round by straight up, and one that points down by straight down.
- **Knees and elbows** go to the side by as much as their group has turned. Halfway they point at the viewer. The thigh and the shin are then seen shorter, by `Segment::shows`, and the leg isn't straightened, so a planted foot stays where it is.
- **The legs** keep their hips and their [walk](#the-walk). A foot that a pose places goes from the front foot's place to the back one's, or the other way.
- **The front arm stays the front one.** As the arms pass the middle, the limb that was at the front becomes the back one, and each takes the other's place. So nothing moves, and the weapon stays in the same hand.
- **A sprite is mirrored** in the tick in which its group passes the middle.
- **A turn back during a turn** starts anew, with the head, from where each group is.
- **Nothing stops a turn.** It goes on during a [move](combat.md#moves), a [stumble](combat.md#the-states), [a fall](#in-a-fall) and [a ledge](#on-a-ledge).
- **Hits** go by the body as it is drawn. A strike can turn the creature in its first tick, so `poses.turn` has to be less than every strike's `startup`, with its weapon's weight. A test checks that for the game's own weapons.
- **With `poses.turn` at 0 or 1** the body turns in the tick of the press.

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

At the player's 9 blocks per second a foot crosses its `stride` in 0.267 s, less than `walk_speed`. It then lifts, and both feet are off the ground for the 0.133 s until the next landing: a run. At 6 blocks per second or less, one foot is always down.

| Situation | Feet |
| --- | --- |
| Standing | Below their hips, with the knees bent |
| Turning | They gather below the hips, then step the other way. The knees follow [the turn](#the-turn) |
| Stopping | The steps shrink as the velocity does |
| Pushing a wall | At rest, since the wall stops the velocity |
| In the air | They gather below the hips, at the bottom of the hitbox |

**`friction`** is how well a foot grips the ground, one number per leg. With the player's numbers, at 9 blocks per second:

| `friction` | On the ground for | Slides over the ground at | Reach each side |
| --- | --- | --- | --- |
| 1 | 0.267 s | 0 | 1.2 blocks |
| 0.5 | 0.4 s | 4.5 blocks/s | 0.9 blocks |
| 0.2 | 0.4 s | 7.2 blocks/s | 0.36 blocks |
| 0 | always | 9 blocks/s | 0: it glides below its hip |

### Arms and other limbs

Without a [pose](#poses), arms and `other_limbs` hang straight down, and bend as elbows do.

### Poses

A pose says how a creature holds its body, on top of all the above. It is a RON file, written for a creature facing right:

| What it sets | How it is measured |
| --- | --- |
| How far the hips are lowered | blocks |
| How far the torso leans | an angle, about the middle of the hips |
| Where each hand is | from its shoulder: blocks forward and up |
| The held weapon's angle | as [a segment's](#angles) |
| Where each foot is, if the pose says so | from where it [rests](#the-walk): blocks forward and up |

A part that a pose leaves out does what it does without one, so the legs go on [walking](#the-walk). Limbs are still [bent](#bending-a-limb) by `solve_limb`. A pose never moves or resizes the hitbox.

- **The lean and the hips.** The torso, the head, the shoulders and `other_limbs` turn with the lean, about the middle of the hips, and go down with the hips. With no legs, they turn about the middle of the torso's bottom edge. The hips themselves only go down. The feet do neither, so the knees bend.
- **Hands and feet** keep to the world's axes, as [angles](#angles) do: forward and up don't turn with the lean, and an arm that the pose leaves out hangs straight down from its shoulder.
- **Front and back.** A pose names its hands and feet `front` and `back`, never left and right. The front one is the one whose `connection_point` is further forward. Other legs than those two go on walking, and any arm pair after the first hangs. Facing left is the exact mirror: the two arms and the two legs swap as well as the offsets, so a swing reaches as far both ways.
- **Turning.** A creature stores its lean and its weapon's angle as if it faced right, and they are turned when they are used, by how far [the turn](#the-turn) is. So a turn takes a blend that is under way with it.
- **Blending.** A pose is blended from the last one by the ends of the limbs, never by their angles, as [between two ticks](#between-two-ticks). The lean and the weapon's angle go the short way round, and clockwise at exactly half a turn. A foot that goes from its walk to a place is part of the way between the two in every tick. A change that is cut short by another goes on from where the body is.
- **How long a blend takes.** A pose has no time of its own. A [move](combat.md#moves) puts each of its key poses at a tick. Any other change, such as [a duck](#the-duck), a [stumble](combat.md#the-states) or the end of a move, takes `poses.blend` ticks. [Getting up](combat.md#getting-up) takes `fall.get_up`.
- **The weapon** is `ArmPair::weapon`, and is [drawn](items.md#a-weapons-sprite) in the front hand. The player's is what is in [the picked hotbar slot](items.md#the-weapon-in-hand). A hand that holds one turns with it, if its joint is `Controlled`. With no pose for the hands, the arms hang and the weapon points straight ahead.
- **The stance.** A weapon's [moveset](combat.md#model) can name a `stance`, a pose for holding it ready. A creature with that weapon is in it whenever it has its balance and is in no move and no duck: standing, walking and in the air. Taking the weapon or putting it down changes the pose in `poses.blend` ticks, but a new instance's player and a new dummy are in it from the start. The axe has one, `soulrend:axe/ready`.
- **Where the parts are** is worked out in `sim`, by `Creature::parts`, since [hits](combat.md#hits) need it, and [drawing](#drawing) reads it from there.

### The duck

The duck is a pose while S is held (`Actions::vertical` at `Down`) on the ground. The body goes down into it in `poses.blend` ticks, and comes up again in as many, to the [stance](#poses) of its weapon if that has one. The body's file names the pose, in `duck`. A body that leaves it out can't duck.

- **What it does.** It lowers the hips, so a high swing passes over the body. No part of the player's duck is as high as the middle of its standing head.
- **The hitbox** stays as it is, so a creature that ducks doesn't fit under a lower roof, and it collides as without the duck.
- **The walk** goes at `movement.duck_walk` of its speed in each tick that S is held and that begins on the ground ([a step](movement.md#a-step)). So the tick of a landing still has the full speed. The tick of a jump tapped with S held has the slower one, though it ends in the air.
- **In the air** there is no duck, and a tick that begins there isn't slowed. S held through a jump ducks on landing.
- **A jump** goes before it: W held with S is `Up`, and a tap on W while S is held jumps too.
- **A move's** poses take its place, and its `walk` the place of the slower walk ([combat](combat.md#moving-during-a-move)). S held through the end of a move ducks then.

### Under a push

A [push](combat.md#push) shows in two ways, on top of the pose and the walk.

**The flinch.** The body leans the way of the push, as a pose's [lean](#poses) does: the torso, the head, the shoulders and `other_limbs`. So one that is hit from the front leans back, and from behind forward, whichever way it faces. It leans by `balance.flinch` for each block per second of the push, but no further than for the largest push that a whole [step](combat.md#the-states) can catch. It is there in the tick after the hit, and goes as the push does. [Hits](combat.md#hits) meet the body where it leans.

**The feet** go by the [state](combat.md#the-states):

| State | Feet |
| --- | --- |
| `Steady` | They go along with the body, which slides over the ground a little. Steps that are under way go on, to the new place |
| `Perturbed` | The foot on the side it is pushed to steps out, to where it will be below its hip once the push is over. Then the others follow. Each takes `balance.step` ticks, and stays where it lands while the body comes to rest over it |
| `Stumbling` | [The walk's](#the-walk) own cycle, at the walk's velocity and the push together, so they take as many steps as it needs |

- **The foot on that side** is the one whose `connection_point` is furthest that way. So the legs don't cross, and a creature hit from the front steps back with its back leg.
- **A catching step** has the curve of the walk's, and lifts as high as one of the walk that goes as far. It is added to the foot's place in the walk or in a pose, so a creature can walk on, or go on with its move, while it catches itself.
- **It is called off** when a wall ends the push, in the air, and when the creature stumbles or falls. The feet then step back below the hips.
- **A new push** starts the steps again, from where the feet are.

### Over a step

The hitbox goes up and down a [one-block step](movement.md#one-block-steps) at once, and its feet with it. The rest of the body follows at `movement.step_rise`, so a step takes it about 6 ticks. Until then `behind` says how far it still is below its place, or above it after a step down, and the hips are lowered by that much more than the pose says, and never by more than a block unless the pose does. So the knees fold on the way up and straighten as the body rises. The view follows the body, not the hitbox ([rendering](rendering.md#the-camera)). [Hits](combat.md#hits) go by the body as it is drawn.

### On a ledge

A creature on [a ledge](movement.md#a-ledge) is in the pose `hang` of its body's file, and goes into it in `poses.blend` ticks. The body hangs lower than its hitbox, so its feet can be in the ground under a ledge of 4 blocks.

- **The front hand** is on the ledge's corner, wherever the pose has it, and the arm bends to reach. So it stays there while the body rises. Its weapon lies on top of the ledge.
- **A climb** goes to the pose `climb`, folded over the ledge, while the hitbox goes up. As it goes over, the hand lets go and the body stands up into its [stance](#poses).
- A body with no `hang` can't hold a ledge. One with no `climb` stays as it hangs until it is up.
- **A light hit** [shakes](movement.md#a-ledge) it: the body leans the way of the push, by `movement.shake_lean`, then swings to and fro one and a half times, less each time, and is still after `movement.shake` ticks. The hand stays on the corner. In a climb the pose waits too.
- After a hit that throws it off, the body goes back to its stance in `poses.blend` ticks, as it falls.
- **A turn** that is under way goes on. The hand goes to the corner all the same, as far as the arm reaches.

### In a fall

In a [fall](combat.md#falls) the body lets go of its pose, and its points say where everything is. They are written as a pose that no file has, from how far the hips are over the bottom of the hitbox to where each hand and foot is, so [hits](combat.md#hits) and drawing read the body as at any other time, and it is averaged [between two ticks](#between-two-ticks) as any pose is. The lean can be anything, up to half a turn either way. There is no walk, no flinch and no catching step.

[A turn](#the-turn) that is under way goes on, but the points have no part in it: only the shoulders, the knees and elbows, and the sprites still show it. A body that turns in [a crawl](combat.md#getting-up) turns like that too. Its two arms change places from the elbow down, so that the front hand stays where it is, with its weapon. That holds the body back a little, by up to a quarter of a block in that tick.

[Getting up](combat.md#getting-up) is a change of pose from there. Hands and feet go straight to where the pose has them, and tiles don't stop them, so a hand can go through the ground on the way.

### Drawing

`Creature::parts` works out where every part of a creature's body is, from back to front: its name, sprite, centre, size and angle, from the hitbox's top-left corner. The weapon is in the list too, with the place of its grip and its angle. The body is the one that its `kinematics_id` names. A part's name, `Part::which`, is `Torso`, `Head`, or `Limb(3, Connection)`: the limb's place among the legs, each pair of arms and the other limbs, from 0, and `Upper`, `Lower`, `Bend` or `Connection`. It stays the same whichever way the creature faces and whatever it holds, which a place in the list doesn't. `draw_creature` draws that list in [the camera's view](rendering.md#the-camera). A sprite is stretched over the whole of its part.

| Part | Where its centre is | Size | Turned by |
| --- | --- | --- | --- |
| Torso | Middle of the hitbox, `vertical_offset` of the hitbox's height further up | `width` x `height` of the hitbox | The lean, of the pose and the [flinch](#under-a-push) together |
| Head | Over the middle of the torso, with its bottom edge on the torso's top edge | `width` x `height` | The lean |
| Upper segment | Halfway between the limb's `connection_point` and the segment's end | `width` across, `length` along | Its [angle](#angles) |
| Lower segment | Halfway between the upper segment's end and its own | `width` across, `length` along | Its angle |
| `bend` joint | The upper segment's end | `width` across, `length` along | Its angle |
| `connection` joint | The lower segment's end | `width` across, `length` along | Its angle |

The places are those with no pose. [A pose](#poses) moves them: the torso, the head and the `connection_point` of arms and other limbs with the lean and the hips, and that of legs with the hips.

Since a joint is centred on the end of its segment, the sole of a foot [at rest](#the-walk) is on the bottom of the hitbox.

**Order**, from back to front: the torso, the head, the legs in the order of `legs`, each arm pair, then `other_limbs`. In a pair, the back arm comes before the front one, and [the weapon](items.md#a-weapons-sprite) is between them, so the front hand closes over its grip. The front limb is the one whose `connection_point` is further forward: facing right, the right arm. A limb is its two segments, then its two joints, and all of it is over the limbs before it.

**Facing** changes which arm is in front, which way the knees and elbows bend, and the sprites, which are drawn for a creature that faces right and mirrored for left (`Part::facing`). In [a turn](#the-turn) each changes as its group passes the middle. The legs keep the order of `legs` both ways, so which leg is on top where they cross isn't mirrored.

**Rounding.** The hitbox's top-left corner is rounded to the nearest whole canvas pixel, once for the whole body, and the parts aren't rounded after that. Each tile is rounded by itself, so a planted foot can be a pixel off from the ground it stands on.

### Between two ticks

`Creature::between(previous, current, t)` is how a creature looks `t` of the way from one [tick](main-loop.md#the-tick) to the next. It is only for drawing, and changes neither of them.

- **The position** is averaged.
- **[The pose](#poses)** is averaged as a blend is: the hips' drop, and the lean and the weapon's angle the short way round.
- **[The flinch](#under-a-push)** and `behind` are averaged.
- **Each limb's end**, measured from its hip or shoulder, is averaged, and the limb is [bent](#bending-a-limb) again to reach it. The angles are never averaged: both can jump by 2π, and a leg that swaps its bend would straighten on the way and push its foot into the ground. A limb whose end hasn't moved keeps its exact angles.
- **[The turn](#the-turn)** is averaged: the side of each group. The front hand goes on from where the front hand was, whichever arm that is.
- **A planted foot** stays where it is, since the body and the foot's place move at opposite speeds. It does while the hips go down too.
- **A hand with a weapon** turns with it.

### What is used today

`Movement::new` takes the body's size from `width` and `height`. `KinematicsData::new` reads the keys of the leg set, the arm pairs, the limbs and their parts, and `walk_speed`. `PoseBlend` reads the pose that it goes to. `KinematicsData::update` reads the leg set's numbers, every `connection_point` but those of other limbs, the `length` of segments and feet, and `balance`. `Creature::parts` reads the torso and the head, every limb's `connection_point`, and every part's sizes and `sprite`, and the weapon's `WeaponType`. [Hits](combat.md#hits) and drawing read what it gives. [Balance](combat.md#push) reads the weights, how high the hips are, how wide the feet stand and the `stride`.

## Interfaces

- **To change the pose:** `PoseBlend::aim`, with the pose's key and how many ticks the change takes. It does nothing if the body already goes there, so it can be asked for in every tick. `PoseBlend::start` always begins a change from where the body is, as a move's key pose does. Then comes `PoseBlend::step` once a tick, before `KinematicsData::update`. What needs the hips or an end reads it from `KinematicsData::held`, and what needs the lean from `KinematicsData::lean`, which adds the flinch.
- **To show a push:** `KinematicsData::flinch`, and `LegSet::catch`, `stop_catching` and `follow_push`, before `KinematicsData::update`.
- **Reads:** the registries ([data](data.md)), in `KinematicsData::new`, which `Creature::new` calls, in `KinematicsData::update`, and in `PoseBlend::aim`, `PoseBlend::start` and `PoseBlend::step`.
- **Each update:** `Creature::update` moves the creature, sets `facing`, moves the turn on, moves the pose on towards a move's next key pose, that of a stumble or of getting up, the duck, the weapon's stance or no pose, then calls `KinematicsData::update` with the horizontal velocity (0 in the air), the hitbox's height, `facing` and the time step. `Creature::face` sets the facing and the whole body at once, for a creature that starts that way. The duck and a move slow the walk, and nothing else here changes [movement](movement.md). A creature that stumbles gives the walk its velocity and its push together ([under a push](#under-a-push)). For one that has [fallen](#in-a-fall), it calls `KinematicsData::lay` instead.
- **Read by:** [movement](movement.md) for the size. `render::creature::draw_creature`, which [draws](#drawing) what `Creature::parts` gives and changes nothing.

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| `walk_speed` | the leg set | Time between one foot landing and the next | s |
| `friction` | the leg set, one per leg | How well a foot grips the ground | 0 to 1 |
| `stride` | the leg set | The most ground a foot covers in one step | blocks |
| `step_height` | the leg set | How high a foot lifts in a full stride | blocks |
| `pace_change` | the leg set | How fast the feet take up a new speed | blocks/s² |
| `poses.blend` | [the params file](data.md#the-params-file) | How long a change of [pose](#poses) takes outside a move | ticks |
| `poses.turn` | same | How long [the turn](#the-turn) of the whole body takes. Less than the `startup` of every strike | ticks |

The player's leg set is `game/assets/soulrend/legs/test.ron`. The body's sizes are in the files beside it ([the files](#the-files)), and how deep its duck is in `game/assets/soulrend/poses/duck.ron`. `balance.flinch` and `balance.step` are in [combat](combat.md#tunables). How fast a duck walks is in [movement](movement.md#tunables).

## Edge cases

- **A leg set with no legs** is left alone by the update.
- **`friction` shorter than `legs`:** the legs left out grip, as at 1. Extra values are ignored.
- **`walk_speed`, `stride` and `pace_change` must be more than 0.** At a `walk_speed` of 0 the update would never end. The game doesn't check; a test does, for every leg set in `game/assets/`.
- **A `stride` longer than the leg reaches** leaves the leg straight towards the foot's place.
- **A knee can go below the ground** if the leg is long for the height of its hip, and it is then drawn over the tiles. Without a pose, the player's can't: with a thigh straight down, the lowest corner of the knee's sprite is at most 41 canvas pixels below the hip, and the ground is 51 below it. In a duck the hips are lower: standing still, nothing goes into the ground, but in the walk the trailing knee does for most of each step, by up to 5 canvas pixels.
- **A long step** can pass several landings in one update. Play never has one: its steps are all one [tick](main-loop.md#the-tick).
- **A knee or an elbow can jump** as a fallen body [gets up](combat.md#getting-up), by up to 1.9 blocks in one tick, when its foot or hand passes close to the hip or shoulder and the limb turns round. It was so in 1 of 8,635 falls in `duel`, and in about 1 of 100 that began in any tick of a walk or a swing.
- **A weapon that points almost straight ahead** has no way to go round by, so most of its turn is in one or two ticks. No stance has one: only one with no [moveset](combat.md#model), or on a ledge.
- **A fall in the first half of a turn** puts the shoulders on the side that they are seen on, and the hands stay. The points of the shoulders are already where a turned body has them, so an arm can look too short to reach for a few ticks.
- **A body whose key isn't registered** makes `Movement::new` panic, with suggestions. A leg set, arm pair, limb, segment or joint that isn't registered makes `Creature::new` panic, also with suggestions. A pose that isn't registered panics when a creature first goes to it. A torso or head that isn't registered makes `Creature::parts` panic, and a sprite `draw_creature`, the first time the body is drawn.

## Deferred

- **The legs in the air** gather below the hips [for now](#the-walk). To be revised: a jump holds the same pose as standing.
- **A giant's turn** **(planned)** is an action (the Turning row in [decisions](../decisions.md#decisions)), and is in [general-giant-walking](../todo/general-giant-walking.md). [turning](../notes/turning.md#giants) has a proposal.
- **A stumble after a parry** looked mostly frozen, or heavily slowed, to the owner on 2026-12-26. Nothing about it is decided. Once the body has caught itself, it holds the pose `soulrend:stumble` until [the parry's `stumble`](combat.md#parries) is over.

## Rationale

The player covers 3.6 blocks in one `walk_speed`. To stay planted until the next one lands, a foot would have to reach 1.8 blocks to each side, and the leg reaches 1.3 along the ground. So a foot has to slide, step faster, or leave the ground early. Leaving early keeps both the player's speed and `walk_speed`, and a gripping foot never slides.

The player's `stride` of 2.4 takes 1.2 blocks to each side, close to all the leg reaches. It makes the steps long, and still leaves the knee a little bent as the foot lands. `walk_speed` is 0.4 s for slower steps.

The player's hips are high enough that each half of a standing leg is 44° from vertical. With lower hips it stood in a crouch. Shorter legs would also stand straighter, but they reach less far, so the steps would be shorter.

`friction` could have been drag, with 1 for a leg dragged behind. Grip is what the word means, and it covers a limp and a shuffle.

Why the body turns part by part, and what else was considered, is in [turning](../notes/turning.md#how-the-body-turns).

The player's duck lowers the hips by 0.6 blocks and leans by 0.5, so that a thrust at the middle of a standing head passes over. The knee goes into the ground only a little, and only while walking. Lowering them by 0.4 and by 0.9 was considered too, and a rule that keeps knees above the ground, which would make a planted foot slide.

### The version before the rework

It was deleted once the player was drawn, since nothing used it. It had three things that the rework began without. The first is [back](#poses), and a [push](combat.md#push) and [hits](combat.md#hits) now do what the other two were for:

- blending between poses (`transition_to`), with a standing, a walking and a prone pose;
- knockback on the head, the torso or a single limb (`apply_impulse_force`);
- finding which part a point hits (`find_intersecting_segment`).

Commit `217a0bf` still has it, commented out: `git show 217a0bf:game/crates/sim/src/kinematics.rs.disabled`. The poses are in `game/assets/soulrend/pose/` there (`standing.json`, `walking.json` and `prone.json`), and a body that never loaded is `game/assets/test/demo/kinematics/main.json`.
