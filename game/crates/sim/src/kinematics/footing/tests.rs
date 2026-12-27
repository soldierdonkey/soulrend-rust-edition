use data::assets;
use data::params::Params;

use super::*;
use crate::kinematics::{LegSet, Pose};
use crate::player::Player;

const TICKS: u32 = 6;

fn leg_set() -> LegSetRegistryData {
    LegSetRegistryData {
        legs: Vec::new(),
        walk_speed: 0.4,
        friction: Vec::new(),
        stride: 1.2,
        step_height: 0.2,
        pace_change: 70.0,
    }
}

/// How far a push that carries a body `distance` in all still carries it after some
/// ticks, for a body whose pushes halve in about 8.
fn left_after(distance: f32, ticks: u32) -> f32 {
    let left = distance * 0.916_f32.powi(ticks as i32);
    if left.abs() < 0.002 { 0.0 } else { left }
}

/// The feet on the map, whose x starts where the body stood: the first and the others,
/// each tick until the steps are over.
fn steps(distance: f32) -> Vec<[Vec2; 2]> {
    let towards = if distance > 0.0 {
        Facing::Right
    } else {
        Facing::Left
    };
    let mut footing = Footing::new(distance, towards, TICKS);
    let mut ticks = 0;
    let mut places = Vec::new();
    while !footing.is_over() {
        ticks += 1;
        assert!(ticks < 200, "they never end");
        let left = left_after(distance, ticks);
        footing.follow(left);
        let body = vec2(distance - left, 0.0);
        places.push([true, false].map(|first| body + footing.place(first, &leg_set())));
    }
    places
}

#[test]
fn each_foot_steps_once_and_stays_where_it_lands() {
    for distance in [0.75, -0.75, 0.4, 1.0] {
        let places = steps(distance);
        for (i, [first, others]) in places.iter().enumerate() {
            let tick = i as u32 + 1;
            // Where it stood, and where the body comes to rest.
            let (start, end) = (Vec2::ZERO, vec2(distance, 0.0));
            if tick >= TICKS {
                assert!(first.abs_diff_eq(end, 1e-3), "{tick}: {first}");
            } else {
                assert!(first.y < 0.0, "it is in the air");
            }
            let expected = match tick {
                tick if tick <= TICKS => Some(start),
                tick if tick >= 2 * TICKS => Some(end),
                _ => None,
            };
            if let Some(expected) = expected {
                assert!(others.abs_diff_eq(expected, 1e-3), "{tick}: {others}");
            } else {
                assert!(others.y < 0.0, "it is in the air");
            }
        }
        assert!(places.len() as u32 > 2 * TICKS);
    }
}

/// A step over a whole `stride` is as high as the walk's, and a shorter one lower.
#[test]
fn a_step_is_as_high_as_it_is_long() {
    for (distance, height) in [(1.2, 0.2), (0.6, 0.1), (-0.6, 0.1)] {
        let highest = |foot: usize| {
            let places = steps(distance);
            places.iter().map(|feet| -feet[foot].y).fold(0.0, f32::max)
        };
        for foot in [0, 1] {
            let highest = highest(foot);
            assert!((highest - height).abs() < 1e-3, "{distance}: {highest}");
        }
    }
}

/// As the walk's: after a third of the time it is 7/27 of the way.
#[test]
fn a_step_starts_and_lands_gently() {
    let mut footing = Footing::new(0.54, Facing::Right, TICKS);
    for (ticks, along) in [(2, 0.14), (1, 0.27), (1, 0.40)] {
        for _ in 0..ticks {
            footing.follow(0.54);
        }
        let foot = footing.place(true, &leg_set());
        assert!((foot.x - along).abs() < 1e-4, "{foot}");
    }
}

#[test]
fn no_foot_jumps_or_goes_below_the_ground() {
    for distance in [0.97, -0.97] {
        let mut before = [Vec2::ZERO; 2];
        for feet in steps(distance) {
            for (foot, before) in feet.iter().zip(&mut before) {
                assert!(foot.y <= 0.0);
                assert!(foot.distance(*before) < 0.35, "{before} to {foot}");
                *before = *foot;
            }
        }
    }
}

