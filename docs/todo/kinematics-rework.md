# kinematics-rework

Finish the kinematics rework that the last commits before the restructure began. Creating an instance works since part 1, and the player is drawn since part 2's drawing step. It hasn't been checked in the running game yet.

- **Feature:** `kinematics` ([doc](../features/kinematics.md))
- **Added:** 2026-12-22
- **Progress:** 11/14 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** creating an instance starts play, and the player is drawn as a body that walks.

## Decisions

Settled on 2026-12-23. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| Keeping up with the walk | A run: a foot grips, then both are off the ground until the next landing. The player's speed stays as it is ([the walk](../spec/kinematics.md#the-walk)) |
| Player's size | Twice as large, hitbox and body: a hitbox of 1 x 2 blocks, with every part and the walk's lengths scaled to match. A step of its own, before the old files are dealt with |

## Open questions

None of these blocks a step. The walk and the drawing are built with each recommendation, and all are best judged at "Checked in the running game". How they work now is in [the walk](../spec/kinematics.md#the-walk) and [drawing](../spec/kinematics.md#drawing).

2. **What does `friction` mean?** Its old comment, "used for leg-drag walk animations", could be read two ways. Affects only leg sets with a value other than 1, and there are none yet.
   - a. Grip: 1 stays where it lands, 0 slides along under the body. **Recommended:** it is what friction means, and the player's legs are already 1.
   - b. Drag: 1 is a leg dragged behind, 0 a normal step. The player's values would become 0.
3. **What do the legs do in the air?** Affects only the look.
   - a. Gather below the hips with the knees bent. **Recommended:** landing is smooth, and nothing leaves the hitbox.
   - b. Keep running.
   - c. Stretch down, which puts the feet below the hitbox.
4. **Are `stride` 1.2, `step_height` 0.2, `pace_change` 70 and `walk_speed` 0.2 right?** At twice the size, both feet are off the ground for only 0.029 s of each 0.2 s step, where it was 0.114 s, and the legs swing almost three times as fast past the body. Affects only `game/assets/soulrend/legs/test.ron` and the tests that use its numbers.
   - a. Keep them, and judge in the running game. **Recommended:** no foot slides, it is still a run, and only watching it can settle the look.
   - b. `walk_speed` 0.4: the same walk as the small body's, at half the pace. Both feet are off the ground for 0.229 s of each 0.4 s, and it takes 2.5 steps a second in place of 5.
   - c. `stride` 1.4: one foot is always down at full speed, so it is a walk. That goes against the settled run.
5. **Is standing too crouched?** Each leg segment is 61° from vertical, with the knee 0.410 blocks forward (53 canvas pixels). It follows from the body's sizes: legs of 0.938 blocks under hips 0.578 blocks above the ground. Affects the leg's `segments/` file, and through it how far a foot can reach. Seen in saved frames: standing, the body is 166 canvas pixels wide on a hitbox of 128, and while walking the trailing knee goes up to 8 pixels below the ground, drawn over the tiles.
   - a. Leave the lengths, look at it drawn, then shorten the leg segments if it looks wrong. **Recommended:** it can't be judged before then.
   - b. Shorten the leg segments now.
6. **Are the legs in front of the torso or behind it?** Affects only the order in `draw_player`.
   - a. Every limb in front. **Recommended:** it is the order in the step and in the old version, and a raised thigh stays visible.
   - b. Legs behind, arms in front. The hips look cleaner, but a raised thigh disappears behind the torso.
   - c. The far arm and leg behind, the near ones in front, swapping when the creature turns. It has the most depth, but the parts swap at once on a turn, and the limbs' files would have to say which side is which.

## Steps

### Part 1: creating an instance works

- [x] Settle the format, and write it into [the spec](../spec/kinematics.md#the-files): the Kinematics format, Body sizes and Held weapon rows in [decisions](../decisions.md#decisions).
- [x] Read RON: the loader takes `.ron` files beside `.json` ones, by the same type folders and keys ([data](../spec/data.md#from-json-to-ron)). Turn on `implicit_some`, so an optional field is written as its plain value. `AssetError` stops saying JSON. A test parses one value from both formats.
- [x] Bring the types up to the spec:
  - Add `HeadRegistryData` (`width`, `height`, `weight`, `sprite`) with its registry and type folder, and `head: Option<String>` on the body.
  - Say in the comments that sizes and lengths are in blocks. `Movement::new` stops dividing by `TILE_SIZE`, and `draw_player` multiplies by it.
  - Take `weapon` out of `ArmPairRegistryData`. `ArmPair` in `sim` gets `weapon: Option<HeldWeapon>`.
- [x] Write the player's body in RON, all under the key `soulrend:test`: the body, torso, head, leg set and arm pair; four limbs; and the segments and joints they share. Take the sizes from `test.json`, divided by 128, and delete it. Take `soulrend:test` off `KNOWN_BROKEN`, and `embedded_assets_parse` passes.
- [x] Tests: `Player::new` works and its size is 0.5 x 1 blocks, and every key the body names is registered.
- [x] Checked in the running game: creating an instance starts play, and walking, jumping and landing work. The player is still not drawn. Update the docs that say it panics (`README.md`, [main-loop](../spec/main-loop.md#edge-cases), [kinematics](../spec/kinematics.md)) and CHANGELOG.md.

### Part 2: the player is drawn

After `rendering-wgpu` (done), so that limbs are only ever drawn with wgpu (the Rewrite order row in [decisions](../decisions.md#decisions)).

- [x] Build `KinematicsData` from the registry in `Creature::new`.
- [x] Solve a limb: from a hip or shoulder, a target and the way it bends, the angles of its upper and lower segments. In `sim`, with tests for a reachable target, one too far and one too close.
- [x] Step the legs with the walk, using `walk_speed` and `friction` from `LegSetRegistryData`, in `Creature::update`. Make `Player::move_player` call it. The creature keeps which way it faces, which decides how knees and elbows bend. Arms hang at rest.
- [x] Draw the torso, the head on top of it, the segments, and the joints over them, in `draw_player`. It takes the body from the creature's `kinematics_id`.
- [x] Make the player twice as large, hitbox and body, 1 x 2 blocks: its files in `game/assets/soulrend/`, the walk's lengths with them, and the tests and docs that give its sizes.
- [ ] Decide what happens to `kinematics.rs.disabled`, `game/assets/soulrend/pose/` and `game/assets/test/demo/`, with the owner, once nothing is needed from them.
- [ ] Checked in the running game.
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `game/Cargo.toml`, `game/crates/data/Cargo.toml` (`ron`)
- `game/crates/data/src/assets.rs`: the loader, the head's registry, `KNOWN_BROKEN`
- `game/crates/data/src/kinematics.rs`
- `game/crates/sim/src/kinematics.rs`, `game/crates/sim/src/kinematics/tests.rs`, `game/crates/sim/src/kinematics.rs.disabled`
- `game/crates/sim/src/creature.rs`, `game/crates/sim/src/creature/tests.rs`, `game/crates/sim/src/player.rs`, `game/crates/sim/src/player/tests.rs`, `game/crates/game/src/in_game.rs`, `game/crates/sim/src/movement.rs`, `game/crates/sim/src/movement/tests.rs`
- `game/crates/render/src/player.rs`, `game/crates/render/src/player/tests.rs`, `game/crates/render/src/scene.rs`
- `game/crates/game/src/frame/tests.rs`
- `game/assets/soulrend/kinematics/`, and `torso/`, `head/`, `legs/`, `arms/`, `limbs/`, `segments/` and `joints/` beside it (new)

## Notes

- 2026-12-23: Keeping up with the walk (was question 1). Considered a run, a foot that slides, faster steps and a slower player. The run won: no foot slides, and the player's speed stays. The owner also asked for a larger player, as a step in between.
- 2026-12-23: Player's size (was question 7). Considered twice as large, one and a half times, and a larger body on the same hitbox. Twice won: it is the size of the old demo body, and longer legs suit the player's speed. The player no longer fits under a ceiling one block high.
- 2026-12-22: the steps of part 2 are inferred from the types and their comments. Check them against the owner's plan.
- 2026-12-22: updated for the settled format and split around the wgpu rewrite. The head's fields and its place on top of the torso are proposals.
- 2026-12-22: `test.json` names sprites that don't exist. The keys of the textures in `game/assets/test/limbs/` leave the folder out: `test:basalt_top`, `test:deepslate` and `test:acacia_log`. `iron_bars`, `deepslate_bricks` and `reinforced_deepslate_top` aren't in `game/assets/`.
- 2026-12-22: part 1 is done. `test.json` gave the sizes and the limbs' weights. The rest of the body's numbers are first guesses to tune when it is drawn: the torso is centred in the hitbox (`vertical_offset` 0), which leaves the head just inside its top; `walk_speed` is 0.2 s and `friction` 1 for each leg; a limb's weight is split between its segments and joints; joints are as wide as their limb. The missing sprites are replaced with `test:acacia_log` (arms), `test:deepslate` (legs) and `test:basalt_top` (joints).
- 2026-12-22: the legs are 60 canvas pixels long and the hips about 37 above the ground, so the knees are well bent when standing, as in the old version.
- 2026-12-23, building `KinematicsData`:
  - Inferred: `LegSet` and `Limb` get a `registry_data` key; `ArmPair` and `KinematicsData` don't (mirrors `Segment` and `Joint` in `game/crates/sim/src/kinematics.rs`, and `Movement::kinematics_id`).
  - Inferred: each type has `new(key)`, and a missing key stops with `global_panic!` (mirrors `game/crates/sim/src/movement.rs`).
  - Inferred: no `Default` on the state types (mirrors the `new_without_default` comment in `game/Cargo.toml`).
  - Inferred: [angles](../spec/kinematics.md#angles) are clockwise radians from hanging straight down, measured from the world (mirrors `SpriteParams::rotation` in `game/crates/render/src/canvas.rs`; the zero is a free choice, taken so that a straight leg and a flat foot are both 0).
  - Inferred: a new creature is at rest, with a full `walk_speed` before its first leg switch (from "Arms hang at rest" in the step on walking, and the comment on `walk_speed` in `game/crates/data/src/kinematics.rs`).
- 2026-12-23, solving a limb ([bending a limb](../spec/kinematics.md#bending-a-limb)):
  - Inferred: `solve_limb` is a pure function that takes the lengths and returns the upper and lower angles (mirrors `approach` in `game/crates/sim/src/helper/approach.rs`, and the tuple `ArmPair::arms`).
  - Inferred: a new enum `Bend`, not `Direction`, whose `Up`, `Down` and `None` would mean nothing here (mirrors `LegSide` in `game/crates/sim/src/kinematics.rs.disabled`).
  - Inferred: the side is relative to the limb, not to the screen (from "which way it faces, which decides how knees and elbows bend" in the step on walking; the old solver chose by screen side).
  - Inferred: a target too far away leaves the limb straight towards it (mirrors `evaluate_skeleton` in `kinematics.rs.disabled`, without its 0.5 px of slack).
  - Inferred: a target too close folds the limb flat, and one at the hip counts as straight below (no precedent: the old limbs had equal halves, and a target at the hip put the knee on the hip).
  - Inferred: the joints' angles are set in the step on walking, when the segments' angles are first written: `Flat` is 0, `Midpoint` is the mean of the two segments' angles, and `Controlled` is left alone (from the comments on `JointBalance` in `game/crates/data/src/kinematics.rs`).
- 2026-12-23, stepping the legs ([the walk](../spec/kinematics.md#the-walk)):
  - Inferred: feet are worked out from the hip each update, not stored. The only new state is `LegSet::pace` and `Creature::facing` (from "Positions aren't stored" in [the spec](../spec/kinematics.md#model)).
  - Inferred: `current_leg` is the leg that landed last (mirrors `planted_side` in `game/crates/sim/src/kinematics.rs.disabled`).
  - Inferred: an enum `Facing`, not `Direction`, starting `Right` (mirrors `Bend` in `game/crates/sim/src/kinematics.rs`; the start is a free choice).
  - Inferred: facing follows `Actions::direction` (mirrors the `match` in `game/crates/sim/src/movement.rs`).
  - Inferred: knees bend forward and elbows back (from "which way it faces, which decides how knees and elbows bend" in the step; the directions are a person's).
  - Inferred: `other_limbs` hang straight and bend as elbows do (from "Arms hang at rest"; no body has any).
  - Inferred: a foot's sole, not its middle, is on the ground (from `Flat` in `game/crates/data/src/kinematics.rs`, "Flat on the ground"). Drawing must centre each joint on the end of its segment for this to hold.
  - Inferred: the walk's numbers are fields of the leg set, not constants (rule 9 in [AGENTS.md](../../AGENTS.md); mirrors `walk_speed` in `game/assets/soulrend/legs/test.ron`).
  - Inferred: `pace` changes through `approach` (mirrors the walk's stop in `game/crates/sim/src/movement.rs`).
- 2026-12-23, drawing the body ([drawing](../spec/kinematics.md#drawing)):
  - Inferred: `draw_player(canvas, player, scene, central_coordinates)` (mirrors `draw_scene` in `game/crates/render/src/scene.rs`).
  - Inferred: `render` shares `view_corner` and `to_canvas` (from the first step of [debug-tools-overlay](debug-tools-overlay.md)).
  - Inferred: limbs are drawn over the torso, one whole limb at a time, legs first (mirrors `draw` in `game/crates/sim/src/kinematics.rs.disabled` for being over the torso, and the field order of `KinematicsData`).
  - Inferred: joints cover their own limb's segments, not later limbs' (from the comment in `LimbRegistryData`, `game/crates/data/src/kinematics.rs`).
  - Inferred: the head's bottom edge is on the torso's top edge, and both are centred across (mirrors `head_pos` in `game/crates/sim/src/kinematics.rs.disabled`).
  - Inferred: `vertical_offset` moves the torso up (from its comment in `game/crates/data/src/kinematics.rs`).
  - Inferred: facing flips no sprite and changes no order (free choice; the old version did neither).
  - Inferred: the body's corner is rounded to a whole pixel, and its parts aren't (mirrors the rounding in `draw_player` before this step, and `draw_rich_text`).
  - Inferred: a missing sprite panics (mirrors the item slot in `game/crates/game/src/menu/widget.rs`).
  - Inferred: the commented-out drawing code in `render/src/player.rs` and `sim/src/creature.rs` is deleted; this step replaces it.
- 2026-12-23, making the player twice as large:
  - Inferred: the player starts at (4, 9), so its feet stay where they were (keeps the place in `game/crates/sim/src/creature.rs`).
  - Inferred: `walk_speed`, `pace_change`, `friction` and the weights keep their values (from "the walk's lengths" in the step; a time, a rate and ratios aren't lengths, and nothing uses the weights).
  - Inferred: tests of a whole creature take its size from `movement.size` (mirrors `foot_at_rest` in `game/crates/sim/src/creature/tests.rs`).
  - Inferred: the movement tests keep their hand-built 0.5 x 1 body (mirrors the comment on `body_at` in `game/crates/sim/src/movement/tests.rs`).
