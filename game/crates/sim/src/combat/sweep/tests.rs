use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use data::assets;
use data::items::HeldWeapon;
use data::params::Params;
use data::poses::PoseRegistryData;
use glam::vec2;

use super::*;
use crate::kinematics::{Facing, LimbPart, Pose};
use crate::player::Player;

/// Hanging down from the grip to a block below it.
fn upright(x: f32, y: f32) -> EdgePlace {
    EdgePlace {
        grip: vec2(x, y),
        angle: 0.0,
        stretch: (0.0, 1.0),
    }
}

/// Straight ahead, to the right.
fn level(x: f32, y: f32, length: f32) -> EdgePlace {
    EdgePlace {
        grip: vec2(x, y),
        angle: -FRAC_PI_2,
        stretch: (0.0, length),
    }
}

fn part(centre: Vec2, size: Vec2, angle: f32) -> Part<'static> {
    Part {
        which: BodyPart::Torso,
        sprite: "",
        centre,
        size,
        angle,
        facing: Facing::Right,
    }
}

fn touch_of(from: &EdgePlace, to: &EdgePlace, part: &Part) -> Option<f32> {
    let way: Vec<[Vec2; 2]> = from.way(to).map(|place| place.ends()).collect();
    first_touch(&way, part)
}

fn assert_touch(found: Option<f32>, expected: f32) {
    let near = found.is_some_and(|at| (at - expected).abs() < 1e-3);
    assert!(near, "{found:?}, not {expected}");
}

#[test]
fn an_edge_touches_a_box_when_it_gets_there() {
    let (from, to) = (upright(0.0, 0.0), upright(1.0, 0.0));
    let thin = part(vec2(0.5, 0.5), Vec2::splat(0.01), 0.0);
    assert_touch(touch_of(&from, &to, &thin), 0.495);
    assert_touch(touch_of(&to, &from, &thin), 0.495);
    // With its corner first.
    let turned = part(vec2(0.5, 0.5), Vec2::splat(0.2), FRAC_PI_4);
    assert_touch(touch_of(&from, &to, &turned), 0.5 - 0.02_f32.sqrt());
    // Past its lower end, over it, and beside the way.
    for centre in [vec2(0.5, 1.2), vec2(0.5, -0.2), vec2(1.2, 0.5)] {
        let beside = part(centre, Vec2::splat(0.2), 0.0);
        assert_eq!(touch_of(&from, &to, &beside), None, "{centre}");
    }
}

/// From straight down to straight ahead, past a box half way round.
#[test]
fn a_turning_edge_touches_a_box_on_its_arc() {
    let down = upright(0.0, 0.0);
    let ahead = level(0.0, 0.0, 1.0);
    let tiny = part(Vec2::splat(0.5_f32.sqrt() * 0.9), Vec2::splat(0.001), 0.0);
    assert_touch(touch_of(&down, &ahead, &tiny), 0.5);
    assert_touch(touch_of(&ahead, &down, &tiny), 0.5);
}

/// The area it sweeps is only a line, and its end is what touches.
#[test]
fn a_thrust_touches_what_its_end_reaches() {
    let (from, to) = (level(0.0, 0.0, 0.5), level(1.0, 0.0, 0.5));
    let target = part(vec2(1.0, 0.0), Vec2::splat(0.2), 0.0);
    assert_touch(touch_of(&from, &to, &target), 0.4);
    let above = part(vec2(1.0, -0.2), Vec2::splat(0.2), 0.0);
    assert_eq!(touch_of(&from, &to, &above), None);
}

#[test]
fn an_edge_that_is_still_touches_only_what_it_is_in() {
    let still = upright(0.5, 0.0);
    // The box is smaller than the edge, so no end is in it.
    let inside = part(vec2(0.5, 0.5), Vec2::splat(0.2), 0.3);
    assert_eq!(touch_of(&still, &still, &inside), Some(0.0));
    let outside = part(vec2(0.8, 0.5), Vec2::splat(0.2), 0.3);
    assert_eq!(touch_of(&still, &still, &outside), None);
}

