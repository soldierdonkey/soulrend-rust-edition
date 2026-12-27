use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::vec2;

use data::params::Params;

use super::*;
use crate::player::Player;

/// A hip away from the origin, so a solver that forgets it fails.
const HIP: Vec2 = vec2(10.0, 20.0);

fn limb_keys(limbs: &[Limb]) -> Vec<&String> {
    limbs.iter().map(|limb| &limb.registry_data).collect()
}

#[test]
fn a_new_creature_has_the_limbs_its_body_names() {
    assets::init();
    let creature = Player::new(&Params::for_tests()).creature;
    let kinematics = &creature.kinematics;
    let body = assets::kinematics::get(&creature.movement.kinematics_id).unwrap();

    assert_eq!(kinematics.leg_set.registry_data, body.leg_set);
    let leg_set = assets::legset::get(&body.leg_set).unwrap();
    assert_eq!(
        limb_keys(&kinematics.leg_set.legs),
        leg_set.legs.iter().collect::<Vec<_>>()
    );

    assert_eq!(kinematics.arm_pairs.len(), body.arm_pairs.len());
    for (pair, key) in kinematics.arm_pairs.iter().zip(&body.arm_pairs) {
        let arms = &assets::armpair::get(key).unwrap().arms;
        assert_eq!(pair.arms.0.registry_data, arms.0);
        assert_eq!(pair.arms.1.registry_data, arms.1);
        assert!(pair.weapon.is_none());
    }

    assert_eq!(
        limb_keys(&kinematics.other_limbs),
        body.other_limbs.iter().collect::<Vec<_>>()
    );

    // The player's `upper` and `lower` share a key, so this can't tell them apart.
    for limb in kinematics.limbs() {
        let blueprint = assets::limb::get(&limb.registry_data).unwrap();
        assert_eq!(limb.upper.registry_data, blueprint.upper);
        assert_eq!(limb.lower.registry_data, blueprint.lower);
        assert_eq!(limb.connection.registry_data, blueprint.connection);
        assert_eq!(limb.bend.registry_data, blueprint.bend);
    }
}

#[test]
fn a_new_creature_is_at_rest() {
    assets::init();
    let kinematics = Player::new(&Params::for_tests()).creature.kinematics;
    for limb in kinematics.limbs() {
        let angles = [
            limb.upper.angle,
            limb.lower.angle,
            limb.connection.angle,
            limb.bend.angle,
        ];
        assert_eq!(angles, [0.0; 4], "{}", limb.registry_data);
    }
    let leg_set = &kinematics.leg_set;
    let walk_speed = assets::legset::get(&leg_set.registry_data)
        .unwrap()
        .walk_speed;
    assert_eq!(leg_set.current_leg, 0);
    assert_eq!(leg_set.time_until_next_leg, walk_speed);
    assert_eq!(leg_set.pace, 0.0);
}

#[test]
#[should_panic(expected = "Could not find limb blueprint 'soulrend:missing'")]
fn a_limb_that_isnt_registered_panics() {
    assets::init();
    Limb::new("soulrend:missing");
}

#[test]
#[should_panic(expected = "Could not find segment blueprint 'soulrend:missing'")]
fn a_segment_that_isnt_registered_panics() {
    assets::init();
    Segment::new("soulrend:missing");
}

/// Where a segment ends, by the formula in docs/spec/kinematics.md#angles.
fn segment_end(from: Vec2, length: f32, angle: f32) -> Vec2 {
    from + length * vec2(-angle.sin(), angle.cos())
}

#[test]
fn a_segment_ends_where_its_angle_points() {
    assets::init();
    let mut segment = Segment::new("soulrend:test/leg");
    let length = segment.length();
    for (angle, offset) in [
        (0.0, vec2(0.0, length)),
        (FRAC_PI_2, vec2(-length, 0.0)),
        (-FRAC_PI_2, vec2(length, 0.0)),
        (PI, vec2(0.0, -length)),
    ] {
        segment.angle = angle;
        let end = segment.end(HIP);
        assert!(end.abs_diff_eq(HIP + offset, 1e-5), "{angle}: {end}");
    }
}

