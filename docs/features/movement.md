# movement

Walking, jumping, falling and stopping at solid tiles. Behaviour is in the spec: [movement](../spec/movement.md).

## Files

- `game/crates/sim/src/movement.rs`: `Movement`: a step and its collisions
- `game/crates/sim/src/movement/tests.rs`: its tests
- `game/crates/sim/src/climb.rs`: `Hold`, `Climb` and `HoldState`: which ledge a creature catches, and the way over it
- `game/crates/sim/src/climb/tests.rs`: its tests
- `game/assets/soulrend/poses/hang.ron`, `game/assets/soulrend/poses/climb.ron`: the poses for it
- `game/crates/game/tests/scripts/climb_a_ledge.ron`, `game/crates/game/tests/scripts/jump_between_ledges.ron`, `game/crates/game/tests/scripts/shaken_on_a_ledge.ron`: scripts, which the tests play
- `game/crates/sim/src/scene.rs`, `game/crates/sim/src/scene/tests.rs`: `SceneMap::handle_collisions`, which finds the tiles and snaps the box to them, and its tests (`scene.rs` belongs to [world](world.md))
- `game/crates/sim/src/rect.rs`: `Rect`
- `game/crates/sim/src/rect/tests.rs`: its tests
- `game/crates/sim/src/creature.rs`: `Creature`: what every creature has: name, `Actions`, `hp`, movement, kinematics, facing, move, balance and place
- `game/crates/sim/src/creature/tests.rs`: its tests, which are about [kinematics](kinematics.md#tests) and [combat](combat.md#tests)
- `game/crates/sim/src/player.rs`, `game/crates/sim/src/player/actions.rs`, `game/crates/sim/src/player/attributes.rs`, `game/crates/sim/src/player/stats.rs`: `Player`, its `Actions`, `Attributes` and `Stats`
- `game/crates/sim/src/player/tests.rs`: its tests
- `game/crates/sim/src/helper.rs`, `game/crates/sim/src/helper/approach.rs`, `game/crates/sim/src/helper/direction.rs`, `game/crates/sim/src/helper/sum.rs`: `Vec2` for serde, `approach`, `Direction`, and `sum_in_order`

## How it works

`sim::step` ([main-loop](main-loop.md)) puts the tick's `Actions` in the player's `Creature::actions`, calls `Player::take_in_hand` ([items](items.md#how-it-works)), then `Creature::update`. Each hands down the params. That calls `Movement::update`, with a `Walk` that is slower in a duck and `InMove` during [a move](combat.md#how-it-works), then poses the limbs ([kinematics](kinematics.md#how-it-works)).

`Movement::update` is also given the speed of a [push](../spec/combat.md#push). For the x pass the velocity is the sum of the two, since `SceneMap::handle_collisions` goes by the velocity it is given, and after it the walk's own is put back, or 0 if it leads into the wall. Without a push neither is touched, so a run is the same to the bit.

After the x pass, `has_step` asks whether what stopped the body is a step of one block, and after the y pass `is_over_step` whether the ground is one block down. Both use `SceneMap::is_clear`. `jumps` keeps the count of the ticks in which a press still counts. What a step came to is a `Moved`: the wall, and the blocks that were climbed, which `Creature::go` hands to `KinematicsData::follow_steps`.

After the step `Creature::catch_ledge` asks `Hold::find` for a ledge that the hands passed. While there is a `Creature::hold`, `Creature::update` calls `hold_on` in place of all the above, unless `jumps_away` says that it leaves by a jump: then it sets the velocity and goes on as in the air. In `hold_on`, `Hold::room` says whether a climb can start, and `Hold::place` where the hitbox is in each tick. It is moved there without a collision, since the whole way was clear as the climb began. `reach_for_ledge` keeps the front hand on the corner. `settle` asks `holds_on` first: a light hit goes into the `Hold` alone, as `push` and `shake`, and the rest of `settle` sees no hit. While it shakes, `hold_on` advances neither the climb nor its pose, and `Hold::lean` is the body's flinch. At a heavy one it lets go, and `thrown_off` keeps the key that is still held from catching on again.

`Movement::update` moves its `hitbox` on one axis at a time, and gives it to `SceneMap::handle_collisions` after each, with the box `before` that move. That compares it with the tiles from `solid_tiles_near`, one after the other, by row. In each pass, `before` with the other pass's `inset` tells which side of a tile the body came from: a tile that the other pass let it past is clear of that box ([collision](../spec/movement.md#collision)).

## Config / tunables

The values are in the file, and only there ([data](data.md#how-it-works)).

| Key | File | Effect |
| --- | --- | --- |
| `movement.gravity` | `game/assets/config/params.ron` | How fast a body falls |
| `movement.walk_speed` | `game/assets/config/params.ron` | Walk speed |
| `movement.walk_change`, `movement.air_change` | `game/assets/config/params.ron` | How fast a walk gets to its speed, on the ground and in the air |
| `movement.jump_speed` | `game/assets/config/params.ron` | Jump speed. Negative is up |
| `movement.jump_early`, `movement.jump_late` | `game/assets/config/params.ron` | For how many ticks before a landing and after leaving a ledge a press jumps |
| `movement.step_rise` | `game/assets/config/params.ron` | How fast the drawn body follows the hitbox up and down a step |
| `movement.hang` | `game/assets/config/params.ron` | How far below the top of the hitbox the hands catch a ledge |
| `movement.grab_reach` | `game/assets/config/params.ron` | How far away a ledge can be caught |
| `movement.climb` | `game/assets/config/params.ron` | How many ticks a climb takes |
| `movement.ledge_jump_speed`, `movement.ledge_jump_away` | `game/assets/config/params.ron` | The jump away from a ledge: up, and away from the wall. Negative is up |
| `movement.hold_push` | `game/assets/config/params.ron` | The push that throws a creature off a ledge |
| `movement.shake`, `movement.shake_lean` | `game/assets/config/params.ron` | How long a lighter one shakes it, and how far it leans |
| `movement.friction` | `game/assets/config/params.ron` | How fast a walk stops, and changes during a move |
| `movement.skin` | `game/assets/config/params.ron` | The collision inset |
| `movement.duck_walk` | `game/assets/config/params.ron` | How much of the walk speed is left while S is held |
| `player.attributes`, `player.stats` | `game/assets/config/params.ron` | A new player's `hp` and `stamina`, the `max_hp` and `max_stamina` of every creature, and how stamina comes back ([combat](combat.md#config--tunables)). `mp` and `max_mp` aren't used yet |

## Tests

`climb/tests.rs` has the player's whole body on ground made for each test, facing each way. In every tick it asserts that the hitbox is in no tile:

- `ledges_of_six_to_eight_blocks_are_climbed_and_one_of_nine_isnt`, from right beside the wall and out of a run; `a_rising_and_a_falling_player_both_catch`; `nothing_is_caught_unless_the_player_reaches_for_it`, `nothing_is_caught_in_a_move` and `a_pushed_creature_catches_nothing`.
- `letting_go_drops_a_player_who_hangs_and_doesnt_stop_a_climb`, `a_held_w_neither_climbs_nor_jumps_on_top` and `a_player_on_a_ledge_does_nothing_else`.
- `w_and_the_way_away_jump_off_the_wall`, `only_w_with_the_way_away_jumps_off`, `a_jump_away_doesnt_catch_the_same_ledge_again` and `each_number_of_the_jump_away_changes_it`.
- `a_light_hit_only_shakes_the_player`, `light_hits_add_up_if_they_are_close_together`, `a_light_hit_can_be_seen_in_the_body`, `a_creature_with_no_hp_left_holds_on_to_nothing`, `a_shaken_player_can_jump_away` and `each_number_of_a_light_hit_changes_it`.
- `a_heavy_hit_throws_the_player_off`, hanging and in every tick of a climb, from each side, and `a_player_thrown_off_catches_again_only_with_a_new_press`.
- `a_climb_with_no_room_on_top_doesnt_start`, `a_climb_onto_a_slope_ends_a_block_over_the_ledge`, and `no_climb_goes_through_a_tile`, for more than 100 climbs in random terrain with random keys.
- `the_front_hand_stays_on_the_edge`, `each_number_of_a_ledge_changes_a_climb`, `the_ledges_of_the_scene_are_what_it_says` and `the_ledges_of_rough_can_be_climbed`.

`movement/tests.rs` runs in the [test scenes](../spec/debug-tools.md#test-scenes) at 60 steps a second. It builds `Movement` by hand and uses `Params::for_tests`, so neither a change to a body's file nor tuning the game moves it.

- `falls_and_lands_on_the_ground`, `jumps_only_from_the_ground`, `a_jump_press_jumps_whatever_is_held_and_only_from_the_ground` (`flat`) and `walks_into_a_wall_and_stops` (`wall`), with a small body.
- `a_body_as_wide_as_a_gap_falls_through_it` and `a_body_as_wide_as_a_gap_walks_over_it`, in `flat` and `wall` with columns changed by the test.
- `flat`: `a_body_with_no_input_stays_put`, `a_jump_rises_over_five_blocks`, `a_jump_carries_a_walk_seven_blocks`. The scenes are sized from the last two.
- `wall`: `a_body_of_the_players_size_stops_at_a_wall`.
- `step`: `a_step_stops_a_walk_and_a_jump_gets_onto_it`.
- `gap`: `a_walk_falls_into_a_gap`, `a_jump_clears_a_gap`.
- `ceiling`: `a_low_roof_cuts_a_jump_short`, `a_low_roof_doesnt_slow_a_walk`.
- `step` and its mirror image: `a_body_rising_beside_a_ledge_is_put_on_it`. `ceiling`, from both sides: `a_body_falling_beside_a_roof_is_put_under_it`. Both use three sizes of body, one of them larger than a tile, and go on until it has landed.
- `ceiling` with a raised floor: `a_body_that_just_fits_goes_into_a_corridor`.
- `step` and `ceiling`: `no_slow_body_snaps_past_a_tile`, for overlaps up to 0.024 blocks and speeds up to 1.5 blocks/s.
- `step`: `a_body_that_starts_inside_the_ledge_comes_out_on_top`.
- `gap`, from both sides: `a_body_drifting_off_a_ledges_side_stays_beside_it`, with the same three sizes, and `no_slow_body_snaps_sideways_past_a_tile`, for overlaps under `skin` and speeds up to 1.3 blocks/s, at the ledges' corners too.
- `gap`: `a_body_that_starts_deep_in_a_ledges_side_goes_where_its_velocity_leads`.
- `step`: `skin_is_how_far_a_body_can_reach_over_a_ledge_and_fall`, for two values of `skin`.
- `corner`: `a_wall_neither_slows_a_fall_nor_grounds_it`.
- `edge`: `a_body_walks_off_either_end_of_the_map`.
- Steps, on `flat` with raised ground, each by a walk, a move and a push: `a_creature_goes_up_and_down_a_stair_on_the_ground_in_every_tick` (both ways, with steps one and two blocks deep), `a_step_of_two_stops_a_creature_and_a_drop_of_two_is_a_fall`. By a walk: `a_step_under_a_low_roof_is_a_wall`, `a_jump_starts_in_the_middle_of_a_stair`, `a_creature_in_the_air_doesnt_go_up_a_step`. That the drawn body follows is in `creature/tests.rs`: `the_drawn_body_follows_its_hitbox_over_a_stair`.
- `a_walk_takes_time_to_change_its_speed`, `a_press_just_before_landing_jumps_once`, `a_press_just_after_leaving_a_ledge_jumps_once` and `a_press_in_a_move_isnt_kept`.
- `flat`: `a_jump_gets_onto_a_rise_of_five_blocks_and_not_of_six`.
- `rough`: `jumps_alone_cross_rough_both_ways` tries walks and jumps from every place it reaches. Run it after changing the scene or the jump.
- `Walk::InMove`: `a_walk_in_a_move_goes_towards_its_part_by_friction`, `a_move_with_no_walk_roots_its_owner`, `no_jump_starts_in_a_move` and `a_move_in_the_air_keeps_its_speed_until_it_lands` (`flat`), `a_move_that_leaves_the_ground_keeps_the_speed_it_left_with` (`gap`), and `a_wall_stops_a_creature_in_a_move` (`wall`).

- With a push: `at_a_wall_what_leads_into_it_becomes_0_and_the_rest_stays`, `a_push_ends_beside_the_wall` and `a_push_away_from_a_wall_isnt_stopped_by_it` (`wall`, and its mirror image), `a_push_and_a_walk_move_a_body_as_one_walk_does` (`wall`, `step`, `gap`, `flat`), and `a_push_carries_a_body_off_a_ledge` (`gap`).

The other tests:

- `a_new_player_is_one_block_wide_and_two_tall`: `Player::new` works.
- `a_new_player_starts_on_the_ground_and_not_in_it`: in the instance creator's scene, with no key, D and A. It uses the game's own params on purpose: `player.start` has to fit `terrain`. If it fails after tuning, move the start.
- `a_new_player_has_what_the_params_say`: each number of `player`, `hp`, `stamina` and their maximums in the creature, and `friction`.
- `step/tests.rs` ([main-loop](main-loop.md#tests)): `each_movement_value_changes_a_run`, so that no number is left in the code.
- `moving_the_player_moves_only_as_movement_does`: the player's `Creature::update` moves exactly as `Movement::update` does alone, so posing the limbs changes nothing here. The duck, which slows the walk, is tested in [kinematics](kinematics.md#tests)'s `creature/tests.rs`.
- `scene/tests.rs`: which tiles each pass looks at, beside the ground, a little into the next column, and at and past the map's edges.
- `rect/tests.rs`: which edges and corners `Rect::contains` counts as inside, and that boxes that only touch overlap.

## Changes

- 2026-12-28: the rest of the ledge climb (`movement-ledge-jump-and-shake`) is finished. The owner checked the jump away and the light hits in the running game: everything works, and no number was changed.
- 2026-12-28: added the test scene `shaft` and the scripts `jump_between_ledges.ron` and `shaken_on_a_ledge.ron`. `game/crates/game/tests/headless.rs` plays them: `the_jump_script_goes_up_between_two_walls` and `the_shake_script_holds_on_through_the_sword`.
- 2026-12-28: a hit with a push under `movement.hold_push`, such as the sword's, only shakes a creature on a ledge, and a climb waits 10 ticks. Two close together still throw it off. Looked at in headless pictures of `shaken_on_a_ledge.ron`: the body swings to the wall and back, and the hand stays on the corner. Not checked in the running game.
- 2026-12-28: from a ledge the player jumps away from the wall with W and the direction away. Without that press nothing moves differently. Not checked in the running game.
- 2026-12-27: `stamina` and `max_stamina` moved from `Stats` and `Attributes` to `Creature`, and `stamina_regen` is read from the params ([combat](combat.md#changes)). `Stats::update` is gone.
- 2026-12-27: a creature that is down has `KinematicsData::is_down`, and one that crawls the other way keeps its front hand in front ([kinematics](kinematics.md#changes)).
- 2026-12-26: the new scale and movement (`general-scale-and-movement`) is finished. The owner played it in the running game: `rough`, the ledge climb, `duel` with the axe and the sword, and a new instance. It feels right, and no number was changed. What is left for later is in [the spec](../spec/movement.md#deferred).
- 2026-12-26: the ledge climb. With left Shift held the player catches a ledge of up to 8 blocks out of a jump, hangs, and climbs it with a press of W in 30 ticks. Looked at in headless pictures of `climb_a_ledge.ron`, from the catch to standing on top. Not checked in the running game.
- 2026-12-26: `Actions` has `grab`, held with left Shift. Nothing acted on it yet.
- 2026-12-26: every creature on the ground goes up and down one-block steps by itself, in a walk, in a move and when pushed, and stays on the ground. The drawn body and the view follow the hitbox over about 6 ticks. A wall is now two blocks high or more. Looked at in headless pictures of a walk up the first steps of `rough`. Not checked in the running game.
- 2026-12-26: a walk takes 6 ticks to its full speed and 12 to turn round, on the ground and in the air, where it was at full speed at once. A press of the jump key counts up to 6 ticks before a landing and after leaving a ledge.
- 2026-12-26: a walk of 9 blocks/s, a `gravity` of 71 and a `jump_speed` of -28. A jump rises 5.29 blocks, is in the air for 0.8 s and carries a walk 7.1 blocks. It clears a rise of 5 and not of 6. At -27, the first value in the plan, it would have risen 4.9. In one tick a body falls 0.0197 blocks from rest, just under `skin`: with a higher `gravity` a walk could fall into a gap as wide as the body. The gap in the test scene `gap` is 7 blocks wide, where it was 10.
- 2026-12-26: every speed and acceleration in the params file doubled with the body ([rendering](rendering.md#changes)), and `skin`, which is about the grid, stayed. The player starts at (8, 17). A run is the same as before in each tick, at twice the size.
- 2026-12-25: a creature that has [fallen](combat.md#changes) makes no movement step: its hitbox follows its body. Nobody who hasn't fallen moves differently.
- 2026-12-25: added `Creature::side_of`, on which side of a creature another is, for the dummy that [turns to the player](combat.md#changes). Nobody moves differently by it.
- 2026-12-25: a [push](combat.md#changes) moves a creature on top of its walk. One that stumbles or has fallen doesn't walk, jump or turn. Nobody who isn't hit moves differently.
- 2026-12-25: `Movement::update` takes the speed of a push, and gives the side of a wall that stopped the body, for [balance](combat.md). Nothing pushes yet: headless runs and pictures were the same before and after.
- 2026-12-25: a hit takes a creature's `hp` ([combat](combat.md#changes)). Nobody moves differently.
- 2026-12-25: during a [move](combat.md#changes) the walk is slower and changes by `friction`, no jump starts, and the creature doesn't turn. With no move nothing moves differently: headless runs of every test scene were the same before and after, but for the digests.
- 2026-12-25: `Movement::update` takes a `Walk` in place of a number, with `InMove` for [moves](combat.md). Nothing uses that yet, and nothing moves differently: headless runs of every test scene had the same digests before and after.
- 2026-12-25: added `Actions::strike` and `Actions::parry`, the presses of the mouse buttons ([main-loop](main-loop.md#changes)). Movement is unchanged.
- 2026-12-25: `name`, `actions`, `hp` and `max_hp` moved from `Player`, `Stats` and `Attributes` to `Creature`, for creatures that aren't the player ([combat](combat.md)). `Creature::update` reads its own `actions`, and `Player::move_player` is gone. Nothing moves differently: 24 headless runs differ only in their digests, which a new field always changes.
- 2026-12-25: added `Actions::pick`, the press of a number key ([items](items.md#changes)). Movement is unchanged.
- 2026-12-25: S on the ground slows the walk to `movement.duck_walk`, for [the duck](kinematics.md#changes). `Movement::update` takes how much of the walk is left. Without S nothing moves differently: 17 headless runs with a line for each tick were the same before and after. Not checked in the running game.
- 2026-12-24: the snap to a tile's far side (`movement-snap-to-far-side`) is closed. The owner checked ledges and low roofs in the running game with the fix for up and down. The sideways fix came after, and was checked by the comparison below only.
- 2026-12-24: a body drifting sideways off a tile no longer snaps to the tile's far side. The x pass of `SceneMap::handle_collisions` uses `before` as the y pass does. Play didn't reach the fault with the game's values: 74 headless runs with a line for each tick, 2 scripts and 11 pictures were the same before and after. No movement value changed.
- 2026-12-24: the movement values, and a new player's `Attributes` and `Stats`, are in [the params file](../spec/data.md#the-params-file), and are handed down as `Params`. `jump_force` is `movement.jump_speed` there. No value changed: 74 headless runs with a line for each tick had the same digests before and after.
- 2026-12-24: removed `Movement::acceleration`, which nothing read. The digests of a run are other numbers for that alone: in 74 headless runs with a line for each tick, everything but the digest was the same before and after.
- 2026-12-23: a body moving slowly up or down beside a tile no longer snaps to the tile's far side, up to 3 blocks away. `SceneMap::handle_collisions` takes the box `before` the move, and the y pass puts the body back on the side it came from. Play didn't reach the fault: 74 headless runs with a line for each tick (every test scene, held directions and random input) printed the same before and after. No movement value changed.
- 2026-12-23: the collision code is in one place. `Movement` calls `SceneMap::handle_collisions`, which was a second copy, and its search for tiles is `SceneMap::solid_tiles_near`. Nothing moves differently: 74 headless runs with a line for each tick (every test scene, held directions and random input) had the same digests before and after, in a debug and a release build.
- 2026-12-23: `Actions` can be written to a file, and one read from a file may leave fields out, for [replays](debug-tools.md#replays). Movement is unchanged.
- 2026-12-23: added `Actions::jump`, the press of the jump key, which jumps as a held Up does ([main-loop](main-loop.md)). No movement value changed.
- 2026-12-23: the tests run in the [test scenes](debug-tools.md), and there is one for each question a scene asks. No movement value changed.
- 2026-12-23: in play every step is a 60th of a second, whatever the frame rate ([main-loop](main-loop.md)). Added `Actions::clear_presses`. No movement value changed.
- 2026-12-23: removed `deserialize_vec2_array` from `helper.rs`. Only the [old kinematics](../spec/kinematics.md#the-version-before-the-rework) used it.
- 2026-12-23: the player is 1 x 2 blocks ([kinematics](kinematics.md)), and starts at (4, 9), was (4, 10). Its feet stay where they were; from the old place the taller body started inside the ground, and was thrown out of it.
- 2026-12-23: `Player::move_player` goes through `Creature::update`, which also poses the limbs. Movement is unchanged.
- 2026-12-23: `Creature::new` builds the creature's limbs from the same body as its hitbox ([kinematics](kinematics.md)). Movement is unchanged.
- 2026-12-22: added `Rect::contains`, which the menus use for the mouse ([menus](menus.md)). `overlaps` is unchanged.
- 2026-12-22: `Movement::new` takes the size in blocks from the body's file, without dividing by `TILE_SIZE` ([kinematics](kinematics.md)).
- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged. `sim` has its own `Rect` in place of macroquad's. Added the first tests.

## Gotchas

- **Which face a slow body snaps to depends on `before`** in `SceneMap::handle_collisions`. Without it, a body that overlaps a tile by less than `skin` and moves slowly away from it (under about 1.2 blocks/s) goes through to the far side. The game's values don't reach that, but near ones do: before the fix, walks off the ledge in `gap`, let go near the edge, went 2 blocks back with `movement.friction` 20 and `movement.walk_speed` 7.03. So after changing the collision code, try other values with `--data` too, not only the game's.
- **A body deeper in a tile than `skin` still goes where its velocity leads**, which can be the far side ([edge cases](../spec/movement.md#edge-cases)). Code that places a body or changes its size has to keep it clear of solid tiles.
