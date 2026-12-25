# combat

Moves, hits, parries, balance and falls. Nothing is built yet: the plan is in [the todo](../todo/general-first-fight.md). Behaviour is in the spec: [combat](../spec/combat.md).

## Files

- `game/crates/data/src/moves.rs` **(planned)**: the types of a move's and a moveset's file
- `game/crates/data/src/moves/tests.rs` **(planned)**: their tests
- `game/crates/sim/src/combat.rs` **(planned)**: moves in play, the sweep, hits and parries
- `game/crates/sim/src/combat/tests.rs` **(planned)**: their tests
- `game/crates/sim/src/balance.rs` **(planned)**: `push` and the states of balance
- `game/crates/sim/src/balance/tests.rs` **(planned)**: their tests
- `game/crates/sim/src/fall.rs` **(planned)**: the fallen body and getting up
- `game/crates/sim/src/fall/tests.rs` **(planned)**: their tests
- `game/assets/soulrend/movesets/` **(planned)**: the movesets
- `game/assets/soulrend/moves/` **(planned)**: the moves
- `game/crates/data/src/items/weapons.rs`: `WeaponType`, whose `moveset` names a weapon's moveset (it belongs to [items](items.md))

Poses belong to [kinematics](kinematics.md), and the weapon in hand to [items](items.md).

## How it works

Nothing is built yet.

## Config / tunables

None yet. The planned ones are in [the spec](../spec/combat.md#tunables).

| Key | File | Default | Effect |
| --- | --- | --- | --- |

## Tests

None yet.

## Changes

- 2026-12-25: wrote the spec and this doc, before any code. Nothing a player sees changed.

## Gotchas

- `Controlled` is a `JointBalance`, for a hand locked to a weapon ([kinematics](../spec/kinematics.md#model)). It isn't a state of balance: the state of a creature that nothing has unbalanced is `Steady`.
- The ticks in a move's file, a parry's working ticks included, are for a `weight_index` of 1. In play they are multiplied by the weapon's ([moves](../spec/combat.md#moves)).
