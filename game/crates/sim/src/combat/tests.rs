use data::moves::Line;
use data::params::Params;
use glam::vec2;

use super::*;
use crate::kinematics::Facing;
use crate::player::Player;

/// A strike with these phases, and a key pose named after each of these ticks.
fn strike(phases: [u32; 3], ticks: &[u32]) -> MoveRegistryData {
    let [startup, active, recovery] = phases;
    let key_pose = |&tick: &u32| KeyPose {
        tick,
        pose: format!("a:{tick}"),
    };
    MoveRegistryData {
        kind: MoveKind::Strike {
            damage: 10.0,
            own_push: 80.0,
            line: Line::High,
        },
        startup,
        active,
        recovery,
        walk: (0.1, 0.2, 0.3),
        push: 40.0,
        reach: (0.7, 0.8, 0.9),
        poses: ticks.iter().map(key_pose).collect(),
    }
}

/// A parry in the ticks 3 and 4.
fn block() -> MoveKind {
    MoveKind::Parry {
        ticks: (3, 4),
        lines: vec![Line::High],
        stumble: 0,
    }
}

/// A half goes up: 11 and 17 times 1.5 are 16.5 and 25.5.
#[test]
fn a_weapons_weight_scales_each_phases_end_and_each_key_pose() {
    let written = [11, 17, 20, 22, 24, 31, 46];
    let data = strike([20, 4, 22], &written);
    for (weight_index, ends, poses) in [
        (0.5, [10, 12, 23], [6, 9, 10, 11, 12, 16, 23]),
        (1.0, [20, 24, 46], written),
        (1.5, [30, 36, 69], [17, 26, 30, 33, 36, 47, 69]),
        (2.0, [40, 48, 92], [22, 34, 40, 44, 48, 62, 92]),
    ] {
        let schedule = Schedule::new(&data, weight_index);
        assert_eq!(schedule.ends, ends, "{weight_index}");
        assert_eq!(schedule.end(), ends[2]);
        let scaled = written.map(|tick| schedule.scaled(tick));
        assert_eq!(scaled, poses, "{weight_index}");
    }
}

#[test]
fn a_phase_is_never_scaled_away_and_one_of_no_ticks_stays_so() {
    let ends = |phases, weight_index| Schedule::new(&strike(phases, &[]), weight_index).ends;
    assert_eq!(ends([1, 1, 1], 0.1), [1, 2, 3]);
    assert_eq!(ends([20, 1, 20], 0.1), [2, 3, 4]);
    assert_eq!(ends([0, 4, 0], 1.5), [0, 6, 6]);
    assert_eq!(ends([0, 1, 5], 0.1), [0, 1, 2]);
    // Weights and phases that the check refuses don't stop the game either.
    assert_eq!(ends([1, 1, 1], f32::NAN), [1, 2, 3]);
    assert_eq!(ends([1, 1, 1], -1.0), [1, 2, 3]);
    assert_eq!(ends([1, u32::MAX, 9], 2.0), [2, u32::MAX, u32::MAX]);
}

/// Tick 11 is the first of `active`, and 0.1 would round it into `startup`.
#[test]
fn a_key_pose_stays_in_its_phase() {
    let data = strike([10, 4, 6], &[]);
    let schedule = Schedule::new(&data, 0.1);
    assert_eq!(schedule.ends, [1, 2, 3]);
    for (written, scaled) in [(1, 1), (10, 1), (11, 2), (14, 2), (15, 3), (20, 3)] {
        assert_eq!(schedule.scaled(written), scaled, "{written}");
    }
    // One past the end, or a tick 0, is a fault in the file.
    assert_eq!(schedule.scaled(21), 3);
    let data = strike([0, 4, 0], &[]);
    assert_eq!(Schedule::new(&data, 1.0).scaled(0), 0);
}

