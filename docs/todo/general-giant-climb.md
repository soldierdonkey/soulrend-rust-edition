# general-giant-climb

Let the player stand on any part of a giant and hold on to it while it moves. It makes the giant part of the terrain, and a climb a short, risky raid.

- **Feature:** `general` (giants, movement, combat)
- **Added:** 2026-12-28
- **Progress:** 0/10 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** in the running game, the player jumps on to a giant's arm, holds on while it moves, strikes from there, and is thrown off by a shake, by an impact or by running out of stamina.

## What is settled

- The Climbing a giant, Limits of a climb, Grabbing and Stamina rows in [decisions](../decisions.md#decisions).
- The player holds left Shift to hold on, and standing on top needs no key. A strike made while holding on costs extra stamina.
- It comes after [general-giant-floating](general-giant-floating.md).

## Open questions

Answer Q33 in [decisions](../decisions.md#open-questions) first, with `/resolve`.

## Steps

- [ ] Write it into `docs/spec/giants.md`, and link it from [movement](../spec/movement.md)
- [ ] `sim`: the player stands on a part of a giant and is carried along by it. Tests: it doesn't slip off or sink in as the part moves and tilts, and solid tiles still stop the player
- [ ] `sim`: with left Shift held, the player holds on to any part, and moves along it as Q33 settles. The body has a pose for it
- [ ] `sim`: holding on costs stamina for each tick, and it doesn't come back meanwhile. At 0 the player falls. The cost is a field in the params file
- [ ] `sim`: strikes while holding on, at an extra cost
- [ ] `sim`: the giant shakes the player off as an action, with a warning
- [ ] `sim`: the impact of an attack throws off whoever is on the limb that made it
- [ ] A script played by a test, and headless pictures of it with and without `--overlay`
- [ ] Checked in the running game by the owner
- [ ] Update the feature docs, the specs, the feature map, [decisions](../decisions.md) (take "Not built yet" off the rows that are), [roadmap](../roadmap.md) and CHANGELOG.md

## Not in this todo

- Holding on to creatures the player's size.
- More of the ledge climb ([movement-ledge-jump-and-shake](movement-ledge-jump-and-shake.md)).

## Files

- `docs/spec/giants.md`, `docs/spec/movement.md`, `docs/spec/combat.md`
- `game/crates/sim/src/movement.rs`, `game/crates/sim/src/climb.rs`, `game/crates/sim/src/creature.rs`, `game/crates/sim/src/combat.rs`, and the modules for giants
- `game/assets/config/params.ron`, `game/crates/data/test_values/params.ron`, `game/crates/data/src/params.rs`
- `game/assets/soulrend/poses/`

## Notes

- 2026-12-28: today the player only stands on tiles, which never move. A floor that moves and tilts is the hardest part, so do it first.
