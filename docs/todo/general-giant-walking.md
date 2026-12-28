# general-giant-walking

Build a giant that walks and turns. Its legs follow the torso, its turn is an action that the player can use, and breaking a leg brings its head within reach.

- **Feature:** `giants`, made by [general-giant-arm](general-giant-arm.md)
- **Added:** 2026-12-28
- **Progress:** 0/10 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** in the running game, the giant walks over rough ground without catching on it, turns slowly enough to get behind, has an answer for a player who stays there, and drops to its knees when a leg breaks.

## What is settled

- The Turning, Giants and tiles and Killing a giant rows in [decisions](../decisions.md#decisions).
- The reasoning: [giants and the terrain](../notes/giants.md#giants-and-the-terrain) and [a giant's turn](../notes/turning.md#giants).
- It comes after [general-giant-floating](general-giant-floating.md).

## Open questions

Answer Q34 in [decisions](../decisions.md#open-questions) first, with `/resolve`.

## Steps

- [ ] Write the walk, the turn and the knees into `docs/spec/giants.md`
- [ ] `sim`: the torso keeps a height above the ground beneath it, and small steps don't stop it. Each foot finds its own place on the ground and stays there until its next step
- [ ] `sim`: where it can go, as Q34 settles
- [ ] `sim`: the turn, an action of 60 to 90 ticks after a short wait. It begins no attack meanwhile, and acts the new way only after it. Its parts turn in the order that [the player's](../spec/kinematics.md#the-turn) do, and it can be hit where they are drawn
- [ ] `sim`: an attack for a player who stays behind it, such as a kick back or a stomp
- [ ] `sim`: a broken leg drops it to its knees. It is slower, its head is in reach, and it has attacks for that
- [ ] A test scene for the fight, over rough ground
- [ ] A script played by a test, and headless pictures of it with and without `--overlay`
- [ ] Checked in the running game by the owner: getting behind it, staying there, and breaking a leg
- [ ] Update the feature docs, the specs, the feature map, [decisions](../decisions.md) (take "Not built yet" off the rows that are), [roadmap](../roadmap.md) and CHANGELOG.md

## Not in this todo

- Giants that climb.

## Files

- `docs/spec/giants.md`, `docs/features/giants.md`, and the modules for giants
- `game/crates/sim/src/kinematics/turn.rs`, `game/crates/sim/src/kinematics/footing.rs`, `game/crates/sim/src/test_scenes.rs`

## Notes

- 2026-12-28: at 9 tiles/s, the player gets past a giant 8 tiles wide in about 67 ticks. A turn much shorter is never worth running for, and one much longer makes the back too safe.
