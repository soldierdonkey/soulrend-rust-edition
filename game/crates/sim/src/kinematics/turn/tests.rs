use data::assets;
use data::items::{HeldWeapon, ItemType};
use data::moves::MoveKind;
use data::params::Params;
use glam::{Vec2, vec2};

use super::*;
use crate::combat::Schedule;
use crate::creature::Creature;
use crate::fall::Fallen;
use crate::helper::direction::Direction;
use crate::kinematics::{BodyPart, Drawn};
use crate::player::Actions;
use crate::scene::SceneMap;
use crate::test_scenes;

const DT: f32 = 1.0 / 60.0;
const BOTH: [Facing; 2] = [Facing::Left, Facing::Right];

/// `turn`'s sides after each tick up to and with the one that ends it.
fn run(turn: &mut Turn, facing: Facing, ticks: u32) -> Vec<Sides> {
    let mut sides = Vec::new();
    loop {
        turn.step(facing, ticks);
        sides.push(turn.sides);
        assert!(sides.len() < 100, "it never ends");
        if turn.tick == 0 {
            return sides;
        }
    }
}

fn list(sides: Sides) -> [f32; 4] {
    [sides.head, sides.torso, sides.arms, sides.weapon]
}

#[test]
fn the_parts_turn_in_order_and_all_end_in_time() {
    for facing in BOTH {
        let mut turn = Turn::new(facing.other());
        let sides = run(&mut turn, facing, 8);
        assert_eq!(turn, Turn::new(facing));
        assert_eq!(sides.len(), 8);
        for (tick, sides) in (1_u8..).zip(sides) {
            for (place, side) in (0_u8..).zip(list(sides)) {
                let turned = f32::from(tick.saturating_sub(place)) * 0.4;
                let expected = facing.sign() * (turned - 1.0).min(1.0);
                assert!((side - expected).abs() < 1e-5, "{tick} {place}: {side}");
            }
        }
    }
}

#[test]
fn a_turn_takes_as_long_as_it_is_told() {
    for ticks in [0, 1, 2, 3, 7, 30] {
        let mut turn = Turn::new(Facing::Right);
        let sides = run(&mut turn, Facing::Left, ticks);
        assert_eq!(sides.len(), ticks.max(1) as usize);
    }
}

#[test]
fn a_turn_back_starts_from_where_the_body_is() {
    let mut turn = Turn::new(Facing::Right);
    (0..4).for_each(|_| turn.step(Facing::Left, 8));
    let before = turn.sides;
    assert!(before.head < 0.0 && before.weapon > 0.0, "{before:?}");
    let back = run(&mut turn, Facing::Right, 8);
    // The head goes first again, and the others wait where they are.
    assert!((back[0].head - before.head - 0.4).abs() < 1e-5);
    assert_eq!(list(back[0])[1..], list(before)[1..]);
    assert_eq!(turn, Turn::new(Facing::Right));
}

#[test]
fn a_weapon_goes_round_by_the_way_it_points() {
    for (angle, middle) in [(-2.35, -1.0), (-3.9, -1.0), (-0.4, 1.0), (0.3, 1.0)] {
        assert_eq!(turned(angle, 1.0), angle);
        assert_eq!(turned(angle, -1.0), -angle);
        let (sin, cos) = turned(angle, 0.0).sin_cos();
        assert!(sin.abs() < 1e-5 && (cos - middle).abs() < 1e-5, "{angle}");
    }
}

/// On the ground of an empty scene, with this in its hand, facing right.
fn standing_with(weapon: Option<&str>) -> (Creature, SceneMap) {
    assets::init();
    let map = test_scenes::get("flat").unwrap().map();
    let mut creature = Creature::new("a", vec2(20.0, 12.0), &Params::for_tests());
    creature.hold(weapon.map(|key| HeldWeapon::OneHand(key.to_string())));
    creature.stand();
    tick(&mut creature, &map, &Actions::new());
    (creature, map)
}

fn tick(creature: &mut Creature, map: &SceneMap, actions: &Actions) {
    creature.actions = actions.clone();
    creature.update(map, DT, &Params::for_tests());
}

fn walk(direction: Direction) -> Actions {
    Actions {
        direction,
        ..Actions::new()
    }
}