/// One limb to solve. Points are relative to `HIP`.
struct Case {
    name: &'static str,
    lengths: (f32, f32),
    target: Vec2,
    bend: Bend,
    angles: (f32, f32),
    knee: Vec2,
    end: Vec2,
}

fn check(cases: &[Case]) {
    for case in cases {
        let name = case.name;
        let (upper_length, lower_length) = case.lengths;
        let (upper, lower) = solve_limb(
            HIP,
            HIP + case.target,
            upper_length,
            lower_length,
            case.bend,
        );
        assert!((upper - case.angles.0).abs() < 1e-4, "{name}: {upper}");
        assert!((lower - case.angles.1).abs() < 1e-4, "{name}: {lower}");
        let knee = segment_end(HIP, upper_length, upper);
        assert!(
            knee.abs_diff_eq(HIP + case.knee, 1e-4),
            "{name}: knee {knee}"
        );
        let end = segment_end(knee, lower_length, lower);
        assert!(end.abs_diff_eq(HIP + case.end, 1e-4), "{name}: end {end}");
    }
}

#[test]
fn a_limb_reaches_its_target_with_its_knee_on_the_side_it_bends() {
    check(&[
        Case {
            name: "below, right",
            lengths: (5.0, 5.0),
            target: vec2(0.0, 8.0),
            bend: Bend::Right,
            angles: (-0.6435, 0.6435),
            knee: vec2(3.0, 4.0),
            end: vec2(0.0, 8.0),
        },
        Case {
            name: "below, left",
            lengths: (5.0, 5.0),
            target: vec2(0.0, 8.0),
            bend: Bend::Left,
            angles: (0.6435, -0.6435),
            knee: vec2(-3.0, 4.0),
            end: vec2(0.0, 8.0),
        },
        Case {
            name: "to the right, right",
            lengths: (3.0, 4.0),
            target: vec2(5.0, 0.0),
            bend: Bend::Right,
            angles: (-2.4981, -0.9273),
            knee: vec2(1.8, -2.4),
            end: vec2(5.0, 0.0),
        },
        Case {
            name: "to the right, left",
            lengths: (3.0, 4.0),
            target: vec2(5.0, 0.0),
            bend: Bend::Left,
            angles: (-0.6435, -2.2143),
            knee: vec2(1.8, 2.4),
            end: vec2(5.0, 0.0),
        },
    ]);
}

#[test]
fn a_target_too_far_away_leaves_the_limb_straight_towards_it() {
    for (name, bend) in [("left", Bend::Left), ("right", Bend::Right)] {
        check(&[Case {
            name,
            lengths: (5.0, 5.0),
            target: vec2(12.0, 16.0),
            bend,
            angles: (-0.6435, -0.6435),
            knee: vec2(3.0, 4.0),
            end: vec2(6.0, 8.0),
        }]);
    }
}

#[test]
fn a_target_too_close_folds_the_limb_flat() {
    check(&[
        Case {
            name: "upper longer, right",
            lengths: (5.0, 3.0),
            target: vec2(0.0, 1.0),
            bend: Bend::Right,
            angles: (0.0, PI),
            knee: vec2(0.0, 5.0),
            end: vec2(0.0, 2.0),
        },
        Case {
            name: "upper longer, left",
            lengths: (5.0, 3.0),
            target: vec2(0.0, 1.0),
            bend: Bend::Left,
            angles: (0.0, -PI),
            knee: vec2(0.0, 5.0),
            end: vec2(0.0, 2.0),
        },
        Case {
            name: "lower longer, right",
            lengths: (3.0, 5.0),
            target: vec2(0.0, 1.0),
            bend: Bend::Right,
            angles: (-PI, 0.0),
            knee: vec2(0.0, -3.0),
            end: vec2(0.0, 2.0),
        },
    ]);
}

