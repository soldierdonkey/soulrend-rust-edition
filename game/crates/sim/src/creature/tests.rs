use data::assets;
use data::params::Params;
use glam::{Vec2, vec2};

use super::*;
use crate::kinematics::{Drawn, Limb, Part};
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
