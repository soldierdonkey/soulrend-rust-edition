use data::params::Params;

use super::*;

/// Standing, facing right, with its hitbox's corner at 0,0.
fn standing() -> Creature {
    assets::init();
    let mut creature = Creature::new(&Params::for_tests());
    creature.stand();
    creature
}

/// Where the middle of each part is, worked out by hand from the files of the
/// player's body.
#[test]
fn with_no_pose_nothing_moves() {
    let creature = standing();
    let parts = creature.parts();
    // From the hip, 0.675 down to the middle of the foot.
    let knee = vec2((0.46875_f32.powi(2) - 0.3375_f32.powi(2)).sqrt(), 0.3375);
    let leg = |x: f32| {
        let hip = vec2(x, 1.2);
        let foot = hip + vec2(0.0, 0.675);
        [
            hip + knee / 2.0,
            foot + vec2(knee.x, -0.3375) / 2.0,
            hip + knee,
            foot,
        ]
    };
    let arm = |x: f32| {
        let shoulder = vec2(x, 0.532);
        [0.234375, 0.703125, 0.46875, 0.9375].map(|y| shoulder + vec2(0.0, y))
    };
    let body = [vec2(0.5, 0.890625), vec2(0.5, 0.28125)];
    let limbs = [leg(0.256), leg(0.744), arm(0.078), arm(0.922)];
    let expected: Vec<Vec2> = body
        .into_iter()
        .chain(limbs.into_iter().flatten())
        .collect();
    assert_eq!(parts.len(), expected.len());
    for (part, centre) in parts.iter().zip(expected) {
        assert!(
            part.centre.abs_diff_eq(centre, 1e-4),
            "{part:?}, not {centre}"
        );
    }
    assert_eq!((parts[0].angle, parts[1].angle), (0.0, 0.0));
}

#[test]
fn the_arm_in_front_is_drawn_last_and_the_legs_keep_their_order() {
    let mut creature = standing();
    // Each limb's four parts, after the torso and the head.
    let joined_at = |creature: &Creature| -> Vec<f32> {
        let parts = creature.parts();
        (0..4)
            .map(|limb| parts[2 + 4 * limb + 3].centre.x)
            .collect()
    };
    let near = |found: Vec<f32>, expected: [f32; 4]| {
        let near = found
            .iter()
            .zip(expected)
            .all(|(a, b)| (a - b).abs() < 1e-4);
        assert!(near, "{found:?}");
    };
    near(joined_at(&creature), [0.256, 0.744, 0.078, 0.922]);
    creature.facing = Facing::Left;
    creature.stand();
    near(joined_at(&creature), [0.256, 0.744, 0.922, 0.078]);
}

#[test]
fn the_front_limb_is_the_one_that_joins_furthest_forward() {
    let creature = standing();
    let legs = &creature.kinematics.leg_set.legs;
    let (left, right) = (&legs[0], &legs[1]);
    for (limbs, facing, expected) in [
        (vec![left, right], Facing::Right, (Some(1), Some(0))),
        (vec![left, right], Facing::Left, (Some(0), Some(1))),
        (vec![right, left], Facing::Right, (Some(0), Some(1))),
        // Two that join at one place are still told apart.
        (vec![left, left], Facing::Left, (Some(1), Some(0))),
        (vec![left, right, left], Facing::Left, (Some(2), Some(1))),
        (vec![left], Facing::Right, (Some(0), None)),
        (vec![], Facing::Right, (None, None)),
    ] {
        assert_eq!(front_and_back(limbs, facing), expected);
    }
}

/// Offsets both ways and none: the player's torso has only a small one, up.
#[test]
fn a_torsos_offset_moves_it_up() {
    for (vertical_offset, y) in [(0.5, 0.0), (0.0, 1.5), (-0.5, 3.0)] {
        let torso = TorsoRegistryData {
            width: 1.0,
            height: 0.5,
            vertical_offset,
            sprite: String::new(),
        };
        assert_eq!(torso_centre(&torso, vec2(2.0, 3.0)), vec2(1.0, y));
    }
}