#[test]
fn a_target_at_the_hip_still_gives_angles() {
    check(&[
        Case {
            name: "equal, right",
            lengths: (5.0, 5.0),
            target: Vec2::ZERO,
            bend: Bend::Right,
            angles: (-FRAC_PI_2, FRAC_PI_2),
            knee: vec2(5.0, 0.0),
            end: Vec2::ZERO,
        },
        Case {
            name: "equal, left",
            lengths: (5.0, 5.0),
            target: Vec2::ZERO,
            bend: Bend::Left,
            angles: (FRAC_PI_2, -FRAC_PI_2),
            knee: vec2(-5.0, 0.0),
            end: Vec2::ZERO,
        },
        Case {
            name: "upper longer, right",
            lengths: (5.0, 3.0),
            target: Vec2::ZERO,
            bend: Bend::Right,
            angles: (0.0, PI),
            knee: vec2(0.0, 5.0),
            end: vec2(0.0, 2.0),
        },
    ]);
}

#[test]
fn the_end_is_always_as_near_the_target_as_the_limb_reaches() {
    const TURNS: usize = 48;
    const DISTANCES: usize = 60;
    for (upper_length, lower_length) in [(0.234375, 0.234375), (0.3, 0.2), (0.2, 0.3)] {
        let nearest = f32::abs(upper_length - lower_length);
        let farthest = upper_length + lower_length;
        for (turn, step) in (0..TURNS).flat_map(|t| (0..=DISTANCES).map(move |d| (t, d))) {
            // Out to 1.5 times the full reach. At 0 the limb hangs straight down.
            let distance = 1.5 * farthest * step as f32 / DISTANCES as f32;
            let angle = if step == 0 {
                0.0
            } else {
                TAU * turn as f32 / TURNS as f32
            };
            let target = segment_end(HIP, distance, angle);
            let expected = segment_end(HIP, distance.clamp(nearest, farthest), angle);
            for (bend, spread) in [(Bend::Right, 0.0..=PI), (Bend::Left, -PI..=0.0)] {
                let name = format!(
                    "{upper_length} and {lower_length}, {bend:?}, {distance} away at {angle}"
                );
                let (upper, lower) = solve_limb(HIP, target, upper_length, lower_length, bend);
                assert!(upper.is_finite() && lower.is_finite(), "{name}");
                let knee = segment_end(HIP, upper_length, upper);
                let end = segment_end(knee, lower_length, lower);
                assert!(end.abs_diff_eq(expected, 1e-3), "{name}: end {end}");
                let between = lower - upper;
                assert!(
                    between >= spread.start() - 1e-5 && between <= spread.end() + 1e-5,
                    "{name}: {between} between the segments"
                );
            }
        }
    }
}

/// Built by hand, so tuning a body's file doesn't move the test that uses it.
fn hand_built_leg_set() -> LegSetRegistryData {
    LegSetRegistryData {
        legs: Vec::new(),
        walk_speed: 0.2,
        friction: Vec::new(),
        stride: 0.6,
        step_height: 0.1,
        pace_change: 70.0,
    }
}

#[test]
fn a_foot_grips_lifts_and_comes_forward() {
    let leg_set = hand_built_leg_set();
    // (pace, friction, age, expected)
    let cases = [
        // At full pace: lands in front, passes the hip, leaves the ground
        // behind, and swings forward.
        (7.0, 1.0, 0.0, vec2(0.3, 0.0)),
        (7.0, 1.0, 0.042857, vec2(0.0, 0.0)),
        (7.0, 1.0, 0.085714, vec2(-0.3, 0.0)),
        (7.0, 1.0, 0.242857, vec2(0.0, -0.1)),
        // Half the friction: on the ground for twice as long.
        (7.0, 0.5, 0.085714, vec2(0.0, 0.0)),
        (7.0, 0.5, 0.285714, vec2(0.0, -0.1)),
        // No friction: never steps.
        (7.0, 0.0, 0.0, Vec2::ZERO),
        (7.0, 0.0, 0.3, Vec2::ZERO),
        // Slow: on the ground for half the cycle, with a small, low step.
        (1.0, 1.0, 0.0, vec2(0.1, 0.0)),
        (1.0, 1.0, 0.1, vec2(0.0, 0.0)),
        (1.0, 1.0, 0.2, vec2(-0.1, 0.0)),
        (1.0, 1.0, 0.3, vec2(0.0, -0.033333)),
        // To the left, and standing.
        (-7.0, 1.0, 0.0, vec2(-0.3, 0.0)),
        (-7.0, 1.0, 0.242857, vec2(0.0, -0.1)),
        (0.0, 1.0, 0.0, Vec2::ZERO),
        (0.0, 1.0, 0.3, Vec2::ZERO),
    ];
    for (pace, friction, age, expected) in cases {
        let offset = foot_offset(pace, friction, age, 0.4, &leg_set);
        assert!(
            offset.abs_diff_eq(expected, 1e-4),
            "pace {pace}, friction {friction}, age {age}: {offset}"
        );
    }
}

