use data::assets;
use data::items::HeldWeapon;
use data::kinematics::KinematicsRegistryData;
use data::moves::Phase;
use data::params::Params;
use glam::{Vec2, vec2};

use super::*;
use crate::helper::approach::approach;
use crate::kinematics::{Drawn, Limb, Part, Pose, Segment, WeaponInHand};
use crate::player::Player;
use crate::test_scenes;

const DT: f32 = 1.0 / 60.0;

fn actions(direction: Direction, vertical: Direction) -> Actions {
    Actions {
        direction,
        vertical,
        ..Actions::new()
    }
}

fn walk(direction: Direction) -> Actions {
    actions(direction, Direction::None)
}

fn run(creature: &mut Creature, map: &SceneMap, actions: &Actions, ticks: usize) {
    let params = Params::for_tests();
    creature.actions = actions.clone();
    for _ in 0..ticks {
        creature.update(map, DT, &params);
    }
}

/// The player's body, standing on the ground at column 4.
fn standing_creature() -> (Creature, SceneMap) {
    assets::init();
    let map = test_scenes::get("wall").unwrap().map();
    let mut creature = Player::new(&Params::for_tests()).creature;
    // Half a block above the ground.
    creature.movement.position = vec2(8.0, 16.0 - creature.movement.size.y - 1.0);
    run(&mut creature, &map, &Actions::new(), 60);
    assert!(creature.movement.is_grounded);
    (creature, map)
}

/// From a leg's hip to its knee, and from its hip to the end of the limb, by the
/// formula in docs/spec/kinematics.md#angles.
fn knee_and_foot(leg: &Limb) -> (Vec2, Vec2) {
    let along = |part: &Segment| {
        let length = assets::segment::get(&part.registry_data).unwrap().length;
        length * part.shows * vec2(-part.angle.sin(), part.angle.cos())
    };
    let knee = along(&leg.upper);
    let foot = knee + along(&leg.lower);
    (knee, foot)
}

fn foot(creature: &Creature, leg: usize) -> Vec2 {
    knee_and_foot(&creature.kinematics.leg_set.legs[leg]).1
}

/// The foot's place when standing: straight below the hip, its sole on the ground.
fn foot_at_rest(creature: &Creature, leg: usize) -> Vec2 {
    let leg = &creature.kinematics.leg_set.legs[leg];
    let hip = assets::limb::get(&leg.registry_data)
        .unwrap()
        .connection_point
        .1;
    let foot = assets::joint::get(&leg.connection.registry_data).unwrap();
    vec2(
        0.0,
        (1.0 - hip) * creature.movement.size.y - foot.length / 2.0,
    )
}

fn assert_feet_at_rest(creature: &Creature) {
    for leg in 0..creature.kinematics.leg_set.legs.len() {
        let foot = foot(creature, leg);
        let rest = foot_at_rest(creature, leg);
        assert!(
            foot.abs_diff_eq(rest, 1e-4),
            "leg {leg}: {foot}, not {rest}"
        );
    }
}

#[test]
fn standing_puts_the_feet_under_the_hips() {
    let (creature, _) = standing_creature();
    assert_feet_at_rest(&creature);
    for leg in &creature.kinematics.leg_set.legs {
        assert!(leg.upper.angle < -0.5, "the knee is bent forward");
        assert!((leg.upper.angle + leg.lower.angle).abs() < 1e-4);
        assert!(leg.bend.angle.abs() < 1e-4);
        assert_eq!(leg.connection.angle, 0.0);
    }
}

/// The only test here with numbers that follow from the player's leg set, so the
/// one to change when that is tuned.
#[test]
fn walking_steps_the_legs_in_turn() {
    let (mut creature, map) = standing_creature();
    let right = walk(Direction::Right);
    let offset = |creature: &Creature, leg| foot(creature, leg) - foot_at_rest(creature, leg);
    // At its full speed from the first tick on.
    creature.movement.velocity.x = Params::for_tests().movement.walk_speed;

    run(&mut creature, &map, &right, 1);
    assert_eq!(creature.kinematics.leg_set.current_leg, 0);
    let (front, back) = (offset(&creature, 0), offset(&creature, 1));
    assert!(front.abs_diff_eq(vec2(0.4278, 0.0), 1e-3), "{front}");
    assert!(back.abs_diff_eq(vec2(-0.462, -0.0204), 1e-3), "{back}");

    // Not on tick 24, when the leg changes: rounding decides which side it falls.
    run(&mut creature, &map, &right, 27);
    assert_eq!(creature.kinematics.leg_set.current_leg, 1);
    let lifted = offset(&creature, 0);
    // Near the top of its swing.
    assert!(lifted.abs_diff_eq(vec2(-0.4406, -0.3696), 1e-3), "{lifted}");

    run(&mut creature, &map, &right, 23);
    assert_eq!(creature.kinematics.leg_set.current_leg, 0);
}

#[test]
fn a_gripping_foot_stays_put_on_the_ground() {
    let (mut creature, map) = standing_creature();
    let right = walk(Direction::Right);
    // Leg 1 lands on tick 24 or 25, and grips until tick 34.
    run(&mut creature, &map, &right, 26);
    let in_the_world = |creature: &Creature| creature.movement.position + foot(creature, 1);
    let landed = in_the_world(&creature);
    for _ in 0..8 {
        run(&mut creature, &map, &right, 1);
        let now = in_the_world(&creature);
        assert!(now.abs_diff_eq(landed, 1e-3), "{landed} to {now}");
    }
}

#[test]
fn feet_stay_within_reach() {
    let (mut creature, map) = standing_creature();
    let script = [
        (walk(Direction::Right), 40),
        (walk(Direction::Left), 40),
        (walk(Direction::None), 30),
        (actions(Direction::Right, Direction::Up), 20),
        (walk(Direction::Left), 60),
        (actions(Direction::None, Direction::Up), 80),
    ];
    let mut feet = [foot(&creature, 0), foot(&creature, 1)];
    let mut jumped = false;
    for (actions, ticks) in script {
        for _ in 0..ticks {
            run(&mut creature, &map, &actions, 1);
            jumped |= !creature.movement.is_grounded;
            for (leg, before) in feet.iter_mut().enumerate() {
                let limb = &creature.kinematics.leg_set.legs[leg];
                let length: f32 = [&limb.upper, &limb.lower]
                    .map(|segment| assets::segment::get(&segment.registry_data).unwrap().length)
                    .iter()
                    .sum();
                let foot = foot(&creature, leg);
                // A target out of reach would leave the leg straight.
                assert!(foot.length() < length - 0.02, "leg {leg}: {foot}");
                assert!(foot.y <= foot_at_rest(&creature, leg).y + 1e-4, "{foot}");
                assert!(foot.distance(*before) < 0.6, "{before} jumps to {foot}");
                *before = foot;
            }
        }
    }
    assert!(jumped);
}

fn assert_faces(creature: &Creature, facing: Facing) {
    assert_eq!(creature.facing, facing);
    for leg in &creature.kinematics.leg_set.legs {
        // Which side of the line from hip to foot the knee is on.
        let (knee, foot) = knee_and_foot(leg);
        let side = knee.perp_dot(foot);
        match facing {
            Facing::Right => assert!(side > 0.0, "{side}"),
            Facing::Left => assert!(side < 0.0, "{side}"),
        }
    }
}

/// At once, and its body after `poses.turn` ticks.
#[test]
fn a_creature_faces_the_way_it_last_went() {
    let (mut creature, map) = standing_creature();
    assert_faces(&creature, Facing::Right);
    run(&mut creature, &map, &walk(Direction::Left), 1);
    assert_eq!(creature.facing, Facing::Left);
    run(&mut creature, &map, &walk(Direction::Left), 7);
    assert_faces(&creature, Facing::Left);
    run(&mut creature, &map, &Actions::new(), 60);
    assert_faces(&creature, Facing::Left);

    // In the air.
    let jump = actions(Direction::None, Direction::Up);
    run(&mut creature, &map, &jump, 5);
    run(&mut creature, &map, &walk(Direction::Right), 8);
    assert!(!creature.movement.is_grounded);
    assert_faces(&creature, Facing::Right);

    // Away from a wall it was pushing, and back towards it.
    run(&mut creature, &map, &walk(Direction::Right), 120);
    assert_eq!(creature.movement.velocity.x, 0.0);
    run(&mut creature, &map, &walk(Direction::Left), 8);
    assert_faces(&creature, Facing::Left);
    run(&mut creature, &map, &walk(Direction::Right), 40);
    assert_eq!(creature.movement.velocity.x, 0.0);
    assert_faces(&creature, Facing::Right);
}