/// At every tick of the steps, the same way and back.
#[test]
fn a_new_push_goes_on_from_where_the_feet_are() {
    for tick in 0..=2 * TICKS + 1 {
        let mut footing = Footing::new(0.6, Facing::Right, TICKS);
        for tick in 1..=tick {
            footing.follow(left_after(0.6, tick));
        }
        let feet = |footing: &Footing| {
            let place = |first| footing.place(first, &leg_set()).x;
            let (first, others) = (place(true), place(false));
            // The right one first, whose turn it is to the right.
            match footing.towards {
                Facing::Right => [first, others],
                Facing::Left => [others, first],
            }
        };
        let before = feet(&footing);
        for (to, towards) in [(0.9, Facing::Right), (-0.9, Facing::Left)] {
            let mut again = footing;
            again.go(to, towards, TICKS);
            assert_eq!(feet(&again), before, "{tick} {towards:?}");
            assert_eq!((again.tick, again.to), (0, to));
        }
    }
}

#[test]
fn steps_of_no_ticks_are_done_at_once() {
    let mut footing = Footing::new(0.5, Facing::Right, 0);
    footing.follow(0.5);
    for first in [true, false] {
        assert_eq!(footing.place(first, &leg_set()), vec2(0.5, 0.0));
    }
    footing.follow(0.0);
    assert!(footing.is_over());
}

/// The player's legs, standing.
fn legs() -> LegSet {
    assets::init();
    Player::new(&Params::for_tests())
        .creature
        .kinematics
        .leg_set
}

/// How far along each foot is from where it rests.
fn along(legs: &mut LegSet, facing: Facing) -> Vec<f32> {
    let side = facing.sign();
    legs.update(0.0, 2.0, (side, side), &Pose::NONE, 1.0 / 60.0);
    let ends = legs.legs.iter().map(|leg| leg.end().x);
    ends.collect()
}

/// Whichever way the creature faces. The player's first leg is its left one.
#[test]
fn the_foot_on_the_side_of_the_push_goes_first() {
    for facing in [Facing::Left, Facing::Right] {
        for (distance, first, other) in [(0.5, 1, 0), (-0.5, 0, 1)] {
            let mut legs = legs();
            legs.catch(distance, TICKS);
            assert!(along(&mut legs, facing).iter().all(|x| x.abs() < 1e-4));
            // The body itself stays put here.
            for _ in 0..TICKS {
                legs.follow_push(distance);
            }
            let feet = along(&mut legs, facing);
            assert!((feet[first] - distance).abs() < 1e-3, "{feet:?}");
            assert!(feet[other].abs() < 1e-3, "{feet:?}");
            for _ in 0..TICKS {
                legs.follow_push(distance);
            }
            let feet = along(&mut legs, facing);
            assert!((feet[other] - distance).abs() < 1e-3, "{feet:?}");
        }
    }
}

#[test]
fn all_other_legs_follow_the_first_together() {
    let mut legs = legs();
    legs.legs.insert(0, legs.legs[0].clone());
    legs.catch(0.5, TICKS);
    for _ in 0..TICKS + TICKS / 2 {
        legs.follow_push(0.5);
    }
    let feet = along(&mut legs, Facing::Right);
    assert!((feet[2] - 0.5).abs() < 1e-3, "{feet:?}");
    assert!((feet[0] - 0.25).abs() < 1e-3 && feet[0] == feet[1]);
}

/// Once, however often it is asked for, and then nothing is left over.
#[test]
fn a_step_that_is_called_off_goes_home() {
    let mut called_off = legs();
    called_off.stop_catching(TICKS);
    assert_eq!(called_off, legs());
    called_off.catch(0.5, TICKS);
    for _ in 0..TICKS {
        called_off.follow_push(0.5);
    }
    let mut ticks = 0;
    while called_off.footing.is_some() {
        called_off.stop_catching(TICKS);
        // What is left of the push doesn't matter to it.
        called_off.follow_push(0.3);
        ticks += 1;
        assert!(ticks <= 2 * TICKS);
    }
    assert_eq!(ticks, 2 * TICKS);
    assert_eq!(called_off, legs());
}
