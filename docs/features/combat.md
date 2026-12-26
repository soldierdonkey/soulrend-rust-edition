# combat

Moves, hits, parries, balance and falls. A limp body can fall, but no creature has one yet: the plan is in [the todo](../todo/general-first-fight.md). Behaviour is in the spec: [combat](../spec/combat.md).

## Files

- `game/crates/sim/src/dummy.rs`: `Dummy`, a creature with no mind, and `DummyStart`, how a scene's starts
- `game/crates/sim/src/dummy/tests.rs`: its tests
- `game/crates/data/src/moves.rs`: `MoveRegistryData` and `MovesetRegistryData`, the types of a move's and a moveset's file
- `game/crates/data/src/moves/tests.rs`: their tests
- `game/crates/sim/src/combat.rs`: `CurrentMove`, the move a creature is in, `Schedule`, when each part of one comes, `find_blows`, what the strikes of a tick meet, how hard they hit and what the rules of a parry say of them, and `find_misses`, what those that meet nothing do to their owners
- `game/crates/sim/src/combat/tests.rs`: their tests
- `game/crates/sim/src/combat/sweep.rs`: `EdgePlace`, where a weapon's edge is, and `first_part`, the part of a body that it meets first on its way
- `game/crates/sim/src/combat/sweep/tests.rs`: their tests
- `game/crates/game/tests/scripts/axe_overhead.ron`: a script that walks up to the dummy and swings
- `game/crates/sim/src/balance.rs`: `Balance`, a creature's `push` and its state of balance, and `Stability`, what its body's files say about them
- `game/crates/sim/src/balance/tests.rs`: their tests
- `game/crates/sim/src/fall.rs`: `Limp`, a body that falls by its points, and `Shape`, what those are for a creature's body
- `game/crates/sim/src/fall/tests.rs`: their tests
- `game/assets/soulrend/movesets/`: the movesets
- `game/assets/soulrend/moves/`: the moves, in a folder for each moveset
- `game/assets/soulrend/poses/axe/`: the poses of the axe's moves (poses belong to [kinematics](kinematics.md))
- `game/crates/data/src/items/weapons.rs`: `WeaponType`, whose `moveset` names a weapon's moveset (it belongs to [items](items.md))

`Creature`, what every creature has, belongs to [movement](movement.md), poses to [kinematics](kinematics.md), and the weapon in hand to [items](items.md).

## How it works

`Dummy` is a struct around a `Creature`, as `Player` is, with room for what only a dummy has. A `TestScene` names its dummy's `DummyStart` ([debug-tools](debug-tools.md)), `Instance::in_test_scene` makes it, and `Instance::dummies` holds it ([world](world.md)). Nothing adds or removes one after the start. A dummy with a `swings_every` asks for a strike in each tick which that number divides: `sim::step` calls `Dummy::ask` before the creatures act, with the `tick` that the step ends with. It sets `strike` in every tick, so nothing has to take the press back. In the tick in which a swing starts, `ask` also sets `facing` to the player's side, by `Creature::side_of`. It asks for no direction, so the dummy doesn't walk. A dummy without `swings_every` keeps the `Actions` it has, so a test can give it some. To see a dummy, and then one that swings, in the tick in which its axe comes down:

```
$ cargo run -q -- --headless --test-scene dummy --hold right --overlay --out target/headless/dummy.png
$ cargo run -q -- --headless --test-scene duel --ticks 153 --overlay --out target/headless/duel.png
```

Code that is about every creature goes over `Instance::creatures`, and `sim::step` updates them all by the same `Creature::update` ([main-loop](main-loop.md)). A new field that any creature can have goes in `Creature`, where comparing two instances and the digest cover it by themselves. One that only the dummy or the player has goes in that struct.

A creature's move is `Creature::current_move`. `Creature::update` starts with `next_move`, which counts its tick up, or drops one that is over and starts the one that the `Actions` ask for, from the moveset of the weapon in hand. Then the `Schedule` gives what the tick needs: `walk` for `Movement::update`, as a `Walk::InMove`, and `next_pose` for `PoseBlend::start`. A `Schedule` takes the move's data itself, so a test can give it a move that no file has. While the move has ticks left, `Player::take_in_hand` and `hold_picked` return at once, by `Creature::can_act`, which keeps its weapon.