#[test]
fn pushing_a_wall_stands_still() {
    let (mut creature, map) = standing_creature();
    let at_the_wall = 24.0 - creature.movement.size.x;
    creature.movement.position.x = at_the_wall - 1.0;
    run(&mut creature, &map, &walk(Direction::Right), 30);
    assert_eq!(creature.movement.position.x, at_the_wall);
    assert_feet_at_rest(&creature);
}

/// In the air the feet gather below the hips, however fast the creature goes.
#[test]
fn feet_gather_under_the_hips_in_the_air() {
    let (mut creature, map) = standing_creature();
    run(&mut creature, &map, &walk(Direction::Right), 15);
    let jump = actions(Direction::Right, Direction::Up);
    run(&mut creature, &map, &jump, 10);
    assert!(!creature.movement.is_grounded && creature.movement.velocity.x > 0.0);
    assert_feet_at_rest(&creature);
}

#[test]
fn arms_hang_at_rest() {
    let (mut creature, map) = standing_creature();
    let jump = actions(Direction::Left, Direction::Up);
    for actions in [walk(Direction::Right), jump] {
        for _ in 0..30 {
            run(&mut creature, &map, &actions, 1);
            for pair in &creature.kinematics.arm_pairs {
                for arm in [&pair.arms.0, &pair.arms.1] {
                    let angles = [
                        arm.upper.angle,
                        arm.lower.angle,
                        arm.connection.angle,
                        arm.bend.angle,
                    ];
                    assert_eq!(angles, [0.0; 4]);
                }
            }
        }
    }
}

/// The parts of the way from one tick to the next that the tests look at.
const PARTS: [f32; 3] = [0.25, 0.5, 0.75];

#[test]
fn a_creature_between_two_ticks_is_drawn_between_them() {
    let (mut creature, map) = standing_creature();
    run(&mut creature, &map, &walk(Direction::Right), 10);
    let previous = creature.clone();
    run(&mut creature, &map, &walk(Direction::Right), 1);
    let (from, to) = (previous.movement.position, creature.movement.position);
    assert!(from != to);
    for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let shown = Creature::between(&previous, &creature, t);
        assert!(shown.movement.position.abs_diff_eq(from.lerp(to, t), 1e-5));
        for leg in 0..2 {
            let expected = foot(&previous, leg).lerp(foot(&creature, leg), t);
            let shown = foot(&shown, leg);
            assert!(shown.abs_diff_eq(expected, 1e-3), "leg {leg} at {t}");
        }
    }
}

/// So a frame drawn before any tick is exactly the state it is given.
#[test]
fn between_a_creature_and_itself_nothing_changes() {
    let (mut creature, map) = standing_creature();
    run(&mut creature, &map, &walk(Direction::Left), 10);
    for t in PARTS {
        assert!(Creature::between(&creature, &creature, t) == creature);
    }
}

/// Walks, turns, stops, jumps and lands. Averaged angles would straighten a leg
/// in the middle of a turn, and push its foot into the ground.
#[test]
fn between_two_ticks_the_feet_stay_above_the_ground_and_the_knees_forward() {
    let (mut creature, map) = standing_creature();
    let script = [
        (walk(Direction::Right), 40),
        (walk(Direction::Left), 40),
        (walk(Direction::None), 30),
        (actions(Direction::Right, Direction::Up), 20),
        (walk(Direction::Left), 60),
        (actions(Direction::None, Direction::Up), 80),
    ];
    let mut turns = 0;
    for (actions, ticks) in script {
        for _ in 0..ticks {
            let previous = creature.clone();
            run(&mut creature, &map, &actions, 1);
            turns += usize::from(previous.facing != creature.facing);
            for t in PARTS {
                let shown = Creature::between(&previous, &creature, t);
                if creature.kinematics.turn.tick == 0 && previous.kinematics.turn.tick == 0 {
                    assert_faces(&shown, creature.facing);
                }
                for leg in 0..2 {
                    let shown_foot = foot(&shown, leg);
                    let expected = foot(&previous, leg).lerp(foot(&creature, leg), t);
                    assert!(
                        shown_foot.abs_diff_eq(expected, 1e-3),
                        "leg {leg}: {shown_foot}, not {expected}"
                    );
                    assert!(shown_foot.y <= foot_at_rest(&shown, leg).y + 1e-3);
                }
            }
        }
    }
    assert_eq!(turns, 3);
}

#[test]
fn a_gripping_foot_stays_put_between_ticks() {
    let (mut creature, map) = standing_creature();
    let right = walk(Direction::Right);
    // As in `a_gripping_foot_stays_put_on_the_ground`.
    run(&mut creature, &map, &right, 26);
    let in_the_world = |creature: &Creature| creature.movement.position + foot(creature, 1);
    let landed = in_the_world(&creature);
    for _ in 0..8 {
        let previous = creature.clone();
        run(&mut creature, &map, &right, 1);
        for t in PARTS {
            let now = in_the_world(&Creature::between(&previous, &creature, t));
            assert!(now.abs_diff_eq(landed, 1e-3), "{landed} to {now}");
        }
    }
}

fn duck_key(creature: &Creature) -> Option<&str> {
    creature.kinematics.pose.to.as_deref()
}

/// Down on `Down`, and up again after it, each in `poses.blend` ticks.
#[test]
fn a_creature_ducks_while_down_is_held() {
    let (mut creature, map) = standing_creature();
    let blend = Params::for_tests().poses.blend as usize;
    let duck = assets::pose::get("soulrend:duck").unwrap();
    let down = actions(Direction::None, Direction::Down);
    let standing = creature.clone();

    run(&mut creature, &map, &down, blend - 1);
    let hips = creature.kinematics.held().hips;
    assert!(hips > 0.0 && hips < duck.hips, "{hips}");
    run(&mut creature, &map, &down, 1);
    assert_eq!(creature.kinematics.held().hips, duck.hips);
    assert_eq!(creature.kinematics.held().lean, duck.lean);
    run(&mut creature, &map, &down, 10);
    assert_eq!(creature.kinematics.held().hips, duck.hips);

    run(&mut creature, &map, &Actions::new(), blend - 1);
    assert!(creature.kinematics.held().hips > 0.0);
    run(&mut creature, &map, &Actions::new(), 1);
    // As if it had never ducked.
    assert!(creature == standing);
}

#[test]
fn a_duck_takes_as_long_as_the_params_say() {
    let (mut creature, map) = standing_creature();
    let mut params = Params::for_tests();
    params.poses.blend = 2;
    creature.actions = actions(Direction::None, Direction::Down);
    for expected in [(1, 2), (0, 0)] {
        creature.update(&map, DT, &params);
        let pose = &creature.kinematics.pose;
        assert_eq!((pose.tick, pose.ticks), expected);
    }
    let duck = assets::pose::get("soulrend:duck").unwrap();
    assert_eq!(creature.kinematics.held().hips, duck.hips);
}

#[test]
fn a_duck_slows_the_walk_on_the_ground_and_not_in_the_air() {
    let (mut creature, map) = standing_creature();
    let mut params = Params::for_tests();
    params.movement.walk_speed = 10.0;
    // At once.
    params.movement.walk_change = 1000.0;
    params.movement.air_change = 1000.0;
    params.movement.duck_walk = 0.5;
    let ducking = actions(Direction::Right, Direction::Down);
    creature.actions = ducking.clone();
    creature.update(&map, DT, &params);
    assert_eq!(creature.movement.velocity.x, 5.0);
    creature.actions = walk(Direction::Right);
    creature.update(&map, DT, &params);
    assert_eq!(creature.movement.velocity.x, 10.0);

    creature.movement.position.y -= 2.0;
    creature.movement.is_grounded = false;
    creature.actions = ducking;
    creature.update(&map, DT, &params);
    assert!(!creature.movement.is_grounded);
    assert_eq!(creature.movement.velocity.x, 10.0);
    assert_eq!(duck_key(&creature), None);
    // It ducks once it lands.
    for _ in 0..60 {
        creature.update(&map, DT, &params);
        assert_eq!(duck_key(&creature).is_some(), creature.movement.is_grounded);
    }
    assert!(creature.movement.is_grounded);
}

