# general-scale-and-movement

Bring the game to its new scale, and make crossing the ground part of the fight: finer tiles, a player of 2 x 4 blocks, a slower walk that goes up one-block steps by itself, a ledge climb, and short swings for a light weapon. Giants need this first: at today's scale they don't fit in the view.

- **Feature:** `general` (rendering, movement, kinematics, combat, items, world, data, debug-tools)
- **Added:** 2026-12-26
- **Progress:** 11/13 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** in the running game, the player crosses rough ground at the new scale by walking, jumping and climbing ledges, still fights the dummy, with a light weapon too, and the owner says that crossing it is pleasant at the lower speed and that the route matters.

## Decisions

Settled on 2026-12-26, as rows in [decisions](../decisions.md#decisions): Scale, Player's size, Player's speed, Ledge climb, Grabbing and Player's swings. The reasoning and the first values are in [scale-and-movement](../notes/scale-and-movement.md). Change them there.

What this todo's own questions settled. Settled on 2026-12-26. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| One-block steps, up (Q17) | Every creature on the ground goes up a one-block step by itself, however it moves: in a free walk, in a move and when pushed. Only a step of two blocks or more is a wall, for a push too |
| One-block steps, down (Q21) | Every creature on the ground stays on it down a one-block step, however it moves: in a free walk, in a move and when pushed. So it can jump and duck on a slope, and a push dies away there. A jump, or a drop of two blocks or more, takes it into the air |
| Change of speed (Q16) | A free walk takes about 6 ticks to full speed and about 12 to reverse, on the ground and in the air. The two are separate numbers in `game/assets/config/params.ron`, with the same first value |
| Forgiven jump press (Q16) | A jump from the ground starts in the tick it is pressed. A press also counts up to 6 ticks before landing, and up to 6 ticks after leaving a ledge |
| Ledge climb (Q18) | With `grab` held in the air, the hands catch a ledge they reach on the side the player faces, rising or falling. The player hangs while it is held, and drops if it is let go. W climbs in about 30 ticks, and a climb once begun goes to its end by itself. It doesn't start with no room on top. No strike or parry until the player stands on top. Any hit, hanging or climbing, makes them let go and fly with its push, as any hit in the air |
| Ledge climb, later (Q18) | Planned, after this todo: a jump away from the wall while hanging, with W and the direction away from it, and a light hit that only shakes the player. Then only a hit that would make a standing creature step or fall throws them off |
| Light weapon (Q19) | An iron sword, `test:iron_sword`, with a moveset of its own: one slash and one parry. The iron axe stays the heavy weapon, with the timing it has now, and the dummy keeps it |
| Sword's slot (Q22) | A new player has the iron axe in the first hotbar slot and the iron sword in the second |
| Map size (Q20) | `terrain.size` is 400 x 100 tiles, about seven views across and three high, with hills wide enough that most slopes go up a block at a time |

**Not in this todo:** turning, giants, holding on to a giant, stamina, and the later part of the ledge climb (its row above). A ledge climb costs no stamina: the Stamina row doesn't list it.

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
- **A push into a one-block step is a push into a wall today,** and makes a creature fall. On finer ground there is such a step everywhere, so until step 6 is built, fights on rough ground have falls that they won't have later.
- **15 times as many tiles are in view,** about 2,040 in place of 135, and each is drawn as a sprite.

## Steps

Each step ends with `./scripts/check.sh` and the headless command for its kind of change ([AGENTS.md](../../AGENTS.md#rules), rule 7). Each takes the **(planned)** mark off what it builds, and updates the specs and feature docs that it makes untrue.

- [x] 1. Double every length, with `TILE_SIZE` at 64, by the table above. Redo the test scenes so that each asks the same question of the larger body. Before starting, save pictures of the player standing, walking, ducking and in each phase of the axe's swing, and compare: the body is the same, the tiles are finer. The scripts in `game/crates/game/tests/scripts/` end the same way as before.
- [x] 2. `TILE_SIZE` to 32. Fix the tests that have 128 written in them (`game/crates/game/tests/headless.rs`). Look at a picture of `wall`, `duel` and the overlay: its lines and numbers are in canvas pixels, and may be too large beside the smaller body.
- [x] 3. A larger map with wider hills: `terrain.size` of 400 x 100, and with it `frequency`, `amplitude`, `base_height` and `player.start`. Look at pictures of several places on it.
- [x] 4. A test scene, `rough`: a long crossing with one-block steps, rises of 2 to 5 blocks, ledges of 6 to 8, pits, and more than one route.
- [x] 5. The new walk and jump: 9 blocks/s, `gravity` about 71 and `jump_speed` about -27. Tests: a jump clears 5 blocks and not 6. Tune the pushes again, so that the axe's hit, miss and parry do what they did.
- [x] 6. Going up and down one-block steps, for every creature on the ground: in a free walk, in a move and when pushed. The hitbox may go up or down at once, but the drawn body rises or sinks over a few ticks. Tests: up and down a stair in both directions, on the ground in every tick, a jump from the middle of a stair, a drop of two takes it into the air, a step under a low roof stops it, a step of two stops it, a move and a push go up one block, a push into a step of two still makes a fall, and no jump is needed anywhere on a one-block slope.
- [x] 7. The walk's change of speed, on the ground and in the air, and the forgiven jump press, with their numbers in the params file. Tests: the ticks to full speed and to reverse, a press 6 ticks before landing or after leaving a ledge jumps and one 7 ticks away doesn't, and no press gives two jumps.
- [x] 8. **The owner's check: is crossing `rough` pleasant, and does the route matter?** Tune with `--data`. If it isn't, stop here and change the plan before building more.
- [x] 9. Left Shift as a held `Actions` field, `grab`: the keys, scripts and recordings, `--hold`, the digest and the state dump.
- [x] 10. The ledge climb: catching, hanging, climbing, letting go and being thrown off, with a pose for hanging and for the climb. Tests: ledges of 6 and 8 blocks are climbed and one of 9 isn't, nothing is caught without `grab`, letting go of `grab` drops a player who hangs and doesn't stop a climb, a hit throws the player off in both, no climb ends inside a tile, and one with no room on top doesn't start.
- [x] 11. The iron sword: its item, its moveset, a slash of about 30 ticks at around 60% of the walk, less in the blow, a parry, and their poses. A new player has it in the second hotbar slot. A script for the slash's hit, played by the headless tests.
- [ ] 12. Checked by the owner in the running game: `rough`, `duel` with both weapons, and a new instance. With the owner's agreement, measure [the frame time](../spec/debug-tools.md#the-target) with the larger view.
- [ ] 13. Last read through: feature docs, specs, the map, the terms, the roadmap and CHANGELOG.md.

## Open questions

None. Q23, whether a light weapon can hold a fallen creature down, is settled in [decisions](../decisions.md#notes): it stays so for now. Q16 to Q22 are settled in the [decisions](#decisions) above. Give a new question the next free number, Q24.

## Files

New:

- Poses for the climb in `game/assets/soulrend/poses/`
- `game/assets/test/items/iron_sword.ron`, `game/assets/soulrend/movesets/sword.ron`, `game/assets/soulrend/moves/sword/`, `game/assets/soulrend/poses/sword/`
- Scripts in `game/crates/game/tests/scripts/`

Changed:

- `game/crates/data/src/consts.rs`, `game/crates/data/src/params.rs`
- `game/assets/config/params.ron`, `game/crates/data/test_values/params.ron`
- `game/assets/soulrend/kinematics/test.ron`, `game/assets/soulrend/legs/test.ron`, `game/assets/soulrend/head/test.ron`, `game/assets/soulrend/segments/test/`, `game/assets/soulrend/joints/test/`, `game/assets/soulrend/poses/`, `game/assets/soulrend/moves/axe/`
- `game/assets/test/items/iron_axe.ron`
- `game/crates/sim/src/movement.rs`, `game/crates/sim/src/scene.rs`, `game/crates/sim/src/creature.rs`, `game/crates/sim/src/player/actions.rs`
- `game/crates/sim/src/balance.rs`, `game/crates/sim/src/fall.rs`, `game/crates/sim/src/digest.rs`
- `game/crates/sim/src/test_scenes.rs`, `game/crates/sim/src/instance.rs`
- `game/crates/render/src/overlay.rs`
- `game/crates/game/src/controls.rs`, `game/crates/game/src/runtime.rs`, `game/crates/game/src/replay.rs`, `game/crates/game/src/args.rs`, `game/crates/game/src/headless.rs`
- `game/crates/game/tests/headless.rs`, `game/crates/game/tests/scripts/`, and the unit tests beside the files above
- `docs/spec/` (movement, kinematics, combat, rendering, world, items, data, debug-tools, headless-render, main-loop) and their feature docs, `README.md` for the keys, `CHANGELOG.md`

## Notes

- 2026-12-26: written from the decisions of that day. Step 8 comes before the climb and the light weapon, since the lower speed is the largest risk and the rest builds on it.
- 2026-12-26: One-block steps, up (was Q17). Considered every creature however it moves, walks and moves but not pushes, and a free walk only. The first won: small bumps never decide a fight, and only a step of two blocks or more is a wall.
- 2026-12-26: One-block steps, down (Q21, raised by step 6). Considered staying on the ground however a creature moves, only in a free walk, and falling as today. The first won: it is the other half of the way up, and a slope is then ground in both directions.
- 2026-12-26: Change of speed and Forgiven jump press (was Q16). Considered 6 ticks to full speed on the ground and in the air, a slower change in the air, and full speed at once as today. The first won: the body has weight without delay, and a jump can still be steered. The air has its own number so that the second can be tried in step 8 without a rebuild.
- 2026-12-26: Ledge climb (was Q18). Considered hanging until W climbs, a catch that climbs at once, and hanging with a jump away and light hits that only shake. The owner chose the first, with the third planned for later: the player picks the moment to go up, and it works as holding on to a giant will.
- 2026-12-26: Light weapon (was Q19). Considered an iron sword with its own moveset, a light axe that uses the axe's moves, and making the iron axe quicker. The first won: light and heavy can be compared, the sword keeps its walk while it swings, and the dummy's axe stays slow enough to read.
- 2026-12-26: steps 1 to 7 are built. The two moves of the scale were checked one after the other and committed as one. `jump_speed` is -28, since at -27 a jump rises 4.9 blocks and doesn't get onto a rise of 5. The lengths in `fall.rs` had two more numbers to double, in `Limp::new` and `Limp::step`, and `LEAST` in `balance.rs` is a speed too.
- 2026-12-26: `rough` can be crossed both ways by jumps alone, so step 8 can be played before the ledge climb exists. Its ledges of 6 to 8 are shortcuts.
- 2026-12-26: the owner played `rough` for step 8: it feels good, with no number changed.
- 2026-12-26: steps 9 and 10 are built. What a ledge does to a creature is in the state dump, as `ledge`, and not the key. Three things that the plan left open: only a press of W climbs, so that a W still held from the jump doesn't; a W held through the climb doesn't jump on top; and after a hit the key has to be let go before it catches again. The hang is by one hand, since the other shoulder is too far from the wall.
- 2026-12-26: the owner played the ledge climb: it feels right. Step 11 is built, with `line: Mid` for the slash. It raised Q23: a sword can hold a fallen creature down.
- 2026-12-26: the frame time for step 12 is measured, and within [the target](../spec/debug-tools.md#the-target): 99% of `frame` 1.9 ms and of `work` 1.1 ms ([the figures](../features/debug-tools.md#frame-times)). The owner's look at the rest of step 12 is left.
