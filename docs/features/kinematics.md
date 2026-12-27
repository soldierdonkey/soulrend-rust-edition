# kinematics

A creature's body as segments and joints. A creature's limbs are built from its body's files, its legs step with its walk, and it is drawn from them. Behaviour is in the spec: [kinematics](../spec/kinematics.md).

## Files

- `game/crates/data/src/kinematics.rs`: the registry types
- `game/crates/data/src/kinematics/tests.rs`: their tests
- `game/crates/data/src/poses.rs`: `PoseRegistryData`, the format of a pose
- `game/crates/data/src/poses/tests.rs`: its tests
- `game/crates/sim/src/kinematics.rs`: the per-creature state, the limb solver and the walk
- `game/crates/sim/src/kinematics/tests.rs`: their tests
- `game/crates/sim/src/kinematics/pose.rs`: `Pose`, a pose or a blend of some, and `PoseBlend`, the change from one to another
- `game/crates/sim/src/kinematics/pose/tests.rs`: its tests
- `game/crates/sim/src/kinematics/turn.rs`: `Turn` and `Sides`, how far each group of parts has turned
- `game/crates/sim/src/kinematics/turn/tests.rs`: its tests, and those of a whole creature that turns
- `game/crates/sim/src/kinematics/footing.rs`: `Footing`, the steps that catch a push
- `game/crates/sim/src/kinematics/footing/tests.rs`: its tests
- `game/crates/sim/src/kinematics/parts.rs`: where every part of a body is, for `Creature::parts`
- `game/crates/sim/src/kinematics/parts/tests.rs`: its tests
- `game/crates/sim/src/creature.rs`: `Creature::update`, which sets `facing` and poses the limbs, `Creature::stand`, `Creature::parts`, and `Creature::between`
- `game/crates/sim/src/creature/tests.rs`: its tests
- `game/crates/game/tests/scripts/turn.ron`: a script of turns at a walk and in the air, with the axe and the sword
- `game/assets/soulrend/kinematics/`: the player's body, `soulrend:test`
- `game/assets/soulrend/torso/`, `game/assets/soulrend/head/`, `game/assets/soulrend/legs/`, `game/assets/soulrend/arms/`, `game/assets/soulrend/limbs/`, `game/assets/soulrend/segments/`, `game/assets/soulrend/joints/`: its parts
- `game/assets/soulrend/poses/`: poses. `soulrend:duck`, `soulrend:stumble` and `soulrend:get_up` are those of the player's body
- `game/assets/test/limbs/`: limb textures