/// W held with S is `Up`. W tapped while S is held is a `jump` with `Down`.
#[test]
fn a_ducking_creature_still_jumps() {
    let (mut creature, map) = standing_creature();
    run(
        &mut creature,
        &map,
        &actions(Direction::None, Direction::Down),
        10,
    );
    let mut tapped = actions(Direction::None, Direction::Down);
    tapped.jump = true;
    for actions in [tapped, actions(Direction::None, Direction::Up)] {
        let mut creature = creature.clone();
        run(&mut creature, &map, &actions, 1);
        assert!(creature.movement.velocity.y < 0.0 && !creature.movement.is_grounded);
        assert_eq!(duck_key(&creature), None);
    }
}

/// Every collision is as without the duck.
#[test]
fn ducking_leaves_the_hitbox_alone() {
    let (mut standing, map) = standing_creature();
    let mut ducking = standing.clone();
    for _ in 0..30 {
        run(&mut standing, &map, &Actions::new(), 1);
        run(
            &mut ducking,
            &map,
            &actions(Direction::None, Direction::Down),
            1,
        );
        assert!(standing.movement == ducking.movement);
    }
    assert!(standing.kinematics != ducking.kinematics);
    // Against the wall too.
    for _ in 0..240 {
        run(
            &mut ducking,
            &map,
            &actions(Direction::Right, Direction::Down),
            1,
        );
    }
    assert_eq!(ducking.movement.position.x, 24.0 - ducking.movement.size.x);
}

/// How far a part reaches up and down, from the hitbox's top.
fn top_and_bottom(part: &Part) -> (f32, f32) {
    let half = part.size / 2.0;
    let reach = half.x * part.angle.sin().abs() + half.y * part.angle.cos().abs();
    (part.centre.y - reach, part.centre.y + reach)
}

fn boxes(creature: &Creature) -> Vec<Part<'_>> {
    let body = |drawn| match drawn {
        Drawn::Part(part) => Some(part),
        Drawn::Weapon(_) => None,
    };
    creature.parts().into_iter().filter_map(body).collect()
}

/// A thrust at the height of a standing head has to pass over a duck.
#[test]
fn the_head_is_lower_in_a_duck() {
    let (mut creature, map) = standing_creature();
    let middle_of_the_head = boxes(&creature)[1].centre.y;
    for direction in [Direction::Right, Direction::Left] {
        let duck = actions(direction, Direction::Down);
        run(&mut creature, &map, &duck, 20);
        run(
            &mut creature,
            &map,
            &actions(Direction::None, Direction::Down),
            60,
        );
        let parts = boxes(&creature);
        for part in &parts {
            let (top, bottom) = top_and_bottom(part);
            assert!(top > middle_of_the_head, "{top}: {part:?}");
            assert!(
                bottom < creature.movement.size.y + 1e-3,
                "{bottom}: {part:?}"
            );
        }
    }
}

/// By the middles of the hitboxes: one of them is wider, so its corner lies elsewhere.
#[test]
fn a_creature_knows_on_which_side_another_is() {
    assets::init();
    let params = Params::for_tests();
    let at = |x: f32, y: f32| Creature::new("", vec2(x, y), &params);
    let mut wide = at(8.0, 12.0);
    // Its middle is at 6, and that of one at x at x + 1.0.
    wide.movement.size.x = 8.0;
    for (x, side) in [
        (2.0, Some(Facing::Left)),
        (10.5, Some(Facing::Left)),
        (11.0, None),
        (11.5, Some(Facing::Right)),
        (18.0, Some(Facing::Right)),
    ] {
        let back = side.map(|side| match side {
            Facing::Left => Facing::Right,
            Facing::Right => Facing::Left,
        });
        for y in [12.0, 4.0] {
            let other = at(x, y);
            assert_eq!(wide.side_of(&other), side, "{x}, {y}");
            assert_eq!(other.side_of(&wide), back, "{x}, {y}");
        }
    }
}

/// Standing with the axe in hand.
fn armed_creature(facing: Facing) -> (Creature, SceneMap) {
    let (mut creature, map) = standing_creature();
    creature.face(facing);
    creature.hold(Some(HeldWeapon::OneHand("test:iron_axe".to_string())));
    run(&mut creature, &map, &Actions::new(), 20);
    (creature, map)
}

fn strike() -> Actions {
    Actions {
        strike: true,
        ..Actions::new()
    }
}

/// The tick of the move that a creature is in.
fn move_tick(creature: &Creature) -> Option<u32> {
    creature.current_move.as_ref().map(|current| current.tick)
}

/// The presses for the axe's two moves.
fn presses() -> [Actions; 2] {
    let parry = Actions {
        parry: true,
        ..Actions::new()
    };
    [strike(), parry]
}

/// This press, with what else is held.
fn press_with(press: &Actions, held: &Actions) -> Actions {
    Actions {
        strike: press.strike,
        parry: press.parry,
        ..held.clone()
    }
}

/// How many ticks the move has that a press starts.
fn move_ticks(press: &Actions) -> u32 {
    let (mut creature, map) = armed_creature(Facing::Right);
    run(&mut creature, &map, press, 1);
    creature.current_move.unwrap().schedule().end()
}

fn strike_ticks() -> u32 {
    move_ticks(&strike())
}

/// Both of the axe's.
#[test]
fn a_move_goes_through_its_ticks_and_ends() {
    let [strike, parry] = &presses();
    for (press, facing) in [
        (strike, Facing::Right),
        (strike, Facing::Left),
        (parry, Facing::Right),
        (parry, Facing::Left),
    ] {
        let (mut creature, map) = armed_creature(facing);
        let mut phases = Vec::new();
        let end = move_ticks(press);
        for tick in 1..=end {
            let asked = if tick == 1 {
                press.clone()
            } else {
                Actions::new()
            };
            run(&mut creature, &map, &asked, 1);
            let current = creature.current_move.as_ref().expect("a move");
            assert_eq!(current.tick, tick);
            assert_eq!(creature.is_in_a_move(), tick < end);
            assert_eq!(creature.facing, facing);
            phases.push(current.phase());
            // Only a strike sweeps, and only a parry guards.
            assert_eq!(current.guard().is_some(), press.parry);
            assert!(!press.parry || current.swept.is_empty());
        }
        phases.dedup();
        // A parry can do without a `startup` or a `recovery`.
        assert!(phases.contains(&Phase::Active));
        if press.strike {
            assert_eq!(phases, [Phase::Startup, Phase::Active, Phase::Recovery]);
        }
        run(&mut creature, &map, &Actions::new(), 1);
        assert_eq!(creature.current_move, None);
    }
}

/// Out of a duck and in the air too, since the move takes the place of both.
#[test]
fn at_each_key_poses_tick_the_body_is_in_it() {
    let held = [
        Actions::new(),
        actions(Direction::None, Direction::Down),
        actions(Direction::Right, Direction::Up),
    ];
    let presses = presses();
    let each = held
        .iter()
        .flat_map(|held| presses.iter().map(move |press| (held, press)));
    for (held, press) in each {
        let (mut creature, map) = armed_creature(Facing::Right);
        run(&mut creature, &map, held, 10);
        let first = press_with(press, held);
        // Already on its way to the first one, and slower.
        creature
            .kinematics
            .pose
            .start(Some("soulrend:axe/raised"), 1000);
        run(&mut creature, &map, &first, 1);
        let current = creature.current_move.clone().unwrap();
        let schedule = current.schedule();
        let data = assets::moves::get(&current.key).unwrap();
        let mut reached = Vec::new();
        for tick in 1..=schedule.end() {
            if tick > 1 {
                run(&mut creature, &map, held, 1);
            }
            assert_eq!(move_tick(&creature), Some(tick));
            let there = data
                .poses
                .iter()
                .rfind(|key_pose| schedule.scaled(key_pose.tick) == tick);
            if let Some(key_pose) = there {
                let pose = Pose::of(assets::pose::get(&key_pose.pose).unwrap());
                assert_eq!(creature.kinematics.pose.now, pose, "{key_pose:?}");
                reached.push(tick);
            }
        }
        // Two can be scaled to one tick, and then the later one counts.
        let all = data
            .poses
            .iter()
            .map(|key_pose| schedule.scaled(key_pose.tick));
        let mut all: Vec<u32> = all.collect();
        all.dedup();
        assert_eq!(reached, all);
    }
}

