use std::f32::consts::FRAC_PI_2;

use data::items::HeldWeapon;
use data::params::Params;

use super::*;
use crate::kinematics::{ArmPair, Pose};
use crate::player::Player;
use data::poses::PoseRegistryData;

/// Standing, facing right, with its hitbox's corner at 0,0.
fn standing() -> Creature {
    assets::init();
    let mut creature = Player::new(&Params::for_tests()).creature;
    creature.stand();
    creature
}

/// Puts its limbs where `pose.now` has them, whatever it holds: `stand` would go to
/// the stance of its weapon.
fn settle(creature: &mut Creature) {
    let (height, facing) = (creature.movement.size.y, creature.facing);
    creature.kinematics.update(0.0, height, facing, 0.0);
}

/// Every part but the weapons.
fn boxes(creature: &Creature) -> Vec<Part<'_>> {
    let body = |drawn| match drawn {
        Drawn::Part(part) => Some(part),
        Drawn::Weapon(_) => None,
    };
    creature.parts().into_iter().filter_map(body).collect()
}

/// Where the middle of each part is, worked out by hand from the files of the
/// player's body.
#[test]
fn with_no_pose_nothing_moves() {
    let creature = standing();
    let parts = boxes(&creature);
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

/// Standing in a pose that isn't in a file.
fn posed(pose: &PoseRegistryData, facing: Facing) -> Creature {
    let mut creature = standing();
    creature.facing = facing;
    creature.kinematics.pose.now = Pose::of(pose);
    settle(&mut creature);
    creature
}

/// Sets everything, with nothing the same in front and at the back.
fn whole_pose() -> PoseRegistryData {
    PoseRegistryData {
        hips: 0.15,
        lean: 0.3,
        front_hand: Some((0.4, 0.5)),
        back_hand: Some((0.2, -0.3)),
        weapon: Some(-2.6),
        front_foot: Some((0.3, 0.0)),
        back_foot: Some((-0.2, 0.1)),
    }
}

/// The middles of the feet of legs 0 and 1.
fn feet(creature: &Creature) -> [Vec2; 2] {
    let parts = boxes(creature);
    [parts[5].centre, parts[9].centre]
}

#[test]
fn a_pose_facing_left_is_the_mirror_of_one_facing_right() {
    let width = standing().movement.size.x;
    let [right, left] = [Facing::Right, Facing::Left].map(|facing| posed(&whole_pose(), facing));
    let (right, mut left) = (boxes(&right), boxes(&left));
    // The legs are in the order of the file both ways, and the arms by facing.
    let (first, second) = left[2..10].split_at_mut(4);
    first.swap_with_slice(second);
    for (i, (a, b)) in right.iter().zip(&left).enumerate() {
        let mirrored = vec2(width - a.centre.x, a.centre.y);
        assert!(mirrored.abs_diff_eq(b.centre, 1e-4), "{i}: {a:?}, {b:?}");
        assert!((a.angle + b.angle).abs() < 1e-4, "{i}: {a:?}, {b:?}");
        assert_eq!((a.sprite, a.size), (b.sprite, b.size));
    }
    assert_eq!(right.len(), 18);
}

#[test]
fn a_poses_hands_and_feet_are_where_it_says() {
    let creature = posed(&whole_pose(), Facing::Right);
    let parts = boxes(&creature);
    // The torso's middle goes to the right and down, so it leans forward.
    let lean = Vec2::from_angle(0.3);
    let shoulder = |x: f32| lean.rotate(vec2(x, 0.532) - vec2(0.5, 1.2)) + vec2(0.5, 1.35);
    for (i, expected, what) in [
        (
            0,
            lean.rotate(vec2(0.0, -0.309375)) + vec2(0.5, 1.35),
            "torso",
        ),
        (
            1,
            lean.rotate(vec2(0.0, -0.91875)) + vec2(0.5, 1.35),
            "head",
        ),
        // The left one is at the back. 1.875 is where a foot rests.
        (5, vec2(0.256 - 0.2, 1.875 - 0.1), "back foot"),
        (9, vec2(0.744 + 0.3, 1.875), "front foot"),
        (13, shoulder(0.078) + vec2(0.2, 0.3), "back hand"),
        (17, shoulder(0.922) + vec2(0.4, -0.5), "front hand"),
    ] {
        let found = parts[i].centre;
        assert!(
            found.abs_diff_eq(expected, 1e-4),
            "{what}: {found}, not {expected}"
        );
    }
    assert_eq!((parts[0].angle, parts[1].angle), (0.3, 0.3));
}

#[test]
fn lowered_hips_leave_the_feet_where_they_were() {
    let before = standing();
    let mut after = before.clone();
    after.kinematics.pose.aim(Some("soulrend:duck"), 6);
    let knee = |creature: &Creature| boxes(creature)[4].centre;
    for tick in 1..=6 {
        let last = after.clone();
        after.kinematics.pose.step();
        settle(&mut after);
        let between = Creature::between(&last, &after, 0.5);
        for (creature, what) in [(&after, "at"), (&between, "before")] {
            for (foot, rest) in feet(creature).into_iter().zip(feet(&before)) {
                assert!(foot.abs_diff_eq(rest, 1e-4), "{what} tick {tick}: {foot}");
            }
        }
        assert!(knee(&after).y > knee(&last).y, "the knees go down");
        let halfway = (knee(&last).y + knee(&after).y) / 2.0;
        assert!((knee(&between).y - halfway).abs() < 0.01);
    }
}

/// A limb has one name both ways, though the arms change places in the order. The
/// right arm and the left are `limbs` 3 and 2.
#[test]
fn every_part_has_its_own_name_whichever_way_the_body_faces() {
    use LimbPart::{Bend, Connection, Lower, Upper};
    let limb = |i| [Upper, Lower, Bend, Connection].map(|part| BodyPart::Limb(i, part));
    let body = [BodyPart::Torso, BodyPart::Head];
    for (facing, arms) in [(Facing::Right, [2, 3]), (Facing::Left, [3, 2])] {
        let expected: Vec<BodyPart> = body
            .into_iter()
            .chain([0, 1, arms[0], arms[1], 4].into_iter().flat_map(limb))
            .collect();
        for weapon in [None, axe()] {
            let mut creature = posed(&whole_pose(), facing);
            creature.kinematics.arm_pairs[0].weapon = weapon;
            creature.kinematics.other_limbs = vec![Limb::new("soulrend:test/arm_left")];
            settle(&mut creature);
            let parts = boxes(&creature);
            let names: Vec<BodyPart> = parts.iter().map(|part| part.which).collect();
            assert_eq!(names, expected, "{facing:?}");

            // The name says which of `limbs` it is.
            for (i, limb) in creature.kinematics.limbs().enumerate() {
                let named = |part| {
                    let which = BodyPart::Limb(i, part);
                    parts.iter().find(|part| part.which == which).unwrap()
                };
                assert_eq!(named(Upper).angle, limb.upper.angle, "{i}");
                assert_eq!(named(Lower).angle, limb.lower.angle, "{i}");
                let sprite = &limb.connection.blueprint().sprite;
                assert_eq!(named(Connection).sprite, sprite, "{i}");
            }
        }
    }
}

/// The front hand facing right, and the back one facing left.
#[test]
fn a_named_hand_is_where_that_limbs_hand_is() {
    for (facing, hand) in [
        (Facing::Right, vec2(0.4, -0.5)),
        (Facing::Left, vec2(-0.2, 0.3)),
    ] {
        let creature = posed(&whole_pose(), facing);
        let named = |which| {
            let parts = boxes(&creature);
            *parts.iter().find(|part| part.which == which).unwrap()
        };
        let right = named(BodyPart::Limb(3, LimbPart::Connection));
        let lean = Vec2::from_angle(0.3 * facing.sign());
        let shoulder = lean.rotate(vec2(0.922, 0.532) - vec2(0.5, 1.2)) + vec2(0.5, 1.35);
        let expected = shoulder + hand;
        assert!(
            right.centre.abs_diff_eq(expected, 1e-4),
            "{facing:?}: {right:?}, not {expected}"
        );
    }
}

/// Hips are the ends of the thighs that don't move.
#[test]
fn the_lean_turns_the_head_and_shoulders_about_the_hips() {
    let lean = PoseRegistryData {
        lean: 0.5,
        ..Default::default()
    };
    let upright = standing();
    for (facing, sign) in [(Facing::Right, 1.0), (Facing::Left, -1.0)] {
        let leaning = posed(&lean, facing);
        assert_eq!(
            feet(&leaning).map(|foot| foot.y),
            feet(&upright).map(|foot| foot.y)
        );
        let (parts, before) = (boxes(&leaning), boxes(&upright));
        let pivot = vec2(0.5, 1.2);
        for (part, upright) in parts[..2].iter().zip(&before) {
            let (now, was) = (part.centre - pivot, upright.centre - pivot);
            let turned = Vec2::from_angle(0.5 * sign).rotate(was);
            assert!(now.abs_diff_eq(turned, 1e-4), "{now}, not {turned}");
            assert!(now.x * sign > 0.0, "forward");
        }
        // The arms still hang straight down, from shoulders that turned.
        for arm in [&parts[10..14], &parts[14..18]] {
            assert!((arm[0].centre.x - arm[3].centre.x).abs() < 1e-4);
        }
        assert!(
            parts[14].centre.y > before[14].centre.y,
            "the front one is lower"
        );
        assert!(
            parts[10].centre.y < before[10].centre.y,
            "the back one is higher"
        );
    }
}

/// The one weapon a creature holds, and its place in the order.
fn weapon(creature: &Creature) -> (usize, WeaponInHand<'_>) {
    let mut weapons = creature.parts().into_iter().enumerate();
    let found = weapons.find_map(|(i, drawn)| match drawn {
        Drawn::Weapon(weapon) => Some((i, weapon)),
        Drawn::Part(_) => None,
    });
    found.expect("a weapon")
}

fn axe() -> Option<HeldWeapon> {
    Some(HeldWeapon::OneHand("test:iron_axe".to_string()))
}

#[test]
fn the_weapon_is_in_the_front_hand_and_under_that_arm() {
    for (facing, sign) in [(Facing::Right, 1.0), (Facing::Left, -1.0)] {
        for (pose, angle) in [(whole_pose(), -2.6), (Default::default(), -FRAC_PI_2)] {
            let mut creature = posed(&pose, facing);
            creature.kinematics.arm_pairs[0].weapon = axe();
            let (i, weapon) = weapon(&creature);
            // After the torso, the head, two legs and the back arm.
            assert_eq!(i, 2 + 3 * 4);
            assert_eq!((weapon.angle, weapon.facing), (angle * sign, facing));
            assert_eq!(weapon.weapon.sprite, "test:iron_axe");
            let hand = boxes(&creature)[17].centre;
            assert!(weapon.grip.abs_diff_eq(hand, 1e-5), "{}", weapon.grip);
        }
    }
}

#[test]
fn a_hand_with_a_weapon_turns_with_it() {
    let mut creature = posed(&whole_pose(), Facing::Right);
    let hands = |creature: &Creature| {
        let arms = &creature.kinematics.arm_pairs[0].arms;
        [arms.0.connection.angle, arms.1.connection.angle]
    };
    assert_eq!(hands(&creature), [0.0, 0.0]);
    creature.kinematics.arm_pairs[0].weapon = axe();
    settle(&mut creature);
    assert_eq!(hands(&creature), [0.0, -2.6]);
    // The other hand is the front one then.
    creature.facing = Facing::Left;
    settle(&mut creature);
    assert_eq!(hands(&creature), [2.6, 0.0]);

    // Between two ticks it is with the weapon too.
    let previous = creature.clone();
    creature.kinematics.pose.now.weapon = -2.0;
    settle(&mut creature);
    let between = Creature::between(&previous, &creature, 0.5);
    let angle = weapon(&between).1.angle;
    assert!((angle - 2.3).abs() < 1e-5, "{angle}");
    assert_eq!(hands(&between), [angle, 0.0]);

    creature.kinematics.arm_pairs[0].weapon = None;
    settle(&mut creature);
    assert_eq!(hands(&creature), [0.0, 0.0]);
}

/// It is drawn before the next step when a slot is changed between two ticks.
#[test]
fn a_hand_turns_as_soon_as_it_takes_a_weapon() {
    for facing in [Facing::Right, Facing::Left] {
        let empty = posed(&whole_pose(), facing);
        let mut taken = empty.clone();
        taken.hold(axe());
        let mut stepped = taken.clone();
        settle(&mut stepped);
        assert!(taken == stepped && taken != empty, "{facing:?}");
        taken.hold(None);
        assert!(taken == empty, "{facing:?}");
    }
    let mut armless = standing();
    armless.kinematics.arm_pairs.clear();
    armless.hold(axe());
}

#[test]
#[should_panic(expected = "Could not find items blueprint 'test:missing'")]
fn a_held_weapon_that_isnt_registered_panics() {
    let mut creature = standing();
    let missing = HeldWeapon::OneHand("test:missing".to_string());
    creature.kinematics.arm_pairs[0].weapon = Some(missing);
    creature.parts();
}

#[test]
fn other_limbs_hang_in_the_direction_of_the_body() {
    let mut creature = standing();
    creature.kinematics.other_limbs = vec![Limb::new("soulrend:test/arm_left")];
    creature.kinematics.pose.now = Pose::of(&whole_pose());
    for facing in [Facing::Right, Facing::Left] {
        creature.facing = facing;
        settle(&mut creature);
        let parts = boxes(&creature);
        let [.., upper, lower, _, _] = parts.as_slice() else {
            panic!("{parts:?}");
        };
        let lean = 0.3 * facing.sign();
        for angle in [upper.angle, lower.angle] {
            assert!((angle - lean).abs() < 1e-3, "{facing:?}: {angle}");
        }
    }
}

#[test]
fn a_pose_places_only_the_first_pair_of_arms() {
    let mut creature = standing();
    creature
        .kinematics
        .arm_pairs
        .push(ArmPair::new("soulrend:test"));
    creature.kinematics.pose.now = Pose::of(&whole_pose());
    settle(&mut creature);
    let straight = |pair: usize| {
        let arms = &creature.kinematics.arm_pairs[pair].arms;
        [&arms.0, &arms.1].map(|arm| arm.upper.angle == 0.0 && arm.lower.angle == 0.0)
    };
    assert_eq!((straight(0), straight(1)), ([false; 2], [true; 2]));
}

/// On top of the lean of a pose, which is forward: to the right by both, and to the
/// left by the one less the other.
#[test]
fn a_flinch_leans_the_body_the_way_of_the_push() {
    for (facing, lean) in [(Facing::Right, 0.3 + 0.2), (Facing::Left, 0.3 - 0.2)] {
        let add_an_arm = |creature: &mut Creature| {
            let arm = Limb::new("soulrend:test/arm_left");
            creature.kinematics.other_limbs = vec![arm];
        };
        let mut flinching = posed(&whole_pose(), facing);
        add_an_arm(&mut flinching);
        flinching.kinematics.flinch = 0.2;
        settle(&mut flinching);
        let mut leaning = posed(
            &PoseRegistryData {
                lean,
                ..whole_pose()
            },
            facing,
        );
        add_an_arm(&mut leaning);
        settle(&mut leaning);
        for (a, b) in boxes(&flinching).iter().zip(&boxes(&leaning)) {
            assert!(a.centre.abs_diff_eq(b.centre, 1e-4), "{a:?}, {b:?}");
            assert!((a.angle - b.angle).abs() < 1e-4, "{a:?}, {b:?}");
        }
    }
}

/// So that it doesn't jump while the body is drawn from one tick to the next.
#[test]
fn between_two_ticks_a_flinch_is_between_them() {
    let previous = standing();
    let mut current = previous.clone();
    current.kinematics.flinch = -0.4;
    let shown = Creature::between(&previous, &current, 0.25);
    assert!((boxes(&shown)[0].angle + 0.1).abs() < 1e-5);
    let after = Creature::between(&current, &previous, 0.25);
    assert!((boxes(&after)[0].angle + 0.3).abs() < 1e-5);
}

/// The middle of the hips is the middle of the torso's bottom edge then.
#[test]
fn a_body_with_no_legs_leans_about_the_bottom_of_its_torso() {
    let mut creature = standing();
    creature.kinematics.leg_set.legs.clear();
    creature.kinematics.pose.now.lean = 0.5;
    let torso = boxes(&creature)[0];
    let bottom = torso.centre + Vec2::from_angle(0.5).rotate(vec2(0.0, torso.size.y / 2.0));
    assert!(bottom.abs_diff_eq(vec2(0.5, 1.25), 1e-4), "{bottom}");
}

#[test]
fn the_arm_in_front_is_drawn_last_and_the_legs_keep_their_order() {
    let mut creature = standing();
    // Each limb's four parts, after the torso and the head.
    let joined_at = |creature: &Creature| -> Vec<f32> {
        let parts = boxes(creature);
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
    settle(&mut creature);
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
            weight: 1.0,
            sprite: String::new(),
        };
        assert_eq!(torso_centre(&torso, vec2(2.0, 3.0)), vec2(1.0, y));
    }
}