The drawing is in [rendering](rendering.md#files)'s `creature.rs`.

## How it works

`Creature::new` makes a `Movement`, which reads the hitbox's `width` and `height`, then passes its `kinematics_id` to `KinematicsData::new`. From there each type's `new` looks up its own key and makes the parts that entry names, down to the segments and joints. They keep the key and an angle, not the sizes.

`solve_limb` works out the angles of a limb's two segments from where its end should be ([bending a limb](../spec/kinematics.md#bending-a-limb)). It is a pure function: its caller passes the lengths, and stores the angles.

`Creature::update` moves the creature, turns it, and calls `KinematicsData::update`. Before that it asks `rest_pose` for the pose of a stumble, the duck, by `duck_of`, or the stance of the weapon in hand, and gives it to `PoseBlend::aim`. It asks `duck_of` once before the step too, since a duck slows the walk. During a [move](combat.md#how-it-works) the key poses come from its `Schedule` instead. `LegSet::update` advances `pace` and the cycle, `foot_offset` works out each foot's place from its leg's age ([the walk](../spec/kinematics.md#the-walk)), and `Limb::pose` solves the limb and sets its joints' angles. Arms go through `ArmPair::hold`, which hangs those that the pose leaves out.

`KinematicsData::pose` is a `PoseBlend`. `aim` starts a change to another pose, and `step` moves it on by a tick. `now` is a `Pose` made of plain numbers. For each hand and foot it has a `share`: 0 leaves it to the walk or lets it hang, 1 puts it where the pose says, and `End::place` mixes the two. So a blend of two poses, or of a blend and a pose, is the average of their numbers, and a foot can go on walking under it. The pose is stored as if the creature faced right, and turned where it is used.

[The turn](../spec/kinematics.md#the-turn) is `KinematicsData::turn`. `Creature::update` steps it towards `Creature::facing` in every tick, wherever the facing was set. `KinematicsData::sides` gives what the pose is multiplied by, which `lean`, `head_lean`, `weapon_angle` and `update` read. `arms_face` says which arm is the front one, and everything that asks for that arm goes by it and not by the facing. `shoulders_out` is how far out the shoulders are, for `shoulder_at`. `Limb::bend_to` bends a knee or an elbow part of the way, by taking the whole bend and showing less of it. While a body is down, `is_down` is set, and `sides` and `arms_face` go by the facing alone, since its points are where they are. `let_go` changes a body from the one to the other with nothing moving.

Under a [push](../spec/kinematics.md#under-a-push), `KinematicsData::flinch` is added to the pose's lean by `KinematicsData::lean`, which everything that leans reads. `LegSet::footing` is where the feet stand while they catch it. Its places are measured from where each foot would be without the push, and the body moves over them: `Footing::follow` takes what the body has moved from them in each tick, so a foot that has landed stays put on the map. `LegSet::update` adds the place to what the walk and the pose give. When the push is over the place is 0, and the `Footing` goes. `Creature::go` and `Creature::settle` set both ([combat](combat.md#how-it-works)).

While a creature is [down](combat.md#how-it-works), `KinematicsData::lay` takes the place of all of this. It is given a `Pose` made from the points of the limp body, which `PoseBlend::set` leaves with no change under way, and where each hand and foot is.

`Creature::hold` puts a weapon in the front hand and turns the hand with it, between two updates too.

`Creature::between` makes the creature to draw between two ticks ([between two ticks](../spec/kinematics.md#between-two-ticks)): a copy whose limbs `KinematicsData::move_back` puts part of the way back.

`Creature::parts` works out where each segment ends with `Segment::end`, and gives every part in the order it is drawn ([drawing](../spec/kinematics.md#drawing)). Each part's `blueprint` is its registry entry. `draw_creature` draws that list with one helper, `draw_part`. Anything else that needs to know where a body is, such as a hit, should read the same list.

## Config / tunables

The player's body, in `game/assets/soulrend/`. Only the sum of the weights has an effect, on a [push](../spec/combat.md#push), and how a limb's weight is split between its parts is a first guess. The hips' height, the feet and the `stride` count for balance too.

| Key | File | Default | Effect |
| --- | --- | --- | --- |
| `width`, `height` | `kinematics/test.ron` | 2, 4 blocks | The hitbox |
| `width`, `height`, `vertical_offset`, `weight` | `torso/test.ron` | 0.84375, 0.359375, 0.0546875 of the hitbox, 20 | The torso's size and place |
| `width`, `height`, `weight` | `head/test.ron` | 1, 1 blocks, 5 | The head |
| `walk_speed` | `legs/test.ron` | 0.4 s | Time between one foot landing and the next |
| `friction` | `legs/test.ron` | 1 per leg | How well a foot grips: 1 stays where it lands, 0 slides along under the body |
| `stride` | `legs/test.ron` | 2.4 blocks | The most ground a foot covers in one step |
| `step_height` | `legs/test.ron` | 0.4 blocks | How high a foot lifts in a full stride |
| `pace_change` | `legs/test.ron` | 140 blocks/s² | How fast the feet take up a new speed |
| `connection_point` | `limbs/test/*.ron` | per limb, of the hitbox | Shoulders and hips |
| `length`, `width`, `weight` | `segments/test/*.ron`, `joints/test/*.ron` | per part, blocks | Half limbs, and the joints over them |
| `hips`, `lean` | `poses/duck.ron` | 0.6 blocks, 0.5 radians | How deep the duck is. Deeper, a knee goes further into the ground in the walk |
| `front_hand`, `back_hand` | `poses/duck.ron` | (0.7, -0.8), (0.4, -1.2) blocks | Where its hands are, forward and up from the shoulders. Left to hang, the front one would be in the ground |
| all of it | `poses/stumble.ron`, `poses/get_up.ron` | In the files | How a creature looks that has lost its balance, and what one that has fallen gets up to. No feet, so that they step |
| `poses.blend` | `game/assets/config/params.ron` | In the file | How many ticks a change of pose takes, such as into the duck |
| `poses.turn` | `game/assets/config/params.ron` | In the file | How many ticks the body takes to turn round. At 8 the sword's blow, from tick 11 on, has 2 to spare |

`movement.duck_walk` is in [movement](movement.md#config--tunables).

## Tests

- `every_key_the_players_body_names_is_registered`: every part and sprite, from the body down to the joints.
- `a_new_player_is_two_blocks_wide_and_four_tall` (`game/crates/sim/src/player/tests.rs`): `Player::new` works, and takes its size from the body.
- `a_new_creature_has_the_limbs_its_body_names`: the keys in a new creature's state are those in the body's files. The player's limbs use one key for both `upper` and `lower`, so it wouldn't notice those two swapped.
- `a_new_creature_is_at_rest`: the angles and the walk's starting state.
- `a_limb_that_isnt_registered_panics`, `a_segment_that_isnt_registered_panics`.
- `a_limb_reaches_its_target_with_its_knee_on_the_side_it_bends`: `solve_limb` against angles worked out by hand, with equal and unequal lengths.
- `a_target_too_far_away_leaves_the_limb_straight_towards_it`, `a_target_too_close_folds_the_limb_flat`, `a_target_at_the_hip_still_gives_angles`: the targets it can't reach, and the one with no direction.
- `the_end_is_always_as_near_the_target_as_the_limb_reaches`: a sweep all the way round, from the hip to past full reach. Also checks that the two angles are at most π apart.
- `every_leg_set_can_walk` (`data`): the numbers of every leg set in the assets are ones the walk can use.
- `a_foot_grips_lifts_and_comes_forward`: `foot_offset` against places worked out separately, with a leg set made in the test.
- `knees_bend_forward_and_elbows_back`, `each_joint_balances_its_own_way`.
- `the_walk_is_the_same_at_any_step_length`, `a_turn_through_a_pace_of_zero_keeps_its_place_in_the_walk`, `a_leg_set_with_no_legs_does_nothing`.
- `one_long_update_lands_as_many_legs_as_short_ones`: a long frame in which several legs land.
- `a_segment_ends_where_its_angle_points`: `Segment::end`.
- `one_leg_and_three_legs_can_walk`: every leg steps, and no foot jumps. Mistakes in the order of the legs or the length of the cycle don't show with two legs, so only this test catches them.

In `game/crates/data/src/poses/tests.rs`:

- `every_field_of_a_pose_can_be_given_or_left_out`, `a_misspelt_field_of_a_pose_is_an_error`, `the_poses_of_the_players_body_are_registered`. A wrong number or key is tested in [data](data.md#tests)'s `check/tests.rs`.

A whole creature in the `wall` [test scene](../spec/debug-tools.md#test-scenes), in `game/crates/sim/src/creature/tests.rs`:

- `standing_puts_the_feet_under_the_hips`, `pushing_a_wall_stands_still`, `feet_gather_under_the_hips_in_the_air`, `arms_hang_at_rest`.
- `walking_steps_the_legs_in_turn`: the only one with numbers that follow from `legs/test.ron`, so change it when that is tuned. `a_gripping_foot_stays_put_on_the_ground` depends on when a leg lands.
- `feet_stay_within_reach`: through a walk, turns, stops, jumps and landings, no foot goes out of reach, below the hitbox, or far in one step.
- `a_creature_faces_the_way_it_last_went`: at once, and its knees after the turn, in the air and against a wall too.
- `a_creature_between_two_ticks_is_drawn_between_them`, `between_a_creature_and_itself_nothing_changes`, `a_gripping_foot_stays_put_between_ticks`, and `between_two_ticks_the_feet_stay_above_the_ground_and_the_knees_forward`, through walks, turns, jumps and landings. With `a_limb_that_passes_straight_above_doesnt_spin_between_ticks` (`game/crates/sim/src/kinematics/tests.rs`), they fail if angles are averaged.

The turn, in `game/crates/sim/src/kinematics/turn/tests.rs`:

- By numbers: `the_parts_turn_in_order_and_all_end_in_time`, `a_turn_takes_as_long_as_it_is_told`, `a_turn_back_starts_from_where_the_body_is`, `a_weapon_goes_round_by_the_way_it_points`.
- With a whole creature: `nothing_jumps_in_a_turn`, at a walk, turned back halfway and in the air, with each weapon and with none, and in small steps between two ticks as well; `a_turn_to_the_left_is_the_mirror_of_one_to_the_right`; `feet_stay_down_and_legs_look_shorter_halfway`; `each_sprite_is_mirrored_as_its_part_passes_the_middle`; and `a_turn_goes_on_through_a_fall`, one that starts in each tick of a turn.
- `every_strike_starts_later_than_a_turn_ends`: the game's own params and weapons. If it fails, a strike is too quick for `poses.turn`.
- `the_hand_reaches_the_edge_during_a_turn` (`game/crates/sim/src/climb/tests.rs`), and in `game/crates/sim/src/step/tests.rs`, `a_parry_pressed_in_the_tick_of_a_turn_works_at_once` and `a_strike_pressed_in_the_tick_of_a_turn_sweeps_as_any_other`, with the sword.
- `a_script_turns_back_and_forth` (`game/crates/game/tests/headless.rs`), which plays `turn.ron`.

Poses, in `game/crates/sim/src/kinematics/pose/tests.rs`:

- `a_mix_is_part_of_the_way_from_one_pose_to_another`, `a_pose_mixed_with_itself_is_itself`, `angles_go_the_short_way_round`.
- `a_change_of_pose_takes_its_ticks_and_leaves_nothing_behind`, `a_change_cut_short_goes_on_from_where_the_body_was`, `a_change_of_no_ticks_is_done_at_once`, `a_start_towards_the_same_pose_takes_its_own_ticks`, `a_pose_that_isnt_registered_panics`.
- `a_foot_half_way_to_its_place_is_half_way_from_its_walk`: in each tick of a walk.

The steps under a push, in `game/crates/sim/src/kinematics/footing/tests.rs`:

- `each_foot_steps_once_and_stays_where_it_lands` on the map, `a_step_is_as_high_as_it_is_long`, `a_step_starts_and_lands_gently`, `no_foot_jumps_or_goes_below_the_ground`, `steps_of_no_ticks_are_done_at_once`, and `a_new_push_goes_on_from_where_the_feet_are`, at each tick of the steps.
- With the player's legs: `the_foot_on_the_side_of_the_push_goes_first`, facing each way, `all_other_legs_follow_the_first_together`, and `a_step_that_is_called_off_goes_home`.

Where the parts are, in `game/crates/sim/src/kinematics/parts/tests.rs`. The poses are made in the test and put in `PoseBlend::now`:

- `with_no_pose_nothing_moves`: every part of a standing player, against places worked out by hand from its body's files, so it changes when they do.
- `a_poses_hands_and_feet_are_where_it_says`, `a_pose_facing_left_is_the_mirror_of_one_facing_right`, `the_lean_turns_the_head_and_shoulders_about_the_hips`.
- `lowered_hips_leave_the_feet_where_they_were`: in each tick of a change, and between two ticks.
- `the_weapon_is_in_the_front_hand_and_under_that_arm`, `a_hand_with_a_weapon_turns_with_it`, `a_hand_turns_as_soon_as_it_takes_a_weapon`, `a_held_weapon_that_isnt_registered_panics`.
- `other_limbs_hang_in_the_direction_of_the_body`, facing each way, `a_pose_places_only_the_first_pair_of_arms`, `a_body_with_no_legs_leans_about_the_bottom_of_its_torso`: with bodies changed by the test, since the player's has neither.
- `a_flinch_leans_the_body_the_way_of_the_push`, facing each way and on top of a pose, and `between_two_ticks_a_flinch_is_between_them`.
- `every_part_has_its_own_name_whichever_way_the_body_faces`, with and without a weapon, and `a_named_hand_is_where_that_limbs_hand_is`.
- `the_arm_in_front_is_drawn_last_and_the_legs_keep_their_order`, `the_front_limb_is_the_one_that_joins_furthest_forward`.
- `a_torsos_offset_moves_it_up`: with torsos made in the test, offset up, down and not at all, since the player's has only a small offset up.

The duck, in `game/crates/sim/src/creature/tests.rs`:

- `a_creature_ducks_while_down_is_held`, `a_duck_takes_as_long_as_the_params_say`, `a_duck_slows_the_walk_on_the_ground_and_not_in_the_air`, `a_ducking_creature_still_jumps`, `ducking_leaves_the_hitbox_alone`.
- With an axe: `a_creature_with_an_axe_stands_in_its_stance`, `standing_with_an_axe_is_in_its_stance_at_once`.
- `the_head_is_lower_in_a_duck`: no part of the player's duck is higher than the middle of its standing head, or in the ground while it stands still. It changes with `duck.ron`.
- `the_player_stands_up_when_a_screen_opens` (`game/crates/game/src/in_game/tests.rs`).

That a body with no `duck` can't duck isn't tested: every body in the assets has one, and a test can't add another.

The drawing, in `game/crates/render/src/creature/tests.rs`, needs a GPU or a software graphics driver. It uses the player's body, so its numbers change when the body's sizes or sprites do:

- `a_standing_player_covers_the_right_pixels`, facing each way, and `a_player_facing_left_is_mirrored_with_its_sprites`.
- `every_part_is_in_its_place_and_order`: which texture is at chosen pixels. The body's three textures share no colour.
- `a_limb_is_drawn_over_the_joints_of_the_one_before`: with one thigh lifted by the test, since the only joint under a later limb when standing is a knee behind a hand, and they share a texture. Only this test catches all the joints being drawn last.
- `a_player_between_pixels_is_drawn_at_the_nearest_whole_one`.
- `a_weapons_grip_is_in_the_hand_and_its_tip_along_its_angle`: by numbers, facing each way, and that the striking side leads. It needs no graphics driver. `a_weapon_is_over_the_torso_and_under_the_hand` does.
- `a_body_that_isnt_registered_panics`: the body drawn is the one in `kinematics_id`.

`the_player_is_drawn_in_play` (`game/crates/game/src/frame/tests.rs`) covers the call from the game.

With the player's body no test can notice a limb's `upper` and `lower` swapped when drawn (they share a key), a joint's `width` and `length` swapped (they are equal), or where `other_limbs` go (there are none). Rounding each part by itself also passes; in saved frames it couldn't be told apart by eye.

How the walk looks in motion can only be judged in the running game.

## Changes

- 2026-12-27: the player's kind of body (`general-player-body`) is finished. The owner checked the turn in the running game: it feels right, and no number was changed.
- 2026-12-27: the body [turns](../spec/kinematics.md#the-turn) in 8 ticks, part by part, where it swapped sides in one. The creature still acts the new way at once. The sprites of a body that faces left are mirrored. Runs in which nobody turns differ only in their digests, and a picture of the player facing right is the same to the byte. Looked at in headless pictures, each tick of a turn at a walk with the axe and with the sword. Not checked in the running game.
- 2026-12-26: the poses of the sword, in `poses/sword/` ([combat](combat.md#changes)).
- 2026-12-26: the poses `hang` and `climb`, and a front hand that stays on the ledge ([movement](movement.md#changes)).
- 2026-12-26: `KinematicsData::behind`: the body follows its hitbox [over a step](../spec/kinematics.md#over-a-step) with its hips, while its feet are on the step ([movement](movement.md#changes)).
- 2026-12-26: the player is 2 x 4 blocks, for the finer tiles ([rendering](rendering.md#changes)). Every length in the files of its body, its poses and the axe doubled, and `pace_change` with them. Fractions, angles, times and weights stay.
- 2026-12-25: a creature that has fallen is drawn where the points of its [limp body](combat.md#changes) are, by `KinematicsData::lay` and `PoseBlend::set`. `soulrend:get_up` is now only the pose that it gets up to. With no fall nothing is drawn differently.
- 2026-12-25: added `KinematicsData::lay` and `PoseBlend::set`, which put a body where the points of a limp one are, and `Trunk`, in `parts.rs`, where the torso and the head of a body with no pose are ([combat](combat.md#changes)). Nothing uses the first two yet, and nothing is drawn differently.
- 2026-12-25: added the poses `soulrend:axe/guard` and `soulrend:axe/shove`, for the axe's parry ([combat](combat.md#changes)).
- 2026-12-25: a body that is hit leans and steps ([combat](combat.md#changes)), and goes to the pose `soulrend:get_up` when it falls. The weights are used. With no hit nothing is drawn differently.
- 2026-12-25: a body can lean and step under a [push](combat.md), and has the poses `soulrend:stumble` and `soulrend:get_up`. Nothing pushes one yet: headless pictures were the same before and after, and runs differ only in their digests.
- 2026-12-25: the torso has a `weight`, the old body's 20, so the player weighs 65. Nothing uses a weight yet: headless runs and pictures were the same before and after.
- 2026-12-25: each part that `Creature::parts` gives has a name, `Part::which`, so that a hit can say which one it met. Nothing is drawn differently.
- 2026-12-25: a creature with an axe stands in its [stance](combat.md#changes), and `Creature::stand` puts it there at once. With an empty hand nothing is drawn differently.
- 2026-12-25: a [move](combat.md#changes) takes the body through its key poses, by the new `PoseBlend::start`. Added the poses of the axe's swing. With no move nothing is drawn differently.
- 2026-12-25: `Creature::hold` puts a weapon in the front hand, or empties it ([items](items.md#changes)).
- 2026-12-25: said in the spec which ticks a duck slows, and tested that `other_limbs` lean the right way facing left too. Nothing in play changed.
- 2026-12-25: the player ducks while S is held on the ground: the hips go down, the body leans forward and the walk slows. Looked at in headless pictures: ducking facing each way, half way down, and in the walk, where a knee goes up to 18 pixels into the ground. With no S, 18 headless pictures and their runs were the same to the byte. Not checked in the running game.
- 2026-12-25: the weapon in `ArmPair::weapon` is drawn in the front hand, and that hand turns with it ([items](items.md#changes)).
- 2026-12-25: a body can be held in a [pose](../spec/kinematics.md#poses), and changes from one to another over some ticks. Nothing gives a creature a pose yet but the tests, so nothing is drawn differently: 20 headless pictures were the same to the byte, and so were the runs but for the digests, which cover the new `KinematicsData::pose`.
- 2026-12-25: `Creature::parts` works out where the parts are, in `sim`, and `draw_player` only draws them. The back arm is drawn before the front one, so the order follows the facing. The arms never touch today, so no pixel changed.
- 2026-12-25: added the format of a [pose](../spec/kinematics.md#poses), the player's duck, and `duck` in a body's file. Nothing reads them yet, so nothing a player sees changed.
- 2026-12-23: play draws the player with `Creature::between`. How the legs look in motion hasn't been checked in the running game since.
- 2026-12-23: added `Creature::between`, for drawing between two ticks. The game doesn't call it yet. `draw_player` takes the player's `Creature`.
- 2026-12-23: added `Creature::stand`, which poses a new instance's player before its first update. Nothing a player sees changed.
- 2026-12-23: the rework (`kinematics-rework`) is finished. The owner checked it in the running game, and all of it passed: the start, running both ways, standing, turning, stopping, walls, jumping and landing, and telling the legs from the torso.
- 2026-12-23: deleted the version before the rework, its poses and a body that never loaded. What it had, and where to find it, is in [the spec](../spec/kinematics.md#the-version-before-the-rework). Nothing a player sees changed, so it wasn't checked in the running game.
- 2026-12-23: the player's hips are higher and its torso shorter from below, so it stands straighter, and `walk_speed` is 0.4 s. The legs keep their length and `stride`; the knees no longer go below the ground. Looked at in frames saved with no window, in a scratch copy: the first frame of play, standing, running and stopping both ways, a turn, a jump and its landing. Not checked in the running game.
- 2026-12-23: the player is twice as large, 1 x 2 blocks. Every size in blocks doubled, and `stride` and `step_height` with them; fractions of the hitbox, times and weights stay. Looked at in frames saved with no window, in a scratch copy: the first frame of play, standing, walking and stopping both ways, a jump and its landing. Not checked in the running game.
- 2026-12-23: `draw_player` draws the player's body. Added `KinematicsData::limbs`, `Segment::end`, and `blueprint` on `Limb` and `Segment`. Looked at in frames saved with no window, in a scratch copy: standing, walking and stopping both ways, a jump and its landing. Not checked in the running game.
- 2026-12-23: the legs step with the walk, and arms hang. Added `Facing`, `LegSet::pace`, and `stride`, `step_height` and `pace_change` in `LegSetRegistryData`. `Player::move_player` calls `Creature::update`. The player isn't drawn yet, so it wasn't checked in the running game.
- 2026-12-23: added `solve_limb` and `Bend`. Nothing calls them yet, so nothing was checked in the running game.
- 2026-12-23: `Creature::new` builds `KinematicsData` from the body's files, at rest, in place of an empty one. `LegSet` and `Limb` keep their registry key, and the state types have no `Default`. Nothing a player sees changed, so it wasn't checked in the running game.
- 2026-12-22: the player's body is in RON, in the new format, so creating an instance works. Added `HeadRegistryData`; sizes are in blocks; the held weapon moved from `ArmPairRegistryData` to `ArmPair`. By hand, in a windowed scratch copy with scripted keys and a fixed 60 Hz step: creating an instance, walking both ways, a jump and its landing, and leaving.
- 2026-12-22: the rework's types split between `data` (registry) and `sim` (state), with their fields made public. Nothing was finished or fixed.

## Gotchas

- The parts of a body share its key, so search by type folder as well as key.
- `walk_speed` and `friction` are also names in [movement](movement.md#config--tunables), for other things: the player's speed, and how fast a walk stops.
- The body has no textures of its own yet. Block textures stand in: `test:basalt_top` for the torso, the head and the joints, `test:acacia_log` for the arms and `test:deepslate` for the legs.