#[test]
fn each_tick_is_in_the_phase_that_ends_at_it_or_later() {
    use Phase::{Active, Recovery, Startup};
    let data = strike([2, 3, 2], &[]);
    let schedule = Schedule::new(&data, 1.0);
    let expected = [
        (Startup, 0.1),
        (Startup, 0.1),
        (Active, 0.2),
        (Active, 0.2),
        (Active, 0.2),
        (Recovery, 0.3),
        (Recovery, 0.3),
        // After its end.
        (Recovery, 0.3),
    ];
    for (tick, (phase, walk)) in (1..).zip(expected) {
        assert_eq!(schedule.phase(tick), phase, "{tick}");
        assert_eq!(schedule.walk(tick), walk, "{tick}");
    }
    // With no `startup`, the first tick is active.
    let data = strike([0, 1, 1], &[]);
    let schedule = Schedule::new(&data, 1.0);
    assert_eq!([1, 2].map(|tick| schedule.phase(tick)), [Active, Recovery]);
}

/// The ticks that start towards a key pose, with the pose and how long it takes.
fn starts(data: &MoveRegistryData, weight_index: f32) -> Vec<(u32, String, u32)> {
    let schedule = Schedule::new(data, weight_index);
    (1..=schedule.end() + 2)
        .filter_map(|tick| {
            let (pose, ticks) = schedule.next_pose(tick)?;
            Some((tick, pose.to_string(), ticks))
        })
        .collect()
}

/// So the body is in it at the end of its tick.
#[test]
fn each_key_pose_is_started_in_the_tick_after_the_one_before_it() {
    let start = |tick, pose: &str, ticks| (tick, pose.to_string(), ticks);
    // The last one is held to the end.
    let data = strike([4, 2, 4], &[3, 6, 7]);
    assert_eq!(
        starts(&data, 1.0),
        [start(1, "a:3", 3), start(4, "a:6", 3), start(7, "a:7", 1)]
    );
    // 4.5, 9 and 10.5 are at 5, 9 and 11.
    assert_eq!(
        starts(&data, 1.5),
        [start(1, "a:3", 5), start(6, "a:6", 4), start(10, "a:7", 2)]
    );
    assert_eq!(starts(&strike([4, 2, 4], &[]), 1.0), []);
    assert_eq!(
        starts(&strike([1, 1, 1], &[1, 2]), 1.0),
        [start(1, "a:1", 1), start(2, "a:2", 1)]
    );
}

/// 1 and 2 are both scaled to tick 1.
#[test]
fn the_later_of_two_key_poses_on_one_tick_counts() {
    let data = strike([4, 2, 4], &[1, 2, 6]);
    let start = |tick, pose: &str, ticks| (tick, pose.to_string(), ticks);
    assert_eq!(starts(&data, 0.5), [start(1, "a:2", 1), start(2, "a:6", 2)]);
}

/// The axe has no parry to try this with in play.
#[test]
fn a_parry_goes_before_a_strike_and_one_that_isnt_there_doesnt() {
    let keys = |keys: &[&str]| keys.iter().map(|key| key.to_string()).collect();
    let moveset = |strikes: &[&str], parries: &[&str]| MovesetRegistryData {
        strikes: keys(strikes),
        parries: keys(parries),
        stance: None,
    };
    let whole = moveset(&["a:chop", "a:thrust"], &["a:block", "a:beat"]);
    let actions = |strike, parry| Actions {
        strike,
        parry,
        ..Actions::new()
    };
    for (strike, parry, expected) in [
        (false, false, None),
        (true, false, Some("a:chop")),
        (false, true, Some("a:block")),
        (true, true, Some("a:block")),
    ] {
        assert_eq!(asked_for(&whole, &actions(strike, parry)), expected);
    }
    let no_parry = moveset(&["a:chop"], &[]);
    assert_eq!(asked_for(&no_parry, &actions(true, true)), Some("a:chop"));
    assert_eq!(asked_for(&no_parry, &actions(false, true)), None);
    let no_strike = moveset(&[], &["a:block"]);
    assert_eq!(asked_for(&no_strike, &actions(true, false)), None);
}