/// In numbers that are exact.
#[test]
fn an_edge_that_only_touches_counts() {
    let quarter = part(vec2(0.5, 0.5), Vec2::splat(0.25), 0.0);
    let (away, beside) = (upright(0.0, 0.0), upright(0.375, 0.0));
    assert_eq!(touch_of(&away, &beside, &quarter), Some(1.0));
    assert_eq!(touch_of(&beside, &away, &quarter), Some(0.0));
    // Along its upper side, and with only the end on a corner.
    let along = [-1.0, 1.0].map(|x| level(x, 0.375, 0.5));
    assert!(touch_of(&along[0], &along[1], &quarter).is_some());
    let corner = upright(0.375, -0.625);
    assert_eq!(touch_of(&corner, &corner, &quarter), Some(0.0));
}

#[test]
fn the_way_goes_straight_and_turns_the_short_way_round() {
    let place = |x, angle| EdgePlace {
        grip: vec2(x, 2.0 * x),
        angle,
        stretch: (0.2, 0.7),
    };
    // Over straight up: 0.4 on, and not back by nearly a whole turn.
    let (from, to) = (place(1.0, PI - 0.2), place(2.0, 0.2 - PI));
    let way: Vec<EdgePlace> = from.way(&to).collect();
    assert_eq!((way[0], way[way.len() - 1]), (from, to));
    for (i, place) in way[..way.len() - 1].iter().enumerate() {
        let t = i as f32 / (way.len() - 1) as f32;
        assert!((place.angle - (from.angle + 0.4 * t)).abs() < 1e-5);
        assert!(place.grip.abs_diff_eq(vec2(1.0 + t, 2.0 + 2.0 * t), 1e-5));
        assert_eq!(place.stretch, (0.2, 0.7));
    }
    let count = |turn: f32| place(1.0, 0.0).way(&place(1.0, turn)).count() - 1;
    assert_eq!([0.0, 0.09, 0.11, 0.99, PI].map(count), [1, 1, 2, 10, 32]);
}

/// Numbers from 0 to 1, the same in every run (xorshift).
struct Random(u32);

impl Random {
    fn between(&mut self, from: f32, to: f32) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        from + (to - from) * (self.0 as f32 / u32::MAX as f32)
    }

    /// Turning up to 3 radians and going up to half a block each way in one tick.
    fn sweep(&mut self) -> (EdgePlace, EdgePlace) {
        let from = EdgePlace {
            grip: vec2(self.between(-1.0, 1.0), self.between(-1.0, 1.0)),
            angle: self.between(-4.0, 4.0),
            stretch: (self.between(0.0, 0.4), self.between(0.5, 1.0)),
        };
        let to = EdgePlace {
            grip: from.grip + vec2(self.between(-0.5, 0.5), self.between(-0.5, 0.5)),
            angle: from.angle + self.between(-3.0, 3.0),
            ..from
        };
        (from, to)
    }
}

/// Where the edge is at `t`, without going by the pieces of `way`.
fn place_at(from: &EdgePlace, to: &EdgePlace, t: f32) -> EdgePlace {
    EdgePlace {
        grip: from.grip + (to.grip - from.grip) * t,
        angle: from.angle + (to.angle - from.angle) * t,
        ..*from
    }
}

#[test]
fn a_fast_swing_cant_skip_a_thin_part() {
    let mut random = Random(6);
    for i in 0..10_000 {
        let (from, to) = random.sweep();
        let t = random.between(0.0, 1.0);
        let [near, far] = place_at(&from, &to, t).ends();
        let centre = near.lerp(far, random.between(0.02, 0.98));
        let thin = part(centre, Vec2::splat(0.001), random.between(-3.0, 3.0));
        let found = touch_of(&from, &to, &thin);
        let in_time = found.is_some_and(|at| at <= t + 0.02);
        assert!(in_time, "{i}: {found:?} for {t}, {from:?} to {to:?}");
    }
}