fn weapon(creature: &Creature) -> WeaponInHand<'_> {
    let held = |drawn| match drawn {
        Drawn::Weapon(weapon) => Some(weapon),
        Drawn::Part(_) => None,
    };
    creature
        .parts()
        .into_iter()
        .find_map(held)
        .expect("a weapon")
}

/// Standing, since a walk always starts with the first leg of the file.
#[test]
fn a_move_to_the_left_is_the_mirror_of_one_to_the_right() {
    let (mut right, map) = armed_creature(Facing::Right);
    let (mut left, _) = armed_creature(Facing::Left);
    let width = right.movement.size.x;
    let across = |place: Vec2| vec2(width - place.x, place.y);
    // The strike, and then the parry.
    let asked = presses().map(|press| {
        let still = vec![Actions::new(); move_ticks(&press) as usize + 9];
        [vec![press], still].concat()
    });
    for (tick, asked) in asked.concat().into_iter().enumerate() {
        run(&mut right, &map, &asked, 1);
        run(&mut left, &map, &asked, 1);
        let (a, mut b) = (boxes(&right), boxes(&left));
        // The legs are in the order of the file both ways, and the arms by facing.
        let (first, second) = b[2..10].split_at_mut(4);
        first.swap_with_slice(second);
        assert_eq!(a.len(), b.len());
        for (a, b) in a.iter().zip(&b) {
            assert!(
                across(a.centre).abs_diff_eq(b.centre, 1e-4),
                "{tick}: {a:?}, {b:?}"
            );
            assert!((a.angle + b.angle).abs() < 1e-4, "{tick}: {a:?}, {b:?}");
        }
        let (a, b) = (weapon(&right), weapon(&left));
        assert!(across(a.grip).abs_diff_eq(b.grip, 1e-4), "{tick}");
        assert!((a.angle + b.angle).abs() < 1e-4, "{tick}");
    }
}

/// The key turns it in the first tick, and not again until the move is over.
#[test]
fn a_move_locks_the_facing() {
    let [strike, parry] = &presses();
    for (press, held, facing, other) in [
        (strike, Direction::Left, Facing::Left, Direction::Right),
        (strike, Direction::Right, Facing::Right, Direction::Left),
        (parry, Direction::Left, Facing::Left, Direction::Right),
        (parry, Direction::Right, Facing::Right, Direction::Left),
    ] {
        // Facing the other way before it.
        let before = match facing {
            Facing::Left => Facing::Right,
            Facing::Right => Facing::Left,
        };
        let (mut creature, map) = armed_creature(before);
        let first = press_with(press, &walk(held));
        run(&mut creature, &map, &first, 1);
        assert_eq!(creature.facing, facing);
        for _ in 2..=move_ticks(press) {
            run(&mut creature, &map, &walk(other.clone()), 1);
            assert_eq!(creature.facing, facing);
        }
        run(&mut creature, &map, &walk(other), 1);
        assert_eq!(creature.facing, before);
    }
}

/// A held W jumps and a held S ducks, both in the first tick after the move and not
/// before.
#[test]
fn a_key_held_through_a_move_counts_again_after_it() {
    let [strike, parry] = &presses();
    for (press, vertical) in [
        (strike, Direction::Up),
        (strike, Direction::Down),
        (parry, Direction::Up),
        (parry, Direction::Down),
    ] {
        let (mut creature, map) = armed_creature(Facing::Right);
        let held = actions(Direction::None, vertical);
        let first = press_with(press, &held);
        run(&mut creature, &map, &first, 1);
        for _ in 2..=move_ticks(press) {
            run(&mut creature, &map, &held, 1);
            assert!(creature.movement.is_grounded);
            assert_ne!(duck_key(&creature), Some("soulrend:duck"));
        }
        run(&mut creature, &map, &held, 1);
        let jumps = creature.movement.velocity.y < 0.0;
        let ducks = duck_key(&creature) == Some("soulrend:duck");
        let expected = held.vertical == Direction::Up;
        assert_eq!((jumps, ducks), (expected, !expected));
    }
}

/// Neither of the axe's two can start during the other, or during itself.
#[test]
fn a_move_asked_for_during_one_is_dropped() {
    let [strike, parry] = &presses();
    for (first, then) in [
        (strike, strike),
        (strike, parry),
        (parry, strike),
        (parry, parry),
    ] {
        let end = move_ticks(first);
        let (mut creature, map) = armed_creature(Facing::Right);
        for tick in 1..=end {
            let asked = if tick == 1 { first } else { then };
            run(&mut creature, &map, asked, 1);
            assert_eq!(move_tick(&creature), Some(tick));
            let current = creature.current_move.as_ref().unwrap();
            assert_eq!(current.guard().is_some(), first.parry);
        }
        let mut waiting = creature.clone();
        run(&mut waiting, &map, &Actions::new(), 1);
        assert_eq!(move_tick(&waiting), None, "no press is kept");
        // In the tick after its last, another starts.
        run(&mut creature, &map, then, 1);
        assert_eq!(move_tick(&creature), Some(1));
        let current = creature.current_move.as_ref().unwrap();
        assert_eq!(current.guard().is_some(), then.parry);
    }
}

#[test]
fn a_parry_goes_before_a_strike() {
    let (mut creature, map) = armed_creature(Facing::Right);
    let both = Actions {
        parry: true,
        ..strike()
    };
    run(&mut creature, &map, &both, 1);
    assert!(creature.current_move.unwrap().guard().is_some());
}

#[test]
fn a_press_that_starts_nothing_stops_nothing() {
    let jumping = |creature: &Creature| creature.movement.velocity.y < 0.0;
    let jump = Actions {
        jump: true,
        ..Actions::new()
    };
    for press in presses() {
        let asked = press_with(&press, &jump);
        // An empty hand.
        let (mut creature, map) = standing_creature();
        run(&mut creature, &map, &asked, 1);
        assert_eq!(creature.current_move, None);
        assert!(jumping(&creature));

        // The move goes before the jump.
        let (mut creature, map) = armed_creature(Facing::Right);
        run(&mut creature, &map, &asked, 1);
        assert_eq!(move_tick(&creature), Some(1));
        assert!(!jumping(&creature));
    }
}

/// Neither a key turned by the player nor a blend of the last pose is left over. What it
/// took is.
#[test]
fn after_a_move_the_body_goes_back_to_what_it_did() {
    for press in presses() {
        let (mut creature, map) = armed_creature(Facing::Right);
        let before = creature.clone();
        run(&mut creature, &map, &press, 1);
        let blend = Params::for_tests().poses.blend;
        let after = move_ticks(&press) - 1 + blend;
        run(&mut creature, &map, &Actions::new(), after as usize);
        assert!(creature.stamina < before.stamina);
        creature.stamina = before.stamina;
        assert!(creature == before);
    }
}

