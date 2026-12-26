# general-first-fight

Build the first fight: the player swings an axe at a dummy, and the dummy swings back and can be parried. Moves are authored as data; the weapon's path, the parry's rules and a balance number decide what comes of them. It follows the kinematics of the owner's other project, *a-tally-of-those-who-died*, cut down for 2D and for platforming.

- **Feature:** `general` (movement, kinematics, items, debug-tools, and a new feature, `combat`)
- **Added:** 2026-12-25
- **Progress:** 15/15 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** in the running game, the player hits a dummy with an overhead axe swing and it flinches, steps or falls by how hard it was hit; the player parries the dummy's own swing, or is hit by it; and the owner says it feels right.

## Decisions

Those settled on 2026-12-25, before the work began, are rows in [decisions](../decisions.md#decisions), from Parries to Duck. Their details are in [combat](../spec/combat.md), [kinematics](../spec/kinematics.md#poses) and [items](../spec/items.md#the-weapon-in-hand). Change them there.

An answer given while this todo is worked on goes in a table here first. It moves to [decisions](../decisions.md#decisions) in the commit that builds it. None is waiting now.

## Design

It is in the spec: [combat](../spec/combat.md), [poses](../spec/kinematics.md#poses) and [the weapon in hand](../spec/items.md#the-weapon-in-hand). What no row in [decisions](../decisions.md#decisions) covers is the agent's proposal, names included: follow it unless it can't work, and then say so in the [notes](#notes).

What wasn't built yet was marked **(planned)** there, and each step took the mark off what it built. None is left. Each also updates what else its change makes untrue. These describe what is built today, so they weren't changed ahead of the code:

| Step | Docs it has to change |
| --- | --- |
| 3 | [items](../spec/items.md), and [menus](../spec/menus.md) for how the hotbar is drawn. [world](../spec/world.md#a-new-instance): the axe is in the head slot. [main-loop](../spec/main-loop.md#the-tick): Keys. [movement](../spec/movement.md#model): `Actions`. [debug-tools](../spec/debug-tools.md#the-format): the format's fields. [headless-render](../spec/headless-render.md#a-menu-screen) and rule 7 of `AGENTS.md`: the example of the inventory with the mouse at 400,210. The keys in `README.md`, and `CHANGELOG.md` |
| 4 | [world](../spec/world.md#model): `Instance`. [main-loop](../spec/main-loop.md#model): `InGameState::previous`. [headless-render](../spec/headless-render.md#the-state-dump): the dump and the digest. [debug-tools](../spec/debug-tools.md#test-scenes): the scenes and the overlay |
| 5 | [data](../spec/data.md): the types, the check, and the line about `moveset` in Deferred. [items](../spec/items.md): the weapon moves that nothing uses. [main-loop](../spec/main-loop.md#the-tick): the mouse buttons. [movement](../spec/movement.md): `Actions` and A step. The keys in `README.md`, and `CHANGELOG.md` |
| 6 | [items](../spec/items.md#the-weapon-in-hand): `edge`. [movement](../spec/movement.md#tunables): that nothing uses `player.stats` and `player.attributes`. [headless-render](../spec/headless-render.md#the-state-dump): `hp` in the dump. [debug-tools](../spec/debug-tools.md#the-overlay): the swept area |
| 7 | [movement](../spec/movement.md): A step and Collision. [kinematics](../spec/kinematics.md#what-is-used-today): that nothing uses the weights. `docs/features/kinematics.md`: the torso's weight, in Gotchas |
| 10 | [debug-tools](../spec/debug-tools.md#test-scenes): the scene |
| 11 | [headless-render](../spec/headless-render.md#the-state-dump): which rule of a parry failed |
| 12 | [movement](../spec/movement.md) and [kinematics](../spec/kinematics.md): in a fall the points are the state, and the hitbox follows without colliding |

## Steps

Each step ends with `./scripts/check.sh` and the headless command for its kind of change ([AGENTS.md](../../AGENTS.md#rules), rule 7).

- [x] 1. Docs first: rows in `docs/decisions.md`, `docs/features/combat.md` and `docs/spec/combat.md`, with what isn't built marked **(planned)**, and `combat` in the feature index and the map. Add move, pose, parry and push to the terms.
- [x] 2. Poses: the type, its registry, blending, mirroring, the lean, the lowered hips, the drawn weapon, and the duck. Look at pictures of one pose facing each way, and of a duck. With no pose set and nothing in hand, every picture is the same to the byte as before.
- [x] 3. The weapon in hand: picking a hotbar slot with 1 to 9, the new player's axe in the first, and the hotbar in play. Look at a picture with each of two slots picked.
- [x] 4. More than one creature in an `Instance`, covered by the digest, the state dump, drawing and the overlay. A test scene with a standing dummy.
- [x] 5. Moves: the file format, the phases, the locked facing, the slowed walk, the input, and the axe's overhead swing. `--check assets` finds a moveset, a move or a pose that doesn't exist, and phases or key poses that don't fit.
- [x] 6. Hits: the sweep, one hit per swing, and `hp`. The overlay draws the swept area and the part that was hit. Tests: a fast swing can't skip a thin part, a high thrust, made in the test, misses a duck, two swings in one tick both land, and the creatures' order doesn't matter.
- [x] 7. Balance: `push`, moving the hitbox by it, the states, the flinch, the catching step and the stumble. Tests for each state, that a push carries a creature off a ledge, that a wall stops a slow one and a fast one makes a fall, and that walking, turning, jumping and landing never leave `Steady`.
- [x] 8. Missed swings cost balance, by `own_push`. A test that the axe's miss recovers, and that a hit during a stumble makes a fall.
- [x] 9. **The owner's check: does hitting the dummy feel right?** Tune the numbers with `--data` and the move's file. If it doesn't feel right, stop here and change the plan before building more.
- [x] 10. The dummy that swings, and being hit by it.
- [x] 11. Parries, by [the rules](../spec/combat.md#parries), with a parry for the axe. Tests: the same parry makes a light attacker stumble and a heavy one only step, each rule failing alone, and the first and last working ticks and the ones just outside them.
- [x] 12. Falls and get-ups. Tests: a body comes to rest on flat ground, on a step and after a ledge, never ends inside a tile, and gets up, after a crawl if it lies in a gap one block high. A hit on a fallen body delays its getting up. The same run twice gives the same digest.
- [x] 13. A script for each outcome (a hit, a miss, a parry, a fall), played by the headless tests.
- [x] 14. Checked by the owner in the running game: hits, misses, parries, falls and get-ups, facing both ways, and beside walls and ledges.
- [x] 15. Update the feature docs, the specs, the map, the roadmap and CHANGELOG.md. The docs of steps 2 to 13 go in with each step; this is the last read through.

## Open questions

None. Q1 to Q8 were settled on 2026-12-25. Give a new question the next free number, Q9: the Q-numbers in the older [notes](#notes) are of earlier questions.

## Files

New:

- `docs/features/combat.md`, `docs/spec/combat.md` (step 1)
- `game/crates/data/src/moves.rs`, `game/crates/data/src/poses.rs`
- `game/crates/sim/src/kinematics/pose.rs`, `game/crates/sim/src/kinematics/parts.rs`
- `game/crates/sim/src/kinematics/footing.rs`, `game/crates/sim/src/helper/sum.rs`
- `game/crates/sim/src/dummy.rs`
- `game/crates/sim/src/combat.rs`, `game/crates/sim/src/combat/sweep.rs`, `game/crates/sim/src/balance.rs`, `game/crates/sim/src/fall.rs`
- `game/assets/soulrend/movesets/`, `game/assets/soulrend/moves/`, `game/assets/soulrend/poses/`
- `game/crates/game/src/menu/hotbar.rs`, `game/assets/soulrend/gui/hotbar/`, `game/assets/soulrend/window/picked/`
- Scripts in `game/crates/game/tests/scripts/`

Changed:

- `game/crates/data/src/kinematics.rs`, `game/crates/data/src/key.rs`, `game/assets/soulrend/torso/test.ron`, `game/crates/sim/src/player/inventory.rs`, `game/crates/sim/src/player.rs`
- `game/assets/soulrend/kinematics/test.ron`, `game/crates/data/src/lib.rs`, `game/crates/sim/src/lib.rs`
- `game/crates/data/src/assets.rs`, `game/crates/data/src/check.rs`, `game/crates/data/src/params.rs`, `game/crates/data/src/items/weapons.rs`
- `game/crates/sim/src/helper.rs`, `game/assets/config/params.ron`, `game/crates/data/test_values/params.ron`, `game/assets/test/items/iron_axe.ron`
- `game/crates/sim/src/kinematics.rs`, `game/crates/sim/src/creature.rs`, `game/crates/sim/src/movement.rs`, `game/crates/sim/src/player/actions.rs`
- `game/crates/sim/src/instance.rs`, `game/crates/sim/src/step.rs`, `game/crates/sim/src/digest.rs`, `game/crates/sim/src/test_scenes.rs`
- `game/crates/game/src/frame.rs`, `game/crates/game/src/menu/layout.rs`, `game/crates/game/src/menu/widget.rs`, `game/crates/game/src/menu/screen.rs`, `game/crates/data/src/ui.rs`
- `game/assets/soulrend/gui/inventory/data.ron`
- `game/crates/render/src/creature.rs` (it was `player.rs` until step 4), `game/crates/render/src/overlay.rs`, `game/crates/render/src/canvas.rs`
- `game/crates/game/src/controls.rs`, `game/crates/game/src/runtime.rs`, `game/crates/game/src/input_state.rs`, `game/crates/game/src/in_game.rs`, `game/crates/game/src/headless.rs`
- `game/crates/game/src/state.rs`, `game/crates/game/src/replay.rs`, `game/crates/game/src/args.rs`
- The specs and feature docs in [Design](#design)'s table

## Notes

- 2026-12-25: the owner asked how the other project's kinematics would work in 2D, chose rules for parries, and asked for this todo. The rest of the design was the agent's. The owner settled its open questions the same day ([decisions](../decisions.md#decisions)).
- 2026-12-25: parries by physical contact were considered. They need the weapons and arms simulated all the time, a much larger project. In a side view everything is also in one plane, so weapons would clash by accident all the time. And a player can learn a rule more easily than a simulation's result, which suits "the player can see why it happened" in [the vision](../vision.md#what-it-should-feel-like).
- 2026-12-25: what the other project learned. Legs that really carried the body ran at 0.8 m/s where 5 was wanted, so it moved to a balance model that drives the body. That works there. Its strikes and parries are planned but not built, so nothing here about combat has been proven by it.
- 2026-12-25: its model drives the pelvis by a limited force. Here the hitbox leads instead, because the player's walk reaches 7 blocks per second at once, and a force would make platforming feel slow to answer.
- 2026-12-25: left out, for later todos: picking between several parry moves, enemies that decide, dodges and rolls, stamina costs, more moves and follow-ups, wounds to single limbs, learning an enemy's moves, bodies that aren't humanoid, a hitbox that shrinks in a duck, and sound.
- 2026-12-25: a horizontal slash can't be told from a thrust in a side view, so strikes are overheads, thrusts, rising cuts and sweeps.
- 2026-12-25: knockback (was Q3). Considered moving the hitbox, only posing the body, and moving it only in stumbles and falls. The owner chose moving it: what is seen then matches the balance rule, and ledges and walls matter in a fight.
- 2026-12-25: falls (was Q2). Considered our own small simulation, `rapier2d` and authored falls. The owner chose our own: its state is plain data, which replays and the digest need, and authored falls look wrong on the ledges and walls that knockback sends bodies to.
- 2026-12-25: what a parry does (was Q1). Considered a fixed stumble, a push that balance decides, and only stopping the strike. The agent recommended the fixed stumble, for a reward that is always the same. The owner chose the push: heavy attackers resist it with no special case.
- 2026-12-25: the lines a parry covers. Considered the weapon deciding, aiming with the mouse, and every parry covering every line. The owner chose the weapon, and wants the player to pick between several parry moves eventually. So strikes have to be told apart from the start, and the file format has room for more parries.
- 2026-12-25: moving during a move (was Q4). Considered a slowed walk set for each phase, standing still, and moving freely. The owner chose the slowed walk: swings stay a commitment without a dead stop, and a move can still root its owner with zeros.
- 2026-12-25: step 1 moved the decisions and the design to the docs. The design as first written is in commit `f7fe1e0`, in this file. These parts of it couldn't work and were changed:
  - A hit from the front would have cancelled the push of a missed swing, and steadied the attacker. Now any hit on a `Stumbling` creature makes it fall.
  - A state read in every tick could have become a fall with no new push, since a move's phases have different `reach`. Now a state gets worse only when a push is added, or on landing.
  - `push` never reached 0, and the walk only goes back to rest at exactly 0. Now it is 0 below 0.01 blocks per second.
  - The state `Controlled` had the name of a `JointBalance`, which a hand with a weapon has. It is `Steady`.
  - A pose for the left and the right hand can't be mirrored: the shoulders are at the two edges of the hitbox, so the reach would depend on the facing. They are the front and the back hand.
  - `test:iron_axe` names its moveset `soulrend:movesets/axe`, but a type folder isn't part of a key ([keys](../spec/data.md#keys)). `game/assets/soulrend/movesets/axe.ron` will be `soulrend:axe`, so step 5 changes the item.
- 2026-12-25: what the design left open about balance, to review:
  - Inferred: `push` dies away as `e^(-ωt)`, the only way that carries a creature `push / ω` (follows from the design)
  - Inferred: `push` doesn't die away in the air (mirrors `game/crates/sim/src/kinematics.rs`, where the air has no ground to walk along). A push of 4 carries a standing player 0.76 blocks, but one hit at the start of a jump about 4. To judge at step 9
  - Inferred: the feet and a step are measured from the body's files, `stride` included, so a larger body is steadier (mirrors `game/assets/soulrend/legs/test.ron`)
  - Inferred: if one push of a tick was a hit, they all count as a hit (follows from "from anything else" in the design)
  - Inferred: at a wall, only the walk or the push that leads into it becomes 0 (mirrors `game/crates/sim/src/scene.rs`, where a velocity that leads away is kept)
  - Inferred: in the air each tick moves a creature by `push` times the tick's length (mirrors `game/crates/sim/src/movement.rs`, where a velocity does)
  - Inferred: a creature that lands with no push since it left the ground is judged by the last tick that had one, so a hit that carries it off a ledge can make a fall (follows from "on landing" in the spec)
  - Inferred: a hit in the tick that a miss or a parry would make a stumble makes a fall, as it would one tick later (follows from the rule for a hit on a `Stumbling` creature)
  - Inferred: a hit in the tick a stumble would end goes first, and makes a fall (follows from the same rule)
  - Inferred: a fall at a wall comes at once, before the strikes are swept, so the creature neither strikes nor parries in that tick, and its strike isn't a miss (follows from "a wall doesn't wait for the landing" in the spec)
- 2026-12-25: what the design left open about moves and hits, to review:
  - Inferred: `weight_index` scales `damage` and `own_push` too (mirrors `game/crates/data/src/items/weapons.rs`: damage times speed stays 1)
  - Inferred: a hit pushes the way the attacker faces, and a parry the way the defender faces (follows from the locked facing)
  - Inferred: a miss is counted at the end of `active`, and a parried strike isn't one (follows from "if it hits nothing" in the design)
  - Inferred: a pick comes before a parry, a parry before a strike, and either before a jump. A move keeps its weapon if the inventory changes (follows from "a move can't be cancelled")
  - Inferred: a held key counts again after a move (mirrors a screen that closes over play, `docs/spec/menus.md`)
- 2026-12-25: what the design left open about bodies and weapons, to review:
  - Inferred: `hp`, `Actions`, the weapon, the move, `push` and the state belong to every creature, and only the inventory to the player (mirrors `ArmPair::weapon` in `game/crates/sim/src/kinematics.rs`)
  - Inferred: a weapon's length, grip, tip and edge are in its `WeaponType` (mirrors its `sprite`, in `game/crates/data/src/items/weapons.rs`)
  - Inferred: a weapon's angle is measured as a segment's (mirrors `Segment::end` in `game/crates/sim/src/kinematics.rs`)
  - Inferred: the body's file names the duck, and a moveset can name a `stance` (mirrors `game/assets/soulrend/kinematics/test.ron`, which names a body's parts by key)
  - Inferred: a change of pose outside a move takes `poses.blend` ticks (mirrors `game/assets/config/params.ron`)
  - Inferred: `sim` works out where the posed parts are, and `render` reads it (mirrors `Segment::end`, which `game/crates/render/src/creature.rs` reads)
- 2026-12-25: step 2 built poses. How later steps use them:
  - A move aims at each key pose with `PoseBlend::aim`, and at its end at the duck, the stance or no pose. Key poses should be less than half a turn apart, since angles go the short way round.
  - Hits read `Creature::parts`, the list that is drawn.
  - The flinch and the catching foot are added in `KinematicsData::held`, which everything that needs the lean, the hips or an end reads.
- 2026-12-25: what step 2 left to infer, to review:
  - Inferred: the registry is `pose` and its folder `poses/`, and a misspelt field in a pose is an error (mirrors `limb` in `game/crates/data/src/assets.rs`, and `game/crates/data/src/params.rs`)
  - Inferred: the pose's state is in `KinematicsData` (mirrors `LegSet::pace` in `game/crates/sim/src/kinematics.rs`)
  - Inferred: the front limb is the one whose `connection_point` is further forward, and a pose places the first arm pair only (follows from "front" and "back" in the spec)
  - Inferred: in a lean, a hand's offset and an unposed arm keep to the world's axes, and `other_limbs` turn with the body (mirrors the angles in `docs/spec/kinematics.md`)
  - Inferred: the arms are drawn back to front by facing, with the weapon between them, and the legs keep the file's order, since swapping them would change today's pictures (follows from "the same to the byte")
  - Inferred: a weapon's sprite has its striking side on the left of the line from grip to tip, and is mirrored facing right (mirrors `game/assets/test/items/iron_axe.png`)
  - Inferred: `edge` waits for step 6, which is the first to use it (follows from the steps: hits are built there)
  - Inferred: a duck slows the walk at once, and neither ducks nor slows in the air (mirrors `game/crates/sim/src/movement.rs`, where a walk starts and turns at once)
  - Inferred: `movement.duck_walk` 0.4, `poses.blend` 6 and the axe's `length` 0.7 are first values, to tune at step 9 (follows from the walk, where one foot is always down at 3 blocks per second or less)
- 2026-12-25: how long a stumble lasts (Q1). Considered at least as long as the move it ended, that with a least time in the params file, and balance alone. The owner chose the first: a heavy miss never frees the attacker sooner, and the move's file sets the opening. By balance alone a stumble is about 14 to 21 ticks.
- 2026-12-25: A and D in the air during a move (Q2). Considered that they do nothing, and that they steer as usual. The owner chose nothing: it makes a swing a commitment.
- 2026-12-25: how deep the duck is (Q3). Considered hips lowered by 0.2, 0.3 and 0.45 blocks, and a rule that keeps knees above the ground. The owner chose 0.3 with a lean of 0.5, as built: a thrust at the middle of a standing head passes over, and the knee goes into the ground only a little and only while walking. The rule would make a planted foot slide.
- 2026-12-25: what play's hotbar does while a screen is open (Q4). Considered not drawing it, keeping it under the screen, and leaving it out only under a screen that shows hotbar slots itself. The owner chose not drawing it, with the picked slot marked in the inventory's own hotbar: otherwise the same nine slots show twice, and only one row can be clicked.
- 2026-12-25: step 3 built the weapon in hand. How later steps use it:
  - `Player::take_in_hand` puts what is in the picked slot in the hand at the start of every tick, and `hold_picked` does after a change to a slot between two ticks. A move keeps its weapon if both return at once while it runs, and the first tick after it takes what is picked then.
  - `Creature::hold` arms any creature, the dummy too.
  - Whatever changes a slot of an instance goes through `Player::swap_slots` or `Player::set_slot`.
  - The mouse does nothing to play's hotbar, so a click over it can strike.
- 2026-12-25: what step 3 left to infer, to review:
  - Inferred: `Actions::pick` is a slot from 0 to 8, not the key's number (mirrors `Hotbar(0)` in a replay's `swaps`, `docs/spec/debug-tools.md`)
  - Inferred: of two number keys in one frame the lower one counts, and of two frames before one tick the later (follows from `keys_pressed`, a set, in `game/crates/game/src/runtime.rs`)
  - Inferred: the number keys are ignored under a screen, and a pick that no tick has had is dropped (mirrors W and R, `docs/spec/menus.md`)
  - Inferred: `--hold` doesn't take a pick (mirrors the dash, `docs/spec/headless-render.md`)
  - Inferred: a replay's version stays 1 (mirrors the rule beside `VERSION`, `game/crates/game/src/replay.rs`)
  - Inferred: the hand follows the slot in every tick, and at once after a swap (mirrors `Creature::update`, which aims at the duck in every tick, `game/crates/sim/src/creature.rs`)
  - Inferred: play's hotbar is a screen's file that nothing opens, with slots of 96x96, 12 from the bottom (mirrors `game/assets/soulrend/gui/inventory/data.ron`; 96 is three times an item's 32 pixels)
  - Inferred: the mark is a white frame, a new three-patch, named by a grid's `picked` (mirrors `sprite` in `SlotGrid`, `game/crates/data/src/ui.rs`)
- 2026-12-25: step 4 built more than one creature, and the standing dummy. How later steps use it:
  - What any creature can have goes in `Creature`, what only the dummy has in `Dummy`, and what only the player has in `Player`. The comparison and the digest cover a new field by themselves.
  - `Instance::creatures` gives them all in a fixed order, the player first. A place in it stands for one creature, so the creatures a strike has hit are a list of places, and place 0 is the player, whose `hp` stops at 1.
  - `sim::step` has the first part of [a tick](../spec/combat.md#a-tick): each creature's `update` in turn. A dummy's `Actions` are set before that loop. The strikes are found after it, from all the creatures, changing nothing. Then what came of them is given to each creature, with the pushes added in the order they were found, so that a run repeats exactly. That last part needs a `creatures_mut`.
  - `Creature::shares_scene` says whether two can meet.
  - A new field in the dump goes in `CreatureDump`, and in the `Creature` of `game/crates/game/tests/headless.rs`. A new line of the overlay goes in `numbers_of`. With about 11 lines the panel reaches the height of the bodies.
  - The swinging dummy counts ticks as the dump does: the step that ends with `tick` 120 is the first that 120 divides.
- 2026-12-25: what step 4 left to infer, to review:
  - Inferred: `name`, `actions`, `hp` and `max_hp` are in `Creature`, and the inventory, `mp` and `stamina` stay in `Player` (mirrors `ArmPair::weapon` in `game/crates/sim/src/kinematics.rs`, and the table in `docs/spec/combat.md`)
  - Inferred: a dummy is a struct around a `Creature`, in a list after the player (mirrors `game/crates/sim/src/player.rs`)
  - Inferred: a dummy's `max_hp` is the player's, `player.attributes.max_hp`, and it starts full (mirrors the body they share, `docs/spec/combat.md`)
  - Inferred: a dummy's place, facing and weapon are constants beside its scene (mirrors `start` in `game/crates/sim/src/test_scenes.rs`, and the owner's 120 ticks)
  - Inferred: the standing dummy holds nothing (follows from the spec: its scene says what it holds, and it never swings)
  - Inferred: the player is drawn over every other creature, and one in another world or scene isn't drawn (mirrors `Instance::scene` in `game/crates/sim/src/instance.rs`, the player's)
  - Inferred: a dump lists every creature of the instance, the player first, and gets a new field in the step that first changes it (mirrors `docs/spec/headless-render.md`)
  - Inferred: the overlay's numbers are for every creature, on one panel (mirrors the dump)
  - Inferred: how many slots there are is in `game/crates/data/src/consts.rs` (mirrors `TILE_SIZE` there)
- 2026-12-25: step 5 built moves and the axe's overhead swing. How later steps use it:
  - A creature strikes in a tick if its `current_move` is there and the `phase` is `Active`. The move is still there in its last tick, after `Creature::update`, and goes at the start of the next. What a strike has hit, and where the edge was, are new fields of `CurrentMove`.
  - Each step adds the fields of a move's file that it is the first to read. What only a strike or a parry has goes in its variant of `MoveKind`. With the first of those fields, put `#[serde(deny_unknown_fields)]` on the enum.
  - The axe's `edge` should start near 0.3 of the way to the tip. From 0.6, a body less than 0.3 blocks away is missed, and creatures walk through each other, so they are often that close.
  - A stumble ends a move by setting `current_move` to `None`. What was left of it is `schedule().end() - tick`. `reach` is read by phase, as `walk` is, and a stumble is one more `Walk`.
  - The swinging dummy asks for a strike by its `actions`, and needs nothing else. `Player` clears nothing in them, so the rule has to take the press back in the next tick.
  - A parry goes in `parries` in `game/assets/soulrend/movesets/axe.ron`. The first tick in which it works is `scaled(first - 1) + 1`: `scaled(first)` can be a tick after its phase's start.
- 2026-12-25: what step 5 left to infer, to review:
  - Inferred: what only a strike or a parry has is in `kind`, an enum (mirrors `ItemType` in `game/crates/data/src/items.rs`)
  - Inferred: a weapon's `moveset` can be left out (mirrors `duck` in `game/crates/data/src/kinematics.rs`)
  - Inferred: a key pose stays in its phase when a weapon's weight scales it (follows from "a key pose on that tick stays on it" in the spec)
  - Inferred: a held A or D turns the creature in a move's first tick, and then the facing is locked (mirrors `Creature::update` in `game/crates/sim/src/creature.rs`, which turns in the tick of the key)
  - Inferred: a parry press with no parry in the moveset does nothing, and a strike in the same tick then starts (follows from "nothing starts" in the spec)
  - Inferred: a move begun on the ground keeps its speed if it leaves it, and one begun in the air slows from the tick after it lands (follows from Q2's answer, and mirrors the duck, which reads the ground at the start of a tick)
  - Inferred: a move is kept until the tick after its last, so that the dump and the later parts of a tick see it (mirrors `Creature::actions`, which stay after the tick)
  - Inferred: a click in the frame in which E closes a screen is the screen's (follows from "never a strike, even if it closes the screen" in the spec)
  - Inferred: a replay's version stays 1, and `--hold` takes neither press (mirrors `Actions::pick`)
  - Inferred: the axe has a stance (follows from `stance` in the spec: with none, the arms hang and it points straight ahead)
  - Inferred: the dump has `facing`, `weapon` and `move`, and the overlay the phase and the tick (mirrors `CreatureDump` in `game/crates/game/src/headless.rs`)
  - Inferred: the swing's numbers are first values, to tune at step 9 (mirrors `game/assets/soulrend/poses/duck.ron`)
  - Inferred: the pose `sunk` leaves the feet free, where the plan planted them. In `recovery` the body moves on with a key held, and both feet slid a quarter of a block with it (follows from the walk, where a gripping foot never slides)
- 2026-12-25: step 6 built hits. How later steps use it:
  - Step 7: a strike's push goes in `Strike` and `Blow`, beside `damage`. Sort the pushes before adding them, as `apply` in `game/crates/sim/src/step.rs` does with damage, and not in the order they were found. The states are read after `hp`, in `apply`.
  - Step 7: a fall that ends a move takes its `hits` with it. So in a trade of hits, the dump and the overlay lose the one that the falling creature landed. If that matters, end the move at the start of the next tick.
  - Step 7: a dummy at 0 `hp` stands until `Falling` is there. Its full `hp` comes back in `Dummy`, not in `Creature`.
  - Step 7: a target counts where it is after its own part of the tick, and what it crossed in that tick isn't swept. Look again at whether a push can carry a thin part past an edge.
  - Step 8: a miss is a strike with no `hits` after its last active tick.
  - Step 9: the axe hits a standing dummy from bodies that overlap by 0.1 blocks to 1.5 blocks apart. One that overlaps the player by more is missed, since the axe comes down in front. The poses decide that, not `edge`. The edge is on the shaft, about 0.2 blocks behind the drawn blade, so a hit counts about a tick after the blade touches.
  - Step 11: `find_blows` is where a parry is asked about, before a `Blow` is made. A parried strike has to be marked as spent in its move.
  - Step 12: `Blow::part` says which points get the push once more.
- 2026-12-25: what step 6 left to infer, to review:
  - Inferred: a strike has a `startup` of at least 1 (follows from the turn in a move's first tick, in the spec)
  - Inferred: `push` waits for step 7, which reads it first (follows from the spec's rule for a move's fields)
  - Inferred: what a strike swept and hit is kept in `CurrentMove`, and goes with the move (mirrors `CurrentMove` in `game/crates/sim/src/combat.rs`)
  - Inferred: the edge goes from one tick to the next much as it is drawn between them (mirrors `Creature::between` in `game/crates/sim/src/creature.rs`)
  - Inferred: parts met within a thousandth of a tick are met at once (follows from "at once" in the spec, and rounding)
  - Inferred: a part's name is its limb's number and its place in the limb (mirrors `KinematicsData::limbs` in `game/crates/sim/src/kinematics.rs`)
  - Inferred: a dummy at 0 `hp` stays there and stands until step 7 (follows from the steps: falls are built there)
  - Inferred: the least `hp` of the player is a constant (mirrors `TICK_TIME` in `game/crates/sim/src/step.rs`; the owner settled the number)
  - Inferred: the overlay keeps the area and the part until the move ends, and `hp` shares a line (follows from the panel's room)
  - Inferred: a `damage` of 20 and the axe's `edge` of 0.3 to 1.0 are first values, to tune at step 9 (mirrors the example in `docs/spec/combat.md`)
- 2026-12-25: step 7 built balance. How later steps use it:
  - Step 8: `Balance::settle` takes a creature's own pushes as `own`, and `Creature::settle` gives it none yet. At the axe's `reach` of 0.4, a miss steps up to an `own_push` of 138 and stumbles above it. About 100 is a clear step. A miss pushes forward, so the flinch takes the blade towards the ground: look at it. A hit from the front soon after a miss counts as it would alone (Q6).
  - Step 8: `moving_about_never_costs_balance` in `game/crates/sim/src/step/tests.rs` swings at nothing, which will cost balance then.
  - Step 9: with one weapon and one move, every axe hit on a standing dummy is the same step, 0.75 blocks. It falls beside a wall and at the fourth hit. To see a flinch or a fall by force alone, try a `push` of 60 or 240 in `game/assets/soulrend/moves/axe/overhead.ron`. That takes a rebuild, not `--data`. A hit at the start of a jump carries a creature about 4 blocks.
  - Step 10: the dummy's own swing goes on through a hit in its wind-up, so the player can't stop it by hitting first.
  - Step 11: a parry's push goes in the attacker's `own`. A `Stability` is plain numbers, so a light and a heavy attacker need no two bodies.
  - Step 12: `get_up` in the body's file is the pose to get up through, and `left` in `Falling` counts the ticks it lies still. A fall at a wall has to start with the push as the tick began, which `Creature::go` has at hand.
  - The scene `brink` has a ledge and a wall behind the dummy. The first hit takes it to the edge, and the second over it and into the wall.
- 2026-12-25: what step 7 left to infer, to review:
  - Inferred: a push moves and dies away by the ground as the tick begins, and the state is read by the ground after the move (mirrors `duck_of` in `game/crates/sim/src/creature.rs`, and `find_blows`, which takes the creatures where they are after their own part)
  - Inferred: `balance.wall_speed` is compared with the push as the tick began (follows from "when it reached the wall" in the spec)
  - Inferred: a wall doesn't start a fallen creature's wait again, and the wait counts only on the ground (follows from "lain still" in the spec)
  - Inferred: only a dummy at 0 gets its `hp` back (follows from the At 0 `hp` row in [decisions](../decisions.md#decisions))
  - Inferred: the catching foot is the one on the side of the push, goes where the creature will come to rest, and the other follows (mirrors the planted foot in [kinematics](../spec/kinematics.md#the-walk))
  - Inferred: the walk's cycle takes the push too only while the creature can't act (follows from "It steps until it has caught itself" in the spec)
  - Inferred: the flinch leans the way of the push, at most as far as for a push that a step can catch (follows from `balance.flinch` in the spec)
  - Inferred: the body's file names `stumble` and `get_up` (mirrors `duck` in `game/assets/soulrend/kinematics/test.ron`)
  - Inferred: a move ended by a hit goes as the next tick begins (mirrors `CurrentMove`, which stays through its last tick)
  - Inferred: a push is at most 60 blocks per second (mirrors the edge case about fast bodies in [movement](../spec/movement.md#edge-cases))
  - Inferred: a body with no legs stands on its hitbox (mirrors `Carriage::of` in `game/crates/sim/src/kinematics/parts.rs`)
  - Inferred: the weights and `h` are read when they are needed and not kept (mirrors `Segment::length` in `game/crates/sim/src/kinematics.rs`)
  - Inferred: a dump leaves out a `push` of 0 and `Steady` (mirrors `weapon` and `move` in `game/crates/game/src/headless.rs`)
  - Inferred: the overlay's `push` line takes the place of `is_grounded`, and the panel is 600 wide (follows from the panel's room; the hitbox's colour says the other)
  - Inferred: the scene `brink` (mirrors `dummy` in `game/crates/sim/src/test_scenes.rs`)
  - Inferred: the axe's `push` and `reach`, the `balance` values and `fall.wait` are first values, to tune at step 9 (mirrors `game/assets/soulrend/moves/axe/overhead.ron`)
- 2026-12-25: step 8 built missed swings. How later steps use it:
  - Step 9: the axe's miss is a step of 0.44 blocks. It is a flinch up to an `own_push` of 83 and a stumble from 139. With `--data` alone, a `gravity` of 10 makes every miss on the ground a stumble. A miss right against a wall makes the player fall, from 0.07 blocks away or less.
  - Step 10: it is the first step in which a hit from the front can meet the push of a miss, which doesn't soften it, and in which a hit on a stumbling creature can be seen. Look at a fall with little push left.
  - Step 11: a parried strike isn't a miss. Mark it in its move, and have `find_misses` in `game/crates/sim/src/combat.rs` skip it. A parry's push goes in the `own` list of `Creature::settle`, the way the defender faces.
  - Step 12: a miss against a wall is an easy way to a fall with the axe in hand.
  - Step 13: a miss needs only a strike at nothing in `flat`. One in `wall`, after a walk up to it, shows the fall there.
- 2026-12-25: what step 8 left to infer, to review:
  - Inferred: a miss is added in the last tick of `active`, so that phase's `reach` counts (follows from "with the hits" in the spec)
  - Inferred: an `own_push` of 0 is no push, and has nothing judged (follows from "gets worse only when a push is added" in the spec)
  - Inferred: a hit on a creature that lies is a hit, so the strike isn't a miss (mirrors `find_blows` in `game/crates/sim/src/combat.rs`)
  - Inferred: `own_push` can be negative, and the check only wants it finite (follows from "a positive one goes the way the owner faces" in the spec)
  - Inferred: the dump and the overlay don't name a miss, since the push and the state show it (mirrors a hit's push there)
  - Inferred: the axe's `own_push` of 100 is a first value, to tune at step 9 (mirrors `push` in `game/assets/soulrend/moves/axe/overhead.ron`)
- 2026-12-25: whether a hit alone can make a stumble (Q5). Considered no, and a stumble for a hit a little beyond a step with a fall for one well beyond it. The owner chose no, as built: a stumble always means that its owner made a mistake, so it always means "strike now". "Done when" said "flinches, stumbles or falls", and now says "steps".
- 2026-12-25: whether a creature's own miss softens a hit from the front (Q6). Considered yes, by the sum of the pushes, as built in step 8; no, a hit counts at least as much as it would alone; and an axe's miss that is a stumble. The owner chose no: a hit in the `recovery` then always does the same, so the player can see why it happened.
- 2026-12-25: Q6 is built, before step 10. What it left to infer, to review:
  - Inferred: **what is left of an earlier hit softens a new one no more than a miss does.** The owner's answer spoke only of a miss. So two hits from two sides in different ticks each count in full, and only hits in one tick cancel. It takes two attackers, so it can't happen in this todo's fight (follows from "the tick's hits by themselves" in [the states](../spec/combat.md#the-states), as the owner's answer was written down). To tell an old hit from an old miss would take a new field in `Balance`
  - Inferred: all hits of a flight count together, so two from two sides cancel there (follows from "every push since the creature left the ground counts as that tick's" in the spec)
  - Inferred: a push from before a ledge is judged on landing by the sum alone (mirrors `Flight::Unpushed` in `game/crates/sim/src/balance.rs`)
  - Inferred: a wall, the flinch and the catching foot go by the sum, which is how the body moves (mirrors `Creature::go` in `game/crates/sim/src/creature.rs`)
  - Inferred: the cap of 60 can still hide a hit, only in the air, if a push stops at the cap and the creature's own push then takes it back in a later tick (follows from the cap in the spec). A push of 60 is 15 times the axe's hit on the player
- 2026-12-25: step 10 built the dummy that swings, in the scene `duel`. The ticks here are of a dump, and k is the number of the swing. How later steps use it:
  - Step 11, the ticks: the dummy's press is in tick 120k, and its blow in 120k + 30 to 120k + 35. A player who stands is hit in 120k + 32 from up to 1.0 blocks between the hitboxes, and in 120k + 33 to + 35 from up to 1.7. From further, or overlapping it by 0.3 or more, the swing misses, in 120k + 35. So from 1.0 blocks, a parry with `ticks: (3, 8)` and the axe's weight, which works in its ticks 4 to 12, has to be pressed in 141 to 149.
  - Step 11, the reward: a parry in tick 152 that makes the dummy stumble holds it to about tick 188, when its swing would have been over (to 212 since Q8 was built, and a click up to 178 makes a fall). The player's axe needs 31 to 36 ticks from the click to its blow. So it only hits in the stumble if the parry itself is over within about 5 ticks of the blow. Look at that when choosing the parry's `recovery`.
  - Step 11: a parried strike isn't a miss, so the dummy doesn't step forward, and the parry pushes it back. Parrying keeps it in the map. To test the rule about facing, let the player turn away.
  - Step 12: falls to look at are those of a hit right after a miss, late in a swing, from behind, in the air, and in a trade, where both fall. In a step under a duck, and in a fall from behind, a foot goes a little into the ground.
  - Step 13: from 1.0 blocks away, the player is hit in 152 if they stand. Both are hit in 153 if the player clicks in 120, the player falls in 152 or 153 if they click in 121 or 122, and the dummy falls if they click from 123 to about 151. A click in 89 to 117 hits the dummy in its wind-up, and the player falls in 153 to 155.
  - Step 14, to look at with `cargo run -- --test-scene duel`, where Comma shows `hp`:
    - whether 2 seconds between swings is a good pace, and the blow can be read from the wind-up;
    - whether being hit is clear, since only the push shows it: no `hp` on the screen, no sound, no flash;
    - whether it is fair that hitting the dummy early leaves the player open, so that they fall;
    - whether taking the hit in one's own wind-up, to knock the dummy down after it, is too good, since `hp` stops at 1;
    - whether being carried about 4 blocks by a hit in a jump, or with W held, is too far;
    - how a fall right after a miss looks, nearly on the spot;
    - that a duck doesn't help against an overhead, and is even hit from a little further away.
- 2026-12-25: what step 10 left to infer, to review:
  - Inferred: the 120 counts the `tick` that a step ends with, so the first swing starts in tick 120 (mirrors a replay's ticks, `docs/spec/debug-tools.md`)
  - Inferred: how often a dummy swings is a field of `DummyStart` and `Dummy`, and the 120 a constant beside the scene (mirrors `weapon` in `game/crates/sim/src/dummy.rs`)
  - Inferred: a dummy with no `swings_every` keeps the `Actions` it was given (follows from the tests that set them)
  - Inferred: the scene is `duel`, 3 blocks from the player (mirrors `dummy` in `game/crates/sim/src/test_scenes.rs`)
  - Inferred: the map is 160 long with walls at its ends, so that a dummy that never turned had room for minutes. It turns now, and the map stays (follows from the miss's step in `docs/spec/combat.md`)
  - Inferred: it holds the player's axe (follows from "the same swing" in the spec: there is one weapon with moves)
  - Inferred: the player's `hp` doesn't come back (follows from the At 0 `hp` row in [decisions](../decisions.md#decisions))
- 2026-12-25: whether the swinging dummy turns to face the player (Q7). Considered never, as built in step 10; as it starts a swing; and a second scene, the mirror of `duel`. The owner chose the second: the dummy never gets stuck away from the player, and being hit and parrying can be checked from both sides in one scene.
- 2026-12-25: Q7 is built, before step 11. How later steps use it:
  - All ticks in step 10's notes stay. So do its places, for a player who is in front of the dummy as its swing starts. With the player to its right, the places and the pushes are the mirror. A player who has turned away is hit from up to 1.5 blocks, and one who faces it from up to 1.7.
  - Step 11: `Creature::side_of` is what the rule about facing asks. The defender faces the attacker if it gives `None` or the defender's `facing`. The dummy always faces a player who stands still, so to see that rule fail, let the player turn away. A parry can be checked from both sides in `duel`: go through the dummy during a swing, and the next one comes from the other side.
  - Step 11: after a parry the dummy is on the same side, so it doesn't turn. A player who goes behind it in its stumble has until the next tick that 120 divides.
  - Step 13: in a script in `duel`, what counts is on which side the player is as each tick 120k begins. A player on the right in one of them is hit to the right.
  - Step 14, to look at: whether the dummy's turn, all in one tick, can be read, and whether 30 ticks from it to the blow is enough for a player behind it.
- 2026-12-25: what Q7 left to infer, to review:
  - Inferred: the side goes by the middles of the two hitboxes, and level keeps the facing (mirrors rule 2 of [the parries](../spec/combat.md#parries))
  - Inferred: the player's place is the one as the tick begins (mirrors `Dummy::ask` in `game/crates/sim/src/dummy.rs`, which runs before the creatures act)
  - Inferred: the dummy turns on the spot and asks for no direction (follows from "its `Actions` ask for nothing but the swings" in [the dummy](../spec/combat.md#the-dummy))
  - Inferred: it doesn't turn when it can't start the swing (follows from "as it starts each swing" in the owner's answer)
  - Inferred: a player in another scene doesn't turn it (mirrors `Creature::shares_scene` in `game/crates/sim/src/creature.rs`)
  - Inferred: the map of `duel` stays 160 wide, since a player can still lead or drive the dummy to either end in minutes (follows from the miss's step in the spec)
  - Inferred: the decision is in the Swinging dummy row (mirrors the Weapon in hand row in [decisions](../decisions.md#decisions), which holds several choices on one thing)
- 2026-12-25: step 11 built the parries, and one for the axe. The ticks here are of a dump, for the dummy's first swing in `duel`, and the next ones are 120 later. The distances are between the two hitboxes. How later steps use it:
  - What a player sees of a parry is in [combat's changes](../features/combat.md#changes). From 0.2 to 1.6 blocks, a press in 141 to 149 parries the blow of 152. At 0.1 it is 142 to 149, and at 1.7 141 to 150, with the blow in 152 or 153. The dummy is `Stumbling` from the blow to 188 (to 212 since Q8 was built). The player acts from 159 for the first of those presses and from 167 for the last.
  - A click after it hits 32 to 35 ticks later, with nothing held from up to 1.0 blocks before the parry. From further away the player has to walk up first: 6 ticks of D are enough from 1.4. (Since Q8 was built, a click up to 178 makes a fall, and one hits from up to 1.4 blocks with nothing held: the axe meets the outstretched hand.) Clicks up to 204 hit before the dummy's next swing starts in 240, so there are 37 to 45 ticks of room.
  - The parry pressed again and again for 15 seconds, at any of nine rhythms, stopped none or one of the four blows that came.
  - From a `push` of 139 in the parry's file the dummy stumbles, and below that it only steps and swings on, through the player. At 150 there is 8% to spare. More also moves it out of reach.
  - Step 12: a parry makes the attacker fall at a wall, with the push it had there. A press up to 6 ticks too early is an easy way to make the player fall. A creature that lies is in no move, so it never parries.
  - Step 13: `met` is there until the parry's last tick, unless the player falls, and `is_parried` only in the tick of the blow if the attacker stumbles. So a script's test has to dump every tick, and should go by `met` and not by 152. Since Q8 was built, a swing in 166 after a press in 146 makes a fall in 200.
  - Step 14, to look at in `duel`, with Comma for `hp` and the rule that failed:
    - that the right mouse button parries, on a mouse and on a trackpad: only the line in `app.rs` that hands the button on has no test;
    - whether 9 ticks, 0.15 seconds, is a fair window, and the moment can be read from the wind-up;
    - whether a parry is plain at a glance or needs a sound or a flash, since it looks like a hit in its first tick;
    - whether it bothers that the blade is drawn through the guard and the head;
    - whether the pose reads as a parry, from both sides;
    - whether falling for a press a little too early is too hard;
    - whether the knockdown after it is a good reward, and there is time for it (Q8);
    - whether it feels like a fault that holding A or D away from the dummy as you press turns your back to it, and the parry fails;
    - whether it is odd that a parry pressed inside the dummy's body makes the blow miss.
- 2026-12-25: what step 11 left to infer, to review:
  - Inferred: a parry's `ticks` have to be in its `active` (mirrors `Phase::Startup` in `game/crates/data/src/moves.rs`, "nothing is hit or parried yet")
  - Inferred: a parry works in at least one tick at any weight, and from its phase's first if it starts there (mirrors "a phase that isn't 0 lasts at least one tick" in `docs/spec/combat.md`)
  - Inferred: it stops every strike that passes, in all its working ticks (follows from "for each strike that would hit" in the spec)
  - Inferred: one that meets nothing costs only its ticks (follows from `own_push`, which only a strike has)
  - Inferred: a `push` of 0 is no push (mirrors `find_misses` in `game/crates/sim/src/combat.rs`)
  - Inferred: what met a parry is a list in the defender's `CurrentMove`, and goes with it (mirrors `hits` there)
  - Inferred: the names `met`, `is_parried`, `Parried`, `NotWorking`, `FacesAway` and `LineNotCovered` (mirrors `is_grounded` and `hits` in the dump)
  - Inferred: the overlay shows the result on the `move` line, and the panel gets wider for it (mirrors `push`, which shares its line with the state)
  - Inferred: `InputState` chooses what each mouse button does (mirrors `InputState::key`)
  - Inferred: the axe's parry, its poses, and its lines `High` and `Mid` are first values (mirrors `game/assets/soulrend/moves/axe/overhead.ron`, and the example in the spec)
- 2026-12-25: step 12's first part built the falls and the getting up. The second part built the crawl, and the test scene `crawl` for it. How later steps use them:
  - A creature is down from the tick of the hit until it can act, `Balance::is_down`. `Falling(left: 0)` is one that has no room, and it can be crawling. Who crawls and where to is in its `Actions`: the player's are the keys, and a dummy's come from `Dummy::ask`. So an enemy that decides needs `Creature::way_out` or a way of its own.
  - The `fall` values are first values. `settle` is 26 so that a creature is hardly ever still down when an axe can hit it again, 64 to 69 ticks after a hit. In random play it is down for 48 to 65 ticks, half of the times 57, and 99% of them 62 or less. The `wait` of 60 that was approved at step 9 is now that whole time. There is no margin on paper, but in 8,635 falls no hit met a dummy still down. Each tick more of `settle`, `wait` or `get_up` brings that nearer, and with much more one attacker could hold a creature down.
  - Step 13: a script of a fall should go by `Falling`, `GettingUp` and the end, and never by a tick or a place, since tuning moves both.
  - Step 14, to look at:
    - whether a fall looks right, and not like a rag, and whether the body lies long enough to be seen;
    - whether a second on the ground is as good as before, and a quarter of a second to get up isn't too quick;
    - whether it is fair to be hit while getting up;
    - in a fall at a wall or a step in the middle of a swing, the arm and the axe that were drawn in the wall are in front of it in the next tick, all at once;
    - a hand goes through the ground for a few ticks as a body gets up from its front or its side, by up to a quarter of a block, and the head of an axe lies about 0.1 blocks in it;
    - a body against a wall or a step sits up for a moment before it goes over the other way, and can still be sitting as it gets up;
    - a body that hangs from a ledge by an arm or its axe lets go after its wait, gets up in the air and lands on its feet;
    - an elbow or a knee can jump by 0.4 to 0.94 blocks for one tick as a body gets up, when its hand or foot passes close to the shoulder or hip and the limb turns round. It was so in 1 of 8,635 falls in `duel`, and in about 1 of 100 from any tick of a walk or a swing;
    - the axe can go through the ground or a wall on the way up;
    - the crawl, in `crawl`: whether a body that slides along as a heap, with limbs that only trail, reads as crawling, and whether 1.5 blocks per second is right;
    - a turn in the crawl, in which the axe changes hands and the knees and elbows change sides in one tick;
    - at the end of the gap, the head and the axe go through the corner of the roof as the body gets up;
    - at a drop the body goes over the edge and gets up below, but an arm can catch the edge, and then it gets up in the air beside it.
- 2026-12-25: what step 12's first part left to infer, to review:
  - Inferred: a body lies once its torso is still, and after `fall.settle` ticks on the ground in any case (follows from "lain still" in the spec, and the 64 to 69 ticks between two hits of an axe)
  - Inferred: there are points at the torso's edges and the weapon's tip too, and without them the torso and the axe sink into the ground (follows from "solid tiles stop the points" in the spec)
  - Inferred: a limp torso is turned over until it lies, and one that is held up goes over the other way (follows from "lies" in the spec: without it bodies end sitting)
  - Inferred: the legs hang from the middle of the hips along the map's axes (mirrors `Carriage` in `game/crates/sim/src/kinematics/parts.rs`)
  - Inferred: a limb folds to 0.35 of its length at most (follows from the limits on knees and elbows)
  - Inferred: `GettingUp` is a state of its own, and any hit in it makes a fall (mirrors `Stumbling` in `game/crates/sim/src/balance.rs`, and "a creature that isn't up yet" in the spec)
  - Inferred: the points of the part that was hit get the push twice, as the spec says, and so does a body that is hit while it lies (mirrors "The start" in [falls](../spec/combat.md#falls))
  - Inferred: the place to stand has the middle of the hips in it, and over a drop it may be in the air (follows from "where the body lies" in the spec)
  - Inferred: the hitbox stands on the body's lowest point (mirrors `standing_drop` in `game/crates/sim/src/kinematics.rs`)
  - Inferred: a body that only its weapon holds up is on the ground (follows from "it stays down until there is room": it would hang there for ever)
  - Inferred: the push goes into the points as a fall starts, and is 0 while the creature is down (follows from "The start" in the spec)
  - Inferred: the `fall` values are first values, to judge at step 14 (mirrors the `balance` values)
- 2026-12-25: what step 12's second part left to infer, to review:
  - Inferred: only the hips, torso and head are driven in a crawl, and the limbs trail (follows from "a fallen body leads" in [decisions](../decisions.md#decisions))
  - Inferred: a dummy crawls by its own `Actions`, by the same rules as the player (mirrors `Dummy::ask` in `game/crates/sim/src/dummy.rs`)
  - Inferred: how near a way out is, is counted in columns of tiles, so that a creature doesn't turn round for a hair (follows from "if two are as near, the way it faces" in the spec)
  - Inferred: a way out goes down drops and up no step, and the map's end is none (follows from the crawl, which can't climb, and from the map's edge, where a body falls for ever)
  - Inferred: the hips can be up to 0.3 blocks beside the place to stand. With none, a head or an arm against the wall behind kept 8 of 2,190 bodies just short of a hole one block wide, for ever (follows from "as soon as there is room" in the spec)
  - Inferred: a body that crawls over an edge falls, and doesn't get up in the air beside it, unless something holds it there. After the fall it doesn't wait again (follows from "it stays down until there is room")
  - Inferred: knees and elbows follow the facing when a crawl turns it (mirrors a turn in `docs/spec/kinematics.md`)
  - Inferred: the scene `crawl` starts its creatures down, by `starts_down` (mirrors `swings_every` in `game/crates/sim/src/dummy.rs`), with a wall at each end of its map (mirrors `duel`)
  - Inferred: `fall.crawl_speed` 2.0 is a first value, to judge at step 14 (mirrors the other `fall` values)
- 2026-12-25: whether a parry opens the attacker long enough for an axe to knock it down (Q8). It didn't as built in step 11: the axe's next hit came after the stumble. Considered leaving it so; keeping a strike pressed during a parry that worked; a least time for the stumble in the parry's file; and a longer `recovery` for the axe's overhead. The owner chose the third: the parry is then the best opening there is, and there is time to see it and answer. The first is no better than stepping back from the blow, the second needs a click too fast to be an answer, and the fourth slows the player's own swing, which feels right. It adds to the first answer on stumbles (Q1), for parries only. Built before step 13, with 40 in the axe's file, which is 60 in play.
- 2026-12-25: Q8 is built, before step 13. The ticks here are of a dump, for the dummy's first swing in `duel` and its blow in 152. How later steps use it:
  - The dummy stumbles in 152 to 211, and can act from 213. A hit in 152 to 212 makes it fall. The axe hits 34 ticks after the click from 0.7 to 1.4 blocks, and 32 or 33 from nearer. So clicks up to 178 or 179 make a fall, from 159, 163 or 167 on, for a press in 141, 145 or 149. From 1.1 blocks on a click only a few ticks later misses.
  - 60 ticks are enough to see the parry and answer it, but not by much: it is plain by about 157, which leaves 21 or 22 ticks, 0.35 seconds. If it is too tight, the next values for the file are 46 (69 in play) and 50 (75). Over 58 the dummy would still stumble at its next press, in 240.
  - After the knockdown the dummy is up in 246 to 268, so its press in 240 is dropped and its next swing starts in 360.
  - Step 13: a script with a press in 146 and a click in 166 has a parry and its reward: `met` says `Parried`, and then the dummy is `Falling`. Go by those and not by ticks, and don't count on the dummy's swing of 240. If the owner tunes `stumble` down, the hit is only a step: expect the fall only if the hit met `Stumbling`.
  - Step 14, to look at in `duel`:
    - whether there is time to see a parry and click for the knockdown, also after a late press;
    - whether a click before the parry is over, which is dropped, feels like a button that doesn't work;
    - whether the dummy looks frozen: from about 177 to 212 it hardly moves, with its arms out. A deeper pose in `game/assets/soulrend/poses/stumble.ron` is the smallest cure;
    - whether a knockdown after every parry is too much. The dummy then misses its next swing, so it is 4 seconds from one swing to the next;
    - whether it feels unfair that the axe misses if D is held after a parry, since the player walks into the dummy;
    - whether it is odd that an axe on the outstretched hand knocks the dummy down.
- 2026-12-25: what Q8 left to infer, to review:
  - Inferred: `stumble` is scaled by the weight of the weapon that parries, so the axe's file says 40 for the owner's 60 (follows from "multiplies every tick number of the move" in the spec)
  - Inferred: the field is `stumble`, only a parry has it, and it is needed (mirrors `own_push` in `game/crates/data/src/moves.rs`)
  - Inferred: 0 is allowed, and holds nobody longer than the move it ended (mirrors a `push` of 0 there)
  - Inferred: it counts from the tick in which the stumble begins, so from the landing for an attacker parried in the air (mirrors `move_left` in `game/crates/sim/src/balance.rs`)
  - Inferred: the parries that count are those among what pushed the creature, of the tick or of the whole flight (mirrors `was_hit` there)
  - Inferred: of two parries the longer counts (follows from "at least" in the owner's answer)
  - Inferred: a parry with a `push` of 0 holds nobody (mirrors `apply` in `game/crates/sim/src/step.rs`, where one of 0 is no push)
  - Inferred: the decision is in the Length of a stumble row (mirrors the Swinging dummy row in [decisions](../decisions.md#decisions), which took Q7's answer)
- 2026-12-26: step 13 built the scripts, listed in [combat](../features/combat.md#how-it-works). For step 14: they can be watched in the window. If the axe is tuned there, the tests of these four scripts can fail, and say what to change. All other tests should still pass. The same goes for another `SWING_EVERY`: from 60 to 240 only the tests of `axe_parry.ron` and `axe_fall.ron` fail, since their presses are timed for a blow in 152.
- 2026-12-26: what step 13 left to infer, to review:
  - Inferred: a script's test fails once tuning makes the script show another outcome, and its message says what to change (mirrors `the_frame_log_script_stays_on_the_map_and_covers_it` in `game/crates/game/tests/headless.rs`)
  - Inferred: the fall is the one after a parry (follows from the owner's answer to Q8)
  - Inferred: the miss is in the scene `dummy`, from its start (mirrors `game/crates/game/tests/scripts/axe_overhead.ron`)
  - Inferred: `axe_overhead.ron` stays the script of the hit, and the new names start with `axe_` too (mirrors its name)
  - Inferred: being hit and falling as the player get no script (follows from the step, which names four outcomes)
- 2026-12-26: between steps 13 and 14, what stood in the way of tuning was mended, and the test scene `pen` was added, since no scene showed a hit on the player or a parry with a wall or a ledge close behind. For step 14: all four can be tried in it by hand ([test scenes](../spec/debug-tools.md#test-scenes)).
- 2026-12-26: what that left to infer, to review:
  - Inferred: the name `pen`, and that it is a scene of its own (mirrors `brink` in `game/crates/sim/src/test_scenes.rs`)
  - Inferred: its dummy swings every `SWING_EVERY` ticks, as in `duel`, so one number sets the pace of both (mirrors `duel`)
  - Inferred: its ground is 5 blocks wide with the dummy about halfway, so that two hits and two parries take it to either end and there is room to turn to it at the ledge, and its pit is that of `brink` (follows from the axe's pushes, 0.75 and 0.66 blocks)
  - Inferred: its test uses pushes made in the test, so tuning the axe can't break it (mirrors `two_hits_send_a_dummy_over_the_edge_and_into_the_wall` in `game/crates/sim/src/step/tests.rs`)
  - Inferred: no line in CHANGELOG.md, as for the other test scenes (mirrors `brink` and `crawl`)
- 2026-12-26: step 14: the owner played the fight, in `duel`, `pen`, `brink`, `wall`, `step` and `crawl`, and watched the four scripts. The fight feels somewhat right, and the todo is done but for step 15. No number was changed. The four outcomes can be told apart, the blow can be seen coming, a fall looks like a body and not a rag, and the falls at walls and ledges are fair.
- 2026-12-26: what the owner noticed or may change later. None of it holds this todo up:
  - the dummy looks mostly frozen, or heavily slowed, while it stumbles after a parry (`game/assets/soulrend/poses/stumble.ron`);
  - the time to press a parry looks fine, and may be made longer (`game/assets/soulrend/moves/axe/parry.ron`);
  - getting up is maybe slightly too fast (`wait` and `get_up` under `fall` in `game/assets/config/params.ron`);
  - the height of a jump may be tweaked;
  - how creatures collide with each other may be tweaked;
  - turning will be revised;
  - the crawl looks like sliding, which is fine since it should be rare.
