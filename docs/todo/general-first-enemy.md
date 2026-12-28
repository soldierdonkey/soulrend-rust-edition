# general-first-enemy

Turn the dummy's body into an enemy: one the player's size that comes closer, strikes, parries and dies. Such enemies fill the road between giants and teach the controls.

- **Feature:** `general` (combat, movement, debug-tools). A new feature, `enemies`, if it gets files of its own
- **Added:** 2026-12-28
- **Progress:** 0/9 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** in the running game, the player fights an enemy that decides for itself and can be killed, and the owner says that it can be read and answered.

## What is settled

- The Kinds of enemy row in [decisions](../decisions.md#decisions), and why: [fewer, larger encounters](../notes/giants.md#fewer-larger-encounters).
- It has the player's kind of body, so the walk, the turn, stamina, balance, parries and falls are built. The mind is what is missing.

## Open questions

Answer Q32, Q35 and Q36 in [decisions](../decisions.md#open-questions) first, with `/resolve`.

## Steps

- [ ] Write the enemy, its mind and its death into the spec
- [ ] `sim`: a mind that fills in a creature's `Actions` each tick, as Q32 settles, and nothing else, so that the enemy follows the same rules as the player. Tests: the same run always chooses the same
- [ ] `sim`: it walks to the player over rough ground, jumps where it has to, and keeps its distance while it waits
- [ ] `sim`: it strikes when in reach, minds its stamina, and parries sometimes. It reacts late enough to be fair, by a number in its file
- [ ] `sim`: at 0 `hp` it dies, as Q36 settles
- [ ] A test scene with one enemy, and one with two
- [ ] A script played by a test, and headless pictures of it with and without `--overlay`
- [ ] Checked in the running game by the owner
- [ ] Update the feature docs, the specs, the feature map, [decisions](../decisions.md) (take "Not built yet" off the rows that are), [roadmap](../roadmap.md) and CHANGELOG.md

## Not in this todo

- Enemies in a new instance, and what they drop.
- The player's death, which waits for the roguelite loop.
- The dummy, which stays as it is for practice and for tests.

## Files

- `docs/spec/combat.md`, `docs/features/combat.md`
- `game/crates/sim/src/dummy.rs`, `game/crates/sim/src/instance.rs`, `game/crates/sim/src/step.rs`, `game/crates/sim/src/creature.rs`, `game/crates/sim/src/digest.rs`, `game/crates/sim/src/test_scenes.rs`
- `game/crates/game/tests/scripts/`, `game/crates/game/tests/headless.rs`

## Notes

- 2026-12-28: this doesn't depend on giants, and can be done before or between them. It shares Q32 with [general-giant-floating](general-giant-floating.md).
- 2026-12-28: a sword can keep a fallen creature down (the Hits on a fallen creature row in [decisions](../decisions.md#decisions)). That was left as it is because nothing but the player has a sword. If this enemy gets one, raise it again.