/// Out of a run, by `friction` towards what each phase leaves of the walk. In the
/// air nothing steers it.
#[test]
fn a_strike_slows_the_walk_and_keeps_a_flight() {
    let movement = Params::for_tests().movement;
    let (mut creature, map) = armed_creature(Facing::Right);
    let right = walk(Direction::Right);
    run(&mut creature, &map, &right, 1);
    let mut speed = creature.movement.velocity.x;
    let start = creature.movement.position;
    for tick in 1..=strike_ticks() {
        // However long the swing is, it never gets to the wall.
        creature.movement.position = start;
        let strike = tick == 1;
        let asked = Actions {
            strike,
            ..right.clone()
        };
        run(&mut creature, &map, &asked, 1);
        let schedule = creature.current_move.as_ref().unwrap().schedule();
        let towards = movement.walk_speed * schedule.walk(tick);
        speed = approach(speed, towards, movement.friction * DT);
        assert_eq!(creature.movement.velocity.x, speed, "{tick}");
    }

    let (mut creature, map) = armed_creature(Facing::Right);
    run(
        &mut creature,
        &map,
        &actions(Direction::Right, Direction::Up),
        1,
    );
    // Until it is as fast as it gets.
    run(&mut creature, &map, &right, 6);
    let mut plain = creature.clone();
    run(&mut creature, &map, &strike(), 1);
    run(&mut plain, &map, &right, 1);
    // To the landing, or to the end of a short swing.
    while creature.is_in_a_move() && !plain.movement.is_grounded {
        assert_eq!(creature.movement, plain.movement);
        run(&mut creature, &map, &walk(Direction::Left), 1);
        run(&mut plain, &map, &right, 1);
    }
}

/// The place that a strike has its weapon's edge now, by the axe's file.
fn edge_now(creature: &Creature) -> EdgePlace {
    let held = weapon(creature);
    let (start, end) = held.weapon.edge;
    EdgePlace {
        grip: creature.movement.position + held.grip,
        angle: held.angle,
        stretch: (start * held.weapon.length, end * held.weapon.length),
    }
}

/// Out of a run, so that the places are on the map and not on the creature.
#[test]
fn a_strike_keeps_where_its_edge_has_been() {
    for (facing, ahead) in [
        (Facing::Right, Direction::Right),
        (Facing::Left, Direction::Left),
    ] {
        let (mut creature, map) = armed_creature(facing);
        let ahead = walk(ahead);
        run(&mut creature, &map, &ahead, 5);
        let mut expected = Vec::new();
        for tick in 1..=strike_ticks() {
            let asked = Actions {
                strike: tick == 1,
                ..ahead.clone()
            };
            run(&mut creature, &map, &asked, 1);
            let current = creature.current_move.as_ref().unwrap();
            let next = current.schedule().phase(tick + 1);
            // The last tick of `startup` too.
            if current.phase() == Phase::Active || next == Phase::Active {
                expected.push(edge_now(&creature));
            }
            assert_eq!(current.swept, expected, "{tick}");
        }
        assert!(expected.len() > 1);
        run(&mut creature, &map, &ahead, 1);
        assert_eq!(creature.current_move, None);
    }
}

#[test]
fn hp_stops_at_the_least_and_never_rises_to_it() {
    let (mut creature, _) = standing_creature();
    let mut lose = |hp, damage, least| {
        creature.hp = hp;
        creature.lose_hp(damage, least);
        creature.hp
    };
    assert_eq!(lose(100.0, 30.0, 1.0), 70.0);
    assert_eq!(lose(30.0, 30.0, 1.0), 1.0);
    assert_eq!(lose(30.0, 40.0, 0.0), 0.0);
    // The params can start a player lower.
    assert_eq!(lose(0.5, 30.0, 1.0), 0.5);
    assert_eq!(lose(0.5, 0.0, 1.0), 0.5);
}

/// The blade is on the side that leads as the angle grows. From standing, a duck
/// and a walk, and facing each way.
#[test]
fn the_axe_swings_forward_and_stays_out_of_the_ground() {
    for facing in [Facing::Right, Facing::Left] {
        let ahead = match facing {
            Facing::Right => Direction::Right,
            Facing::Left => Direction::Left,
        };
        for held in [
            Actions::new(),
            actions(Direction::None, Direction::Down),
            walk(ahead),
        ] {
            let (mut creature, map) = armed_creature(facing);
            run(&mut creature, &map, &held, 10);
            let first = Actions {
                strike: true,
                ..held.clone()
            };
            run(&mut creature, &map, &first, 1);
            let mut last = weapon(&creature).angle;
            for _ in 2..=strike_ticks() {
                run(&mut creature, &map, &held, 1);
                let axe = weapon(&creature);
                let tip = axe.grip + axe.weapon.length * vec2(-axe.angle.sin(), axe.angle.cos());
                assert!(tip.y < creature.movement.size.y, "{held:?}: {tip}");
                let current = creature.current_move.as_ref().unwrap();
                if current.phase() == Phase::Active {
                    let turn = (axe.angle - last) * facing.sign();
                    assert!(turn > 0.0, "{held:?}: {turn}");
                }
                last = axe.angle;
            }
        }
    }
}

/// The pose that the axe's moveset names for standing with it.
fn stance() -> (&'static str, Pose) {
    assets::init();
    let moveset = assets::movesets::get("soulrend:axe").unwrap();
    let key = moveset.stance.as_deref().expect("a stance");
    (key, Pose::of(assets::pose::get(key).unwrap()))
}

/// Outside a duck, on the ground and in the air.
#[test]
fn a_creature_with_an_axe_stands_in_its_stance() {
    let (key, stance) = stance();
    let blend = Params::for_tests().poses.blend as usize;
    let (mut creature, map) = standing_creature();
    let empty = creature.clone();
    let axe = Some(HeldWeapon::OneHand("test:iron_axe".to_string()));

    // Taken in play, it goes there as to any pose, and back when it is put down.
    creature.hold(axe);
    run(&mut creature, &map, &Actions::new(), blend - 1);
    assert_eq!(creature.kinematics.pose.to.as_deref(), Some(key));
    assert_ne!(creature.kinematics.pose.now, stance);
    run(&mut creature, &map, &Actions::new(), 1);
    assert_eq!(creature.kinematics.pose.now, stance);
    let armed = creature.clone();
    creature.hold(None);
    run(&mut creature, &map, &Actions::new(), blend);
    assert!(creature == empty);

    // The duck goes before it, and it comes back after.
    let mut creature = armed.clone();
    let down = actions(Direction::None, Direction::Down);
    run(&mut creature, &map, &down, blend);
    let duck = Pose::of(assets::pose::get("soulrend:duck").unwrap());
    assert_eq!(creature.kinematics.pose.now, duck);
    run(&mut creature, &map, &Actions::new(), blend);
    assert!(creature == armed);

    // A walk and a jump leave it as it is.
    for held in [
        walk(Direction::Right),
        actions(Direction::None, Direction::Up),
    ] {
        run(&mut creature, &map, &held, 10);
        assert_eq!(creature.kinematics.pose.now, stance);
    }
    assert!(!creature.movement.is_grounded);
}

/// So that a new creature is drawn in it before its first tick.
#[test]
fn standing_with_an_axe_is_in_its_stance_at_once() {
    let (_, stance) = stance();
    let (mut creature, _) = standing_creature();
    creature.stand();
    assert_eq!(creature.kinematics.pose.now, Pose::NONE);
    creature.hold(Some(HeldWeapon::OneHand("test:iron_axe".to_string())));
    creature.stand();
    assert_eq!(creature.kinematics.pose.now, stance);
}

/// A tick that ends with these hits on it, by how fast they push it, in blocks per
/// second.
fn pushed_tick(creature: &mut Creature, map: &SceneMap, actions: &Actions, pushes: &[f32]) {
    let params = Params::for_tests();
    let weight = Stability::of(creature, 1.0).weight;
    let hits: Vec<(BodyPart, f32)> = pushes.iter().map(|push| on_torso(push * weight)).collect();
    run(creature, map, actions, 1);
    creature.settle(&hits, &[], 0, false, map, &params);
}

/// A hit there, as a move's file gives its push.
fn on_torso(push: f32) -> (BodyPart, f32) {
    (BodyPart::Torso, push)
}

/// The push that carries a creature this far, to the right if it is more than 0.
fn push_for(creature: &Creature, distance: f32) -> f32 {
    distance * Stability::of(creature, Params::for_tests().movement.gravity).omega
}

/// On the ground of a test scene, with its corner at `x`.
fn standing_in(name: &str, x: f32) -> (Creature, SceneMap) {
    let (mut creature, _) = standing_creature();
    let map = test_scenes::get(name).unwrap().map();
    creature.movement.position = vec2(x, 8.0);
    run(&mut creature, &map, &Actions::new(), 60);
    assert!(creature.movement.is_grounded);
    (creature, map)
}