Outside a move, `rest_pose` gives the pose of a stumble or a fall, the duck, or the `stance` of the moveset, which `PoseBlend::aim` is asked for in every tick, so a change of weapon changes the pose by itself. To see an axe without one, take the line out of `game/assets/soulrend/movesets/axe.ron`.

To see the axe's swing, at its 32nd tick (add `--overlay` for the area it has swept, and what it hit from the 33rd on):

```
$ cargo run -q -- --headless --script crates/game/tests/scripts/axe_overhead.ron --every 1
$ mkdir -p target/headless
$ sed 's/ticks: 90/ticks: 42/' crates/game/tests/scripts/axe_overhead.ron > target/headless/swing.ron
$ cargo run -q -- --headless --script target/headless/swing.ron --out target/headless/swing.png
```

In a strike's active ticks, and in the one before them, `Creature::update` ends by adding the `EdgePlace` of its weapon to `CurrentMove::swept`. Once every creature has acted, `sim::step` does the rest. `CurrentMove::strike` gives what a strike sweeps in this tick, from the last place to this one, its damage and its push, and in its last active tick its `own_push`. `CurrentMove::guard` gives the `Guard` of a creature in a parry: whether that works in this tick, the lines it covers and its push. `land` finds what comes of them, and changes nothing yet: `find_blows` tries each strike against every other creature, and asks the rules of a parry (`ask`) where that has a `Guard`. A `Blow` is one strike that met one creature, with what the rules said, and it `is_hit` unless they said `Parried`. `find_misses` gives the `own_push` of the strikes that have met nobody, now or earlier in their move. Then `apply` takes the `hp` of the hits, lets each creature `settle` its pushes, those of the parries among its own, and adds each `Hit` to its attacker's move, which is how a swing knows whom it has already hit. It marks a parried strike in its move (`is_parried`), which `find_blows` and `find_misses` then skip, and adds what the rules said to the defender's move (`met`). All of this goes when the move does. At the end, `Dummy::recover` gives a dummy that got up at 0 its `hp` back. What a later step adds to a hit goes in `Strike` and `Blow`, beside `damage`.

`first_part` finds what an edge meets on its way from one `EdgePlace` to another. `EdgePlace::way` cuts a turn into pieces small enough for the edge's ends to go straight in each. In a piece, two shapes that meet do so with a corner of one on the other, so `touch` solves for three things: when an end of the edge enters the box (`entry`), when the edge passes over a corner of it (`pass`), and whether they touch at the start. It takes no samples, so how thin a part is and how fast the weapon goes don't matter. The times of all parts are compared, and of those within `AT_ONCE` of the first the last in `Creature::parts` is the one hit. Nothing there knows a facing: what it is given is already mirrored.

`Balance` is what a creature remembers of its pushes: the `push` itself, the state, whether one of the last pushes was a hit, and, in the air, what has pushed it since it left the ground (`Flight`). It knows no creature and no map. `slide` is the push's part of a move and lets it die away, `stop_at_wall` ends it, and `settle` adds the pushes of a tick and reads the state once. What the body adds is handed in as a `Stability`, plain numbers that a test can make up, so a light and a heavy creature need no two bodies. `Stability::of` works them out from the body's files, only for a creature that is pushed, since it looks up every part.

`Creature` has a `Balance`, and uses it at both ends of a tick:

