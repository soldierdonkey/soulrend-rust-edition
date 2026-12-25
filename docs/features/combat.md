# combat

Moves, hits, parries, balance and falls. Only the dummy to fight and the files of the moves are built yet: the plan is in [the todo](../todo/general-first-fight.md). Behaviour is in the spec: [combat](../spec/combat.md).

## Files

- `game/crates/sim/src/dummy.rs`: `Dummy`, a creature with no mind, and `DummyStart`, how a scene's starts
- `game/crates/sim/src/dummy/tests.rs`: its tests
- `game/crates/data/src/moves.rs`: `MoveRegistryData` and `MovesetRegistryData`, the types of a move's and a moveset's file
- `game/crates/data/src/moves/tests.rs`: their tests
- `game/crates/sim/src/combat.rs` **(planned)**: moves in play, the sweep, hits and parries
- `game/crates/sim/src/combat/tests.rs` **(planned)**: their tests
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

## Tests

- `game/crates/data/src/moves/tests.rs`: a move and a moveset from text, what is an error in one, where each phase ends, and that all that the axe names is registered.
- `game/crates/data/src/check/tests.rs`: each thing that [the check](../spec/data.md#the-check) finds in a weapon, a moveset and a move.
- `dummy/tests.rs`: where a new dummy is, its facing, its weapon and its `hp`, and that it already stands.
- `game/crates/sim/src/instance/tests.rs`: the order of the creatures.
- `game/crates/sim/src/step/tests.rs`: a dummy in the air falls and keeps its facing, the player and a dummy pass through each other, in `dummy`, and each creature stands on the ground of its own scene.
- `game/crates/sim/src/digest/tests.rs`: a dummy's place, its `hp` and its absence each change the digest.
- `game/crates/sim/src/test_scenes/tests.rs`: a scene's dummy stands on the ground, in view, and faces the player.
- Drawing it is tested in [main-loop](main-loop.md#tests), the overlay in [debug-tools](debug-tools.md#tests), and a dump with it in `game/crates/game/tests/headless.rs`.
- By hand, with `cargo run -- --test-scene dummy`: how the two look together in the window.

## Changes

- 2026-12-25: moves and movesets are data files, and the axe has one strike, an overhead swing. Nothing plays it yet, so nothing a player sees changed.
- 2026-12-25: added the test scene `dummy`, where a dummy stands across from the player. Looked at in headless pictures: the player standing, ducking, jumping, walking through the dummy, where it is in front, and past it. Not checked in the running game.
- 2026-12-25: an `Instance` can hold dummies. No scene had one yet, so nothing a player sees changed.
- 2026-12-25: wrote the spec and this doc, before any code. Nothing a player sees changed.

## Gotchas

- `Controlled` is a `JointBalance`, for a hand locked to a weapon ([kinematics](../spec/kinematics.md#model)). It isn't a state of balance: the state of a creature that nothing has unbalanced is `Steady`.
- The ticks in a move's file, a parry's working ticks included, are for a `weight_index` of 1. In play they are multiplied by the weapon's ([moves](../spec/combat.md#moves)).
