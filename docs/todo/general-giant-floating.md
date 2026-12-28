# general-giant-floating

Build the first whole giant: a torso that floats, with two arms and a head. It faces the viewer, so it never turns, and has no legs. It is the cheapest kind that can be fought from start to end.

- **Feature:** `giants`, made by [general-giant-arm](general-giant-arm.md)
- **Added:** 2026-12-28
- **Progress:** 0/12 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** in the running game, the player can fight the giant from start to end: break its arms in either order or only one, reach the head, and kill it. The owner says that it feels huge and clumsy, and that the choice of limb matters.

## What is settled

- The Giant's body, Killing a giant and Giants' attacks rows in [decisions](../decisions.md#decisions).
- The reasoning: [limbs](../notes/giants.md#limbs) and [giants that face the viewer](../notes/turning.md#giants-that-face-the-viewer).
- It comes after [general-giant-arm](general-giant-arm.md), which builds the limb.

## Open questions

Answer Q30 to Q32 in [decisions](../decisions.md#open-questions) first, with `/resolve`.

## Steps

- [ ] Write the whole body, its mind and its death into `docs/spec/giants.md`
- [ ] Data: a giant's file names its torso, its limbs, its head and its attacks
- [ ] `sim`: the torso moves along a path and leans towards the player, and the limbs hang from it and lag behind
- [ ] `sim`: it chooses its attacks, as Q32 settles. Tests: the same run always chooses the same
- [ ] `sim`: a parry against a limb, as Q30 settles
- [ ] `sim`: the head is out of reach or covered at first, as Q31 settles, and breaking arms opens the way
- [ ] `sim`: it adapts. With one arm broken, the other has attacks that it didn't have before
- [ ] `sim`: when the head's health is gone it dies, and its whole body goes limp
- [ ] A test scene for the fight, with terrain to hide under and to climb
- [ ] A script played by a test, and headless pictures of it with and without `--overlay`
- [ ] Checked in the running game by the owner: a whole fight, more than once, breaking different limbs
- [ ] Update the feature docs, the specs, the feature map, [decisions](../decisions.md) (take "Not built yet" off the rows that are), [roadmap](../roadmap.md) and CHANGELOG.md

## Not in this todo

- Standing on it or holding on to it ([general-giant-climb](general-giant-climb.md)).
- Legs and turning ([general-giant-walking](general-giant-walking.md)).
- Where giants are met in an instance: the world has no generator for that yet.

## Files

- `docs/spec/giants.md`, `docs/features/giants.md`, and the modules for giants that [general-giant-arm](general-giant-arm.md) adds
- `game/crates/sim/src/combat.rs`, `game/crates/sim/src/step.rs`, `game/crates/sim/src/test_scenes.rs`
- `game/crates/game/tests/scripts/`, `game/crates/game/tests/headless.rs`

## Notes

- 2026-12-28: `sim::step` reads nothing random, and replays depend on it. Any chance in the giant's choices has to come from a seed kept in the `Instance`.