- `Creature::go`, in `update`, calls `slide`, gives the speed to `Movement::update`, and calls `stop_at_wall` if the push led into the wall that stopped it. Then it shows the push in the body: the `flinch`, and the catching steps ([kinematics](kinematics.md#how-it-works)).
- `Creature::settle`, called by `apply`, takes two lists, the pushes of the `hits` and the creature's `own`, since only a hit can make a fall, and a hit counts at least as much as it would alone. It divides them by the creature's weight, asks its move for the `reach` and the ticks left, and calls `Balance::settle`. That reads the state from `push`, or from the hits by themselves if they carry further: they are what `push` has beyond `without_hits`. If it leaves the creature `Perturbed`, its feet start to step.

A move that a stumble or a fall ends goes in the next `update`, so what it hit still shows for a tick. A creature that can't act gets `Walk::InMove(0.0)`, which lets its walk run out, starts no jump and keeps a flight. `Creature::can_act` is what `Player::take_in_hand` and `hold_picked` go by.

To see the axe's parry, in the tick in which the dummy's blow meets it, and what the rules say of it (`met`). The line for the parry in a script is `(tick: 146, actions: (parry: true))`:

```
$ mkdir -p target/headless
$ echo '(version: 1, scene: "duel", ticks: 152, inputs: [(tick: 1, actions: (direction: Right)), (tick: 13, actions: ()), (tick: 146, actions: (parry: true))])' > target/headless/parry.ron
$ cargo run -q -- --headless --script target/headless/parry.ron --overlay --out target/headless/parry.png
```

To add a move:

1. Write its key poses in `game/assets/soulrend/poses/<moveset>/`, for a creature that faces right.
2. Write the move in `game/assets/soulrend/moves/<moveset>/`, with [the fields it needs](../spec/combat.md#moves), and its ticks for a `weight_index` of 1.
3. Name it in its moveset's `strikes` or `parries`, and the moveset in the weapon's `moveset`.
4. Run `cargo run -- --check assets`.

## Config / tunables

The values are in the files, and only there. The planned ones are in [the spec](../spec/combat.md#tunables).

| Key | File | Effect |
| --- | --- | --- |
| `startup`, `active`, `recovery` | a move's own file, such as `game/assets/soulrend/moves/axe/overhead.ron` | How long each phase is, in ticks |
| `walk` | the same | How much of the walk speed is left in each phase |
| `push` | the same | How hard it pushes, before the weapon's weight and that of the creature that takes it |
| `reach` | the same | How much of a step can catch its owner in each phase |
| `own_push` | a strike's own file | What a miss does to its owner's balance, before the weapon's weight and its owner's |
| `line` | a strike's own file | Where it comes in, which a parry has to cover |
| `ticks`, `lines` | a parry's own file | In which ticks it works, and the lines it covers |
| `poses` | a move's own file | Which pose the body is in at which tick |
| `damage` | a strike's own file | The `hp` a hit takes, before the weapon's weight |
| `balance.leave` | `game/assets/config/params.ron` | How well within its feet a creature has to be to be steady again |
| `balance.wall_speed` | the same | The least push into a wall that makes a fall |
| `balance.flinch` | the same | How far a body leans for a push |
| `balance.step` | the same | How many ticks each foot takes to step out and catch the body |
| `fall.wait` | the same | How many ticks a fallen creature lies |
| `fall.settle` | the same | How many ticks a limp body is on the ground, at most, before it counts as lying |
| `fall.friction` | the same | How fast what slides over the ground stops |
| `fall.drag` | the same | How much of its speed what touches the ground loses in each tick |
| `fall.topple` | the same | How hard a torso that sits up is turned over |
| `edge` | a weapon's own file ([items](items.md#config--tunables)) | Which stretch of it hits |
| `stance` | a moveset's own file, such as `game/assets/soulrend/movesets/axe.ron` | The pose for holding the weapon outside a move |

## Tests

- `game/crates/data/src/moves/tests.rs`: a move and a moveset from text, what is an error in one, where each phase ends, and that all that the axe names is registered.
- `game/crates/data/src/check/tests.rs`: each thing that [the check](../spec/data.md#the-check) finds in a weapon, a moveset and a move.
- `combat/tests.rs`: in which ticks a parry works, at four weights, tick by tick, and that it guards by those and not by its phase. From a parry that works, each rule failing alone, from each side, and of several the first; one that is level with its attacker; and that a parried strike meets nobody later and is no miss. How a weapon's weight scales phases, key poses, damage and pushes, on moves made in the test; which phase a tick is in, and the `walk` and `reach` it has; in which tick each key pose is started; in which ticks a strike sweeps, and from where; that only its last active tick has an `own_push`; which strikes are a miss, and which way each pushes; and whom a strike made in the test hits: not its owner, not one in another scene or world, and not one that it has hit already.
- `combat/sweep/tests.rs`: when an edge touches a box, against numbers worked out by hand; 10,000 random fast swings, each past a box a thousandth of a block thick; random swings against points along the edge; touches at the end of a tick, and corners at the very end of the edge; which part of a standing body is met first from each side, and of several at once; a high thrust that hits a standing head and misses a duck; and that the target's weapon and the place on the map don't matter. The sweeps and the poses are made in the test.
- `balance/tests.rs`: on numbers made in the test: how far a push carries on the ground and in the air; each state from the others, at its boundary and past it, by a hit and by an own push; that any hit on a stumbling creature makes it fall, and one in the tick a stumble would begin; that a miss never softens a hit, in its tick, in any later one and in the air, and that hits from two sides cancel only in one tick; how long a step, a stumble and a fall last; that a stumble's ticks count in the air too; what waits for a landing; walls, slow and fast, and one in the air after a hit on a stumbling creature; no `hp`; that the order of the pushes doesn't matter; and values that could give a NaN. And that `Stability::of` the player's body comes from its files.
- `fall/tests.rs`: 200 falls in random terrain, from any pose, at up to a block in a tick and hit again on the way: no point ends a tick in a tile, and every body comes to rest. Bodies that rest on flat ground, on and against a step, and below a ledge. That each length holds and each knee and elbow stays on its side; which way a body goes over, that it ends lying, and that one held up by a step goes over the other way; that the part that is hit goes first; that a body posed with its axe in a wall starts clear of it; that what is drawn is where the points are; that the order of the hits doesn't matter; that a hit wakes a body at rest; and bodies with no legs, no arms or a third arm, no gravity, and pushes past any limit. They use poses and the axe from the files, and values made for tests.
- `game/crates/sim/src/creature/tests.rs`: the axe's strike and its parry, facing each way: their ticks and phases, that the body is in each key pose at its tick, that the two facings mirror each other, the locked facing, keys held through them, that neither starts during the other, what goes first, and that nothing is left over. Of the strike, the slowed walk and the flight, that the axe swings forward and stays out of the ground, and that `swept` is where the axe was on the map in each tick. That `hp` stops at the least it is given. That a creature knows on which side another is, by the middles of their hitboxes. They read the ticks from the move's file, so tuning it breaks none of them. The two tests of the stance need the axe to have one.
- The same file, on pushes, facing each way: how far a push carries a standing creature, that it leans the way of the push and no further than a limit, that each foot steps once and stays where it lands, and within reach, that nothing is left over, a push within the feet, a new one during a step, a step called off by a jump, a wall and a fall, a ledge, a wall slowly and fast, a push in a jump, and that a creature that catches itself walks, turns, jumps and strikes. In each tick of the axe's strike, what its `reach` leaves. A creature that stumbles or has fallen does nothing it is asked for, whatever is held and pressed, and one that falls at a wall doesn't strike in that tick.
- `game/crates/sim/src/player/tests.rs`: a move, a stumble and a fall keep the weapon and drop picks, and a pick goes before a strike.
- `game/crates/game/src/in_game/tests.rs`: a click swings once, until the move or a stumble ends it, and a recording with a swing plays back the same. In `duel`, a player with the inventory open is hit as one that does nothing.
- `game/crates/game/tests/headless.rs`: the program plays `axe_overhead.ron`, and dumps the move at each tick, up to a miss if the owner's numbers make it one. It parries the dummy in `duel`, by a script written in the test.
- `dummy/tests.rs`: where a new dummy is, its facing, its weapon, its `hp` and its `swings_every`, that it already stands, in which ticks it asks for a strike, and for nothing else, and that it turns to the player only as it starts a swing: not between two, nor if it can't act, nor to one in another scene.
- `game/crates/sim/src/instance/tests.rs`: the order of the creatures.
- `game/crates/sim/src/step/tests.rs`: a dummy in the air falls and keeps its facing, the player and a dummy pass through each other, in `dummy`, each creature stands on the ground of its own scene, and an armed dummy strikes by its own `Actions`. A swing that the dummy can't start is dropped, and the next comes at its usual time. In `duel` it starts one on every beat on which it can act, turning to the player only then, to where they were as the tick began, and hits a player who stands where its swing goes, on either side: the test puts them there by the axe's files, so tuning it breaks none of these. With strikes made in the test: two in one tick both land, the player stops at 1 and a dummy at 0, and all six orders of three dummies, one of which parries, end the same, to the bit, balance included. A hit pushes the way the attacker faces, by the target's weight, and moves it from the next tick on; in `brink`, two hits send the dummy over the edge and into the wall; in a trade both fall, and both hits show for that tick; a dummy at 0 falls and gets up with full `hp`, one with `hp` left keeps it, and the player at 1 doesn't fall. A miss pushes its owner the way it faces, by its own weight, and nobody else; a swing that hits costs nothing, now or earlier in its move; a hit during the stumble of a miss makes a fall, and so does a small one in the tick of a miss that would make a stumble. Walking, turning, jumping, landing and ducking in every test scene never cost balance, and swinging only by a miss. With parries made in the test: the same one makes a light attacker stumble and a heavy one only step, facing each way; a parried strike takes no `hp`, still hits another in its tick, and is spent after it; one parry stops the strike in front and not the one behind; two that parry one strike both push; a hit on the attacker in that tick makes a fall, and so does a wall; in the air the stumble waits for the landing; and one with no push changes nothing. With the axe, facing each way: a swing takes the `hp` once and the next one again, one behind the player's back or in another scene keeps its own, and a dummy's swing hits the player. A miss pushes the player as the files say, never makes a fall in the open, and leaves nothing behind; in each tick from the miss to the end of the swing, the least hit from the front that makes a fall without the miss makes one with it; a fall at a wall in the last active tick isn't one. In `duel`, from each side, the dummy's swing meets every tick of the axe's parry: it is parried in exactly those that the files say work, so in the first and the last and not just outside them. With the button, pressed in each tick from too early to too late, each parry does what the rules say of the tick it was met in, and the dummy goes the way the player faces. A swing after a parry hits. The dummy is put where a swing at nothing went, and back there after a hit, and the damage comes from the files, so tuning the axe breaks none of them.
- `game/crates/sim/src/digest/tests.rs`: a dummy's place, its `hp`, its `swings_every` and its absence each change the digest, and so do where a strike has been, what it has hit, that it was parried, what a parry has met, and each part of a creature's balance.
- `game/crates/sim/src/test_scenes/tests.rs`: a scene's dummy stands on the ground, in view, and faces the player.
- Drawing it is tested in [main-loop](main-loop.md#tests), the overlay in [debug-tools](debug-tools.md#tests), and a dump with it in `game/crates/game/tests/headless.rs`.
- By hand, with `cargo run -- --test-scene dummy`, or `brink` for a ledge and a wall, or `duel` for a dummy that swings back: how the two look together in the window, and how a swing, a hit and being hit feel.

## Changes

- 2026-12-25: added `Limp`, a body that falls by its points, and the `fall` values it goes by. No creature uses it yet: headless runs and pictures were the same before and after, digests included.
- 2026-12-25: a test tells the ticks in which a parry works from its phase, and the test that plays a recording back also passes with an axe twice as heavy. The game is the same.
- 2026-12-25: the right mouse button parries with the axe. Of its 18 ticks, 4 to 12 work, against a blow from the front that comes in `High` or `Mid`. In `duel`, from 0.2 to 1.6 blocks away, a press in the 9 ticks from 3 to 11 before the blow parries it. The player keeps their `hp` and their place, and the dummy stumbles for 36 ticks and goes 0.66 blocks back. The player can act again 7 to 15 ticks after the blow, and a click then hits: 30 `hp` and a step, since the dummy has caught itself by then. Pressed up to 6 ticks too early the player falls, and earlier or too late they step back. So close that the two overlap, the raised axe takes the body out of the blow's way, and it is a miss. Looked at in headless pictures, facing each way: the axe is a level bar over the head by the 3rd tick, unlike the stance and the wind-up. In the tick of the blow a parry looks like a hit. From the next one on the player stays upright and the dummy's arms fly out, where after a hit the player leans away and the dummy bends low over its axe. The blade is drawn through the guard and the head, since weapons don't meet. Runs and pictures with no parry are the same, digests included. All tests pass with 12 other sets of values. Not checked in the running game.
- 2026-12-25: a creature in a parry can stop a strike, by the three rules, and pushes its attacker. No weapon has a parry yet, so nothing a player sees changed: headless runs and pictures were the same before and after, but for the digests, which cover the new `is_parried` and `met`, in the ticks of a move.
- 2026-12-25: a strike has a `line`, and a parry `ticks` and `lines`. The axe's strike comes in `High`. Nothing reads them yet, and no weapon has a parry: headless runs and pictures were the same before and after.
- 2026-12-25: the dummy in `duel` turns to face the player as it starts each swing, all in that one tick. Behind it is no longer safe: it hits a player there as it does one in front, and pushes them to the other side by the same 0.75 blocks. Walking through it in mid-swing still works, since its facing is locked. Played headless in `duel` for 12 minutes by each of 13 made-up players: one who walks to and fro through it, or keeps behind its back, now holds it within 3 blocks of its start, and one who keeps away or only hits it still takes it to an end of the map. Runs in which the player is in front of it at each swing are the same, digests included, and so are the other scenes. Looked at in headless pictures: a hit from each side, one the mirror of the other, and the player walking through it. The turn has no tick in between, as the player's has none, and the wind-up after it shows where the blow will go. Not checked in the running game.
- 2026-12-25: in the new test scene `duel`, the dummy swings back every 120 ticks, and hits and pushes the player by the same rules as the player does it. Its axe takes 30 `hp`. A player who stands, walks, ducks or winds up a swing steps 0.75 blocks back. One in the blow of a swing or after it falls for 60 ticks: 0.72 blocks back at the swing's end, and 0.34 right after a miss. In a jump the push isn't braked, and carries them 3.8 blocks. The fourth hit leaves 1 `hp`, and nothing gives it back. A duck doesn't help against an overhead. Looked at in headless pictures: a miss, and hits on a player who stands, ducks, jumps, swings in the air, has just missed, is late in a swing, has turned away, and has hit the dummy in its wind-up, which doesn't stop its swing. They read well. In a duck, and in a fall from behind, a foot goes a little into the ground while it steps. The other scenes are the same, digests included. Not checked in the running game.
- 2026-12-25: a dummy can ask for a strike at a steady beat, by `swings_every`. No scene has one that does yet, so nothing a player sees changed: headless runs and pictures were the same before and after, but for the digests of runs with a dummy.
- 2026-12-25: a creature's own miss doesn't soften a hit from the front. The axe's hit makes a fall in every tick from the miss to the end of the swing, where in the first 20 of those 34 it made a flinch or a step. The body still moves by the sum of the pushes, so right after the miss it falls 0.31 blocks back and not 0.75. Nothing in play shows it yet, since nobody can hit the player: headless runs and pictures were the same before and after, digests included. All tests pass with an `own_push` of 0, 60, 130, 170, 300 and -80, and with other weights and `reach`. Not looked at in a picture.
- 2026-12-25: a swing that hits nothing costs its owner balance. The axe's miss carries the player 0.44 blocks forward: it leans into it, the front foot steps out, the back one follows, and the swing goes on. It is steady after 5 ticks. In a jump it goes up to 1.3 blocks, and right against a wall it falls. Nothing in play makes a stumble yet: that takes an `own_push` of 139. Looked at in headless pictures: a miss standing, facing each way, walking, in a jump, at a ledge and against a wall, and a stumble, on the flat and off a ledge, with a `gravity` of 10. The blade stays above the ground. Runs and pictures in which no swing misses are the same, digests included. All tests pass with an `own_push` of 0, 60, 130, 170, 300 and -80, and with other weights, a shorter axe, a slower swing and other `balance` values. Not checked in the running game.
- 2026-12-25: a strike has an `own_push`, what a miss does to its owner. The axe's is 100, which its weight makes 150. Nothing reads it yet: headless runs and pictures were the same before and after.
- 2026-12-25: tests say what a stumble does in the air: its ticks count there, and a slow wall doesn't undo a hit on it. The game is the same.
- 2026-12-25: a test of the strike's walk no longer fails when a longer swing leaves more of the walk, which took its player to a wall. Tried with a `recovery` of 40 and a `walk` of (0.8, 0.6, 0.6).
- 2026-12-25: a hit pushes its target off its balance. The axe's hit on a standing dummy moves it 0.75 blocks back: it leans away, one foot steps out to catch it and the other follows, and it is steady after 11 ticks. It falls, for now into a deep hunch for 60 ticks, if a wall stops it early, if it is hit in the blow of its own swing or after it, and at 0 `hp`, after which it has all of it again. No hit makes a stumble. Looked at in headless pictures: a hit from each side, and four in a row with the fall and the getting up. Runs and pictures without a hit differ only in their digests. Not checked in the running game.
- 2026-12-25: added `Balance`, the rules of a push and of the states it makes, and the `balance` and `fall` values. Nothing uses them yet: headless runs and pictures were the same before and after.
- 2026-12-25: a move has a `push` and a `reach`. The axe's strike pushes with 170, which its weight makes 255. Nothing reads them yet: headless runs and pictures were the same before and after.
- 2026-12-25: a swing takes `hp` from each creature that the axe's edge goes through, once. The axe's 30 brings a dummy to 0 in four hits, where it stands on. Nobody moves or is drawn differently: headless pictures were the same before and after, and digests differ only during a strike and after a hit. Not checked in the running game.
- 2026-12-25: added `first_part`, which finds the part of a body that a moving edge meets first. Nothing called it yet.
- 2026-12-25: a strike has a `damage`, and a weapon an `edge`. The axe's strike does 20, which its weight makes 30. Nothing read them yet: headless runs and pictures were the same before and after.
- 2026-12-25: a test of the strike's walk and flight no longer breaks when the swing is made shorter or lets the player walk faster. Tried with both.
- 2026-12-25: the axe has a stance: the player holds it up in front, standing, walking and in the air, and swings from there. Looked at in headless pictures facing each way. Nobody moves differently: headless runs differ only in their digests. Not checked in the running game.
- 2026-12-25: a click swings the axe overhead, and the walk, the facing, jumps and the picked slot are held to the move until it ends. Looked at in headless pictures: the swing standing, out of a run, in the air and off a ledge, facing each way. The tip goes where the poses were planned to put it, and the blade leads and stays 0.17 blocks above the ground. The feet are free from the pose `sunk` on: planted there, both slid a quarter of a block with a key held. Not checked in the running game.
- 2026-12-25: moves and movesets are data files, and the axe has one strike, an overhead swing. Nothing plays it yet, so nothing a player sees changed.
- 2026-12-25: added the test scene `dummy`, where a dummy stands across from the player. Looked at in headless pictures: the player standing, ducking, jumping, walking through the dummy, where it is in front, and past it. Not checked in the running game.
- 2026-12-25: an `Instance` can hold dummies. No scene had one yet, so nothing a player sees changed.
- 2026-12-25: wrote the spec and this doc, before any code. Nothing a player sees changed.

## Gotchas

- `CurrentMove::guard` is there in every phase of a parry, not only while it works, so that a wrong tick can be told from no parry at all.
- `Controlled` is a `JointBalance`, for a hand locked to a weapon ([kinematics](../spec/kinematics.md#model)). It isn't a state of balance: the state of a creature that nothing has unbalanced is `Steady`.
- The ticks in a move's file, a parry's working ticks included, are for a `weight_index` of 1. In play they are multiplied by the weapon's ([moves](../spec/combat.md#moves)).
