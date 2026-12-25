use std::f32::consts::FRAC_PI_2;

use data::params::Params;

use super::*;
use crate::kinematics::{LegSet, Limb};
use crate::player::Player;

/// Places everything.
fn whole() -> Pose {
    Pose::of(&PoseRegistryData {
        hips: 0.2,
        lean: 0.4,
        front_hand: Some((0.5, 0.25)),
        back_hand: Some((-0.25, -0.5)),
        weapon: Some(-2.5),
        front_foot: Some((0.25, 0.0)),
        back_foot: Some((-0.25, 0.125)),
    })
}

#[test]
fn a_mix_is_part_of_the_way_from_one_pose_to_another() {
    let (from, to) = (Pose::NONE, whole());
    assert_eq!(from.mix(&to, 0.0), from);
    let half = from.mix(&to, 0.5);
    assert!((half.hips - 0.1).abs() < 1e-6 && (half.lean - 0.2).abs() < 1e-6);
    let end = |share, forward, up| End { share, forward, up };
    assert_eq!(half.hands.front, end(0.5, 0.25, 0.125));
    assert_eq!(half.hands.back, end(0.5, -0.125, -0.25));
    assert_eq!(half.feet.front, end(0.5, 0.125, 0.0));
    assert_eq!(half.feet.back, end(0.5, -0.125, 0.0625));
    assert!((half.weapon - (-2.5 - FRAC_PI_2) / 2.0).abs() < 1e-6);
    // A pose that isn't at the end of a blend mixes in the same way.
    let quarter = from.mix(&half, 0.5);
    assert_eq!(quarter.hands.front, end(0.25, 0.125, 0.0625));
}

/// Exactly, whatever `t` is: `between` rests on it.
#[test]
fn a_pose_mixed_with_itself_is_itself() {
    let pose = Pose::NONE.mix(&whole(), 0.3);
    for t in [0.0, 0.1, 0.7, 1.0] {
        assert_eq!(pose.mix(&pose, t), pose);
    }
}

#[test]
fn angles_go_the_short_way_round() {
    for (from, to, turn) in [
        (0.5, 1.0, 0.5),
        (1.0, 0.5, -0.5),
        (3.0, -3.0, TAU - 6.0),
        (-3.0, 3.0, 6.0 - TAU),
        // Half a circle is always clockwise.
        (0.0, PI, PI),
        (0.0, -PI, PI),
        // Written a whole turn apart.
        (0.25, 0.25 + 2.0 * TAU, 0.0),
    ] {
        let found = short_way(from, to);
        assert!((found - turn).abs() < 1e-5, "{from} to {to}: {found}");
    }
    let at = |lean, weapon| Pose {
        lean,
        weapon,
        ..Pose::NONE
    };
    let half = at(3.0, -3.0).mix(&at(-3.0, 3.0), 0.5);
    assert!((half.lean - PI).abs() < 1e-5, "{}", half.lean);
    assert!((half.weapon + PI).abs() < 1e-5, "{}", half.weapon);
}

fn duck() -> Pose {
    assets::init();
    Pose::of(assets::pose::get("soulrend:duck").unwrap())
}

#[test]
fn a_change_of_pose_takes_its_ticks_and_leaves_nothing_behind() {
    let duck = duck();
    let mut blend = PoseBlend::new();
    blend.aim(Some("soulrend:duck"), 4);
    assert_eq!(blend.now, Pose::NONE);
    for tick in 1..4 {
        blend.step();
        assert_eq!(blend.now, Pose::NONE.mix(&duck, tick as f32 / 4.0));
        // Asking again doesn't start it over.
        blend.aim(Some("soulrend:duck"), 4);
    }
    blend.step();
    let there = PoseBlend {
        to: Some("soulrend:duck".to_string()),
        now: duck,
        from: duck,
        tick: 0,
        ticks: 0,
    };
    assert_eq!(blend, there);
    blend.step();
    assert_eq!(blend, there);

    blend.aim(None, 2);
    blend.step();
    blend.step();
    assert_eq!(blend, PoseBlend::new());
}