#[test]
fn a_move_is_over_once_it_has_had_its_last_tick() {
    assets::init();
    let mut current = CurrentMove::new("soulrend:axe/overhead", 1.5);
    let end = current.schedule().end();
    assert_eq!((current.tick, current.is_over()), (1, false));
    assert_eq!(current.phase(), Phase::Startup);
    current.tick = end - 1;
    assert!(!current.is_over());
    current.tick = end;
    assert!(current.is_over());
    assert_eq!(current.phase(), Phase::Recovery);
}

#[test]
#[should_panic(expected = "Could not find moves blueprint 'a:missing'")]
fn a_move_that_isnt_registered_panics() {
    assets::init();
    CurrentMove::new("a:missing", 1.0).schedule();
}

#[test]
fn a_strike_sweeps_from_the_end_of_startup_to_the_end_of_active() {
    let sweeping = |data: &MoveRegistryData, weight_index| -> Vec<u32> {
        let schedule = Schedule::new(data, weight_index);
        (1..10).filter(|&tick| schedule.sweeps(tick)).collect()
    };
    let hitting = |data: &MoveRegistryData, weight_index| -> Vec<u32> {
        let schedule = Schedule::new(data, weight_index);
        (1..10)
            .filter(|&tick| schedule.damage(tick).is_some())
            .collect()
    };
    let chop = strike([2, 3, 2], &[]);
    assert_eq!(sweeping(&chop, 1.0), [2, 3, 4, 5]);
    assert_eq!(hitting(&chop, 1.0), [3, 4, 5]);
    // 3 and 7.5.
    assert_eq!(sweeping(&chop, 1.5), [3, 4, 5, 6, 7, 8]);
    // The check refuses one with no `startup`. It has no tick before the first.
    let sudden = strike([0, 2, 2], &[]);
    assert_eq!(sweeping(&sudden, 1.0), [1, 2]);
    let parry = MoveRegistryData {
        kind: block(),
        ..chop
    };
    assert_eq!(sweeping(&parry, 1.0), [0; 0]);
}

#[test]
fn a_heavier_weapon_does_more_damage_and_pushes_harder() {
    let chop = strike([2, 3, 2], &[]);
    for (weight_index, damage, push) in [(0.5, 5.0, 20.0), (1.0, 10.0, 40.0), (1.5, 15.0, 60.0)] {
        let schedule = Schedule::new(&chop, weight_index);
        let last = schedule.ends[1];
        assert_eq!(schedule.damage(last), Some(damage));
        assert_eq!(schedule.push(), push);
    }
}

/// The ticks that have one, with what it is.
#[test]
fn a_strike_has_its_own_push_in_its_last_active_tick_only() {
    let own = |data: &MoveRegistryData, weight_index| -> Vec<(u32, f32)> {
        let schedule = Schedule::new(data, weight_index);
        (0..12)
            .filter_map(|tick| Some((tick, schedule.own_push(tick)?)))
            .collect()
    };
    let chop = strike([2, 3, 2], &[]);
    // 2.5 and 7.5 go up.
    assert_eq!(own(&chop, 0.5), [(3, 40.0)]);
    assert_eq!(own(&chop, 1.0), [(5, 80.0)]);
    assert_eq!(own(&chop, 1.5), [(8, 120.0)]);
    assert_eq!(own(&strike([2, 1, 2], &[]), 1.0), [(3, 80.0)]);
    let parry = MoveRegistryData {
        kind: block(),
        ..chop
    };
    assert_eq!(own(&parry, 1.0), []);
}

#[test]
fn each_phase_has_its_own_walk_and_reach() {
    let chop = strike([2, 3, 2], &[]);
    let schedule = Schedule::new(&chop, 1.0);
    for (ticks, walk, reach) in [(1..=2, 0.1, 0.7), (3..=5, 0.2, 0.8), (6..=7, 0.3, 0.9)] {
        for tick in ticks {
            let found = (schedule.walk(tick), schedule.reach(tick));
            assert_eq!(found, (walk, reach), "{tick}");
        }
    }
}