/// The two ends of every part and of the weapon on the map. They are in the order they are
/// drawn in, so the front arm stays in its place in the list, whichever it is.
fn ends(creature: &Creature) -> Vec<[Vec2; 2]> {
    let corner = creature.movement.position;
    let ends = |drawn: Drawn| match drawn {
        Drawn::Part(part) => {
            // A joint's own angle is no place.
            let half = match part.which {
                BodyPart::Limb(..) => 0.0,
                BodyPart::Torso | BodyPart::Head => part.size.y / 2.0,
            };
            let way = Vec2::from_angle(part.angle).rotate(vec2(0.0, half));
            [part.centre - way, part.centre + way].map(|end| corner + end)
        }
        Drawn::Weapon(held) => {
            let way = Vec2::from_angle(held.angle).rotate(vec2(0.0, held.weapon.length));
            [held.grip, held.grip + way].map(|end| corner + end)
        }
    };
    creature.parts().into_iter().map(ends).collect()
}

/// The furthest that any part is in one from where it is in the other.
fn furthest(a: &Creature, b: &Creature) -> f32 {
    let (a, b) = (ends(a), ends(b));
    assert_eq!(a.len(), b.len());
    let ends = a.iter().flatten().zip(b.iter().flatten());
    ends.map(|(a, b)| a.distance(*b)).fold(0.0, f32::max)
}

/// Frames next to a tick show nearly what the tick does, on both sides of it.
fn assert_smooth_between(before: &Creature, after: &Creature, what: &str) {
    // As a body falls, its head no longer turns ahead of the torso, which moves it a little.
    let near = |tick: &Creature, t: f32| furthest(tick, &Creature::between(before, after, t));
    assert!(near(before, 0.0) < 3e-2, "{what}: {}", near(before, 0.0));
    assert!(near(after, 1.0) < 1e-2, "{what}: {}", near(after, 1.0));
    for i in 0..20_u8 {
        let [a, b] = [i, i + 1].map(|i| Creature::between(before, after, f32::from(i) / 20.0));
        let moved = furthest(&a, &b);
        assert!(moved < 0.35, "{what} at {i}: {moved}");
    }
}

/// Back and forth at a walk, turned back halfway, and in the air. The tip of the sword
/// goes furthest: it points further forward than the axe.
#[test]
fn nothing_jumps_in_a_turn() {
    for weapon in [None, Some("test:iron_axe"), Some("test:iron_sword")] {
        let (mut creature, map) = standing_with(weapon);
        let mut most = 0.0_f32;
        for (direction, jump, ticks) in [
            (Direction::Right, false, 30),
            (Direction::Left, false, 30),
            (Direction::Right, false, 4),
            (Direction::Left, false, 3),
            (Direction::Right, false, 20),
            (Direction::Left, true, 12),
            (Direction::Right, false, 5),
            (Direction::Left, false, 40),
        ] {
            for i in 0..ticks {
                let before = creature.clone();
                let mut actions = walk(direction.clone());
                actions.jump = jump && i == 0;
                tick(&mut creature, &map, &actions);
                assert_eq!(creature.facing.sign() > 0.0, direction == Direction::Right);
                most = most.max(furthest(&before, &creature));
                assert_smooth_between(&before, &creature, &format!("{weapon:?} {direction:?} {i}"));
            }
        }
        assert!(most < 1.9, "{weapon:?}: {most}");
    }
}

/// `x` and the angles swap sides, and so do the two arms and the two legs.
#[test]
fn a_turn_to_the_left_is_the_mirror_of_one_to_the_right() {
    let turns = BOTH.map(|facing| {
        let (mut creature, map) = standing_with(Some("test:iron_axe"));
        creature.face(facing.other());
        tick(&mut creature, &map, &Actions::new());
        creature.facing = facing;
        let ticks = (0..9).map(|_| {
            tick(&mut creature, &map, &Actions::new());
            creature.clone()
        });
        ticks.collect::<Vec<_>>()
    });
    let middle = turns[0][0].movement.position.x + 1.0;
    for (i, (left, right)) in turns[0].iter().zip(&turns[1]).enumerate() {
        let (mut left, right) = (ends(left), ends(right));
        // The legs, of four parts each, come after the torso and the head.
        let legs: Vec<_> = left.drain(2..10).collect();
        left.splice(2..2, legs[4..].iter().chain(&legs[..4]).copied());
        for (a, b) in left.iter().flatten().zip(right.iter().flatten()) {
            let mirrored = vec2(2.0 * middle - a.x, a.y);
            assert!(mirrored.abs_diff_eq(*b, 1e-4), "{i}: {mirrored}, not {b}");
        }
    }
}