#[test]
fn a_change_cut_short_goes_on_from_where_the_body_was() {
    let duck = duck();
    let mut blend = PoseBlend::new();
    blend.aim(Some("soulrend:duck"), 4);
    blend.step();
    blend.step();
    let halfway = blend.now;
    blend.aim(None, 4);
    assert_eq!(blend.now, halfway);
    blend.step();
    assert_eq!(blend.now, halfway.mix(&Pose::NONE, 0.25));
    assert!(blend.now.hips > 0.0 && blend.now.hips < duck.hips / 2.0);
}

/// `aim` leaves a change to the same pose as it is. A move's key pose has its own
/// ticks.
#[test]
fn a_start_towards_the_same_pose_takes_its_own_ticks() {
    let duck = duck();
    let mut blend = PoseBlend::new();
    blend.aim(Some("soulrend:duck"), 6);
    blend.step();
    blend.step();
    let underway = blend.clone();
    blend.aim(Some("soulrend:duck"), 3);
    assert_eq!(blend, underway);
    let from = blend.now;
    blend.start(Some("soulrend:duck"), 3);
    for t in [1.0 / 3.0, 2.0 / 3.0] {
        blend.step();
        assert_eq!(blend.now, from.mix(&duck, t));
    }
    blend.step();
    assert_eq!((blend.now, blend.ticks), (duck, 0));

    // From the pose to itself nothing moves.
    blend.start(Some("soulrend:duck"), 2);
    assert_eq!(blend.ticks, 2);
    for _ in 0..2 {
        blend.step();
        assert_eq!(blend.now, duck);
    }
    assert_eq!(blend.ticks, 0);
}

#[test]
fn a_change_of_no_ticks_is_done_at_once() {
    let duck = duck();
    let mut blend = PoseBlend::new();
    blend.aim(Some("soulrend:duck"), 0);
    assert_eq!((blend.now, blend.tick, blend.ticks), (duck, 0, 0));
}

#[test]
#[should_panic(expected = "Could not find pose blueprint 'soulrend:missing'")]
fn a_pose_that_isnt_registered_panics() {
    assets::init();
    PoseBlend::new().aim(Some("soulrend:missing"), 0);
}

/// The walk goes on under a blend, so a foot is between where the walk has it
/// now and where the pose does, in every tick.
#[test]
fn a_foot_half_way_to_its_place_is_half_way_from_its_walk() {
    assets::init();
    let mut walking = Player::new(&Params::for_tests())
        .creature
        .kinematics
        .leg_set;
    let feet = |leg_set: &LegSet| -> Vec<Vec2> { leg_set.legs.iter().map(Limb::end).collect() };
    let placed = Pose {
        hips: 0.0,
        ..whole()
    };
    let half = Pose::NONE.mix(&placed, 0.5);
    let mut last = Vec2::ZERO;
    for _ in 0..30 {
        let (mut at_the_place, mut between) = (walking.clone(), walking.clone());
        for (legs, pose) in [
            (&mut walking, Pose::NONE),
            (&mut at_the_place, placed),
            (&mut between, half),
        ] {
            legs.update(3.0, 2.0, Facing::Right, &pose, 1.0 / 60.0);
        }
        let (a, b) = (feet(&walking), feet(&at_the_place));
        for (i, foot) in feet(&between).into_iter().enumerate() {
            let expected = a[i].midpoint(b[i]);
            assert!(foot.abs_diff_eq(expected, 1e-4), "{foot}, not {expected}");
        }
        assert!(a[0] != last, "it walks");
        last = a[0];
        // The right leg is the front one. Both rest 0.675 below their hips.
        assert!(b[1].abs_diff_eq(vec2(0.25, 0.675), 1e-4), "{}", b[1]);
        assert!(b[0].abs_diff_eq(vec2(-0.25, 0.55), 1e-4), "{}", b[0]);
    }
}