/// By the phases, and the first and the last tick in which it works.
fn parry(phases: [u32; 3], ticks: (u32, u32)) -> MoveRegistryData {
    MoveRegistryData {
        kind: MoveKind::Parry {
            ticks,
            lines: vec![Line::High],
            stumble: 0,
        },
        ..strike(phases, &[])
    }
}

/// The first is the tick after the one before it is over, and the last is scaled as every
/// tick is. 4 times 1.5 and 2.5 are 6 and 10, and 7 times 2.2 is 15.4.
#[test]
fn a_parry_works_from_its_first_tick_to_its_last_at_any_weight() {
    for (phases, ticks, working) in [
        ([2, 6, 4], (3, 8), [(2, 4), (3, 8), (4, 12), (5, 18)]),
        ([2, 6, 4], (4, 4), [(2, 2), (4, 4), (6, 6), (8, 9)]),
        ([2, 6, 4], (5, 7), [(3, 4), (5, 7), (7, 11), (10, 15)]),
        // It works from the press on.
        ([0, 4, 2], (1, 4), [(1, 2), (1, 4), (1, 6), (1, 9)]),
        // However light, one tick is left of it.
        ([2, 6, 4], (8, 8), [(4, 4), (8, 8), (12, 12), (16, 18)]),
    ] {
        let data = parry(phases, ticks);
        for (weight_index, (first, last)) in [0.5, 1.0, 1.5, 2.2].into_iter().zip(working) {
            let schedule = Schedule::new(&data, weight_index);
            for tick in 0..=schedule.end() + 2 {
                let expected = (first..=last).contains(&tick);
                let found = schedule.works(tick);
                assert_eq!(found, expected, "{ticks:?} at {weight_index}: {tick}");
                assert!(!found || schedule.phase(tick) == Phase::Active);
            }
        }
    }
    let data = parry([20, 1, 20], (21, 21));
    let light = Schedule::new(&data, 0.1);
    let works: Vec<u32> = (0..9).filter(|&tick| light.works(tick)).collect();
    assert_eq!(works, [3]);
    let chop = strike([2, 6, 4], &[]);
    let chop = Schedule::new(&chop, 1.0);
    assert!(!(0..20).any(|tick| chop.works(tick)));
}

/// It is rounded by itself, and can be longer than the move. 15 times 0.5 and 1.5 are 7.5
/// and 22.5.
#[test]
fn a_weapons_weight_scales_the_stumble_of_a_parry() {
    for (stumble, scaled) in [
        (0, [0, 0, 0, 0]),
        (15, [8, 15, 23, 33]),
        (40, [20, 40, 60, 88]),
    ] {
        let data = MoveRegistryData {
            kind: MoveKind::Parry {
                ticks: (3, 8),
                lines: vec![Line::High],
                stumble,
            },
            ..strike([2, 6, 4], &[])
        };
        for (weight_index, expected) in [0.5, 1.0, 1.5, 2.2].into_iter().zip(scaled) {
            let schedule = Schedule::new(&data, weight_index);
            for tick in 1..=schedule.end() {
                let guard = schedule.guard(tick).unwrap();
                assert_eq!(guard.stumble, expected, "{stumble} at {weight_index}");
            }
        }
    }
}

/// Upright, from the grip to a block below it.
fn edge(x: f32, y: f32) -> EdgePlace {
    EdgePlace {
        grip: vec2(x, y),
        angle: 0.0,
        stretch: (0.0, 1.0),
    }
}