#[test]
fn knees_bend_forward_and_elbows_back() {
    assert_eq!(Facing::Right.knee(), Bend::Right);
    assert_eq!(Facing::Right.elbow(), Bend::Left);
    assert_eq!(Facing::Left.knee(), Bend::Left);
    assert_eq!(Facing::Left.elbow(), Bend::Right);
}

/// The player has a `Flat` foot, a `Midpoint` knee and a `Controlled` hand.
#[test]
fn each_joint_balances_its_own_way() {
    assets::init();
    let mut kinematics = Player::new(&Params::for_tests()).creature.kinematics;
    let end = vec2(0.2, 0.2);

    let leg = &mut kinematics.leg_set.legs[0];
    leg.connection.angle = 1.0;
    leg.pose(end, Bend::Right);
    let midpoint = (leg.upper.angle + leg.lower.angle) / 2.0;
    assert!(midpoint.abs() > 0.1, "off to one side: {midpoint}");
    assert_eq!(leg.connection.angle, 0.0);
    assert_eq!(leg.bend.angle, midpoint);

    let arm = &mut kinematics.arm_pairs[0].arms.0;
    arm.connection.angle = 1.0;
    arm.pose(end, Bend::Right);
    assert_eq!(arm.connection.angle, 1.0);
}

/// The player's hitbox height, which its leg set is made for.
fn height() -> f32 {
    assets::kinematics::get("soulrend:test").unwrap().height
}

/// Walks a leg set right for half a second.
fn walk(leg_set: &mut LegSet, steps: usize) {
    for _ in 0..steps {
        leg_set.update(
            7.0,
            height(),
            Facing::Right,
            &Pose::NONE,
            0.5 / steps as f32,
        );
    }
}

fn leg_angles(leg_set: &LegSet) -> Vec<f32> {
    let angles = |leg: &Limb| [leg.upper.angle, leg.lower.angle, leg.bend.angle];
    leg_set.legs.iter().flat_map(angles).collect()
}

#[test]
fn the_walk_is_the_same_at_any_step_length() {
    assets::init();
    let mut coarse = Player::new(&Params::for_tests())
        .creature
        .kinematics
        .leg_set;
    let mut fine = coarse.clone();
    walk(&mut coarse, 30);
    walk(&mut fine, 120);
    assert_eq!(coarse.current_leg, fine.current_leg);
    for (a, b) in leg_angles(&coarse).iter().zip(leg_angles(&fine)) {
        assert!((a - b).abs() < 1e-3, "{a} and {b}");
    }
}

#[test]
fn one_long_update_lands_as_many_legs_as_short_ones() {
    assets::init();
    let mut long = Player::new(&Params::for_tests())
        .creature
        .kinematics
        .leg_set;
    let mut short = long.clone();
    let walk_speed = assets::legset::get(&long.registry_data).unwrap().walk_speed;
    // Three landings, and half of the wait for the fourth.
    let time = 3.5 * walk_speed;
    long.update(7.0, height(), Facing::Right, &Pose::NONE, time);
    for _ in 0..70 {
        short.update(7.0, height(), Facing::Right, &Pose::NONE, time / 70.0);
    }
    assert_eq!(long.current_leg, 3 % long.legs.len());
    assert_eq!(long.current_leg, short.current_leg);
    let (a, b) = (long.time_until_next_leg, short.time_until_next_leg);
    assert!((a - b).abs() < 1e-3, "{a} and {b}");
}

