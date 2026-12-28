# movement-ledge-jump-and-shake

Add the two parts of the ledge climb that were left for later: a jump away from the wall while hanging, and light hits that only shake the creature.

- **Feature:** `movement` ([doc](../features/movement.md))
- **Added:** 2026-12-28
- **Progress:** 0/7 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** in the running game, the player jumps from one wall to another by its ledges, and a light hit doesn't throw them off one.

## What is settled

- The Ledge climb row in [decisions](../decisions.md#decisions), and how the climb works today: [a ledge](../spec/movement.md#a-ledge).
- The jump away is W with the direction away from the wall, while hanging.

## Open questions

Answer Q37 in [decisions](../decisions.md#open-questions) first, with `/resolve`.

## Steps

- [ ] Write both into [the spec](../spec/movement.md#a-ledge)
- [ ] `sim`: the jump away. It leaves the wall with a speed of its own, a field in the params file, and the creature can catch another ledge. Tests: W alone still climbs, and the same ledge isn't caught again at once
- [ ] `sim`: a light hit takes `hp` and shakes the creature, and a heavy one throws it off as now, as Q37 settles. Tests for each side of the line, hanging and climbing
- [ ] The shake can be seen in the body
- [ ] A test scene with two walls, a script played by a test, and headless pictures
- [ ] Checked in the running game by the owner
- [ ] Update the feature doc, the spec, the Ledge climb row in [decisions](../decisions.md), [roadmap](../roadmap.md) and CHANGELOG.md

## Not in this todo

- Holding on to a giant ([general-giant-climb](general-giant-climb.md)).

## Files

- `docs/spec/movement.md`, `docs/features/movement.md`
- `game/crates/sim/src/climb.rs`, `game/crates/sim/src/movement.rs`, `game/crates/sim/src/creature.rs`, `game/crates/sim/src/test_scenes.rs`
- `game/assets/config/params.ron`, `game/crates/data/test_values/params.ron`, `game/crates/data/src/params.rs`
- `game/crates/game/tests/scripts/`, `game/crates/game/tests/headless.rs`

## Notes

- 2026-12-28: this is small and depends on no other todo, so it can be done at any time.