/// With the axe's own move, whose schedule decides which ticks hit.
#[test]
fn a_tick_sweeps_from_the_last_place_to_this_one() {
    assets::init();
    let mut current = CurrentMove::new("soulrend:axe/overhead", 1.5);
    let schedule = current.schedule();
    let [startup, active, _] = schedule.ends;
    let hit = (schedule.damage(active).unwrap(), schedule.push());
    let places = [edge(0.0, 0.0), edge(1.0, 0.0), edge(3.0, 0.0)];
    let found = |current: &CurrentMove| {
        let strike = current.strike()?;
        assert_eq!((strike.damage, strike.push), hit);
        Some((strike.from, strike.to))
    };

    current.tick = startup;
    current.swept.push(places[0]);
    assert_eq!(found(&current), None);
    current.tick = active;
    // As with no `startup`: only where it is.
    assert_eq!(found(&current), Some((places[0], places[0])));
    current.swept.push(places[1]);
    assert_eq!(found(&current), Some((places[0], places[1])));
    current.swept.push(places[2]);
    assert_eq!(found(&current), Some((places[1], places[2])));
    assert_eq!(
        current.strike().unwrap().own_push,
        schedule.own_push(active)
    );
    assert!(schedule.own_push(active).is_some());
    // The one before it is `startup`'s last if only one is active.
    current.tick = active - 1;
    assert_eq!(current.strike().and_then(|strike| strike.own_push), None);
    current.tick = active + 1;
    assert_eq!(found(&current), None);
}

/// Standing, with its hitbox's corner at `x`,0.
fn creature(x: f32) -> Creature {
    assets::init();
    let mut creature = Player::new(&Params::for_tests()).creature;
    creature.movement.position = vec2(x, 0.0);
    creature.stand();
    creature
}

/// In one tick from 0 to 10, as high as the arms.
fn wide_strike() -> Option<Strike> {
    Some(Strike {
        from: edge(0.0, 0.4),
        to: edge(10.0, 0.4),
        damage: 7.0,
        line: Line::Mid,
        push: 3.0,
        own_push: None,
    })
}

/// The same, as the last tick of a strike.
fn last_strike(own_push: f32) -> Option<Strike> {
    Some(Strike {
        own_push: Some(own_push),
        ..wide_strike().unwrap()
    })
}

/// Who hits whom, with a strike of the first creature only.
fn hit_by_the_first(creatures: &[&Creature]) -> Vec<(usize, usize)> {
    let mut strikes = vec![None; creatures.len()];
    strikes[0] = wide_strike();
    let blows = find_blows(&strikes, &vec![None; creatures.len()], creatures);
    let sign = creatures[0].facing.sign();
    for blow in &blows {
        assert_eq!((blow.damage, blow.push), (7.0, 3.0 * sign));
        assert_eq!((blow.parry, blow.pushed_back), (None, None));
        assert!(blow.is_hit());
    }
    blows.iter().map(|blow| (blow.by, blow.on)).collect()
}

#[test]
fn a_strike_hits_every_other_creature_in_its_way() {
    let [me, near, far, beyond] = [2.0, 4.0, 6.0, 12.0].map(creature);
    let all = [&me, &near, &far, &beyond];
    assert_eq!(hit_by_the_first(&all), [(0, 1), (0, 2)]);
    // To the other side, it still hits what its edge meets.
    let mut left = me.clone();
    left.facing = Facing::Left;
    assert_eq!(hit_by_the_first(&[&left, &near]), [(0, 1)]);
    assert_eq!(find_blows(&[None; 4], &[None; 4], &all), []);
}

#[test]
fn a_strike_hits_nothing_in_another_scene_or_world() {
    let me = creature(2.0);
    let [mut scene, mut world] = [4.0, 6.0].map(creature);
    scene.scene = 1;
    world.world = 1;
    assert_eq!(hit_by_the_first(&[&me, &scene, &world]), []);
}