/// Else what the edge touches at the end of a tick would count only if it is still
/// there in the next. The box's corner is on the edge, or within a rounding of it.
#[test]
fn a_touch_at_the_very_end_is_never_lost() {
    let mut random = Random(9);
    let mut touched = 0;
    for i in 0..10_000 {
        let (from, to) = random.sweep();
        let [near, far] = to.ends();
        let (angle, half) = (random.between(-3.0, 3.0), random.between(0.01, 0.3));
        let corner = Vec2::from_angle(angle).rotate(Vec2::splat(half));
        let centre = near.lerp(far, random.between(0.0, 1.0)) - corner;
        let target = part(centre, Vec2::splat(2.0 * half), angle);
        if touch_of(&to, &to, &target).is_some() {
            touched += 1;
            let found = touch_of(&from, &to, &target);
            assert!(found.is_some(), "{i}: {from:?} to {to:?}, {target:?}");
        }
    }
    assert!(touched > 5000, "{touched}");
}

/// The end only slides past the corner, and the edge behind it goes into the box. So
/// neither the end nor the corner is clearly on the other.
#[test]
fn a_corner_that_the_end_slides_over_is_touched_in_time() {
    let mut random = Random(10);
    for i in 0..10_000 {
        let t = random.between(0.2, 0.8);
        let angle = random.between(-3.0, 3.0);
        let turned = |x, y| Vec2::from_angle(angle).rotate(vec2(x, y));
        // Upright, the box is to the right of the corner and below it. The edge goes
        // up to the right, and moves down and a little to the left.
        let corner = vec2(random.between(-1.0, 1.0), random.between(-1.0, 1.0));
        let line = turned(0.5, -0.5);
        let way = turned(-0.2, 1.0);
        let start = corner - way * t;
        let from = [start, start + line];
        let to = from.map(|end| end + way);
        let target = part(corner + turned(0.2, 0.2), Vec2::splat(0.4), angle);
        let found = first_touch(&[from, to], &target);
        let in_time = found.is_some_and(|at| (at - t).abs() < 1e-3);
        assert!(in_time, "{i}: {found:?}, not {t}");
    }
}

/// Against points along the edge at many times, which could miss a thin box but not
/// find one that isn't there.
#[test]
fn an_edge_touches_a_box_neither_before_nor_after_it_does() {
    /// Whether a point of the edge is in the box, grown by `more` on each side.
    fn is_in(place: &EdgePlace, part: &Part, more: f32) -> bool {
        let [near, far] = place.ends();
        let half = part.size / 2.0 + more;
        (0..=60).any(|i| {
            let point = near.lerp(far, i as f32 / 60.0) - part.centre;
            let point = Vec2::from_angle(-part.angle).rotate(point).abs();
            point.x <= half.x && point.y <= half.y
        })
    }
    let mut random = Random(7);
    let mut touched = 0;
    for i in 0..2000 {
        let (from, to) = random.sweep();
        let centre = vec2(random.between(-1.0, 1.0), random.between(-1.0, 1.0));
        let size = vec2(random.between(0.05, 0.5), random.between(0.05, 0.5));
        let target = part(centre, size, random.between(-3.0, 3.0));
        let found = touch_of(&from, &to, &target);
        if let Some(at) = found {
            touched += 1;
            let there = place_at(&from, &to, at);
            assert!(is_in(&there, &target, 0.02), "{i}: not there at {at}");
        }
        let until = found.unwrap_or(1.0);
        for step in 0..40 {
            if until == 0.0 {
                break; // Nothing comes before it.
            }
            let before = place_at(&from, &to, until * step as f32 / 40.0);
            assert!(!is_in(&before, &target, -0.005), "{i}: before {found:?}");
        }
    }
    assert!((200..1800).contains(&touched), "{touched}");
}

