use data::assets;
use glam::vec2;

use super::*;
use crate::player::Actions;

#[test]
fn a_new_dummy_is_as_its_start_says_with_full_hp() {
    assets::init();
    let mut params = Params::for_tests();
    params.player.attributes.max_hp = 70.0;
    params.player.stats.hp = 30.0;
    for (facing, weapon, swings_every) in [
        (Facing::Left, None, None),
        (Facing::Right, Some("test:iron_axe"), Some(90)),
    ] {
        let start = DummyStart {
            start: vec2(3.0, 5.0),
            facing,
            weapon,
            swings_every,
        };
        let dummy = Dummy::new(&start, &params);
        assert_eq!(dummy.swings_every, swings_every);
        let creature = dummy.creature;
        assert_eq!(creature.name, "Dummy");
        assert_eq!(creature.actions, Actions::new());
        assert_eq!(creature.movement.position, vec2(3.0, 5.0));
        assert_eq!(creature.facing, facing);
        // The player's most, and not what the player starts with.
        assert_eq!((creature.hp, creature.max_hp), (70.0, 70.0));
        let held = weapon.map(|key| HeldWeapon::OneHand(key.to_string()));
        assert_eq!(creature.kinematics.arm_pairs[0].weapon, held);
    }
}

/// It can be drawn before its first tick.
#[test]
fn a_new_dummy_already_stands() {
    assets::init();
    for facing in [Facing::Left, Facing::Right] {
        let start = DummyStart {
            start: vec2(3.0, 5.0),
            facing,
            weapon: Some("test:iron_axe"),
            swings_every: None,
        };
        let dummy = Dummy::new(&start, &Params::for_tests());
        assert!(dummy.creature.kinematics.leg_set.legs[0].upper.angle != 0.0);
        let mut again = dummy.clone();
        again.creature.stand();
        assert!(again == dummy);
    }
}

/// And takes it back in every other. One that never swings keeps what it was given.
#[test]
fn a_swinging_dummy_asks_for_a_strike_in_each_tick_its_number_divides() {
    assets::init();
    let start = DummyStart {
        start: vec2(3.0, 5.0),
        facing: Facing::Left,
        weapon: None,
        swings_every: Some(120),
    };
    let mut dummy = Dummy::new(&start, &Params::for_tests());
    let mut asked_in = Vec::new();
    for tick in 1..=400 {
        dummy.ask(tick);
        let strike = dummy.creature.actions.strike;
        if strike {
            asked_in.push(tick);
        }
        let expected = Actions {
            strike,
            ..Actions::new()
        };
        assert_eq!(dummy.creature.actions, expected);
    }
    assert_eq!(asked_in, [120, 240, 360]);

    dummy.swings_every = None;
    for strike in [true, false] {
        dummy.creature.actions.strike = strike;
        for tick in 1..=400 {
            dummy.ask(tick);
            assert_eq!(dummy.creature.actions.strike, strike);
        }
    }
}