#[test]
fn a_swing_hits_each_creature_once() {
    let [mut me, near, far] = [2.0, 4.0, 6.0].map(creature);
    let mut swing = CurrentMove::new("a:not registered", 1.0);
    swing.hits.push(Hit {
        creature: 1,
        part: BodyPart::Head,
        tick: 3,
    });
    me.current_move = Some(swing);
    assert_eq!(hit_by_the_first(&[&me, &near, &far]), [(0, 2)]);
}

/// Each creature's own push, with these strikes.
fn missed(strikes: &[Option<Strike>], creatures: &[&Creature]) -> Vec<Option<f32>> {
    let blows = find_blows(strikes, &vec![None; creatures.len()], creatures);
    find_misses(strikes, creatures, &blows)
}

/// The two are in scenes of their own, so neither meets the other.
#[test]
fn a_miss_pushes_its_owner_the_way_it_faces_or_back() {
    let mut right = creature(2.0);
    let mut left = creature(4.0);
    left.scene = 1;
    left.facing = Facing::Left;
    right.current_move = Some(CurrentMove::new("a:not registered", 1.0));
    let both = [&right, &left];
    let found = missed(&[last_strike(9.0), last_strike(5.0)], &both);
    assert_eq!(found, [Some(9.0), Some(-5.0)]);
    let found = missed(&[last_strike(-9.0), last_strike(-5.0)], &both);
    assert_eq!(found, [Some(-9.0), Some(5.0)]);
    // Before its last active tick a strike can still hit.
    assert_eq!(missed(&[wide_strike(), None], &both), [None, None]);
    // Not even a push of 0, which would have older ones judged again.
    assert_eq!(missed(&[last_strike(0.0), None], &both), [None, None]);
}

/// Now or earlier in its move, and whatever the others do.
#[test]
fn a_strike_that_has_hit_anything_is_no_miss() {
    let [mut me, near] = [2.0, 4.0].map(creature);
    let mut away = creature(6.0);
    away.scene = 1;
    let strikes = [last_strike(9.0), None, last_strike(5.0)];
    assert_eq!(
        missed(&strikes, &[&me, &near, &away]),
        [None, None, Some(5.0)]
    );
    // One that it has hit isn't hit again, and nobody else is there.
    let mut swing = CurrentMove::new("a:not registered", 1.0);
    swing.hits.push(Hit {
        creature: 1,
        part: BodyPart::Head,
        tick: 3,
    });
    me.current_move = Some(swing);
    let creatures = [&me, &near, &away];
    assert_eq!(find_blows(&strikes, &[None; 3], &creatures), []);
    assert_eq!(missed(&strikes, &creatures), [None, None, Some(5.0)]);
}

/// One that stops `wide_strike`, for a creature that faces its owner.
fn guard() -> Guard<'static> {
    Guard {
        is_working: true,
        lines: &[Line::High, Line::Mid],
        push: 5.0,
        stumble: 9,
    }
}

/// What comes of the strike of the first at the second, which guards itself like this.
fn met_with(attacker: &Creature, defender: &Creature, guard: Guard) -> Blow {
    let strikes = [wide_strike(), None];
    let blows = find_blows(&strikes, &[None, Some(guard)], &[attacker, defender]);
    let [blow] = blows[..] else {
        panic!("{blows:?}");
    };
    assert_eq!((blow.by, blow.on, blow.damage), (0, 1, 7.0));
    blow
}