/// How far a step reaches: between the feet and this a push makes one.
fn a_step(creature: &Creature) -> f32 {
    let body = Stability::of(creature, 1.0);
    body.feet + body.step / 2.0
}

/// Both ways, facing the push and with the back to it.
#[test]
fn a_push_moves_a_standing_creature_and_leaves_nothing_behind() {
    for facing in [Facing::Right, Facing::Left] {
        for sign in [1.0, -1.0] {
            let (mut creature, map) = standing_creature();
            creature.face(facing);
            run(&mut creature, &map, &Actions::new(), 1);
            let before = creature.clone();
            let distance = a_step(&creature) * sign;
            let push = push_for(&creature, distance);
            pushed_tick(&mut creature, &map, &Actions::new(), &[push]);
            assert_eq!(creature.balance.state, BalanceState::Perturbed);
            // Nothing shows before the next tick.
            let mut unpushed = creature.clone();
            unpushed.balance = Balance::default();
            unpushed.kinematics.leg_set.footing = None;
            assert!(unpushed == before);

            let mut flinch = f32::MAX;
            for _ in 0..200 {
                pushed_tick(&mut creature, &map, &Actions::new(), &[]);
                // It leans the way it is pushed, and less and less.
                let lean = creature.kinematics.flinch * sign;
                assert!(lean >= 0.0 && lean <= flinch);
                assert!(flinch < f32::MAX || lean > 0.0);
                flinch = lean;
            }
            let moved = creature.movement.position.x - before.movement.position.x;
            assert!((moved - distance).abs() < 1e-3, "{moved}, not {distance}");
            creature.movement.position = before.movement.position;
            assert!(creature == before);
        }
    }
}

/// The back foot of one that is hit from the front, and then the other. On the map,
/// both are planted from where they land to the end.
#[test]
fn a_step_catches_a_push_and_its_feet_stay_where_they_land() {
    let params = Params::for_tests();
    let ticks = params.balance.step;
    for (sign, first, other) in [(1.0, 1, 0), (-1.0, 0, 1)] {
        let (mut creature, map) = standing_creature();
        let on_the_map =
            |creature: &Creature, leg| creature.movement.position + foot(creature, leg);
        let start = [0, 1].map(|leg| on_the_map(&creature, leg));
        let distance = a_step(&creature) * sign;
        let push = push_for(&creature, distance);
        pushed_tick(&mut creature, &map, &Actions::new(), &[push]);
        let mut before = creature.clone();
        for tick in 1..200 {
            pushed_tick(&mut creature, &map, &Actions::new(), &[]);
            for (leg, from, to) in [(first, 0, ticks), (other, ticks, 2 * ticks)] {
                let now = on_the_map(&creature, leg);
                let end = start[leg] + vec2(distance, 0.0);
                if tick <= from {
                    assert!(now.abs_diff_eq(start[leg], 1e-3), "{tick}: {now}");
                } else if tick >= to {
                    assert!(now.abs_diff_eq(end, 1e-3), "{tick}: {now}, not {end}");
                } else {
                    assert!(now.y < start[leg].y, "{tick}: it is in the air");
                }
                // Between two ticks it is between them.
                let shown = Creature::between(&before, &creature, 0.5);
                let halfway = on_the_map(&before, leg).midpoint(now);
                assert!(on_the_map(&shown, leg).abs_diff_eq(halfway, 1e-3));
            }
            before = creature.clone();
        }
    }
}

/// Up to 1.94 blocks, all that a step can catch, no foot is out of the leg's reach.
#[test]
fn a_foot_that_catches_a_push_is_within_reach() {
    for sign in [1.0, -1.0] {
        let (mut creature, map) = standing_creature();
        let body = Stability::of(&creature, 1.0);
        let distance = (body.feet + body.step) * 0.99 * sign;
        let push = push_for(&creature, distance);
        pushed_tick(&mut creature, &map, &Actions::new(), &[push]);
        assert_eq!(creature.balance.state, BalanceState::Perturbed);
        for _ in 0..60 {
            pushed_tick(&mut creature, &map, &Actions::new(), &[]);
            for leg in 0..2 {
                let limb = &creature.kinematics.leg_set.legs[leg];
                let length = limb.upper.blueprint().length + limb.lower.blueprint().length;
                assert!(foot(&creature, leg).length() < length - 0.02);
            }
        }
    }
}

/// `step`'s ledge is a block high and starts at 10.
#[test]
fn a_push_carries_a_creature_off_a_ledge() {
    let (mut creature, map) = standing_in("step", 18.8);
    assert_eq!(creature.movement.position.y, 10.0);
    let distance = -a_step(&creature);
    let push = push_for(&creature, distance);
    pushed_tick(&mut creature, &map, &Actions::new(), &[push]);
    let mut in_the_air = 0;
    for _ in 0..90 {
        pushed_tick(&mut creature, &map, &Actions::new(), &[]);
        if !creature.movement.is_grounded {
            in_the_air += 1;
            // It has no ground to brake on.
            let push = creature.balance.push;
            pushed_tick(&mut creature, &map, &Actions::new(), &[]);
            assert!(creature.movement.is_grounded || creature.balance.push == push);
        }
    }
    assert!(in_the_air > 3, "{in_the_air}");
    assert_eq!(creature.movement.position.y, 12.0);
    // Further than on level ground.
    assert!(creature.movement.position.x < 18.8 + distance);
    assert_eq!(creature.balance, Balance::default());
    assert_feet_at_rest(&creature);
}

/// The wall's face is at 24, and in its mirror image at 40.
#[test]
fn a_wall_ends_a_slow_push_and_a_fast_one_makes_a_fall() {
    assets::init();
    let params = Params::for_tests();
    for facing in [Facing::Right, Facing::Left] {
        for sign in [1.0, -1.0] {
            let mut map = test_scenes::get("wall").unwrap().map();
            let mut at_the_wall = 22.0;
            if sign < 0.0 {
                map.tiles.iter_mut().for_each(|row| row.reverse());
                at_the_wall = 40.0;
            }
            let (mut creature, _) = standing_creature();
            creature.face(facing);
            creature.movement.position.x = at_the_wall - 0.4 * sign;
            run(&mut creature, &map, &Actions::new(), 1);
            let resting = creature.clone();

            // It has this speed when it gets there, a little less than in the tick
            // before.
            let speed = params.balance.wall_speed;
            for (at_it, falls) in [(speed * 0.6, false), (speed * 1.4, true)] {
                let mut creature = resting.clone();
                let push = at_it * sign + push_for(&creature, 0.4 * sign);
                pushed_tick(&mut creature, &map, &Actions::new(), &[push]);
                while creature.balance.push != 0.0 {
                    pushed_tick(&mut creature, &map, &Actions::new(), &[]);
                    let gone = creature.movement.position.x - resting.movement.position.x;
                    assert!(gone * sign >= 0.0);
                }
                assert_eq!(creature.movement.position.x, at_the_wall);
                assert_eq!(creature.balance.is_down(), falls, "{at_it}");
                for _ in 0..120 {
                    pushed_tick(&mut creature, &map, &Actions::new(), &[]);
                }
                creature.movement.position = resting.movement.position;
                assert!(creature == resting);
            }
        }
    }
}

/// In the middle of a swing, and in the tick of the wall itself.
#[test]
fn a_creature_that_falls_at_a_wall_doesnt_strike_in_that_tick() {
    let (mut creature, map) = armed_creature(Facing::Right);
    creature.movement.position.x = 22.0;
    run(&mut creature, &map, &strike(), 1);
    while creature.current_move.as_ref().unwrap().phase() != Phase::Active {
        run(&mut creature, &map, &Actions::new(), 1);
    }
    let current = creature.current_move.as_ref().unwrap();
    assert!(current.strike().is_some() && creature.is_in_a_move());
    creature.balance.push = 10.0;
    run(&mut creature, &map, &Actions::new(), 1);
    assert_eq!(creature.current_move, None);
    let left = Params::for_tests().fall.wait;
    assert_eq!(creature.balance.state, BalanceState::Falling { left });
}