/// The player's body in this pose, with its hitbox's corner at 0,0.
fn body(pose: &PoseRegistryData, facing: Facing) -> Creature {
    assets::init();
    let mut creature = Player::new(&Params::for_tests()).creature;
    creature.movement.position = Vec2::ZERO;
    creature.face(facing);
    creature.kinematics.pose.now = Pose::of(pose);
    let height = creature.movement.size.y;
    creature.kinematics.update(0.0, height, facing, 0.0);
    creature
}

fn standing(facing: Facing) -> Creature {
    body(&PoseRegistryData::default(), facing)
}

/// A place written for a body that faces right, for one that faces `facing`.
fn as_faced(place: EdgePlace, facing: Facing) -> EdgePlace {
    match facing {
        Facing::Right => place,
        Facing::Left => EdgePlace {
            grip: vec2(2.0 - place.grip.x, place.grip.y),
            angle: -place.angle,
            ..place
        },
    }
}

/// What a body that faces each way is hit on by the same sweep, mirrored.
fn hit_each_way(pose: &PoseRegistryData, from: EdgePlace, to: EdgePlace) -> [Option<BodyPart>; 2] {
    [Facing::Right, Facing::Left].map(|facing| {
        let [from, to] = [from, to].map(|place| as_faced(place, facing));
        first_part(&from, &to, &body(pose, facing))
    })
}

/// The front arm is limb 3 facing right, and limb 2 facing left.
#[test]
fn the_part_met_first_is_hit() {
    let upper = |limb| Some(BodyPart::Limb(limb, LimbPart::Upper));
    let head = Some(BodyPart::Head);
    let short = |x, y| EdgePlace {
        stretch: (0.0, 0.2),
        ..upright(x, y)
    };
    for (from, to, expected, what) in [
        (
            short(3.0, 1.5),
            short(-1.0, 1.5),
            [3, 2].map(upper),
            "in front",
        ),
        (
            short(-1.0, 1.5),
            short(3.0, 1.5),
            [2, 3].map(upper),
            "behind",
        ),
        (
            short(3.0, 0.4),
            short(-1.0, 0.4),
            [head; 2],
            "in front, high",
        ),
        (
            level(0.4, -1.0, 1.2),
            level(0.4, 3.0, 1.2),
            [head; 2],
            "above",
        ),
        (short(3.0, -0.6), short(-1.0, -0.6), [None; 2], "over it"),
    ] {
        let found = hit_each_way(&PoseRegistryData::default(), from, to);
        assert_eq!(found, expected, "{what}");
    }
}

/// The torso, both arms: the front one is drawn last. And only the torso.
#[test]
fn of_parts_met_at_once_the_one_drawn_last_is_hit() {
    let upper = |limb| Some(BodyPart::Limb(limb, LimbPart::Upper));
    let pose = PoseRegistryData::default();
    let across = level(0.0, 1.6, 2.0);
    let after = level(0.0, 1.8, 2.0);
    assert_eq!(hit_each_way(&pose, across, across), [3, 2].map(upper));
    assert_eq!(hit_each_way(&pose, across, after), [3, 2].map(upper));
    let middle = level(0.8, 1.6, 0.4);
    let torso = Some(BodyPart::Torso);
    assert_eq!(hit_each_way(&pose, middle, across), [torso; 2]);

    // The upper arm and the elbow, whose fronts are one line. The edge leans, so its
    // upper end is at the arm before the rest is at the elbow: by a half of a
    // thousandth of the way, and by two.
    let elbow = |limb| Some(BodyPart::Limb(limb, LimbPart::Bend));
    let leaning = |angle, x| EdgePlace {
        grip: vec2(x, 1.6),
        angle,
        stretch: (0.0, 0.5),
    };
    for (angle, expected) in [(-0.01, [3, 2].map(elbow)), (-0.04, [3, 2].map(upper))] {
        let [from, to] = [3.0, -1.0].map(|x| leaning(angle, x));
        assert_eq!(hit_each_way(&pose, from, to), expected, "{angle}");
    }
}

