# combat

Moves, hits, parries, balance and falls. Only the dummy to fight and moves that hit nothing are built yet: the plan is in [the todo](../todo/general-first-fight.md). Behaviour is in the spec: [combat](../spec/combat.md).

## Files

- `game/crates/sim/src/dummy.rs`: `Dummy`, a creature with no mind, and `DummyStart`, how a scene's starts
- `game/crates/sim/src/dummy/tests.rs`: its tests
- `game/crates/data/src/moves.rs`: `MoveRegistryData` and `MovesetRegistryData`, the types of a move's and a moveset's file
- `game/crates/data/src/moves/tests.rs`: their tests
- `game/crates/sim/src/combat.rs`: `CurrentMove`, the move a creature is in, and `Schedule`, when each part of one comes. **(planned)** Hits and parries
- `game/crates/sim/src/combat/tests.rs`: their tests
- `game/crates/sim/src/combat/sweep.rs`: `EdgePlace`, where a weapon's edge is, and `first_part`, the part of a body that it meets first on its way
- `game/crates/sim/src/combat/sweep/tests.rs`: their tests
- `game/crates/game/tests/scripts/axe_overhead.ron`: a script that walks up to the dummy and swings
- `game/crates/sim/src/balance.rs` **(planned)**: `push` and the states of balance
- `game/crates/sim/src/balance/tests.rs` **(planned)**: their tests
- `game/crates/sim/src/fall.rs` **(planned)**: the fallen body and getting up
- `game/crates/sim/src/fall/tests.rs` **(planned)**: their tests
- `game/assets/soulrend/movesets/`: the movesets
- `game/assets/soulrend/moves/`: the moves, in a folder for each moveset
- `game/assets/soulrend/poses/axe/`: the poses of the axe's moves (poses belong to [kinematics](kinematics.md))
- `game/crates/data/src/items/weapons.rs`: `WeaponType`, whose `moveset` names a weapon's moveset (it belongs to [items](items.md))

`Creature`, what every creature has, belongs to [movement](movement.md), poses to [kinematics](kinematics.md), and the weapon in hand to [items](items.md).

## How it works

`Dummy` is a struct around a `Creature`, as `Player` is, with room for what only a dummy has. A `TestScene` names its dummy's `DummyStart` ([debug-tools](debug-tools.md)), `Instance::in_test_scene` makes it, and `Instance::dummies` holds it ([world](world.md)). Nothing adds or removes one after the start. To see it:

```
$ cargo run -q -- --headless --test-scene dummy --hold right --overlay --out target/headless/dummy.png
```

Code that is about every creature goes over `Instance::creatures`, and `sim::step` updates them all by the same `Creature::update` ([main-loop](main-loop.md)). A new field that any creature can have goes in `Creature`, where comparing two instances and the digest cover it by themselves. One that only the dummy or the player has goes in that struct.

A creature's move is `Creature::current_move`. `Creature::update` starts with `next_move`, which counts its tick up, or drops one that is over and starts the one that the `Actions` ask for, from the moveset of the weapon in hand. Then the `Schedule` gives what the tick needs: `walk` for `Movement::update`, as a `Walk::InMove`, and `next_pose` for `PoseBlend::start`. A `Schedule` takes the move's data itself, so a test can give it a move that no file has. While the move has ticks left, `Player::take_in_hand` and `hold_picked` return at once, which keeps its weapon.

Outside a move, `rest_pose` gives the duck or the `stance` of the moveset, which `PoseBlend::aim` is asked for in every tick, so a change of weapon changes the pose by itself. To see an axe without one, take the line out of `game/assets/soulrend/movesets/axe.ron`.

To see the axe's swing, at its 32nd tick:

```
$ cargo run -q -- --headless --script crates/game/tests/scripts/axe_overhead.ron --every 1
$ mkdir -p target/headless
$ sed 's/ticks: 90/ticks: 42/' crates/game/tests/scripts/axe_overhead.ron > target/headless/swing.ron
$ cargo run -q -- --headless --script target/headless/swing.ron --out target/headless/swing.png
```

`first_part` finds what an edge meets on its way from one `EdgePlace` to another. `EdgePlace::way` cuts a turn into pieces small enough for the edge's ends to go straight in each. In a piece, two shapes that meet do so with a corner of one on the other, so `touch` solves for three things: when an end of the edge enters the box (`entry`), when the edge passes over a corner of it (`pass`), and whether they touch at the start. It takes no samples, so how thin a part is and how fast the weapon goes don't matter. The times of all parts are compared, and of those within `AT_ONCE` of the first the last in `Creature::parts` is the one hit. Nothing there knows a facing: what it is given is already mirrored.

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
| `poses` | the same | Which pose the body is in at which tick |
| `damage` | the same | The `hp` a hit takes, before the weapon's weight |
| `edge` | a weapon's own file ([items](items.md#config--tunables)) | Which stretch of it hits |
| `stance` | a moveset's own file, such as `game/assets/soulrend/movesets/axe.ron` | The pose for holding the weapon outside a move |