/// Everything that can be asked for at once, to the left.
fn everything(vertical: Direction) -> Actions {
    Actions {
        jump: true,
        dash: true,
        strike: true,
        parry: true,
        ..actions(Direction::Left, vertical)
    }
}

/// Whatever is held and pressed, on the ground, out of a walk.
#[test]
fn a_creature_that_stumbles_does_nothing_it_is_asked_for() {
    let friction = Params::for_tests().movement.friction;
    for vertical in [Direction::Up, Direction::Down] {
        let (mut creature, map) = armed_creature(Facing::Right);
        run(&mut creature, &map, &walk(Direction::Right), 10);
        let mut speed = creature.movement.velocity.x;
        creature.balance.state = BalanceState::Stumbling { left: 30 };
        let all = everything(vertical);
        let mut ticks = 0;
        while !creature.balance.can_act() {
            pushed_tick(&mut creature, &map, &all, &[]);
            ticks += 1;
            assert_eq!(creature.current_move, None);
            assert_eq!(creature.facing, Facing::Right);
            assert!(creature.movement.is_grounded);
            speed = approach(speed, 0.0, friction * DT);
            assert_eq!(creature.movement.velocity.x, speed);
            assert_eq!(creature.kinematics.pose.to, assets_body().stumble);
        }
        assert_eq!(ticks, 30);
        // What is still held or pressed counts again.
        pushed_tick(&mut creature, &map, &all, &[]);
        assert_eq!(move_tick(&creature), Some(1));
        assert_eq!(creature.facing, Facing::Left);
    }
}

/// It falls, lies and gets up as one that is asked for nothing, to the bit.
#[test]
fn a_creature_that_is_down_does_nothing_it_is_asked_for() {
    for vertical in [Direction::Up, Direction::Down] {
        let (mut creature, map) = armed_creature(Facing::Right);
        run(&mut creature, &map, &walk(Direction::Right), 10);
        pushed_tick(&mut creature, &map, &Actions::new(), &[-18.0]);
        assert!(creature.balance.is_down());
        let mut left_alone = creature.clone();
        let all = everything(vertical);
        let mut ticks = 0;
        while creature.balance.is_down() {
            assert!(!creature.can_act());
            pushed_tick(&mut creature, &map, &all, &[]);
            pushed_tick(&mut left_alone, &map, &Actions::new(), &[]);
            left_alone.actions = all.clone();
            assert!(creature == left_alone);
            assert_eq!(creature.current_move, None);
            ticks += 1;
            assert!(ticks < 200);
        }
        assert_eq!(creature.balance, Balance::default());
        assert_eq!(creature.fallen, None);
        pushed_tick(&mut creature, &map, &all, &[]);
        assert_eq!(move_tick(&creature), Some(1));
        assert_eq!(creature.facing, Facing::Left);
    }
}

/// Every point has the speed of the walk and the push together, at a wall the one that led
/// into it, and the part that was hit that of the hit once more.
#[test]
fn a_fall_starts_with_the_walk_and_the_push() {
    let speeds = |creature: &Creature| -> Vec<f32> {
        let Some(Fallen::Limp(limp)) = &creature.fallen else {
            panic!("it isn't limp: {:?}", creature.balance);
        };
        limp.points.iter().map(|point| point.velocity.x).collect()
    };
    let count = |speeds: &[f32], speed: f32| {
        let near = |found: &&f32| (**found - speed).abs() < 1e-3;
        speeds.iter().filter(near).count()
    };
    let (mut creature, map) = standing_creature();
    pushed_tick(&mut creature, &map, &walk(Direction::Right), &[18.0]);
    assert!(creature.balance.is_down());
    let walk_speed = creature.movement.velocity.x;
    assert!(walk_speed > 1.0);
    let found = speeds(&creature);
    // The outline of the torso.
    assert_eq!(count(&found, walk_speed + 36.0), 8, "{found:?}");
    assert_eq!(count(&found, walk_speed + 18.0), found.len() - 8);

    let (mut creature, map) = standing_in("wall", 22.0);
    creature.balance.push = 12.0;
    run(&mut creature, &map, &Actions::new(), 1);
    let found = speeds(&creature);
    assert_eq!(count(&found, 12.0), found.len(), "{found:?}");
}

fn assets_body() -> &'static KinematicsRegistryData {
    assets::init();
    assets::kinematics::get("soulrend:test").unwrap()
}

/// It has its own feet to walk with, and steps in place of sliding.
#[test]
fn a_creature_that_stumbles_walks_with_its_push() {
    let (mut creature, map) = standing_creature();
    creature.balance.push = 8.0;
    creature.balance.state = BalanceState::Stumbling { left: 30 };
    for _ in 0..5 {
        run(&mut creature, &map, &Actions::new(), 1);
    }
    let legs = &creature.kinematics.leg_set;
    assert_eq!(legs.pace, creature.balance.push);
    assert!(legs.pace > 0.0 && legs.footing.is_none());

    // One that catches itself goes on standing under it.
    creature.balance.state = BalanceState::Perturbed;
    for _ in 0..5 {
        run(&mut creature, &map, &Actions::new(), 1);
    }
    assert_eq!(creature.kinematics.leg_set.pace, 0.0);
}

/// A push takes nothing from its walk, its jump or its turn.
#[test]
fn a_creature_that_catches_itself_does_what_it_is_asked_for() {
    let walk_speed = Params::for_tests().movement.walk_speed;
    let (mut creature, map) = armed_creature(Facing::Right);
    let push = push_for(&creature, a_step(&creature));
    pushed_tick(&mut creature, &map, &Actions::new(), &[push]);
    let x = creature.movement.position.x;
    // As fast as a walk gets.
    creature.movement.velocity.x = -walk_speed;
    pushed_tick(&mut creature, &map, &walk(Direction::Left), &[]);
    assert_eq!(creature.balance.state, BalanceState::Perturbed);
    assert_eq!(creature.movement.velocity.x, -walk_speed);
    assert_eq!(creature.facing, Facing::Left);
    let moved = creature.movement.position.x - x;
    assert!(moved < 0.0 && moved > -walk_speed * DT, "{moved}");
    let mut jumping = creature.clone();
    let jump = actions(Direction::None, Direction::Up);
    pushed_tick(&mut jumping, &map, &jump, &[]);
    assert!(jumping.movement.velocity.y < 0.0);
    pushed_tick(&mut creature, &map, &strike(), &[]);
    assert_eq!(move_tick(&creature), Some(1));
}

/// Pushed in the air it leans, and its feet gather as in any jump. It is judged as it
/// lands.
#[test]
fn a_push_in_a_jump_is_caught_on_the_ground() {
    let (mut creature, map) = standing_creature();
    let jump = actions(Direction::None, Direction::Up);
    let push = push_for(&creature, a_step(&creature));
    pushed_tick(&mut creature, &map, &jump, &[push]);
    assert!(!creature.movement.is_grounded);
    let start = creature.movement.position.x;
    let mut ticks = 0;
    loop {
        pushed_tick(&mut creature, &map, &Actions::new(), &[]);
        ticks += 1;
        assert_eq!(creature.balance.push, push);
        assert!(creature.kinematics.flinch > 0.0);
        assert_feet_at_rest(&creature);
        if creature.movement.is_grounded {
            break;
        }
        assert_eq!(creature.balance.state, BalanceState::Steady);
    }
    assert_eq!(creature.balance.state, BalanceState::Perturbed);
    let moved = creature.movement.position.x - start;
    assert!((moved - ticks as f32 * push * DT).abs() < 1e-3, "{moved}");
}

/// It leans no further than for the largest push that a step can catch.
#[test]
fn a_flinch_has_a_limit() {
    let params = Params::for_tests();
    let (mut creature, map) = standing_creature();
    let most = Stability::of(&creature, params.movement.gravity).most_caught();
    for sign in [1.0, -1.0] {
        creature.balance.push = 50.0 * sign;
        run(&mut creature, &map, &Actions::new(), 1);
        let expected = params.balance.flinch * most * sign;
        assert!((creature.kinematics.flinch - expected).abs() < 1e-5);
    }
}

