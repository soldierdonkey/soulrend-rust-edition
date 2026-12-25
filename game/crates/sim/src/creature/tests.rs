use data::assets;
use data::items::HeldWeapon;
use data::moves::Phase;
use data::params::Params;
use glam::{Vec2, vec2};

use super::*;
use crate::helper::approach::approach;
use crate::kinematics::{Drawn, Limb, Part, Pose, WeaponInHand};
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
    creature.movement.position = vec2(4.0, 8.0 - creature.movement.size.y - 0.5);
    run(&mut creature, &map, &Actions::new(), 60);
    assert!(creature.movement.is_grounded);
    (creature, map)
}

/// From a leg's hip to its knee, and from its hip to the end of the limb, by the
/// formula in docs/spec/kinematics.md#angles.
fn knee_and_foot(leg: &Limb) -> (Vec2, Vec2) {
    let along = |key: &str, angle: f32| {
        assets::segment::get(key).unwrap().length * vec2(-angle.sin(), angle.cos())
    };
    let knee = along(&leg.upper.registry_data, leg.upper.angle);
    let foot = knee + along(&leg.lower.registry_data, leg.lower.angle);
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

    run(&mut creature, &map, &right, 1);
    assert_eq!(creature.kinematics.leg_set.current_leg, 0);
    let (front, back) = (offset(&creature, 0), offset(&creature, 1));
    assert!(front.abs_diff_eq(vec2(0.2139, 0.0), 1e-3), "{front}");
    assert!(back.abs_diff_eq(vec2(-0.2310, -0.0102), 1e-3), "{back}");

    // Not on tick 24, when the leg changes: rounding decides which side it falls.
    run(&mut creature, &map, &right, 27);
    assert_eq!(creature.kinematics.leg_set.current_leg, 1);
    let lifted = offset(&creature, 0);
    // Near the top of its swing.
    assert!(lifted.abs_diff_eq(vec2(-0.0545, -0.1991), 1e-3), "{lifted}");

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
                assert!(foot.length() < length - 0.01, "leg {leg}: {foot}");
                assert!(foot.y <= foot_at_rest(&creature, leg).y + 1e-4, "{foot}");
                assert!(foot.distance(*before) < 0.3, "{before} jumps to {foot}");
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

#[test]
fn a_creature_faces_the_way_it_last_went() {
    let (mut creature, map) = standing_creature();
    assert_faces(&creature, Facing::Right);
    run(&mut creature, &map, &walk(Direction::Left), 5);
    assert_faces(&creature, Facing::Left);
    run(&mut creature, &map, &Actions::new(), 60);
    assert_faces(&creature, Facing::Left);

    // In the air.
    let jump = actions(Direction::None, Direction::Up);
    run(&mut creature, &map, &jump, 5);
    run(&mut creature, &map, &walk(Direction::Right), 1);
    assert!(!creature.movement.is_grounded);
    assert_faces(&creature, Facing::Right);

    // Away from a wall it was pushing, and back towards it.
    run(&mut creature, &map, &walk(Direction::Right), 120);
    assert_eq!(creature.movement.velocity.x, 0.0);
    run(&mut creature, &map, &walk(Direction::Left), 1);
    assert_faces(&creature, Facing::Left);
    run(&mut creature, &map, &walk(Direction::Right), 20);
    assert_eq!(creature.movement.velocity.x, 0.0);
    assert_faces(&creature, Facing::Right);
}

#[test]
fn pushing_a_wall_stands_still() {
    let (mut creature, map) = standing_creature();
    let at_the_wall = 12.0 - creature.movement.size.x;
    creature.movement.position.x = at_the_wall - 0.5;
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
                assert_faces(&shown, creature.facing);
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
    params.movement.walk_speed = 5.0;
    params.movement.duck_walk = 0.5;
    let ducking = actions(Direction::Right, Direction::Down);
    creature.actions = ducking.clone();
    creature.update(&map, DT, &params);
    assert_eq!(creature.movement.velocity.x, 2.5);
    creature.actions = walk(Direction::Right);
    creature.update(&map, DT, &params);
    assert_eq!(creature.movement.velocity.x, 5.0);

    creature.movement.position.y -= 1.0;
    creature.movement.is_grounded = false;
    creature.actions = ducking;
    creature.update(&map, DT, &params);
    assert!(!creature.movement.is_grounded);
    assert_eq!(creature.movement.velocity.x, 5.0);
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
    assert_eq!(ducking.movement.position.x, 12.0 - ducking.movement.size.x);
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

/// Standing with the axe in hand.
fn armed_creature(facing: Facing) -> (Creature, SceneMap) {
    let (mut creature, map) = standing_creature();
    creature.facing = facing;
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

/// How many ticks the axe's strike has.
fn strike_ticks() -> u32 {
    let (mut creature, map) = armed_creature(Facing::Right);
    run(&mut creature, &map, &strike(), 1);
    creature.current_move.unwrap().schedule().end()
}

#[test]
fn a_strike_goes_through_its_ticks_and_ends() {
    let end = strike_ticks();
    for facing in [Facing::Right, Facing::Left] {
        let (mut creature, map) = armed_creature(facing);
        let mut phases = Vec::new();
        for tick in 1..=end {
            let asked = if tick == 1 { strike() } else { Actions::new() };
            run(&mut creature, &map, &asked, 1);
            let current = creature.current_move.as_ref().expect("a move");
            assert_eq!(current.tick, tick);
            assert_eq!(creature.is_in_a_move(), tick < end);
            assert_eq!(creature.facing, facing);
            phases.push(current.phase());
        }
        phases.dedup();
        assert_eq!(phases, [Phase::Startup, Phase::Active, Phase::Recovery]);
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
    for held in held {
        let (mut creature, map) = armed_creature(Facing::Right);
        run(&mut creature, &map, &held, 10);
        let first = Actions {
            strike: true,
            ..held.clone()
        };
        // Already on its way to the first one, and slower.
        creature
            .kinematics
            .pose
            .start(Some("soulrend:axe/raised"), 1000);
        run(&mut creature, &map, &first, 1);
        let current = creature.current_move.clone().unwrap();
        let schedule = current.schedule();
        let data = assets::moves::get(&current.key).unwrap();
        let mut reached = 0;
        for tick in 1..=schedule.end() {
            if tick > 1 {
                run(&mut creature, &map, &held, 1);
            }
            assert_eq!(move_tick(&creature), Some(tick));
            let there = data
                .poses
                .iter()
                .rfind(|key_pose| schedule.scaled(key_pose.tick) == tick);
            if let Some(key_pose) = there {
                let pose = Pose::of(assets::pose::get(&key_pose.pose).unwrap());
                assert_eq!(creature.kinematics.pose.now, pose, "{key_pose:?}");
                reached += 1;
            }
        }
        assert_eq!(reached, data.poses.len());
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
fn a_strike_to_the_left_is_the_mirror_of_one_to_the_right() {
    let (mut right, map) = armed_creature(Facing::Right);
    let (mut left, _) = armed_creature(Facing::Left);
    let width = right.movement.size.x;
    let across = |place: Vec2| vec2(width - place.x, place.y);
    for tick in 1..=strike_ticks() + 10 {
        let asked = if tick == 1 { strike() } else { Actions::new() };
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
fn a_strike_locks_the_facing() {
    for (held, facing, other) in [
        (Direction::Left, Facing::Left, Direction::Right),
        (Direction::Right, Facing::Right, Direction::Left),
    ] {
        // Facing the other way before it.
        let before = match facing {
            Facing::Left => Facing::Right,
            Facing::Right => Facing::Left,
        };
        let (mut creature, map) = armed_creature(before);
        let first = Actions {
            strike: true,
            ..walk(held)
        };
        run(&mut creature, &map, &first, 1);
        assert_eq!(creature.facing, facing);
        for _ in 2..=strike_ticks() {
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
fn a_key_held_through_a_strike_counts_again_after_it() {
    for vertical in [Direction::Up, Direction::Down] {
        let (mut creature, map) = armed_creature(Facing::Right);
        let held = actions(Direction::None, vertical);
        let first = Actions {
            strike: true,
            ..held.clone()
        };
        run(&mut creature, &map, &first, 1);
        for _ in 2..=strike_ticks() {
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

#[test]
fn a_strike_asked_for_during_one_is_dropped() {
    let end = strike_ticks();
    let (mut creature, map) = armed_creature(Facing::Right);
    for tick in 1..=end {
        run(&mut creature, &map, &strike(), 1);
        assert_eq!(move_tick(&creature), Some(tick));
    }
    // In the tick after its last, another starts.
    run(&mut creature, &map, &strike(), 1);
    assert_eq!(move_tick(&creature), Some(1));

    let (mut creature, map) = armed_creature(Facing::Right);
    run(&mut creature, &map, &strike(), end as usize);
    run(&mut creature, &map, &Actions::new(), 1);
    assert_eq!(move_tick(&creature), None, "no press is kept");
}

/// The axe has no parry yet.
#[test]
fn a_press_that_starts_nothing_stops_nothing() {
    let jumping = |creature: &Creature| creature.movement.velocity.y < 0.0;
    let parry = Actions {
        parry: true,
        jump: true,
        ..Actions::new()
    };
    let (mut creature, map) = armed_creature(Facing::Right);
    run(&mut creature, &map, &parry, 1);
    assert_eq!(creature.current_move, None);
    assert!(jumping(&creature));

    // An empty hand.
    let (mut creature, map) = standing_creature();
    let both = Actions {
        strike: true,
        ..parry.clone()
    };
    run(&mut creature, &map, &both, 1);
    assert_eq!(creature.current_move, None);
    assert!(jumping(&creature));

    // The strike goes before the jump.
    let (mut creature, map) = armed_creature(Facing::Right);
    run(&mut creature, &map, &both, 1);
    assert_eq!(move_tick(&creature), Some(1));
    assert!(!jumping(&creature));
}

/// Neither a key turned by the player nor a blend of the last pose is left over.
#[test]
fn after_a_strike_the_body_goes_back_to_what_it_did() {
    let (mut creature, map) = armed_creature(Facing::Right);
    let before = creature.clone();
    run(&mut creature, &map, &strike(), 1);
    let blend = Params::for_tests().poses.blend;
    let after = strike_ticks() - 1 + blend;
    run(&mut creature, &map, &Actions::new(), after as usize);
    assert!(creature == before);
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
    for tick in 1..=strike_ticks() {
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
