use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::vec2;

use super::*;
use crate::creature::Creature;

/// A hip away from the origin, so a solver that forgets it fails.
const HIP: Vec2 = vec2(10.0, 20.0);

fn all_limbs(kinematics: &KinematicsData) -> Vec<&Limb> {
    let arms = kinematics
        .arm_pairs
        .iter()
        .flat_map(|pair| [&pair.arms.0, &pair.arms.1]);
    kinematics
        .leg_set
        .legs
        .iter()
        .chain(arms)
        .chain(&kinematics.other_limbs)
        .collect()
}

fn limb_keys(limbs: &[Limb]) -> Vec<&String> {
    limbs.iter().map(|limb| &limb.registry_data).collect()
}

#[test]
fn a_new_creature_has_the_limbs_its_body_names() {
    assets::init();
    let creature = Creature::new();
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
    for limb in all_limbs(kinematics) {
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
    let kinematics = Creature::new().kinematics;
    for limb in all_limbs(&kinematics) {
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
