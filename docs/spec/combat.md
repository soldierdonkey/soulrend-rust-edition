# combat

## Summary

Creatures fight with moves, which are data files. Where the weapon goes, the rules of a parry and one number for balance decide what comes of a move. Stamina limits how many can come in a row.

So far there is a dummy to fight, which can swing back, the axe's overhead swing, which takes `hp` from whom it hits and pushes them off their balance, and costs its owner some balance if it misses, and the axe's parry, which stops a swing and pushes the attacker off balance. A sword has a quicker slash and parry of its own. What no row in [decisions](../decisions.md#decisions) covers, names included, was worked out as it was built. The owner has played it, but hasn't settled it.

## Decisions

- The Parries row in [decisions](../decisions.md#decisions).
- The Parried strikes row in [decisions](../decisions.md#decisions).
- The Parry lines row in [decisions](../decisions.md#decisions).
- The Knockback row in [decisions](../decisions.md#decisions).
- The Pushed into a wall row in [decisions](../decisions.md#decisions).
- The Falls row in [decisions](../decisions.md#decisions).
- The Getting up row in [decisions](../decisions.md#decisions).
- The Hits on a fallen creature row in [decisions](../decisions.md#decisions).
- The Creature weight row in [decisions](../decisions.md#decisions).
- The Length of a stumble row in [decisions](../decisions.md#decisions).
- The Cause of a stumble row in [decisions](../decisions.md#decisions).
- The A hit soon after a miss row in [decisions](../decisions.md#decisions).
- The Moving during a move row in [decisions](../decisions.md#decisions).
- The Flight during a move row in [decisions](../decisions.md#decisions).
- The Player's swings row in [decisions](../decisions.md#decisions).
- The Stamina row in [decisions](../decisions.md#decisions).
- The Fight buttons row in [decisions](../decisions.md#decisions).
- The At 0 `hp` row in [decisions](../decisions.md#decisions).
- The Swinging dummy row in [decisions](../decisions.md#decisions).
- The Physics row in [decisions](../decisions.md#decisions).
- The Tick row in [decisions](../decisions.md#decisions).

## Model

In `data`:

- **`MoveRegistryData`**: one [move](#moves), with its `MoveKind` and its `KeyPose`s.
- **`MovesetRegistryData`**: a weapon's `strikes` and `parries`, each a list of move keys, and an optional `stance` ([poses](kinematics.md#poses)). A weapon names its moveset in `WeaponType::moveset`, and one with no moves leaves that out.

In `sim`:

| Belongs to | What |
| --- | --- |
| Every creature (`Creature`) | `hp` and `max_hp`, its maximum. A [hit](#hits) takes `hp` |
| | `stamina` and `max_stamina`, how many ticks it takes until some comes back (`stamina_pause`), and whether a press in the last tick found none left (`is_refused`) ([stamina](#stamina)) |
| | What it is asked for this tick (`Actions`) |
| | The weapon it holds |
| | Its [pose](kinematics.md#poses) |
| | The move it is in (`CurrentMove`): its key, its tick, the `weight_index` of the weapon it began with, and what became of its strike: where the weapon's edge has been (`swept`), each [hit](#hits) (`hits`): the creature, the part and the move's tick, and whether it was parried (`is_parried`). And what met its own parry (`met`): the creature, the parry's tick, and what [the rules](#parries) said |
| | Its balance (`Balance`): its [`push`](#push), its [state](#the-states), and what that state needs to know of its last pushes: whether one of them was a hit (`was_hit`), how long a stumble from them lasts at least by the [parries](#parries) among them (`stumble`), and in the air whether any came since it left the ground, and what the push would be without the hits among them (`Flight`) |
| | Its body while it is down (`Fallen`): the points of a [limp](#falls) one, each with its place and its velocity, or the place it [gets up](#getting-up) to |
| The player only (`Player`) | The inventory and the picked slot |
| | That `hp` stops at 1 |
| The dummy only (`Dummy`) | That it gets up with full `hp`, and how often it asks for a strike (`swings_every`) |

An `Instance` holds its creatures in a fixed order, the player first: `player`, then `dummies`. `Instance::creatures` gives them all, and a place in that order stands for one creature. All of this is plain data in them, so `Instance`'s comparison, [the digest](headless-render.md#the-digest) and [replays](debug-tools.md#replays) cover it.

Two creatures can hit each other only in the same world and scene, and none hits itself.

## Behaviour

### The hitbox leads

The hitbox is in charge of where a creature is. Walking, jumping and [tile collision](movement.md#collision) work as without combat, and a pose never moves or resizes the hitbox. A [push](#push) moves it. Physics never drives a creature on its feet. Only in a [fall](#falls) the hitbox follows the body.

### A tick

Each tick goes in this order:

1. Each creature in turn, the player first, takes its `Actions`, starts a move or goes on with one, moves by its walk and its push, and is posed. One that meets a [wall](#push) too fast falls here. One that is down goes where [its body](#falls) does, or gets up.
2. Every strike in its `active` phase is swept against every other creature, all of them where step 1 left them. A strike that meets one is [parried](#parries) or is a [hit](#hits).
3. All hits are applied together, and with them the parries, and what each strike that ended with nothing hit does to [its owner](#hits): first the hits take `hp`, then all of them add to `push`. Then each creature's [state](#the-states) is read once, from its `push` and from the hits in it.

So two swings can land in the same tick, and the order of the creatures never matters. What several hits take from one creature, and how they push it, is added up from the smallest to the largest, since sums in another order can round differently.

A push given in one tick first moves the creature in the next, and first shows then.

### Moves

A move is a RON file. Every field is needed:

| Field | What it is |
| --- | --- |
| `kind` | A strike or a parry, such as `Strike(damage: 20.0, own_push: 100.0, line: High)` or `Parry(ticks: (3, 8), lines: [High, Mid], stumble: 40)`. What only one of the two has is in it, so a parry can't have `damage` |
| `damage` | The `hp` that a [hit](#hits) takes, for a `weight_index` of 1. At 0 it takes none |
| `own_push` | What a [miss](#hits) does to its owner's balance, for a `weight_index` of 1. A positive one pushes the way it faces, a negative one back |
| `line` | Where a strike comes in: `High`, `Mid` or `Low` ([parries](#parries)) |
| `ticks` | The first and the last tick in which a parry works. Both are in `active` |
| `lines` | The lines that a parry covers, one or more |
| `stumble` | How long a stumble that a parry causes lasts at least, in ticks, for a `weight_index` of 1. At 0 it lasts as any other ([parries](#parries)) |
| `cost` | The [stamina](#stamina) that it takes, for a `weight_index` of 1. At 0 it takes none |
| `startup`, `active`, `recovery` | How long each phase is, in ticks. `active` is never 0, nor is a strike's `startup`: in its first tick a move can still turn the creature, and the weapon would sweep from the other side of its body |
| `walk` | How much of the walk speed is left in each phase, from 0 to 1, such as `(0.4, 0.0, 0.2)` ([moving during a move](#moving-during-a-move)) |
| `push` | How hard it pushes, for a `weight_index` of 1: a strike, the creature it hits; a parry, the attacker ([push](#push)) |
| `reach` | How much of a [step](#the-states) can catch the owner in each phase, from 0 to 1 |
| `poses` | Key [poses](kinematics.md#poses), each a `tick` and the `pose` that the body is in at the end of it, in the order of their ticks |

The weapon turns the short way round from one key pose to the next, so two in a row are less than half a turn apart. [The check](data.md#the-check) finds what doesn't fit.

How a move goes:

- **The buttons.** The left mouse button asks for a strike and the right one for a parry. Each is a press in `Actions` ([keys](main-loop.md#the-tick)).
- **Ticks** count from 1, the tick that got the press. A move with a `startup` of 10 and an `active` of 4 is active in ticks 11 to 14. Key poses and a parry's ticks count the same way.
- **The weapon's `weight_index`** multiplies every tick number of the move, its `cost`, its `damage`, its `push` and its `own_push`. So a heavier weapon is slower and hits harder, and damage times speed stays the same ([items](items.md#model)). At 1 the move is as written.
- **Rounding.** What is scaled and rounded, a half up, is the last tick of each phase, not the phase's length, so a key pose on that tick stays on it. A phase that isn't 0 lasts at least one tick, and a key pose stays in its phase. If two key poses come to one tick, the later one counts. A parry works from the tick after `first - 1`, scaled, to `last`, scaled, and in one tick at least. So one that starts to work with its phase does so at any weight. Its `stumble` is scaled and rounded by itself, and can be longer than the move.
- **From one key pose to the next** the body [blends](kinematics.md#poses) for the ticks between them, and from wherever it is to the first. After the last it holds that pose.
- **Facing** is locked from the first tick to the last, so the body never flips in mid-swing. A held A or D still turns it in the first. The body is then still on [its way round](kinematics.md#the-turn), and is there before a strike's `active` ticks. A parry can work before that.
- **It can't be cancelled.** A press during a move is dropped, and so is picking another hotbar slot. In a stumble or a fall every press is dropped too. A key still held counts again once the move, the stumble or the fall is over: a held W then jumps.
- **Several presses in one tick:** picking a slot comes first. Then a parry goes before a strike, and either goes before a jump. A press that starts nothing stops nothing: a parry with a weapon that has none lets a strike start, and a jump. So does a press for which there is [no stamina](#stamina), but then no other move starts.
- **The weapon** stays the one the move began with, even if the inventory changes under it.
- **It ends** with its last tick. In the next one another can start. If none does, the body goes to the pose it has without a move, in `poses.blend` ticks: [the duck](kinematics.md#the-duck) if S is held, or [the stance](kinematics.md#poses) of its weapon. The axe's last key pose is its stance, so nothing moves then.
- **A stumble or a fall ends it too.** It goes as the next tick begins, so what it hit in its last tick still shows. Only a fall at a [wall](#push) ends it at once.
- **With no weapon,** or a weapon with no moveset, nothing starts, and so with no [stamina](#stamina) left.
- **A moveset's** `strikes` and `parries` are lists, so that there can be more later. For now the first of each is used.

### Stamina

Strikes and parries take stamina from every creature that starts one, the dummy too. Nothing else does: walking, jumping, ducking and [the ledge climb](movement.md#a-ledge) are free.

- **What it takes** is the move's `cost` times the weapon's `weight_index`, in the tick of the press, whatever comes of the move. Of the 100 that a creature has:

| | Iron axe | Iron sword |
| --- | --- | --- |
| Swing | 25.5 | 12 |
| Parry | 10.5 | 10 |

- **Any stamina that is left is enough.** The move starts and takes it to 0 at the least. So nobody has to count, and the last swing is never lost.
- **At 0 nothing starts.** The press is dropped, `is_refused` is set for that tick, and the player's [bar](menus.md#the-bars-in-play) flashes. A jump in the same tick still starts. A dummy that has none for its swing doesn't turn for it either.
- **It comes back** at `player.attributes.stamina_regen`, up to the maximum, once `player.attributes.stamina_pause` ticks have gone by since the end of the last move, its `recovery` included. A stumble or a fall that ends the move counts as its end. After that it comes back whatever the creature does, in the air, in a stumble and while it is down too. Another move starts the pause again.
- **In a row,** the axe swings four times and the sword nine. From 0, all of it is back 195 ticks after the last move, a little over three seconds.

### Moving during a move

On the ground, the walk goes towards the phase's `walk` times the walk speed, the way that is held. It changes by `friction` and not at once, so a swing out of a run carries on a little. The creature keeps facing the locked way, even if it walks backwards. With a `walk` of 0 a move roots its owner.

No jump can start until the move ends.

**A light weapon** swings quickly and on the move, and a heavy one is slower and roots its owner (the Player's swings row in [decisions](../decisions.md#decisions)). By their files, with each weapon's `weight_index`:

| | Iron axe | Iron sword |
| --- | --- | --- |
| Swing | `soulrend:axe/overhead`, 69 ticks | `soulrend:sword/slash`, 30 ticks |
| The blow | ticks 31 to 36 | ticks 11 to 14 |
| Walk before, in and after the blow | 0.4, 0, 0.2 | 0.6, 0.3, 0.6 |
| Where it comes in | `High` | `Mid` |
| A hit on one who stands | 30 `hp`, and a step back | 13 `hp`, and a slide of half a block with no step |
| A miss | A step forward | A lean |
| Parry | 18 ticks, of which 4 to 12 work | 14 ticks, of which 2 to 9 work |
| What a parry does to an axe's owner in the blow | A stumble of at least 60 ticks | One of at least 36 |

A slash started soon after a parry still knocks the attacker down. Why these values, is in [scale-and-movement](../notes/scale-and-movement.md#the-players-own-attacks).

A move begun in the air keeps its flight: `walk` counts for nothing there, and the horizontal speed stays as it was, whatever is held. A wall still stops it.

Whether the creature is on the ground is read as each tick begins, as for the duck. So a move begun in the air goes by its phase's `walk` from the tick after it lands, and one begun on the ground that goes off a ledge keeps the speed it left with.

A move's poses take the place of a [duck](kinematics.md#the-duck), and its `walk` the place of the duck's slower walk.

### Hits

In each tick of the `active` phase, the weapon's [edge](items.md#model) sweeps the area between where it was in the last tick and where it is now. In the first active tick, that is from where it was at the end of `startup`. Between two ticks the grip goes straight and the weapon turns the short way round, much as it is [drawn](kinematics.md#between-two-ticks). The whole area counts, so a fast swing can't skip a thin part.

- **What is hit.** A creature is hit if the area meets one of its parts as they are posed this tick: the torso, the head, a segment or a joint. The hitbox doesn't count, and neither does the weapon in its hand. So ducking or leaning out of the way works because the body isn't there.
- **Which part.** The one met earliest along the sweep. If several are met at once, it is the one drawn last. Parts met within a thousandth of a tick are met at once, so that rounding doesn't choose between a hand and the arm that it is flush with.
- **Once.** A swing hits each creature at most once.
- **Tiles** don't stop a weapon.
- **What it does.** A hit takes `hp`: the move's `damage` times the weapon's `weight_index`. It adds to the target's [`push`](#push), the way the attacker faces.
- **At 0 `hp`.** `hp` never goes below 0. The player's stops at 1. A dummy at 0 falls, however small the push, and has full `hp` once it is up. It can still be hit meanwhile. One that fell with `hp` left keeps what it has.
- **A miss** is a strike whose `active` phase ends with nothing hit. In the last tick of that phase its `own_push` is added to its owner's [`push`](#push): a positive one goes the way the owner faces. An `own_push` of 0 is no push. A strike that hit anything in its swing, even a creature that lies, costs nothing. Neither does one that was [parried](#parries).

### Parries

For each strike that would hit a creature in a parry, these rules are checked in this order. It is parried if all of them hold, and is an ordinary hit if any doesn't. The first that fails is the result (`ParryResult`), which [the state dump](headless-render.md#the-state-dump) has, so a missed parry can be explained:

1. The defender is in the working ticks of its parry, its `ticks` (or `NotWorking`).
2. The defender faces the attacker: the middle of the attacker's hitbox is on the side the defender faces, or level with the middle of its own (or `FacesAway`). A body that is still [turning](kinematics.md#the-turn) doesn't matter: what counts is the way it faces.
3. The parry covers the strike's `line` (or `LineNotCovered`). One that it doesn't cover has to be jumped, ducked or stepped away from.

The weapons don't have to touch. Where both creatures are after their own part of [the tick](#a-tick) counts.

A parry stops every strike that passes, in each of its working ticks, and one that doesn't pass still hits. It works the same in the air. It gives its owner no push, and one that meets nothing costs only its ticks: a creature hit in those that don't work is pushed off its balance by the `reach` of that phase, as in any move. A held A or D turns the creature in the first tick, so holding away from the attacker makes the parry fail.

A parried strike does no damage and doesn't count as a miss. It is spent: it hits nothing in later ticks. In the same tick, it still hits the creatures that didn't parry it.

The attacker takes the parry's `push`, the way the defender faces, and [the states](#the-states) say what comes of it. Either it flinches or steps and its move goes on into `recovery`, or it stumbles and its move ends. The push counts as from its own swing, so a parry alone never makes it fall, except [into a wall](#push). A hit does, while it stumbles or in the tick the stumble would begin.

A stumble that a parry causes lasts at least the parry's `stumble`, counted from the tick in which it begins. So a strike started soon after the blow still meets the attacker in it and makes it fall. If two parries cause one, the longer counts. An attacker that only flinches or steps isn't held, and every other stumble lasts as long as [the states](#the-states) say.

### Push

In a side view, balance is one number for each creature. It counts what hits and swings add, and never walking or jumping, so moving about costs nothing.

- **`push`** is in blocks per second, positive to the right. A hit adds the number in the move's file, times the weapon's `weight_index`, divided by the weight of the creature that takes it. So does a [miss](#hits), with its `own_push` and the weight of its owner, and a [parry](#parries), with its own `push` and `weight_index` and the weight of the attacker. It is never more than 60, at which a creature moves a block in a tick, so that it can't pass through a tile.
- **Weight** is the sum of the weights of the torso, the head, and every segment and joint. What the creature holds or wears doesn't count. The player's is 65.
- **It dies away** on the ground, as `e^(-ωt)`. `ω` is `√(gravity / h)`, and `h` is how high the hips are above the ground when the body stands, from its files. A pose doesn't change `h`. Below 0.02 blocks per second `push` becomes 0, so a creature comes fully to rest.
- **How far it carries the creature** on the ground is `push / ω` in all. Each tick there moves it by the `push` before the tick less the `push` after it, divided by `ω`, so the ticks add up to exactly that. The player's `h` is 1.6 blocks and its `ω` 6.66 per second, so a push of 4 carries it 0.6 blocks. A hit of the axe is one of 9.9, and carries it 1.5. A miss of the axe is one of 5.9, and carries its owner 0.88.
- **In the air** it doesn't die away, since there are no feet to brake it. Each tick moves the creature by `push` times the tick's length. So the axe's hit carries a creature about 8 blocks if it comes at the start of a jump, and a miss in a jump its owner up to 1.2.
- **Whether it is on the ground** is read as the tick begins, as for the walk. So in the tick that it jumps or goes off a ledge the push still dies away, and in the tick that it lands it doesn't yet.
- **With the walk.** It is kept apart from the walk's velocity, which goes by the keys. The hitbox moves by the two together, in one move on x, so [collision](movement.md#collision) sees their sum.
- **At a wall,** whichever of the two leads into the wall becomes 0, and the other stays. If `push` leads into it and is `balance.wall_speed` or more, the creature falls, whatever pushed it, a parry included. The walk's speed doesn't count. What is compared is the push as the tick began, before it dies away in it. It falls at once, in the first part of [the tick](#a-tick), and its move ends there: it neither sweeps a strike nor parries in that tick, and the strike it broke off isn't a [miss](#hits). A miss of the axe is over 5 as it begins, so right against a wall it makes its owner fall. A [step of one block](movement.md#one-block-steps) isn't a wall: a push carries a creature up and down it.
- **Off a ledge.** A push carries a creature over an edge as a walk does. Creatures still don't push each other.
- **How it looks** is in [kinematics](kinematics.md#under-a-push): the body leans, and the feet step.

### The states

The axe's own miss is a step. A heavier one makes a stumble, and so does the axe's parry of an axe's blow.

```mermaid
stateDiagram-v2
    [*] --> Steady
    Steady --> Perturbed: beyond the feet
    Perturbed --> Steady: within the feet again
    Steady --> Stumbling: beyond a step, by its own swing or a parry
    Perturbed --> Stumbling: beyond a step, by its own swing or a parry
    Stumbling --> Steady: caught itself
    Steady --> Falling: beyond a step, by a hit
    Perturbed --> Falling: beyond a step, by a hit
    Stumbling --> Falling: any hit
    Falling --> GettingUp: has lain, and has room
    GettingUp --> Steady: is up
    GettingUp --> Falling: any hit
```

From any state in which it is on its feet, a [wall](#push) at `balance.wall_speed` or more makes a fall, and so does a dummy's `hp` at 0. A hit in the tick a stumble would begin makes one too, whatever the sum of the pushes.

The state follows from how far the push would still carry the creature on the ground, `d = |push| / ω`, against two distances from the body's files. A hit can count for more, as said below. A larger body is harder to unbalance.

- **The feet** reach from the middle of the hitbox to the outer edge of the outermost foot, as the body stands.
- **A step** reaches half a [`stride`](kinematics.md#the-walk) further, times the `reach` of the move's phase. Outside a move, it is all of that half.

| State | `d` | For the player | What happens |
| --- | --- | --- | --- |
| `Steady` | Within the feet | Up to 0.738 blocks, a push of 4.9 | It flinches. It can do everything, and a move goes on |
| `Perturbed` | Within a step | Up to 1.938 blocks, a push of 12.9 | One foot steps to catch it. It can do everything, and a move goes on |
| `Stumbling` | Beyond a step, by its own swing or a parry | | Its move ends. It steps until it has caught itself, in its body's pose `stumble`. Its `Actions` are ignored, and its walk stops by `friction` |
| `Falling` | Beyond a step, by a hit | | Its move ends, and it [falls](#falls) and lies. Its `Actions` are ignored, but for a [crawl](#getting-up) |
| `GettingUp` | | | It [gets up](#getting-up). Its `Actions` are ignored |

- **It gets worse** only when a push is added, or on landing. A later phase with a shorter `reach` doesn't make a stumble by itself.
- **It gets better** only once `d` is at most `balance.leave` times the feet, so a state doesn't flicker.
- **What pushed it** is every push of that tick. If one of them was a hit, they count as a hit.
- **A hit on a `Stumbling` creature** makes it fall, however small it is and from whichever side. So a missed heavy swing is a real opening. By the sum alone, a hit from the front would cancel the push of the missed swing and steady the creature.
- **A hit in the tick a stumble would begin** makes it fall too: if its own swing or a parry would have made it stumble without the hit, the hit doesn't cancel that.
- **A hit after a miss** counts at least as much as it would alone: the state is read from the sum of the pushes, or from the tick's hits by themselves, whichever gives the greater `d`. So the push of a creature's own miss never softens a hit from the front, and neither does what is left of an earlier hit. The body still moves by the sum, so it can fall nearly on the spot, and a [wall](#push) meets only the sum. Hits from two sides in one tick still cancel. On a landing with no push since the ground, only the sum is left to read.
- **A stumble ends,** in a tick with no hit, once `d` is at most `balance.leave` times the feet, but not before the move it ended would have been over, nor before the `stumble` of a [parry](#parries) that caused it.
- **In the air** there are no feet to stand on: a push is added, and the state stays as it is. It is read on landing, where the creature is after its move, and every push since the creature left the ground counts as that tick's. If there was none, what pushed it is every push of the last tick that had one. So a hit in the tick that it leaves the ground waits for the landing, and one in the tick that it lands counts at once. A wall in the air that ends a push leaves nothing of it to judge, but for a hit on a `Stumbling` creature: that still makes it fall as it lands. A wall and a dummy's `hp` at 0 don't wait for the landing.
- **On a ledge** a light hit only shakes the creature, and adds nothing to `push` ([a ledge](movement.md#a-ledge)).
- **Walking, turning, jumping and landing** add no push, so they never leave `Steady`.

### Falls

A creature that falls lets go of its pose. From the next tick on its body is limp (`Limp`), a small simulation of our own, until it [gets up](#getting-up):

- **The points.** The body is a point at each knee, elbow, foot and hand, one at the middle of the hips and at each shoulder, one for the head, eight around the edge of the torso, and one at the tip of a held weapon. Each is a small box with a weight, both from the body's files. Gravity pulls them down.
- **The lengths.** Every segment and the weapon keep their length, and the hips, the torso, the head and the shoulders keep their shape between them. Knees and elbows can't bend the wrong way, which is decided by the way the creature faces, and a limb folds to about a third of its length at most. All of this is put right eight times in a tick, so a length can be a little off while a tile holds a joint back.
- **Tiles** stop the points. At the end of a tick no point's box is ever further than 0.01 blocks in a solid tile. What is between two points isn't stopped, so an arm can lie across the corner of a tile. Limbs pass through each other and through other creatures.
- **It goes over.** While something of the body touches the ground, a torso that isn't lying is turned about the hips by `fall.topple`, the way the body was pushed. With no push, that is the way it leans, and if it doesn't lean, backwards. One that is held up on that side, as by a step, goes over the other way. One that stands on its head is turned onto its side. Without this, a body would come to rest sitting on its wide torso.
- **On the ground,** what slides over it is stopped by `fall.friction`, and what touches it loses `fall.drag` of its speed in each tick, the whole of the hips, torso and head together. Every point also loses a twentieth of its speed in each tick, and none is faster than 60 blocks per second.
- **The start.** Every point starts where the body is posed, with the creature's velocity, its walk and its push together, the new hit's included. The points of the part that was hit get that hit's push once more, so the body turns about it. A fall at a wall starts with the push the creature had when it reached the wall. A pose can have a hand or a weapon in a wall: its points start in front of it.
- **The hitbox** follows the body. It keeps its size, tiles don't stop it, and [the movement step](movement.md#a-step) doesn't run. The hips are in it from side to side where a standing body has them, and its bottom is at the lowest place of the body, its weapon left out. So a body that lies on flat ground keeps the hitbox on the ground, and the camera, which follows it as always, at its height. The creature's velocity is the mean of its points', and it counts as on the ground if anything of it, its weapon included, touches some.
- **The push** goes into the points, so [`push`](#push) is 0 from the tick after the fall starts. Nothing else a creature does or is asked for has any effect while it is down, but for [a crawl](#getting-up): it neither walks, jumps, turns nor strikes, and its picks are dropped.

### Getting up

- **When it lies.** A body lies once its hips, torso and head have moved slower than 1 block per second for 3 ticks in a row, on the ground, and in any case once it has been on the ground for `fall.settle` ticks, however it still moves. Its limbs can go on sinking while it lies.
- **The wait.** It lies for `fall.wait` ticks. Only ticks in which it lies count, so time in the air doesn't.
- **Room.** Then it gets up as soon as there is room: a place for the whole hitbox that is clear of solid tiles, on the ground under the body, at most two blocks below it. The middle of the hips has to be in that place, or at most 0.6 blocks beside it, so there is never a wall between the two. It is centred on the hips, or flush with a tile beside or above them, and the nearest one counts. Where there is no such place, as for a body that hangs from a ledge by an arm or by its axe, it can be in the air: the body lets go, gets up and falls on its feet.
- **How it gets up.** In `fall.get_up` ticks the body goes from how it lies to its pose `get_up`, and the hitbox to that place. Then the creature is `Steady`, with no push and no speed, and goes on to its stance as from any [pose](kinematics.md#poses).
- **How long it is down.** On flat ground that is `fall.settle`, `fall.wait` and `fall.get_up` together at most, and the ticks in which a tumbling body is off the ground, seldom more than 10. In play it is mostly 57 and hardly ever more than 62. An axe hits again 64 to 69 ticks after a hit, so one attacker hardly ever finds a creature still down. If it were much longer, they could hold it there.
- **Without room** it stays down, and can crawl. While the player holds A or D, the hips, torso and head go that way at `fall.crawl_speed` and drag the limbs along, which hold them back a little: with 4.0 the player crawls at about 3 blocks per second. The creature turns that way. It gets up as soon as there is room, and with no key held it lies still. If it crawls over an edge it falls, and below it gets up or crawls on with no new wait. But it slides across a hole that is narrower than it is long, such as one two blocks wide. While it crawls, a place in the air counts only if something holds it there, so it doesn't get up beside the edge.
- **A creature with no input** crawls towards the nearest place it can stand, counted in columns of tiles from that of its hips. If two are as near, it is the way it faces. It looks along the ground, down every drop, up no step, and through no gap lower than its hitbox is wide, which is about how high it lies. A solid tile in the way ends the search, and so does the map's end. With no room either way it stays where it is.
- **A hit** on a creature that isn't up yet, one that is getting up included, takes `hp`, pushes the body as at the start of a fall, and starts the wait again. One that crawls stops for it. A hit that pushes nothing does too.

### The dummy

A second creature with the player's body, `soulrend:test`, and no mind: its `Actions` ask for nothing but the swings below, and for the way out if it lies where it has [no room to get up](#getting-up). Its `max_hp` is the player's, `player.attributes.max_hp`, and it starts with full `hp` and [stamina](#stamina). It has no inventory: its scene says where it stands, which way it faces, what it holds and whether it swings (`DummyStart`).

It is only in [test scenes](debug-tools.md#test-scenes), so the fight is played with `--test-scene`. It stands across from the player and faces it. In the scenes `dummy` and `brink` it stands, with nothing in its hand, and in `crawl` it starts [down](#falls) in a gap two blocks high.

In the scene `shaft` it stands below a ledge with a sword, to hit who hangs there, and swings as often as in the two that follow. In the scenes `duel` and `pen` it holds an axe and starts the same swing every 120 ticks, so that being hit and parrying can be practised and tested. It asks for a strike in each tick whose number 120 divides. A tick's number is the `tick` of [a state dump](headless-render.md#the-state-dump) after it, so the first swing starts in tick 120. If the dummy can't act then, the strike is dropped like any press, and the next comes 120 ticks later. The 120 is a constant beside the scenes. That leaves it 6 ticks in which stamina comes back, about 4 points of the 25 that a swing takes, so it is nearly out after a few swings. It always has a little left, and never misses one. Each miss takes the dummy a step forward, so the map of `duel` is long, with a wall at each end. `pen` is small instead: a wall is close behind one of the two, and a ledge behind the other.

As it starts a swing, it turns to face the player: to the side of its own middle on which the middle of the player's hitbox is, where both are as the tick begins. If the two are level, it stays as it faces. It turns on the spot, as [any body does](kinematics.md#the-turn), and doesn't walk. From then on its [facing is locked](#moves), as in any swing, so the player can still walk through it. If it can't act in that tick it doesn't turn either, and if the player is in another scene it swings the way it faces. At any other time it turns only in a crawl, and so does a dummy that doesn't swing.

## Interfaces

- **`CurrentMove`** (`Creature::current_move`): the move, its `phase` in this tick, and whether it `is_over`. It is there from its first tick until the tick after its last begins, so whatever comes after the creatures' own part of a tick still sees it in its last one. `Creature::is_in_a_move` says whether it has ticks left.
- **`Schedule`**: when each phase and key pose of a move comes with a weapon's weight, how much of the walk is left in a tick, what a hit in it takes, and whether a parry works in it.
- **`Balance`** (`Creature::balance`): the push and the state. `Creature::can_act` says whether a creature does what it is asked for in the next tick: it is in no move with ticks left, and neither stumbles nor is down. `Balance::is_down` says whether it has fallen and isn't up yet.
- **`Fallen`** (`Creature::fallen`): the body of a creature that is down, a `Limp` or on its way up. `None` for one that is up.
- **`Stability`**: what a body's files say about its balance: its weight, `ω`, its feet and its step.
- **`EdgePlace`**: where a weapon's edge is on the map, and `way`, the places it goes through to another.
- **Reads:** the `Actions` of every creature; the registries of moves, movesets, items and bodies ([data](data.md)); `SceneMap`; [the params](data.md#the-params-file).
- **Writes:** the instance's creatures only, inside [`sim::step`](main-loop.md#the-tick).
- **Moves the hitbox** by a push, through [movement](movement.md#a-step), which moves it by the walk.
- **Is given** where the posed parts are, by [kinematics](kinematics.md#drawing), and which stretch of the weapon is its edge, by [items](items.md#model).
- **Gives** [kinematics](kinematics.md#under-a-push) how far a push leans the body, and when and where the feet step to catch it.
- **Shown by** [the overlay](debug-tools.md#the-overlay) and [the state dump](headless-render.md#the-state-dump).
- **Thread:** the main one, as everything else.

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| A move's fields | its file, in `game/assets/soulrend/moves/` | [Moves](#moves) | ticks; points for `damage` and `cost`; weight x blocks/s for `push` and `own_push`; fractions for `walk` and `reach` |
| `player.attributes.max_stamina` | [the params file](data.md#the-params-file) | The most [stamina](#stamina) of every creature | points |
| `player.attributes.stamina_regen` | same | How fast it comes back | points/s |
| `player.attributes.stamina_pause` | same | How long after a move none comes back | ticks |
| `weight_index`, `length`, `edge` | a weapon's file ([items](items.md#model)) | How slow and hard its moves are, and how far and with which stretch it hits | the last two in blocks and fractions |
| `balance.leave` | [the params file](data.md#the-params-file) | How far inside a boundary a state gets better | fraction |
| `balance.wall_speed` | same | The least push into a wall that makes a fall | blocks/s |
| `balance.step` | same | How long each foot takes to step out and catch the creature | ticks |
| `balance.flinch` | same | How far the torso leans for each block per second of push | rad per block/s |
| `fall.wait` | same | How long a body lies before it gets up | ticks |
| `fall.get_up` | same | How long it takes to get up | ticks |
| `fall.settle` | same | How long a limp body is on the ground, at most, before it counts as lying | ticks |
| `fall.friction` | same | How fast what slides over the ground in a fall stops | blocks/s² |
| `fall.drag` | same | How much of its speed what touches the ground in a fall loses in each tick | fraction |
| `fall.topple` | same | How hard a torso that isn't lying is turned over | rad/s² |
| `fall.crawl_speed` | same | How fast the torso of a crawling body goes | blocks/s |

## Edge cases

- **A body with no legs** stands on its hitbox: its feet reach half the hitbox's width, its `h` is half the height, and it has no step.
- **A `gravity` of 0 or less** has nothing to pull a body down to its feet: its `ω` is 0, a push never dies away, and any push is beyond a step.
- **A parry with a `push` of 0** stops the strike and pushes nobody.
- **Hits that cancel** in one tick, from two sides, leave the creature `Steady`. For the state, a hit and the creature's own push don't cancel ([the states](#the-states)). The body still moves by their sum.
- **A limb that crosses the place the edge has just left,** in the tick it moves, could be missed. A walk alone is too slow for that: it moves the player 0.15 blocks in a tick, and the player's thinnest part is 0.38 blocks thick. With a push on top, or a limb that swings, it can happen.
- **A fallen body past the map's end** falls for ever, as a standing one does. The player can crawl there, as they can walk there. The search for a way out stops at a hole with no bottom, so a dummy lies still at one that a held key can take the player across.
- **A way out that is wrong** is possible for a body that lies across tiles of two heights, since only the column of its hips is looked at. It then crawls against what stops it.
- **With a `gravity` of 0 or less** a body that falls comes to no ground, and never gets up.
- **A limb or a weapon that a tile holds** away from its body can stay stretched at rest, by up to its own length. It hardly ever happens. The limb is drawn as long as ever, towards where its end is.
- **A click on a screen open over play** is the screen's and never a strike, even if it closes the screen. So is one in the frame in which E closes the screen.
- **A move that a wrong file gives** key poses out of order, or past its end, only blends oddly. A move, a moveset or a pose that isn't registered panics when it is first used.
- **A mouse button pressed in play and let go on a screen** that was opened meanwhile is both a strike and a click there.
- **The digest leaves out the tick,** so two instances with a swinging dummy can have the same digest and swing at different times.

## Deferred

**(planned)** Giants, which are fought a limb at a time beside enemies the player's size, and the stamina that holding on to one costs. What is settled is in the Stamina row and the rows from Kinds of enemy to Turning in [decisions](../decisions.md#decisions), and the reasoning is in [giants](../notes/giants.md). Their todos start with [general-giant-arm](../todo/general-giant-arm.md), and the first enemy the player's size is in [general-first-enemy](../todo/general-first-enemy.md).

Left out of the first fight, for later: picking between several parry moves, enemies that decide, dodges and rolls, more moves and follow-ups, wounds to single limbs of creatures that aren't giants, learning an enemy's moves, bodies that aren't humanoid, a hitbox that shrinks in a duck, and sound.

The owner played the fight on 2026-12-26, and said this of it. Nothing about it is decided:

- **The time to press a parry** looks fine, and may be made longer later. In the axe's file that means a longer `active`, with the last of its `ticks` and the last two key poses moved by as much.
- **Getting up** is maybe slightly too fast. `fall.wait` and `fall.get_up` set it, and [how long a creature may be down](#getting-up) limits both.
- **The crawl** looks like sliding, which is fine since it should be rare.

## Rationale

- **Parries by rules,** and not by weapons that touch: contact needs weapons and arms that are simulated all the time, and in a side view they would clash by accident. A rule is also easier to learn, so the player can see why a parry failed.
- **A parry pushes,** and doesn't always make a stumble: a heavy attacker resists it with no special case.
- **Our own falls,** and not a physics library or authored falls: the state is plain data, which replays and the digest need, and authored falls look wrong on the ledges and walls that a push sends bodies to.
- **The hitbox leads,** and no force drives the body. The design follows the owner's other project, *A Tally of Those Who Died*, where one does. Here the walk reaches its speed at once, and a force would make platforming slow to answer.
- **A push moves the hitbox,** and doesn't only pose the body, or move it only in a stumble or a fall. What is seen then matches the rule, and ledges and walls matter in a fight.
- **The weapon decides which lines a parry covers,** and not the mouse, and a parry doesn't cover every line just by being one. So strikes are told apart from the start, and there is room for more parries to pick from. In a side view a horizontal slash can't be told from a thrust, so strikes are overheads, thrusts, rising cuts and sweeps.
- **A move slows the walk,** and neither stops it nor leaves it free: a swing is a commitment without a dead stop, and a move can still root its owner. In the air A and D do nothing, for the same commitment.
- **A stumble lasts as long as the move it ended,** at least: a heavy miss never frees its owner sooner, and the move's file sets the opening. By balance alone, the stumble that the axe's parry makes would be over after 10 ticks, where the swing it ends has 36 left.
- **A parry's file has a least time for its stumble,** so that a parry is the best opening there is, with time to see it and answer. Without one the axe's next hit came after the stumble. A strike kept pressed during the parry would need a click too fast to be an answer, and a longer `recovery` for the overhead would slow the player's own swing.
- **A hit alone never makes a stumble.** So a stumble always means that its owner made a mistake, and always means "strike now".
- **A miss never softens a hit.** A hit in the `recovery` then always does the same, so the player can see why it happened.
- **Everyone pays stamina, and it comes back quickly after a pause.** One rule holds for both sides of a duel, and stopping to breathe is a choice. A steady return, and stamina for the player alone, were considered.
- **The swinging dummy turns** as it starts a swing. One that never turned got stuck facing away from the player, and a second scene, the mirror of `duel`, would have been needed to practise both sides.
