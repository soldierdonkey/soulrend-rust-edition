# movement-ledge-jump-and-shake

Add the two parts of the ledge climb that were left for later: a jump away from the wall while hanging, and light hits that only shake the creature.

- **Feature:** `movement` ([doc](../features/movement.md))
- **Added:** 2026-12-28
- **Progress:** 5/7 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** in the running game, the player jumps from one wall to another by its ledges, and a light hit doesn't throw them off one.

## What is settled

- The Ledge climb row in [decisions](../decisions.md#decisions), and how the climb works today: [a ledge](../spec/movement.md#a-ledge).
- The jump away is W with the direction away from the wall, while hanging.

## Decisions

Settled on 2026-12-28. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| Light hits (was Q37) | A hit whose push is under `hold_push`, a number in the params file, only shakes the creature. One at or over it throws the creature off. It starts at 6.0: the sword's slash is 4.0 on the player, the axe's overhead 9.9 |
| Light hits that follow each other | They add up over a short time: the push fades on a ledge as it does on the ground, a new hit adds to what is left, and the sum is what counts |
| A light hit during a climb | The climb pauses for as long as the shake lasts, about 10 ticks (a field in the params file), then goes on |
| Speed of the jump away | As from the ground to start with: 28 up and 9 away from the wall, in blocks per second. Both are fields of their own in the params file |
| W and the direction away during a climb | Nothing: the jump away is only from hanging, and a climb goes to its end by itself |

## Steps

- [x] Write both into [the spec](../spec/movement.md#a-ledge)
- [x] `sim`: the jump away. It leaves the wall with speeds of its own, up and away, fields in the params file, and the creature can catch another ledge. Tests: W alone still climbs, and the same ledge isn't caught again at once
- [x] `sim`: a light hit takes `hp` and shakes the creature, and a heavy one throws it off as now, by `hold_push`. A climb pauses while it shakes. Tests for each side of the line, hanging and climbing, for two light hits close together and far apart, and for the pause
- [x] The shake can be seen in the body
- [x] A test scene with two walls, a script played by a test, and headless pictures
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
- 2026-12-28: Light hits (was Q37). Considered the push against a number in the params file, a field in each move's file, and the balance rule used on the ground. The first won: weight counts, every new move has an answer, and it can be tuned apart from fights on the ground.
- 2026-12-28: built and tested, with the docs. What is left is the owner's look, in `--test-scene shaft`, and then marking it done in the roadmap. A jump away that is steered back at once lands on top of the ledge it left, since it rises 5.3 blocks. That takes longer than the climb's 30 ticks.
