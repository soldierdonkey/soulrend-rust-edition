# general-scale-and-movement

Bring the game to its new scale, and make crossing the ground part of the fight: finer tiles, a player of 2 x 4 blocks, a slower walk that goes up one-block steps by itself, a ledge climb, and short swings for a light weapon. Giants need this first: at today's scale they don't fit in the view.

- **Feature:** `general` (rendering, movement, kinematics, combat, items, world, data, debug-tools)
- **Added:** 2026-12-26
- **Progress:** 0/13 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** in the running game, the player crosses rough ground at the new scale by walking, jumping and climbing ledges, still fights the dummy, with a light weapon too, and the owner says that crossing it is pleasant at the lower speed and that the route matters.

## Decisions

Settled on 2026-12-26, as rows in [decisions](../decisions.md#decisions): Scale, Player's size, Player's speed, Ledge climb, Grabbing and Player's swings. The reasoning and the first values are in [scale-and-movement](../notes/scale-and-movement.md). Change them there.

**Not in this todo:** turning, giants, holding on to a giant, and stamina. A ledge climb costs no stamina: the Stamina row doesn't list it.

## Design

What no row covers is a proposal: follow it unless it can't work, and then say so in the [notes](#notes).

**Change the scale in two moves, so that a mistake shows.**

1. Double every length in blocks, with speeds, pushes and accelerations, and halve `TILE_SIZE` to 64. Times, angles, weights and fractions stay. A body then moves and fights as before, and is drawn at the same size on the canvas. Only the tiles are finer.
2. Set `TILE_SIZE` to 32. Only the drawing changes.

The new speeds come after that, so that a change in how a fight goes has one cause.

**What is measured in blocks,** and has to double in the first move:

| Where | What |
| --- | --- |
| `game/assets/config/params.ron` | `movement`: `gravity`, `walk_speed`, `jump_speed`, `friction`. `balance`: `wall_speed`, while `flinch`, an angle for each block per second, halves. `fall`: `friction`, `crawl_speed`. `player.start`. `movement.skin` is about the grid and not the body: keep it, unless the tests say otherwise |
| `game/crates/data/test_values/params.ron` | The same. The tests use the game's own body files with these values, so one can't change without the other |
| `game/assets/soulrend/` | The body's `width` and `height`, `stride`, `step_height`, `pace_change`, each pose's `hips` and its hands and feet, and each move's `push` and `own_push`, and the `width`, `height` and `length` of the head, the segments and the joints. The torso and the connection points are fractions of the hitbox and follow it |
| `game/assets/test/items/iron_axe.ron` | `length`. `grip`, `tip` and `edge` are fractions |
| `game/crates/sim/src/fall.rs` | The constants that are the body's lengths or speeds: `SMALL`, `TIP`, `STILL`, `REACH` and `BESIDE`. Not `INSET` and `SLACK`, which are about the grid as `skin` is, nor the angles `LYING`, `UPRIGHT` and `OVER` |
| `game/crates/sim/src/test_scenes.rs` | The maps, the starts and the dummies |

**Known traps:**

- **`gravity` sets the balance too.** How far a push carries a creature depends on `gravity` and the height of the hips ([push](../spec/combat.md#push)). The new jump needs about 71, where doubling gives 44, so step 5 changes every flinch, stumble and fall. The pushes have to be tuned again there.
- **The cap on a push, `MOST` in `game/crates/sim/src/balance.rs`, stays at 60.** It is a block in a tick, so that no body misses a tile. A doubled push that comes to more is cut short, so the hardest pushes may do less than before.
- **`skin` is close to its limit.** In one tick a body falls `gravity` / 3600 blocks: 0.0197 at 71, and `skin` is 0.02. Above it, a walk can fall into a gap as wide as the body ([edge cases](../spec/movement.md#edge-cases)).
- **A push into a one-block step is a push into a wall today,** and makes a creature fall. On finer ground there is such a step everywhere (Q17).
- **15 times as many tiles are in view,** about 2,040 in place of 135, and each is drawn as a sprite.

## Steps

Each step ends with `./scripts/check.sh` and the headless command for its kind of change ([AGENTS.md](../../AGENTS.md#rules), rule 7). Each takes the **(planned)** mark off what it builds, and updates the specs and feature docs that it makes untrue.

- [ ] 1. Double every length, with `TILE_SIZE` at 64, by the table above. Redo the test scenes so that each asks the same question of the larger body. Before starting, save pictures of the player standing, walking, ducking and in each phase of the axe's swing, and compare: the body is the same, the tiles are finer. The scripts in `game/crates/game/tests/scripts/` end the same way as before.
- [ ] 2. `TILE_SIZE` to 32. Fix the tests that have 128 written in them (`game/crates/game/tests/headless.rs`). Look at a picture of `wall`, `duel` and the overlay: its lines and numbers are in canvas pixels, and may be too large beside the smaller body.
- [ ] 3. A larger map with wider hills (Q20): `terrain.size`, `frequency`, `amplitude`, `base_height` and `player.start`. Look at pictures of several places on it.
- [ ] 4. A test scene, `rough`: a long crossing with one-block steps, rises of 2 to 5 blocks, ledges of 6 to 8, pits, and more than one route.
- [ ] 5. The new walk and jump: 9 blocks/s, `gravity` about 71 and `jump_speed` about -27. Tests: a jump clears 5 blocks and not 6. Tune the pushes again, so that the axe's hit, miss and parry do what they did.
- [ ] 6. Walking up one-block steps (Q17). The hitbox may go up at once, but the drawn body rises over a few ticks. Tests: up and down a stair in both directions, a step under a low roof stops it, a step of two stops it, and no jump is needed anywhere on a one-block slope.
- [ ] 7. How the walk and the jump answer (Q16), with their numbers in the params file.
- [ ] 8. **The owner's check: is crossing `rough` pleasant, and does the route matter?** Tune with `--data`. If it isn't, stop here and change the plan before building more.
- [ ] 9. Left Shift as a held `Actions` field, `grab`: the keys, scripts and recordings, `--hold`, the digest and the state dump.
- [ ] 10. The ledge climb (Q18): catching, hanging, climbing and letting go, with a pose for each. Tests: ledges of 6 and 8 blocks are climbed and one of 9 isn't, nothing is caught without `grab`, no climb ends inside a tile, and one with no room on top doesn't start.
- [ ] 11. A light weapon with a swing of about 30 ticks at around 60% of the walk (Q19). A script for its hit, played by the headless tests.
- [ ] 12. Checked by the owner in the running game: `rough`, `duel` with both weapons, and a new instance. With the owner's agreement, measure [the frame time](../spec/debug-tools.md#the-target) with the larger view.
- [ ] 13. Last read through: feature docs, specs, the map, the terms, the roadmap and CHANGELOG.md.

## Open questions

To settle with `/resolve docs/todo/general-scale-and-movement.md`. Q17 and Q20 change steps before the owner's check, so settle them all before starting. Give a new question the next free number, Q21.

- **Q16: Does the walk speed up over time, and is a jump press forgiven?** Today the walk is at full speed at once, and a press in the air is lost. *Recommended:* about 6 ticks to full speed and twice that to reverse. A jump still answers in the tick it is pressed, and also counts if pressed up to 6 ticks before landing or after leaving a ledge ([scale-and-movement](../notes/scale-and-movement.md#weight-without-delay)).
- **Q17: What goes up a one-block step by itself?** *Recommended:* every creature on the ground, in a free walk, in a move and when pushed. So a hit never makes a creature fall over a bump, and only a step of two blocks or more is a wall.
- **Q18: How does the ledge climb go?** *Recommended:* with left Shift held in the air, the hands catch a ledge they reach. The player hangs until W climbs, in about 30 ticks, or Shift is let go. They can't strike or parry meanwhile, and any hit throws them off.
- **Q19: Which light weapon comes first?** *Recommended:* an iron sword, `test:iron_sword`, whose sprite is already there, with a moveset of its own: one slash, and a parry. The iron axe stays the heavy one, with the timing it has now. The other way is to make the axe's own swing shorter, with no new weapon.
- **Q20: How large is the map?** It is 100 x 50 tiles, less than two views across. *Recommended:* 400 x 100, about seven views across and three high, with hills wide enough that most slopes go up a block at a time.

## Files

New:

- Poses for the climb in `game/assets/soulrend/poses/`
- The light weapon's item, moveset, moves and poses, under `game/assets/`
- Scripts in `game/crates/game/tests/scripts/`

Changed:

- `game/crates/data/src/consts.rs`, `game/crates/data/src/params.rs`
- `game/assets/config/params.ron`, `game/crates/data/test_values/params.ron`
- `game/assets/soulrend/kinematics/test.ron`, `game/assets/soulrend/legs/test.ron`, `game/assets/soulrend/head/test.ron`, `game/assets/soulrend/segments/test/`, `game/assets/soulrend/joints/test/`, `game/assets/soulrend/poses/`, `game/assets/soulrend/moves/axe/`
- `game/assets/test/items/iron_axe.ron`
- `game/crates/sim/src/movement.rs`, `game/crates/sim/src/scene.rs`, `game/crates/sim/src/creature.rs`, `game/crates/sim/src/player/actions.rs`
- `game/crates/sim/src/balance.rs`, `game/crates/sim/src/fall.rs`, `game/crates/sim/src/digest.rs`
- `game/crates/sim/src/test_scenes.rs`
- `game/crates/render/src/overlay.rs`
- `game/crates/game/src/controls.rs`, `game/crates/game/src/runtime.rs`, `game/crates/game/src/replay.rs`, `game/crates/game/src/args.rs`, `game/crates/game/src/headless.rs`
- `game/crates/game/tests/headless.rs`, `game/crates/game/tests/scripts/`, and the unit tests beside the files above
- `docs/spec/` (movement, kinematics, combat, rendering, world, items, data, debug-tools, headless-render, main-loop) and their feature docs, `README.md` for the keys, `CHANGELOG.md`

## Notes

- 2026-12-26: written from the decisions of that day. Step 8 comes before the climb and the light weapon, since the lower speed is the largest risk and the rest builds on it.