/// Before and after, the edge is clear of the body: up beside it, and down.
#[test]
fn half_a_turn_in_one_tick_doesnt_skip_an_arm() {
    for (facing, front_arm) in [(Facing::Right, 3), (Facing::Left, 2)] {
        let place = |angle: f32| {
            let place = EdgePlace {
                grip: vec2(2.6, 1.8),
                angle: angle.to_radians(),
                stretch: (0.2, 0.9),
            };
            as_faced(place, facing)
        };
        let (up, down) = (place(175.0), place(5.0));
        let target = standing(facing);
        assert_eq!(first_part(&up, &up, &target), None);
        assert_eq!(first_part(&down, &down, &target), None);
        for (from, to) in [(up, down), (down, up)] {
            let hit = first_part(&from, &to, &target);
            let arm = matches!(hit, Some(BodyPart::Limb(limb, _)) if limb == front_arm);
            assert!(arm, "{facing:?}: {hit:?}");
        }
    }
}

/// At the height of the middle of the standing head, right across the body.
#[test]
fn a_high_thrust_misses_a_duck() {
    let duck = PoseRegistryData {
        hips: 0.6,
        lean: 0.5,
        front_hand: Some((0.7, -0.8)),
        back_hand: Some((0.4, -1.2)),
        ..Default::default()
    };
    let parts = standing(Facing::Right);
    let head = parts.parts().into_iter().find_map(|drawn| match drawn {
        Drawn::Part(part) if part.which == BodyPart::Head => Some(part.centre.y),
        _ => None,
    });
    let y = head.unwrap();
    // From in front of it, and from behind.
    let ahead = (level(-3.0, y, 1.4), level(3.0, y, 1.4));
    let back = |place: EdgePlace| as_faced(place, Facing::Left);
    for (from, to) in [ahead, (back(ahead.0), back(ahead.1))] {
        let upright = hit_each_way(&PoseRegistryData::default(), from, to);
        assert_eq!(upright, [Some(BodyPart::Head); 2]);
        assert_eq!(hit_each_way(&duck, from, to), [None; 2]);
    }
}

/// It points straight ahead from a hand held out, clear of the body.
#[test]
fn the_weapon_of_the_one_that_is_hit_doesnt_count() {
    let held_out = PoseRegistryData {
        front_hand: Some((1.2, 0.4)),
        ..Default::default()
    };
    let mut target = body(&held_out, Facing::Right);
    target.hold(Some(HeldWeapon::OneHand("test:iron_axe".to_string())));
    let (grip, length) = target
        .parts()
        .into_iter()
        .find_map(|drawn| match drawn {
            Drawn::Weapon(held) => Some((held.grip, held.weapon.length)),
            Drawn::Part(_) => None,
        })
        .unwrap();
    let beside = |along: f32| upright(grip.x + along * length, grip.y - 1.0);
    assert_eq!(first_part(&beside(2.0), &beside(0.3), &target), None);
    let hand = Some(BodyPart::Limb(3, LimbPart::Connection));
    assert_eq!(first_part(&beside(2.0), &beside(0.0), &target), hand);
}

/// The parts are measured from the corner, so far out nothing changes.
#[test]
fn where_on_the_map_it_happens_doesnt_matter() {
    let mut random = Random(8);
    let mut target = standing(Facing::Right);
    let mut hits = 0;
    for _ in 0..300 {
        let (from, to) = random.sweep();
        let here = first_part(&from, &to, &target);
        let corner = vec2(95.25, 40.5);
        let [from, to] = [from, to].map(|place| EdgePlace {
            grip: place.grip + corner,
            ..place
        });
        target.movement.position = corner;
        let there = first_part(&from, &to, &target);
        target.movement.position = Vec2::ZERO;
        assert_eq!(here, there, "{from:?} to {to:?}");
        hits += usize::from(here.is_some());
    }
    assert!(hits > 50, "{hits}");
}