/// The wall counts by the push as the tick began, and only one that leads into it.
/// The body touches it at 22.
#[test]
fn a_wall_is_hit_by_the_push_that_leads_into_it() {
    let speed = Params::for_tests().balance.wall_speed;
    let (mut standing, map) = standing_in("wall", 22.0);
    run(&mut standing, &map, &Actions::new(), 1);
    for (push, falls) in [(speed - 0.02, false), (speed, true)] {
        let mut creature = standing.clone();
        creature.balance.push = push;
        run(&mut creature, &map, &Actions::new(), 1);
        assert_eq!(creature.balance.push, 0.0);
        assert_eq!(creature.balance.is_down(), falls, "{push}");
    }
    // Walking into it against a push, which goes on.
    let mut creature = standing;
    creature.movement.velocity.x = Params::for_tests().movement.walk_speed;
    creature.balance.push = -speed * 1.2;
    run(&mut creature, &map, &walk(Direction::Right), 1);
    assert_eq!(creature.movement.position.x, 22.0);
    assert!(creature.balance.push < -speed && !creature.balance.is_down());
}

/// The most that either foot moves on the map in a tick.
fn furthest_step(before: &Creature, after: &Creature) -> f32 {
    let on_the_map = |creature: &Creature, leg| creature.movement.position + foot(creature, leg);
    [0, 1]
        .map(|leg| on_the_map(before, leg).distance(on_the_map(after, leg)))
        .into_iter()
        .fold(0.0, f32::max)
}

/// By a jump, by a wall and by a fall. The feet go home in steps, and don't jump there.
#[test]
fn a_step_is_called_off_and_the_feet_go_home() {
    let params = Params::for_tests();
    let jump = actions(Direction::None, Direction::Up);
    for (x, held, hit) in [
        (8.0, jump, &[][..]),
        // So slow by then that it doesn't fall.
        (21.3, Actions::new(), &[]),
        (8.0, Actions::new(), &[10.0]),
    ] {
        let (mut creature, map) = standing_in("wall", x);
        let push = push_for(&creature, a_step(&creature));
        pushed_tick(&mut creature, &map, &Actions::new(), &[push]);
        for _ in 0..3 {
            pushed_tick(&mut creature, &map, &Actions::new(), &[]);
        }
        let is_out = |creature: &Creature| {
            let footing = creature.kinematics.leg_set.footing;
            footing.is_some_and(|footing| footing.to != 0.0)
        };
        assert!(is_out(&creature));
        pushed_tick(&mut creature, &map, &held, hit);
        let mut ticks = 1;
        while is_out(&creature) {
            let before = creature.clone();
            pushed_tick(&mut creature, &map, &Actions::new(), &[]);
            assert!(furthest_step(&before, &creature) < 0.4);
            ticks += 1;
            // Before the push is over by itself.
            assert!(ticks < 10, "{x}");
        }
        for _ in 0..2 * params.balance.step {
            let before = creature.clone();
            pushed_tick(&mut creature, &map, &Actions::new(), &[]);
            assert!(furthest_step(&before, &creature) < 1.2);
        }
        assert_eq!(creature.kinematics.leg_set.footing, None);
        assert_eq!(creature.balance.is_down(), !hit.is_empty());
    }
}

/// So they skate a little, which is less than half a block.
#[test]
fn a_push_within_the_feet_takes_them_along() {
    let (mut creature, map) = standing_creature();
    let body = Stability::of(&creature, 1.0);
    let push = push_for(&creature, body.feet * 0.99);
    pushed_tick(&mut creature, &map, &Actions::new(), &[push]);
    assert_eq!(creature.balance.state, BalanceState::Steady);
    for _ in 0..60 {
        pushed_tick(&mut creature, &map, &Actions::new(), &[]);
        assert_feet_at_rest(&creature);
        assert_eq!(creature.kinematics.leg_set.footing, None);
    }
}

/// A push that would only take its feet along, while they are still out for another.
#[test]
fn a_step_under_way_goes_on_to_the_new_place() {
    let mut params = Params::for_tests();
    // Slow feet, so that it is steady before they are done.
    params.balance.step = 15;
    let (mut creature, map) = standing_creature();
    let weight = Stability::of(&creature, 1.0).weight;
    let first = push_for(&creature, a_step(&creature)) * weight;
    let second = push_for(&creature, -0.6) * weight;
    creature.update(&map, DT, &params);
    creature.settle(&[on_torso(first)], &[], 0, false, &map, &params);
    while creature.balance.state != BalanceState::Steady {
        creature.update(&map, DT, &params);
        creature.settle(&[], &[], 0, false, &map, &params);
    }
    assert!(creature.kinematics.leg_set.footing.is_some());
    creature.settle(&[on_torso(second)], &[], 0, false, &map, &params);
    assert_eq!(creature.balance.state, BalanceState::Steady);
    for _ in 0..90 {
        let before = creature.clone();
        creature.update(&map, DT, &params);
        creature.settle(&[], &[], 0, false, &map, &params);
        assert!(furthest_step(&before, &creature) < 0.3);
    }
    assert_eq!(creature.kinematics.leg_set.footing, None);
    assert_feet_at_rest(&creature);
}

/// In each tick of the axe's strike, by the `reach` its file gives and the ticks it has
/// left, which a stumble by a push of its own shows.
#[test]
fn a_move_leaves_less_of_a_step_to_catch_its_owner() {
    let params = Params::for_tests();
    let (mut creature, map) = armed_creature(Facing::Right);
    let body = Stability::of(&creature, params.movement.gravity);
    run(&mut creature, &map, &strike(), 1);
    for tick in 1..=strike_ticks() {
        let schedule = creature.current_move.as_ref().unwrap().schedule();
        let limit = (body.feet + body.step * schedule.reach(tick)) * body.omega;
        for (push, falls) in [(limit - 0.01, false), (limit + 0.01, true)] {
            let mut hit = creature.clone();
            hit.settle(
                &[on_torso(push * body.weight)],
                &[],
                0,
                false,
                &map,
                &params,
            );
            assert_eq!(hit.balance.is_down(), falls, "{tick}: {push}");
            // Nothing has ended its move yet.
            assert_eq!(move_tick(&hit), Some(tick));
        }
        let mut unsteady = creature.clone();
        let own = (limit + 0.01) * body.weight;
        unsteady.settle(&[], &[own], 0, false, &map, &params);
        let left = strike_ticks() - tick;
        let stumbling = BalanceState::Stumbling { left };
        assert_eq!(unsteady.balance.state, stumbling, "{tick}");
        run(&mut creature, &map, &Actions::new(), 1);
    }
}

/// On a stair of one-block steps the hitbox goes up and down at once, and what is drawn
/// follows: the head never moves by more in a tick than the body can follow, and the feet
/// stay on the ground.
#[test]
fn the_drawn_body_follows_its_hitbox_over_a_stair() {
    let params = Params::for_tests().movement;
    for (from, direction) in [(2.0, Direction::Right), (40.0, Direction::Left)] {
        let (mut creature, _) = standing_creature();
        let mut map = test_scenes::get("flat").unwrap().map();
        for column in 10..30 {
            let top = 16 - (column - 9_usize).min(30 - column);
            for row in &mut map.tiles[top..16] {
                row[column].update("test:grass".to_string());
            }
        }
        creature.movement.position.x = from;
        run(&mut creature, &map, &Actions::new(), 2);
        let head = |creature: &Creature| creature.movement.position + boxes(creature)[1].centre;
        let mut most_behind = 0.0_f32;
        for tick in 0..240 {
            let before = head(&creature).y;
            run(&mut creature, &map, &walk(direction.clone()), 1);
            assert!(creature.movement.is_grounded, "{tick}");
            let moved = (head(&creature).y - before).abs();
            assert!(moved <= params.step_rise * DT + 1e-3, "{tick}: {moved}");
            most_behind = most_behind.max(creature.kinematics.behind.abs());
        }
        assert!((0.5..1.2).contains(&most_behind), "{most_behind}");
        assert_eq!(creature.kinematics.behind, 0.0);
    }
}
