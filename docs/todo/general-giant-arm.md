# general-giant-arm

Build one arm of a giant, with no giant: it hangs from a fixed point, slams, sticks in the ground and can be broken. It is the cheapest test of whether giants are fun, and everything later builds on it. If it isn't fun, stop here and think again.

- **Feature:** `general` (combat, kinematics, rendering, debug-tools, data). The first step makes a new feature, `giants`
- **Added:** 2026-12-28
- **Progress:** 0/12 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** in the running game, the player avoids the arm's slams by moving and by the terrain, hits it while it is stuck, and breaks it. The owner says whether that is fun.

## Decisions

Settled on 2026-12-28. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| A giant's type (Q28) | A type of its own, `Giant`, in a list `giants` in `Instance`, beside `player` and `dummies`. It isn't a `Creature`, and shares only the timing of moves and how hits are found |
| An attack's file | A type of its own, not `MoveRegistryData`, whose `cost`, `walk` and `reach` mean nothing for a giant. The phases are the same `startup`, `active` and `recovery` |
| The slam's shape | A fist straight down. The shoulder is high above, the elbow folds to lift the fist, and the arm straightens to drive it into the ground. No sweep in this todo |
| The slam's aim | It aims once: the fist takes the player's place in the first tick of `startup` and keeps to it. If that is out of reach, it goes as near as it can. The key poses are shifted to the target |
| What a slam hurts with | The fist alone. So only the fist stops at solid tiles in the `active` ticks, and the rest of the arm always passes through them |
| A slam's push | Sideways, away from the middle of the fist |
| Showing damage (Q29) | Cracks on the limb, in stages: some at 2/3 of its health, more at 1/3, then broken. No bar, unless playing it shows that cracks can't be read |
| Size | A fist 6 tiles wide on an arm 16 long, as first values to tune |
| The opening | A `recovery` of 90 ticks, as a first value to tune |
| Health | 150, about 5 openings well used, as a first value to tune |
| After it breaks | It stays limp until the scene is started again |

## What is settled

- The Giant's body, Giants and tiles and Giants' attacks rows in [decisions](../decisions.md#decisions).
- The reasoning: [how the limbs lag](../notes/giants.md#the-torso-is-driven-and-the-limbs-lag), [the loop of a fight](../notes/giants.md#the-loop-of-a-fight) and [how to test it](../notes/giants.md#how-to-test-it).

## Steps

- [ ] Write `docs/spec/giants.md` and `docs/features/giants.md`, with rows in [the docs index](../README.md#feature-index) and in [the spec's index](../spec/README.md), and the word giant in [the terms](../README.md#terms)
- [ ] Data: a giant's limb is described in files, with its segments, weights, health, and the strength that pulls it. An attack has its key poses and its `startup`, `active` and `recovery` ticks. `--check assets` finds what is wrong in them
- [ ] `sim`: `Giant` and `Instance::giants`. The arm hangs from a fixed point, and is pulled towards its pose with limited strength, so that it starts late, swings past and settles. Tests: it arrives by the first `active` tick, and the same run always gives the same result
- [ ] `sim`: the slam, a fist driven straight down on the place where the player was as it started. It hurts only in its `active` ticks, only with the fist, which stops at the first solid tile then. The rest of the arm, and the fist at any other time, pass through tiles. It hits the player by [the rules of a hit](../spec/combat.md#hits), and pushes them away from the middle of the fist. Tests: under a roof the player isn't hit, and the fist lands where the player was in the first tick, or as near as the arm reaches
- [ ] `sim`: it stays stuck where it landed through its `recovery`, which is the opening
- [ ] `sim`: finding hits knows limbs as well as creatures. The player's strikes take health from the arm where they meet it, and move it a little. At 0 it breaks, hangs limp and attacks no more, until the scene is started again
- [ ] `render`: the arm is drawn, with cracks at 2/3 and 1/3 of its health
- [ ] The arm is in the state dump, the digest and the overlay, and is drawn smoothly between two ticks
- [ ] Two test scenes, over flat ground and over rough ground with a roof to hide under. The arm slams at a steady interval, a constant beside the scenes, as the dummy's swing is
- [ ] A script played by a test, and headless pictures of it with and without `--overlay`
- [ ] Checked in the running game by the owner, in both scenes: is it fun, can a slam be read, and is the terrain a defence?
- [ ] Update the feature docs, the specs, the feature map, [decisions](../decisions.md) (take "Not built yet" off the rows that are), [roadmap](../roadmap.md) and CHANGELOG.md

## Not in this todo

- A torso, a head, or more than one limb ([general-giant-floating](general-giant-floating.md)).
- Parrying the arm, and choosing between attacks: the same todo.
- Standing on it or holding on to it ([general-giant-climb](general-giant-climb.md)).

## Files

- `docs/spec/giants.md`, `docs/features/giants.md` (new)
- New modules for giants in `game/crates/data/src/`, `game/crates/sim/src/` and `game/crates/render/src/`, and their files under `game/assets/soulrend/`
- `game/crates/data/src/check.rs`, `game/crates/data/src/assets.rs`
- `game/crates/sim/src/instance.rs`, `game/crates/sim/src/step.rs`, `game/crates/sim/src/combat.rs`, `game/crates/sim/src/fall.rs`, `game/crates/sim/src/digest.rs`, `game/crates/sim/src/test_scenes.rs`
- `game/crates/render/src/overlay.rs`
- `game/crates/game/src/headless.rs`, `game/crates/game/tests/scripts/`, `game/crates/game/tests/headless.rs`

## Notes

- 2026-12-28: the points at each joint in `game/crates/sim/src/fall.rs` are a start for the simulated arm. Here they are pulled towards a pose as well.
- 2026-12-28: a slam needs a `startup` of at least 45 ticks for one 6 tiles wide, and 60 to 90 for most ([how that is worked out](../notes/giants.md#how-long-a-warning-has-to-be)).
- 2026-12-28: A giant's type (was Q28). Considered a type of its own, a `Creature` with other parts, and each limb as a `Creature`. The first won: a giant has no single `hp`, leading hitbox, balance or falls, and the player's code stays free of special cases.
- 2026-12-28: The slam's shape. Considered a fist straight down, a whole arm swung over to lie along the ground, and both in turn. The first won: it has the clearest warning, cover and opening, and the floating giant can use it unchanged.
- 2026-12-28: The slam's aim. Considered aiming once as it starts, following the player until a lock, and always the same spot. The first won: the whole `startup` is a fair warning, it looks clumsy, and the player can lead the fist on to a roof or a rise. If slams are too easy to walk away from, a tick for the lock in the attack's file gives the second.