#[test]
fn a_turn_through_a_pace_of_zero_keeps_its_place_in_the_walk() {
    assets::init();
    let mut leg_set = Player::new(&Params::for_tests())
        .creature
        .kinematics
        .leg_set;
    let dt = 1.0 / 60.0;
    let pace_change = assets::legset::get(&leg_set.registry_data)
        .unwrap()
        .pace_change;
    leg_set.current_leg = 1;
    leg_set.pace = pace_change * dt;
    leg_set.update(-7.0, height(), Facing::Left, &Pose::NONE, dt);
    assert_eq!((leg_set.pace, leg_set.current_leg), (0.0, 1));

    // Standing still starts the walk over.
    leg_set.update(0.0, height(), Facing::Left, &Pose::NONE, dt);
    assert_eq!((leg_set.pace, leg_set.current_leg), (0.0, 0));
}

#[test]
fn a_leg_set_with_no_legs_does_nothing() {
    assets::init();
    let mut leg_set = Player::new(&Params::for_tests())
        .creature
        .kinematics
        .leg_set;
    leg_set.legs.clear();
    walk(&mut leg_set, 30);
    assert_eq!(leg_set.current_leg, 0);
}

/// Where each leg ends, from its hip.
fn leg_ends(leg_set: &LegSet) -> Vec<Vec2> {
    let end = |leg: &Limb| {
        let knee = segment_end(Vec2::ZERO, leg.upper.length(), leg.upper.angle);
        segment_end(knee, leg.lower.length(), leg.lower.angle)
    };
    leg_set.legs.iter().map(end).collect()
}

/// Legs stepping in reverse order, or a cycle fixed at two legs, can't be told
/// from the right walk with two legs. With three, a foot jumps.
#[test]
fn one_leg_and_three_legs_can_walk() {
    assets::init();
    let two = Player::new(&Params::for_tests())
        .creature
        .kinematics
        .leg_set;
    let mut one = two.clone();
    one.legs.pop();
    // The third leg has no `friction` in the file, so it grips.
    let mut three = two.clone();
    three.legs.push(two.legs[0].clone());

    for mut leg_set in [one, three] {
        let count = leg_set.legs.len();
        let mut standing = leg_set.clone();
        standing.update(0.0, height(), Facing::Right, &Pose::NONE, 0.1);
        let mut stepped = vec![false; count];
        let mut last_ends = leg_ends(&standing);
        for _ in 0..240 {
            leg_set.update(14.0, height(), Facing::Right, &Pose::NONE, 1.0 / 240.0);
            assert!(leg_angles(&leg_set).iter().all(|angle| angle.is_finite()));
            let ends = leg_ends(&leg_set);
            for (i, (end, last)) in ends.iter().zip(&last_ends).enumerate() {
                let moved = end.distance(*last);
                assert!(moved < 0.4, "leg {i} of {count} jumped {moved}");
            }
            last_ends = ends;
            for (i, leg) in leg_set.legs.iter().enumerate() {
                stepped[i] |= (leg.upper.angle - standing.legs[i].upper.angle).abs() > 0.1;
            }
        }
        assert_eq!(stepped, vec![true; count]);
    }
}

/// Both angles jump by 2π as the end passes straight above. Averaged, they
/// would point the limb down in the middle.
#[test]
fn a_limb_that_passes_straight_above_doesnt_spin_between_ticks() {
    assets::init();
    let mut previous = Limb::new("soulrend:test/arm_left");
    let mut current = previous.clone();
    let (left, right) = (vec2(-0.05, -0.6), vec2(0.05, -0.6));
    previous.pose(left, Bend::Right);
    current.pose(right, Bend::Right);
    let jump = (previous.upper.angle - current.upper.angle).abs();
    assert!(jump > PI, "the angles jump: {jump}");

    current.move_back(&previous, Bend::Right, 0.5);
    let end = current.end();
    assert!(end.abs_diff_eq(vec2(0.0, -0.6), 1e-3), "{end}");
}