/// A standing leg would push its foot into the ground if it straightened. It shows less
/// of its thigh and shin instead.
#[test]
fn feet_stay_down_and_legs_look_shorter_halfway() {
    let (mut creature, map) = standing_with(None);
    let feet = |creature: &Creature| {
        let legs = creature.kinematics.leg_set.legs.iter();
        legs.map(|leg| leg.end()).collect::<Vec<_>>()
    };
    let before = feet(&creature);
    creature.facing = Facing::Left;
    let mut least = 1.0_f32;
    for _ in 0..8 {
        tick(&mut creature, &map, &Actions::new());
        for (foot, before) in feet(&creature).iter().zip(&before) {
            assert!(foot.abs_diff_eq(*before, 1e-4), "{foot}, not {before}");
        }
        least = least.min(creature.kinematics.leg_set.legs[0].upper.shows);
    }
    assert!((0.7..0.75).contains(&least), "{least}");
    assert_eq!(creature.kinematics.leg_set.legs[0].upper.shows, 1.0);
}

/// Each part is mirrored in the tick in which it passes the middle, the head first.
#[test]
fn each_sprite_is_mirrored_as_its_part_passes_the_middle() {
    let (mut creature, map) = standing_with(Some("test:iron_axe"));
    creature.facing = Facing::Left;
    let mut mirrored = [None; 4];
    for i in 1..=8 {
        tick(&mut creature, &map, &Actions::new());
        for drawn in creature.parts() {
            let (group, looks) = match drawn {
                Drawn::Weapon(held) => (3, held.facing),
                Drawn::Part(part) => match part.which {
                    BodyPart::Head => (0, part.facing),
                    BodyPart::Limb(limb, _) if limb >= 2 => (2, part.facing),
                    BodyPart::Torso | BodyPart::Limb(..) => (1, part.facing),
                },
            };
            if looks == Facing::Left {
                mirrored[group].get_or_insert(i);
            }
        }
    }
    assert_eq!(mirrored, [3, 4, 5, 6].map(Some));
}

/// In each tick of a turn: the body goes on from where it is seen, and finishes the turn.
#[test]
fn a_turn_goes_on_through_a_fall() {
    let params = Params::for_tests();
    for start in 1..8 {
        let (mut creature, map) = standing_with(Some("test:iron_axe"));
        for _ in 0..start {
            tick(&mut creature, &map, &walk(Direction::Left));
        }
        let turned = creature.kinematics.turn.sides;
        for i in 0..70 {
            let before = creature.clone();
            if i > 0 {
                tick(&mut creature, &map, &Actions::new());
            }
            let hits = [(BodyPart::Torso, 2000.0)];
            let hits = if i == 0 { &hits[..] } else { &[] };
            creature.settle(hits, &[], 0, false, &map, &params);
            if i == 0 {
                assert!(matches!(creature.fallen, Some(Fallen::Limp(_))));
                assert_eq!(creature.kinematics.turn.sides, turned);
            }
            let moved = furthest(&before, &creature);
            assert!(moved < 1.6, "{start} {i}: {moved}");
            assert_smooth_between(&before, &creature, &format!("{start} {i}"));
        }
        assert_eq!(creature.kinematics.turn, Turn::new(Facing::Left));
        assert!(!creature.kinematics.is_down && creature.can_act());
    }
}

/// So the params and the files leave the whole turn before the blow. Embedded params: this
/// is about the game's own values.
#[test]
fn every_strike_starts_later_than_a_turn_ends() {
    assets::init();
    let turn = Params::embedded().unwrap().poses.turn;
    let mut strikes = 0;
    for (key, item) in assets::items::iter() {
        let ItemType::Weapon(weapon) = &item.item_type else {
            continue;
        };
        let Some(moveset) = &weapon.moveset else {
            continue;
        };
        for strike in &assets::movesets::get(moveset).unwrap().strikes {
            let data = assets::moves::get(strike).unwrap();
            assert!(matches!(data.kind, MoveKind::Strike { .. }));
            let schedule = Schedule::new(data, weapon.weight_index);
            // It turns in its first tick, and its first sweep starts where this one ends.
            let first = (1..).find(|tick| schedule.sweeps(*tick)).unwrap();
            assert!(turn <= first, "{key}, {strike}: {turn} and {first}");
            strikes += 1;
        }
    }
    assert!(strikes >= 2);
}