/// From a parry that works, with one thing changed each time. The attacker comes from
/// each side.
#[test]
fn each_rule_of_a_parry_fails_alone() {
    for (x, facing) in [(2.0, Facing::Left), (6.0, Facing::Right)] {
        let [attacker, mut defender] = [x, 4.0].map(creature);
        defender.facing = facing;
        let parried = met_with(&attacker, &defender, guard());
        assert_eq!(parried.parry, Some(ParryResult::Parried));
        assert_eq!(parried.pushed_back, Some(5.0 * facing.sign()));
        assert_eq!(parried.stumble, 9);
        assert!(!parried.is_hit());

        let sleeping = Guard {
            is_working: false,
            ..guard()
        };
        let low = Guard {
            lines: &[Line::Low, Line::High],
            ..guard()
        };
        let mut away = defender.clone();
        away.facing = match facing {
            Facing::Left => Facing::Right,
            Facing::Right => Facing::Left,
        };
        // The last three: of several, the first.
        for (defender, guard, result) in [
            (&defender, sleeping, ParryResult::NotWorking),
            (&away, guard(), ParryResult::FacesAway),
            (&defender, low, ParryResult::LineNotCovered),
            (&away, sleeping, ParryResult::NotWorking),
            (&away, low, ParryResult::FacesAway),
            (
                &defender,
                Guard {
                    is_working: false,
                    ..low
                },
                ParryResult::NotWorking,
            ),
        ] {
            let hit = met_with(&attacker, defender, guard);
            assert_eq!(hit.parry, Some(result), "{facing:?}");
            assert!(hit.is_hit());
            assert_eq!((hit.pushed_back, hit.stumble), (None, 0));
        }
    }
}

/// Neither side is behind it.
#[test]
fn a_parry_stops_the_strike_of_one_that_is_level() {
    let [attacker, mut defender] = [4.0, 4.0].map(creature);
    assert_eq!(defender.side_of(&attacker), None);
    for facing in [Facing::Left, Facing::Right] {
        defender.facing = facing;
        let blow = met_with(&attacker, &defender, guard());
        assert_eq!(blow.parry, Some(ParryResult::Parried));
        assert_eq!(blow.pushed_back, Some(5.0 * facing.sign()));
    }
}

/// In the tick of the parry and in each later one, with a third creature in its way.
#[test]
fn a_parried_strike_is_spent_and_no_miss() {
    let [mut me, mut near, far] = [2.0, 4.0, 6.0].map(creature);
    near.facing = Facing::Left;
    let mut away = creature(6.0);
    away.scene = 1;
    let strikes = [last_strike(9.0), None, None];
    let guards = [None, Some(guard()), None];
    let two = [&me, &near, &away];
    let blows = find_blows(&strikes, &guards, &two);
    assert!(matches!(blows[..], [blow] if !blow.is_hit()));
    assert_eq!(find_misses(&strikes, &two, &blows), [None; 3]);

    let mut swing = CurrentMove::new("a:not registered", 1.0);
    swing.is_parried = true;
    me.current_move = Some(swing);
    let all = [&me, &near, &far];
    assert_eq!(find_blows(&strikes, &[None; 3], &all), []);
    assert_eq!(missed(&strikes, &all), [None; 3]);
}

/// The axe's parry works in all of its `active`, so it can't tell the two apart.
#[test]
fn a_parry_guards_by_its_ticks_and_not_by_its_phase() {
    let data = parry([2, 6, 4], (4, 6));
    let schedule = Schedule::new(&data, 1.0);
    for tick in 1..=schedule.end() {
        assert_eq!(
            schedule.phase(tick) == Phase::Active,
            (3..=8).contains(&tick)
        );
        let guard = schedule.guard(tick).unwrap();
        assert_eq!(guard.is_working, (4..=6).contains(&tick), "{tick}");
    }
}

#[test]
fn only_a_parry_covers_lines_and_only_a_strike_comes_in_one() {
    let data = parry([2, 6, 4], (4, 7));
    let schedule = Schedule::new(&data, 1.5);
    assert_eq!(schedule.lines(), Some(&[Line::High][..]));
    assert_eq!(schedule.line(), None);
    let chop = strike([2, 6, 4], &[]);
    let chop = Schedule::new(&chop, 1.5);
    assert_eq!((chop.lines(), chop.line()), (None, Some(Line::High)));

    assets::init();
    let mut swing = CurrentMove::new("soulrend:axe/overhead", 1.5);
    for tick in 1..=swing.schedule().end() {
        swing.tick = tick;
        assert_eq!(swing.guard(), None);
    }
}
