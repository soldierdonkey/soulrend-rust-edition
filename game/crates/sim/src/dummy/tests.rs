use data::assets;
use glam::vec2;

use super::*;
use crate::balance::BalanceState;
use crate::combat::CurrentMove;
use crate::fall::{Fallen, Limp, Shape};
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
            start: vec2(6.0, 10.0),
            facing,
            weapon,
            swings_every,
        };
        let dummy = Dummy::new(&start, &params);
        assert_eq!(dummy.swings_every, swings_every);
        let creature = dummy.creature;
        assert_eq!(creature.name, "Dummy");
        assert_eq!(creature.actions, Actions::new());
        assert_eq!(creature.movement.position, vec2(6.0, 10.0));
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
            start: vec2(6.0, 10.0),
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

/// And takes it back in every other. It is asked for nothing else, so it doesn't walk
/// when it turns. One that never swings keeps what it was given, and its facing.
#[test]
fn a_swinging_dummy_asks_for_a_strike_in_each_tick_its_number_divides() {
    assets::init();
    let params = Params::for_tests();
    let map = SceneMap::new(20, 10);
    let start = DummyStart {
        start: vec2(6.0, 10.0),
        facing: Facing::Left,
        weapon: None,
        swings_every: Some(120),
    };
    let mut dummy = Dummy::new(&start, &params);
    let behind = Creature::new("Player", vec2(12.0, 10.0), &params);
    let mut asked_in = Vec::new();
    for tick in 1..=400 {
        dummy.ask(tick, &behind, &map);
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

    let mut dummy = Dummy::new(&start, &params);
    dummy.swings_every = None;
    for strike in [true, false] {
        dummy.creature.actions.strike = strike;
        for tick in 1..=400 {
            dummy.ask(tick, &behind, &map);
            assert_eq!(dummy.creature.actions.strike, strike);
            assert_eq!(dummy.creature.facing, Facing::Left);
        }
    }
}

/// To the side of its middle that the player's is on. Not between two swings, nor if it
/// can't start this one, nor to a player in another scene.
#[test]
fn a_dummy_turns_to_the_player_only_as_it_starts_a_swing() {
    assets::init();
    let params = Params::for_tests();
    let map = SceneMap::new(20, 10);
    let falling = BalanceState::Falling { left: 9 };
    let stumbling = BalanceState::Stumbling { left: 9 };
    for facing in [Facing::Left, Facing::Right] {
        let start = DummyStart {
            start: vec2(12.0, 10.0),
            facing,
            weapon: Some("test:iron_axe"),
            swings_every: Some(120),
        };
        let free = Dummy::new(&start, &params);
        let in_state = |state| {
            let mut dummy = free.clone();
            dummy.creature.balance.state = state;
            dummy
        };
        let mut in_a_move = free.clone();
        let strike = CurrentMove::new("soulrend:axe/overhead", 1.0);
        in_a_move.creature.current_move = Some(strike);
        assert!(in_a_move.creature.is_in_a_move());
        for (x, side) in [(4.0, Facing::Left), (18.0, Facing::Right), (12.0, facing)] {
            let player = Creature::new("Player", vec2(x, 10.0), &params);
            let mut elsewhere = player.clone();
            elsewhere.scene = 1;
            for (dummy, player, tick, expected) in [
                (&free, &player, 240, side),
                (&in_state(BalanceState::Perturbed), &player, 240, side),
                (&free, &player, 239, facing),
                (&free, &player, 241, facing),
                (&in_state(falling), &player, 240, facing),
                (&in_state(stumbling), &player, 240, facing),
                (&in_a_move, &player, 240, facing),
                (&free, &elsewhere, 240, facing),
            ] {
                let mut dummy = dummy.clone();
                dummy.ask(tick, player, &map);
                let creature = &dummy.creature;
                let now = (creature.facing, creature.actions.strike);
                assert_eq!(now, (expected, tick == 240), "{facing:?} {x} {tick}");
            }
        }
    }
}

/// The nearer way, in a gap two blocks high that is open up to 8 and from 28, once its wait is
/// over. One that doesn't swing does too. What it was asked for before it fell is gone.
#[test]
fn a_dummy_with_no_room_asks_for_the_way_out() {
    assets::init();
    let params = Params::for_tests();
    let mut map = SceneMap::new(40, 20);
    let solid = |map: &mut SceneMap, row: usize, columns: std::ops::Range<usize>| {
        for tile in &mut map.tiles[row][columns] {
            tile.update("test:grass".to_string());
        }
    };
    solid(&mut map, 14, 0..40);
    solid(&mut map, 11, 8..28);
    for swings_every in [None, Some(120)] {
        for (x, expected) in [(11.0, Direction::Left), (23.0, Direction::Right)] {
            let start = DummyStart {
                start: vec2(x, 10.0),
                facing: Facing::Left,
                weapon: None,
                swings_every,
            };
            let mut dummy = Dummy::new(&start, &params);
            let player = Creature::new("Player", vec2(2.0, 10.0), &params);
            let ask = |dummy: &mut Dummy| {
                dummy.ask(1, &player, &map);
                dummy.creature.actions.direction.clone()
            };
            dummy.creature.actions.direction = Direction::Up;
            assert_eq!(ask(&mut dummy), Direction::Up);

            // Its hips are at a height of 2 blocks or less, in the gap.
            let creature = &mut dummy.creature;
            creature.kinematics.pose.start(Some("soulrend:get_up"), 0);
            let shape = Shape::of(creature);
            let at = creature.movement.position;
            let mut limp = Limp::new(creature, &shape, &SceneMap::new(40, 20), Vec2::ZERO, at);
            limp.is_grounded = true;
            creature.fallen = Some(Fallen::Limp(limp));
            for (state, expected) in [
                (BalanceState::Falling { left: 1 }, Direction::None),
                (BalanceState::Falling { left: 0 }, expected),
                (BalanceState::GettingUp { left: 3 }, Direction::None),
            ] {
                dummy.creature.balance.state = state;
                assert_eq!(ask(&mut dummy), expected, "{x} {state:?}");
            }
        }
    }
}
