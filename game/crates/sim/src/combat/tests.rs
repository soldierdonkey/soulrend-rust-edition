use data::moves::MoveKind;

use super::*;

/// A strike with these phases, and a key pose named after each of these ticks.
fn strike(phases: [u32; 3], ticks: &[u32]) -> MoveRegistryData {
    let [startup, active, recovery] = phases;
    let key_pose = |&tick: &u32| KeyPose {
        tick,
        pose: format!("a:{tick}"),
    };
    MoveRegistryData {
        kind: MoveKind::Strike { damage: 10.0 },
        startup,
        active,
        recovery,
        walk: (0.1, 0.2, 0.3),
        poses: ticks.iter().map(key_pose).collect(),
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