## Tests

- `game/crates/data/src/moves/tests.rs`: a move and a moveset from text, what is an error in one, where each phase ends, and that all that the axe names is registered.
- `game/crates/data/src/check/tests.rs`: each thing that [the check](../spec/data.md#the-check) finds in a weapon, a moveset and a move.
- `combat/tests.rs`: how a weapon's weight scales phases and key poses, on moves made in the test; which phase a tick is in; and in which tick each key pose is started.
- `combat/sweep/tests.rs`: when an edge touches a box, against numbers worked out by hand; 10,000 random fast swings, each past a box a thousandth of a block thick; random swings against points along the edge; touches at the end of a tick, and corners at the very end of the edge; which part of a standing body is met first from each side, and of several at once; a high thrust that hits a standing head and misses a duck; and that the target's weapon and the place on the map don't matter. The sweeps and the poses are made in the test.
- `game/crates/sim/src/creature/tests.rs`: the axe's strike, facing each way: its ticks and phases, that the body is in each key pose at its tick, that the two facings mirror each other, the locked facing, keys held through it, presses during it, what goes first, the slowed walk and the flight, that the axe swings forward and stays out of the ground, and that nothing is left over after it. They read the ticks from the move's file, so tuning it breaks none of them. The two tests of the stance need the axe to have one.
- `game/crates/sim/src/player/tests.rs`: a move keeps its weapon and drops picks, and a pick goes before a strike.
- `game/crates/game/src/in_game/tests.rs`: a click swings once, and a recording with a swing plays back the same.
- `game/crates/game/tests/headless.rs`: the program plays `axe_overhead.ron`, and dumps the move at each tick.
- `dummy/tests.rs`: where a new dummy is, its facing, its weapon and its `hp`, and that it already stands.
- `game/crates/sim/src/instance/tests.rs`: the order of the creatures.
- `game/crates/sim/src/step/tests.rs`: a dummy in the air falls and keeps its facing, the player and a dummy pass through each other, in `dummy`, each creature stands on the ground of its own scene, and an armed dummy strikes by its own `Actions`.
- `game/crates/sim/src/digest/tests.rs`: a dummy's place, its `hp` and its absence each change the digest.
- `game/crates/sim/src/test_scenes/tests.rs`: a scene's dummy stands on the ground, in view, and faces the player.
- Drawing it is tested in [main-loop](main-loop.md#tests), the overlay in [debug-tools](debug-tools.md#tests), and a dump with it in `game/crates/game/tests/headless.rs`.
- By hand, with `cargo run -- --test-scene dummy`: how the two look together in the window, and how a swing feels.

## Changes

- 2026-12-25: added `first_part`, which finds the part of a body that a moving edge meets first. Nothing calls it yet.
- 2026-12-25: a strike has a `damage`, and a weapon an `edge`. The axe's strike does 20, which its weight makes 30. Nothing reads them yet: headless runs and pictures were the same before and after.
- 2026-12-25: a test of the strike's walk and flight no longer breaks when the swing is made shorter or lets the player walk faster. Tried with both.
- 2026-12-25: the axe has a stance: the player holds it up in front, standing, walking and in the air, and swings from there. Looked at in headless pictures facing each way. Nobody moves differently: headless runs differ only in their digests. Not checked in the running game.
- 2026-12-25: a click swings the axe overhead, and the walk, the facing, jumps and the picked slot are held to the move until it ends. Looked at in headless pictures: the swing standing, out of a run, in the air and off a ledge, facing each way. The tip goes where the poses were planned to put it, and the blade leads and stays 0.17 blocks above the ground. The feet are free from the pose `sunk` on: planted there, both slid a quarter of a block with a key held. Not checked in the running game.
- 2026-12-25: moves and movesets are data files, and the axe has one strike, an overhead swing. Nothing plays it yet, so nothing a player sees changed.
- 2026-12-25: added the test scene `dummy`, where a dummy stands across from the player. Looked at in headless pictures: the player standing, ducking, jumping, walking through the dummy, where it is in front, and past it. Not checked in the running game.
- 2026-12-25: an `Instance` can hold dummies. No scene had one yet, so nothing a player sees changed.
- 2026-12-25: wrote the spec and this doc, before any code. Nothing a player sees changed.

## Gotchas

- `Controlled` is a `JointBalance`, for a hand locked to a weapon ([kinematics](../spec/kinematics.md#model)). It isn't a state of balance: the state of a creature that nothing has unbalanced is `Steady`.
- The ticks in a move's file, a parry's working ticks included, are for a `weight_index` of 1. In play they are multiplied by the weapon's ([moves](../spec/combat.md#moves)).
