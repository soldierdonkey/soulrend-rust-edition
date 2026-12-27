use data::assets;
use data::items::{HeldWeapon, ItemType, WeaponType};
use data::moves::{Line, MoveKind, Phase};
use data::params::{MovementParams, Params};
use glam::{Vec2, vec2};

use super::*;
use crate::balance::{Balance, BalanceState, Stability};
use crate::combat::{CurrentMove, EdgePlace, ParryResult, Strike};
use crate::dummy::{Dummy, DummyStart};
use crate::fall::Fallen;
use crate::helper::direction::Direction;
use crate::kinematics::{BodyPart, Drawn, Facing, Limb};
use crate::test_scenes;

/// A new instance after 600 ticks of walking, jumping, turning and standing.
fn after_600_ticks() -> Instance {
    // (direction, vertical, dash, ticks)
    let script = [
        (Direction::Right, Direction::None, false, 150),
        (Direction::Right, Direction::Up, false, 100),
        (Direction::Left, Direction::None, true, 1),
        (Direction::Left, Direction::Up, false, 199),
        (Direction::None, Direction::None, false, 60),
        (Direction::Right, Direction::None, false, 90),
    ];
    let params = Params::for_tests();
    let mut instance = Instance::new(&params);
    for (direction, vertical, dash, ticks) in script {
        let actions = Actions {
            direction,
            vertical,
            grab: false,
            jump: false,
            dash,
            strike: false,
            parry: false,
            pick: None,
        };
        for _ in 0..ticks {
            step(&mut instance, &actions, &params);
        }
    }
    instance
}

#[test]
fn the_same_actions_give_equal_states() {
    assets::init();
    let params = Params::for_tests();
    let (a, b) = (after_600_ticks(), after_600_ticks());
    assert_eq!(a.tick, 600);
    // Without printing them: an instance has 5000 tiles.
    assert!(a == b);
    assert!(a != Instance::new(&params), "the script changes it");
}

/// One tick apart, so equal states above mean something.
#[test]
fn one_different_tick_gives_a_different_state() {
    assets::init();
    let params = Params::for_tests();
    let (mut a, mut b) = (Instance::new(&params), Instance::new(&params));
    let mut right = Actions::new();
    right.direction = Direction::Right;
    step(&mut a, &right, &params);
    step(&mut b, &Actions::new(), &params);
    // The actions themselves are part of the state, so make them the same.
    step(&mut a, &Actions::new(), &params);
    step(&mut b, &Actions::new(), &params);
    assert!(a != b);
}

#[test]
fn a_step_moves_the_player_by_one_tick() {
    assets::init();
    let params = Params::for_tests();
    let mut stepped = Instance::new(&params);
    let mut right = Actions::new();
    right.direction = Direction::Right;
    step(&mut stepped, &right, &params);

    let mut moved = Instance::new(&params);
    moved.player.creature.actions = right;
    let scene = moved.environment.scene_of(&moved.player.creature);
    let creature = &mut moved.player.creature;
    creature.update(&scene.tiles, 1.0 / 60.0, &params);
    assert!(stepped.player == moved.player);
    assert_eq!((stepped.tick, moved.tick), (1, 0));
}

/// A slot that isn't there can only come from code: a script with one is refused.
#[test]
fn a_pick_stays_until_another_and_a_slot_that_isnt_there_changes_nothing() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = Instance::new(&params);
    let picks = [None, Some(8), None, Some(9), Some(2), Some(0)];
    let selected = picks.map(|pick| {
        let actions = Actions {
            pick,
            ..Actions::new()
        };
        step(&mut instance, &actions, &params);
        instance.player.inventory.hotbar_selected
    });
    assert_eq!(selected, [0, 8, 8, 8, 2, 0]);
}

/// A number that is still written in the code, or read in place of another, would
/// give the same run. `skin` and the ticks of a jump press have their
/// own tests in `movement/tests.rs`.
#[test]
fn each_movement_value_changes_a_run() {
    type Change = fn(&mut MovementParams);
    let changes: [(&str, Change); 6] = [
        ("gravity", |params| params.gravity *= 1.5),
        ("walk_speed", |params| params.walk_speed *= 1.5),
        ("walk_change", |params| params.walk_change *= 0.5),
        ("air_change", |params| params.air_change *= 0.5),
        ("jump_speed", |params| params.jump_speed *= 1.5),
        ("friction", |params| params.friction *= 1.5),
    ];
    assets::init();
    /// The highest that the player gets, how fast it walks, where it stops, 12 ticks after
    /// it lets go, and how fast it is 3 ticks into a jump with the key held.
    fn run(params: &Params) -> [f32; 4] {
        let scene = test_scenes::get("flat");
        let mut instance = Instance::starting_in(scene, params);
        let mut actions = Actions::new();
        actions.jump = true;
        let mut top = f32::MAX;
        for tick in 0..120 {
            step(&mut instance, &actions, params);
            top = top.min(instance.player.creature.movement.position.y);
            actions.jump = tick < 3;
        }
        actions.direction = Direction::Right;
        for _ in 0..8 {
            step(&mut instance, &actions, params);
        }
        let speed = instance.player.creature.movement.velocity.x;
        for _ in 0..12 {
            step(&mut instance, &Actions::new(), params);
        }
        let stop = instance.player.creature.movement.position.x;
        for _ in 0..30 {
            step(&mut instance, &Actions::new(), params);
        }
        actions.direction = Direction::None;
        actions.jump = true;
        step(&mut instance, &actions, params);
        actions.jump = false;
        actions.direction = Direction::Left;
        for _ in 0..3 {
            step(&mut instance, &actions, params);
        }
        let in_the_air = instance.player.creature.movement.velocity.x;
        [top, speed, stop, in_the_air]
    }
    let usual = run(&Params::for_tests());
    for (name, change) in changes {
        let mut params = Params::for_tests();
        change(&mut params.movement);
        let changed = run(&params);
        let differs: Vec<bool> = usual.iter().zip(changed).map(|(a, b)| *a != b).collect();
        let expected = match name {
            "gravity" | "jump_speed" => [true, false, false, false],
            "walk_speed" | "walk_change" => [false, true, true, false],
            "air_change" => [false, false, false, true],
            _ => [false, false, true, false],
        };
        assert_eq!(differs, expected, "{name}: {changed:?}, not {usual:?}");
    }
}

/// `flat`, with a dummy that has its hitbox's corner at `start`.
fn with_a_dummy(start: Vec2, params: &Params) -> Instance {
    let mut instance = Instance::starting_in(test_scenes::get("flat"), params);
    let start = DummyStart {
        start,
        facing: Facing::Left,
        weapon: None,
        swings_every: None,
    };
    instance.dummies.push(Dummy::new(&start, params));
    instance
}

/// With the player walking the other way, whose `Actions` aren't the dummy's.
#[test]
fn a_dummy_in_the_air_falls_and_keeps_facing_its_way() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = with_a_dummy(vec2(20.0, 6.0), &params);
    let mut right = Actions::new();
    right.direction = Direction::Right;
    step(&mut instance, &right, &params);
    let dummy = &instance.dummies[0].creature;
    assert!(!dummy.movement.is_grounded && dummy.movement.velocity.y > 0.0);
    for _ in 0..60 {
        step(&mut instance, &right, &params);
    }
    let dummy = &instance.dummies[0].creature;
    assert!(dummy.movement.is_grounded);
    assert_eq!(dummy.movement.position, vec2(20.0, 12.0));
    assert_eq!(dummy.facing, Facing::Left);
    assert_eq!(dummy.actions, Actions::new());
}

#[test]
fn the_player_and_a_dummy_pass_through_each_other() {
    assets::init();
    let params = Params::for_tests();
    let scene = test_scenes::get("dummy");
    let mut instance = Instance::starting_in(scene, &params);
    let mut alone = Instance::starting_in(scene, &params);
    alone.dummies.clear();
    let mut right = Actions::new();
    right.direction = Direction::Right;
    // The first tick finds that it is on the ground.
    step(&mut instance, &right, &params);
    step(&mut alone, &right, &params);
    let standing = instance.dummies[0].clone();
    for _ in 0..79 {
        step(&mut instance, &right, &params);
        step(&mut alone, &right, &params);
    }
    assert!(instance.player == alone.player);
    assert!(instance.player.creature.movement.position.x > 22.0);
    assert!(instance.dummies[0] == standing);
    assert_eq!(standing.creature.movement.position, vec2(20.0, 12.0));
}

/// By its own `actions`, as the swinging dummy does.
#[test]
fn an_armed_dummy_strikes_and_the_player_doesnt() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = with_a_dummy(vec2(14.0, 12.0), &params);
    let dummy = &mut instance.dummies[0].creature;
    dummy.hold(Some(HeldWeapon::OneHand("test:iron_axe".to_string())));
    dummy.actions.strike = true;
    step(&mut instance, &Actions::new(), &params);
    instance.dummies[0].creature.actions.strike = false;
    for tick in 2..10 {
        step(&mut instance, &Actions::new(), &params);
        let current = instance.dummies[0].creature.current_move.as_ref();
        assert_eq!(current.map(|current| current.tick), Some(tick));
        assert_eq!(instance.player.creature.current_move, None);
    }
}

/// It lies when its number comes round, and gets up well before the next time. The player is
/// behind it, and it doesn't turn for the swing that it can't start.
#[test]
fn a_swing_that_the_dummy_cant_start_is_dropped() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = with_a_dummy(vec2(24.0, 12.0), &params);
    instance.tick = 118;
    instance.player.creature.movement.position.x = 32.0;
    let dummy = &mut instance.dummies[0];
    dummy.swings_every = Some(120);
    let creature = &mut dummy.creature;
    creature.hold(Some(HeldWeapon::OneHand("test:iron_axe".to_string())));
    creature.balance.state = BalanceState::Falling { left: 30 };
    while instance.tick < 239 {
        step(&mut instance, &Actions::new(), &params);
        let dummy = &instance.dummies[0].creature;
        assert_eq!(dummy.actions.strike, instance.tick == 120);
        assert_eq!(dummy.current_move, None, "{}", instance.tick);
        assert_eq!(dummy.facing, Facing::Left, "{}", instance.tick);
    }
    assert!(instance.dummies[0].creature.can_act());
    step(&mut instance, &Actions::new(), &params);
    let dummy = &instance.dummies[0].creature;
    let current = dummy.current_move.as_ref();
    assert_eq!(current.map(|current| current.tick), Some(1));
    assert_eq!(dummy.facing, Facing::Right);
}

/// The dummy's scene has its ground 10 blocks further down than the player's.
#[test]
fn a_dummy_in_another_scene_stands_on_that_scenes_ground() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = with_a_dummy(vec2(14.0, 12.0), &params);
    let mut lower = test_scenes::get("flat").unwrap().scene();
    let air = lower.tiles.tiles[0].clone();
    lower.tiles.tiles.splice(0..0, vec![air; 10]);
    lower.tiles.height += 10;
    instance.environment.worlds[0].scenes.push(lower);
    instance.dummies[0].creature.scene = 1;
    for _ in 0..120 {
        step(&mut instance, &Actions::new(), &params);
    }
    let heights: Vec<f32> = instance
        .creatures()
        .map(|creature| creature.movement.position.y)
        .collect();
    assert_eq!(heights, [12.0, 22.0]);
}

/// Upright, from the grip to a block below it.
fn edge(x: f32, y: f32) -> EdgePlace {
    EdgePlace {
        grip: vec2(x, y),
        angle: 0.0,
        stretch: (0.0, 1.0),
    }
}

/// In one tick across all of `flat`, as high as the arms of whoever stands there. It
/// pushes nobody.
fn wide_strike(damage: f32) -> Option<Strike> {
    pushing_strike(damage, 0.0)
}

fn pushing_strike(damage: f32, push: f32) -> Option<Strike> {
    Some(Strike {
        from: edge(0.0, 12.8),
        to: edge(40.0, 12.8),
        damage,
        line: Line::High,
        push,
        own_push: None,
    })
}

/// The last active tick of a strike that goes over everyone's head.
fn missing_strike(own_push: f32) -> Option<Strike> {
    Some(Strike {
        from: edge(0.0, -10.0),
        to: edge(40.0, -10.0),
        damage: 1.0,
        line: Line::High,
        push: 130.0,
        own_push: Some(own_push),
    })
}

/// In a move of its own, for its hits to go in: the first tick of the axe's.
fn in_a_move(creature: &mut Creature) {
    creature.current_move = Some(CurrentMove::new("soulrend:axe/overhead", 1.5));
}

/// The end of a tick in which the creatures strike like this, in their order.
fn hit_with(instance: &mut Instance, strikes: &[Option<Strike>]) {
    meet(instance, strikes, &vec![None; strikes.len()]);
}

/// The same, with what each of them parries.
fn meet(instance: &mut Instance, strikes: &[Option<Strike>], guards: &[Option<Guard>]) {
    land(instance, strikes, guards, &Params::for_tests());
}

fn hps(instance: &Instance) -> Vec<f32> {
    instance.creatures().map(|creature| creature.hp).collect()
}

/// The places of the creatures that this one's move has hit.
fn has_hit(creature: &Creature) -> Vec<usize> {
    let hits = &creature.current_move.as_ref().unwrap().hits;
    hits.iter().map(|hit| hit.creature).collect()
}

/// On each other, and both on a third.
#[test]
fn two_swings_in_one_tick_both_land() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = with_a_dummy(vec2(18.0, 12.0), &params);
    let third = with_a_dummy(vec2(24.0, 12.0), &params).dummies.remove(0);
    instance.dummies.push(third);
    in_a_move(&mut instance.player.creature);
    in_a_move(&mut instance.dummies[0].creature);
    let strikes = [wide_strike(10.0), wide_strike(25.0), None];
    hit_with(&mut instance, &strikes);
    assert_eq!(hps(&instance), [75.0, 90.0, 65.0]);
    assert_eq!(has_hit(&instance.player.creature), [1, 2]);
    assert_eq!(has_hit(&instance.dummies[0].creature), [0, 2]);
    // And not again.
    hit_with(&mut instance, &strikes);
    assert_eq!(hps(&instance), [75.0, 90.0, 65.0]);
}

/// The one with no `hp` left swung too.
#[test]
fn hp_stops_at_1_for_the_player_and_at_0_for_a_dummy() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = with_a_dummy(vec2(18.0, 12.0), &params);
    let deadly = [wide_strike(500.0), wide_strike(500.0)];
    hit_with(&mut instance, &deadly);
    assert_eq!(hps(&instance), [1.0, 0.0]);
    hit_with(&mut instance, &deadly);
    assert_eq!(hps(&instance), [1.0, 0.0]);
    instance.player.creature.hp = 0.5;
    hit_with(&mut instance, &deadly);
    assert_eq!(hps(&instance), [0.5, 0.0]);
}

fn weight(creature: &Creature) -> f32 {
    Stability::of(creature, 1.0).weight
}

/// Each takes it by its own weight, and is moved by it in the next tick and not
/// before.
#[test]
fn a_hit_pushes_the_way_the_attacker_faces() {
    assets::init();
    let params = Params::for_tests();
    for facing in [Facing::Right, Facing::Left] {
        let mut instance = with_a_dummy(vec2(18.0, 12.0), &params);
        let mut lighter = with_a_dummy(vec2(24.0, 12.0), &params).dummies.remove(0);
        lighter.creature.kinematics.arm_pairs.clear();
        instance.dummies.push(lighter);
        step(&mut instance, &Actions::new(), &params);
        instance.player.creature.face(facing);
        let before = instance.dummies.clone();
        hit_with(&mut instance, &[pushing_strike(1.0, 130.0), None, None]);
        let pushes = [0, 1].map(|i| instance.dummies[i].creature.balance.push);
        let weights = [0, 1].map(|i| weight(&instance.dummies[i].creature));
        assert!(weights[1] < weights[0]);
        for i in [0, 1] {
            let expected = 130.0 / weights[i] * facing.sign();
            assert!((pushes[i] - expected).abs() < 1e-5, "{pushes:?}");
            let now = &instance.dummies[i].creature;
            assert_eq!(now.movement, before[i].creature.movement);
        }
        assert_eq!(instance.player.creature.balance, Balance::default());
        step(&mut instance, &Actions::new(), &params);
        for i in [0, 1] {
            let x = instance.dummies[i].creature.movement.position.x;
            let moved = x - before[i].creature.movement.position.x;
            assert!(moved * facing.sign() > 0.0, "{moved}");
        }
    }
}

/// By its own weight, from the next tick on, and nobody else.
#[test]
fn a_miss_pushes_its_owner_the_way_it_faces() {
    assets::init();
    let params = Params::for_tests();
    for facing in [Facing::Right, Facing::Left] {
        let mut instance = with_a_dummy(vec2(18.0, 12.0), &params);
        let bystander = with_a_dummy(vec2(24.0, 12.0), &params).dummies.remove(0);
        instance.dummies.push(bystander);
        let lighter = &mut instance.dummies[0].creature;
        lighter.kinematics.arm_pairs.clear();
        lighter.face(facing);
        instance.player.creature.face(facing);
        step(&mut instance, &Actions::new(), &params);
        let before: Vec<Creature> = instance.creatures().cloned().collect();
        let strikes = [missing_strike(130.0), missing_strike(130.0), None];
        hit_with(&mut instance, &strikes);
        let weights: Vec<f32> = instance.creatures().map(weight).collect();
        assert!(weights[1] < weights[0]);
        for (i, now) in instance.creatures().enumerate() {
            let own_push = [130.0, 130.0, 0.0][i];
            let expected = own_push / weights[i] * facing.sign();
            assert!((now.balance.push - expected).abs() < 1e-5, "{i}");
            assert!(!now.balance.was_hit);
            assert_eq!(now.movement, before[i].movement);
            assert_eq!(now.hp, before[i].hp);
        }
        step(&mut instance, &Actions::new(), &params);
        for (i, now) in instance.creatures().enumerate() {
            let moved = now.movement.position.x - before[i].movement.position.x;
            let has_missed = i < 2;
            assert_eq!(moved * facing.sign() > 0.0, has_missed, "{i}: {moved}");
        }
    }
}

/// Now, or earlier in the same move.
#[test]
fn a_swing_that_hits_costs_nothing() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = with_a_dummy(vec2(18.0, 12.0), &params);
    step(&mut instance, &Actions::new(), &params);
    let last = Some(Strike {
        own_push: Some(1000.0),
        ..wide_strike(1.0).unwrap()
    });
    for strikes in [&[last][..], &[wide_strike(1.0), missing_strike(1000.0)]] {
        in_a_move(&mut instance.player.creature);
        for strike in strikes {
            hit_with(&mut instance, &[*strike, None]);
        }
        assert_eq!(has_hit(&instance.player.creature), [1]);
        assert_eq!(instance.player.creature.balance, Balance::default());
    }
    // The next swing is another one.
    in_a_move(&mut instance.player.creature);
    hit_with(&mut instance, &[missing_strike(1000.0), None]);
    assert_ne!(instance.player.creature.balance, Balance::default());
}

/// An `own_push` that carries its owner further than a whole step, so that it stumbles
/// whatever the `reach` of its move is.
fn heavy_miss(creature: &Creature, params: &Params) -> f32 {
    let body = Stability::of(creature, params.movement.gravity);
    1.1 * body.most_caught() * body.weight
}

/// However small the hit, and from the front or from behind.
#[test]
fn a_hit_during_the_stumble_of_a_miss_makes_a_fall() {
    assets::init();
    let params = Params::for_tests();
    let everything = Actions {
        direction: Direction::Left,
        vertical: Direction::Up,
        grab: true,
        jump: true,
        dash: true,
        strike: true,
        parry: true,
        pick: Some(3),
    };
    for facing in [Facing::Right, Facing::Left] {
        for from in [Facing::Right, Facing::Left] {
            let mut instance = with_a_dummy(vec2(18.0, 12.0), &params);
            instance.dummies[0].creature.face(from);
            instance.player.creature.face(facing);
            step(&mut instance, &Actions::new(), &params);
            in_a_move(&mut instance.player.creature);
            in_a_move(&mut instance.dummies[0].creature);
            let steady = instance.player.creature.clone();
            let own_push = heavy_miss(&instance.player.creature, &params);
            hit_with(&mut instance, &[missing_strike(own_push), None]);
            let stumble = instance.player.creature.balance.state;
            let BalanceState::Stumbling { left } = stumble else {
                panic!("{stumble:?}");
            };
            assert!(left > 10);
            for _ in 0..10 {
                step(&mut instance, &everything, &params);
                assert_eq!(instance.player.creature.current_move, None);
            }
            let left = left - 10;
            let player = &instance.player.creature;
            assert_eq!(player.balance.state, BalanceState::Stumbling { left });
            assert_eq!(player.facing, facing);

            let hit = [None, pushing_strike(1.0, 0.1)];
            hit_with(&mut instance, &hit);
            let left = params.fall.wait;
            let fallen = BalanceState::Falling { left };
            assert_eq!(instance.player.creature.balance.state, fallen);
            // It is the stumble that makes it one.
            instance.player.creature = steady;
            in_a_move(&mut instance.dummies[0].creature);
            hit_with(&mut instance, &hit);
            let state = instance.player.creature.balance.state;
            assert_eq!(has_hit(&instance.dummies[0].creature), [0]);
            assert_eq!(state, BalanceState::Steady);
        }
    }
}

/// A step would catch the hit, and what the two come to.
#[test]
fn a_hit_in_the_tick_of_a_heavy_miss_makes_a_fall() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = with_a_dummy(vec2(18.0, 12.0), &params);
    step(&mut instance, &Actions::new(), &params);
    let own_push = heavy_miss(&instance.player.creature, &params);
    let hit = own_push * 0.2;
    // The dummy faces the player.
    let strikes = [missing_strike(own_push), pushing_strike(1.0, hit)];
    hit_with(&mut instance, &strikes);
    let balance = &instance.player.creature.balance;
    let body = Stability::of(&instance.player.creature, params.movement.gravity);
    assert!(hit / body.weight < body.most_caught());
    assert!(balance.push.abs() < body.most_caught());
    assert!(balance.is_down());
}

/// A parry that works and covers every line.
fn guard(push: f32) -> Option<Guard<'static>> {
    Some(Guard {
        is_working: true,
        lines: &[Line::High, Line::Mid, Line::Low],
        push,
        stumble: 0,
    })
}

/// One that also holds an attacker that it makes stumble for this many ticks.
fn holding_guard(push: f32, stumble: u32) -> Option<Guard<'static>> {
    guard(push).map(|guard| Guard { stumble, ..guard })
}

/// `flat`, with the player facing a dummy at 18, from the left or from the right. Both
/// are in a move.
fn face_to_face(facing: Facing, params: &Params) -> Instance {
    let mut instance = with_a_dummy(vec2(18.0, 12.0), params);
    let (player, dummy) = (&mut instance.player, &mut instance.dummies[0]);
    player.creature.movement.position = vec2(18.0 - 6.0 * facing.sign(), 12.0);
    player.creature.face(facing);
    dummy.creature.face(facing.other());
    step(&mut instance, &Actions::new(), params);
    in_a_move(&mut instance.player.creature);
    in_a_move(&mut instance.dummies[0].creature);
    instance
}

/// Whose strikes this one's move has met, with what the rules said.
fn has_met(creature: &Creature) -> Vec<(usize, ParryResult)> {
    let met = &creature.current_move.as_ref().unwrap().met;
    met.iter().map(|met| (met.creature, met.result)).collect()
}

fn is_parried(creature: &Creature) -> bool {
    creature.current_move.as_ref().unwrap().is_parried
}

/// The heavy one has the dummy's body with more legs hung on it, which add weight and
/// change neither its feet nor its step. Neither is in a move, whose `reach` would count.
#[test]
fn the_same_parry_makes_a_light_attacker_stumble_and_a_heavy_one_only_step() {
    assets::init();
    let params = Params::for_tests();
    for facing in [Facing::Right, Facing::Left] {
        let start = face_to_face(facing, &params);
        let light = &start.dummies[0].creature;
        let push = heavy_miss(light, &params);
        let mut heavy = light.clone();
        let distance = |creature: &Creature| {
            let body = Stability::of(creature, params.movement.gravity);
            let distance = body.carries(push / body.weight);
            (distance, body.feet, body.feet + body.step)
        };
        loop {
            let (distance, feet, most) = distance(&heavy);
            if distance < (feet + most) / 2.0 {
                assert!(distance > feet);
                break;
            }
            let more = Limb::new("soulrend:test/leg_left");
            heavy.kinematics.other_limbs.push(more);
        }

        for (attacker, stumbles) in [(light, true), (&heavy, false)] {
            let mut instance = face_to_face(facing, &params);
            let mut attacker = attacker.clone();
            attacker.current_move = None;
            instance.dummies[0].creature = attacker;
            meet(
                &mut instance,
                &[None, pushing_strike(30.0, 1000.0)],
                &[holding_guard(push, 90), None],
            );
            let attacker = &instance.dummies[0].creature;
            let expected = push / weight(attacker) * facing.sign();
            assert!((attacker.balance.push - expected).abs() < 1e-5);
            let state = attacker.balance.state;
            if stumbles {
                assert!(matches!(state, BalanceState::Stumbling { .. }), "{state:?}");
            } else {
                assert_eq!(state, BalanceState::Perturbed);
            }
            assert_eq!(attacker.can_act(), !stumbles);
            assert_eq!(hps(&instance), [100.0, 100.0]);
            assert_eq!(instance.player.creature.balance, Balance::default());
            assert_eq!(
                has_met(&instance.player.creature),
                [(1, ParryResult::Parried)]
            );

            let from = instance.dummies[0].creature.movement.position.x;
            let mut ticks_held = 0;
            for _ in 0..120 {
                ticks_held += u32::from(!instance.dummies[0].creature.can_act());
                step(&mut instance, &Actions::new(), &params);
                assert!(!instance.dummies[0].creature.balance.is_down());
            }
            assert_eq!(ticks_held, if stumbles { 90 } else { 0 });
            let attacker = &instance.dummies[0].creature;
            assert_eq!(attacker.balance, Balance::default());
            let moved = attacker.movement.position.x - from;
            assert!((moved * facing.sign() - distance(attacker).0).abs() < 1e-3);
        }
    }
}

/// The other one that it meets in the same tick is still hit. From the next one on it
/// hits nobody, and it is no miss: with a push of 0 the parry costs its owner nothing.
#[test]
fn a_parried_strike_is_spent_after_its_tick() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = face_to_face(Facing::Right, &params);
    let third = with_a_dummy(vec2(24.0, 12.0), &params).dummies.remove(0);
    instance.dummies.push(third);
    let last = Some(Strike {
        own_push: Some(1000.0),
        ..wide_strike(10.0).unwrap()
    });
    let guards = [None, guard(0.0), None];
    meet(&mut instance, &[last, None, None], &guards);
    assert_eq!(hps(&instance), [100.0, 100.0, 90.0]);
    let player = &instance.player.creature;
    assert_eq!(has_hit(player), [2]);
    assert!(is_parried(player));
    assert_eq!(player.balance, Balance::default());
    let dummy = &instance.dummies[0].creature;
    assert_eq!(has_met(dummy), [(0, ParryResult::Parried)]);
    assert!(!is_parried(dummy) && has_hit(dummy).is_empty());

    // With its hits forgotten, only the parry can stop it.
    let player = &mut instance.player.creature;
    player.current_move.as_mut().unwrap().hits.clear();
    for _ in 0..2 {
        hit_with(&mut instance, &[last, None, None]);
        assert_eq!(hps(&instance), [100.0, 100.0, 90.0]);
        assert_eq!(instance.player.creature.balance, Balance::default());
    }
    // The next swing is another one.
    in_a_move(&mut instance.player.creature);
    hit_with(&mut instance, &[last, None, None]);
    assert_eq!(hps(&instance), [100.0, 90.0, 80.0]);
}

/// Not even one of 0, which would have an older push judged again.
#[test]
fn a_parry_with_no_push_leaves_the_attacker_as_it_was() {
    assets::init();
    let params = Params::for_tests();
    for parries in [true, false] {
        let mut instance = face_to_face(Facing::Right, &params);
        let slipping = Balance {
            push: -1.0,
            was_hit: true,
            ..Balance::default()
        };
        instance.dummies[0].creature.balance = slipping;
        let guards = [holding_guard(0.0, 90).filter(|_| parries), None];
        meet(&mut instance, &[None, wide_strike(10.0)], &guards);
        assert_eq!(instance.dummies[0].creature.balance, slipping);
        assert_eq!(is_parried(&instance.dummies[0].creature), parries);
    }
}

/// Each strike is asked by itself.
#[test]
fn a_parry_stops_the_strike_in_front_and_not_the_one_behind() {
    assets::init();
    let params = Params::for_tests();
    for facing in [Facing::Right, Facing::Left] {
        let mut instance = face_to_face(facing, &params);
        let x = instance.player.creature.movement.position.x;
        let behind = vec2(x - 6.0 * facing.sign(), 12.0);
        let mut behind = with_a_dummy(behind, &params).dummies.remove(0);
        in_a_move(&mut behind.creature);
        instance.dummies.push(behind);
        let strikes = [None, wide_strike(10.0), wide_strike(25.0)];
        meet(&mut instance, &strikes, &[guard(130.0), None, None]);
        // The strikes also hit each other's owners.
        assert_eq!(hps(&instance), [75.0, 75.0, 90.0]);
        let [front, behind] = [0, 1].map(|i| &instance.dummies[i].creature);
        assert_eq!((has_hit(front), is_parried(front)), (vec![2], true));
        assert_eq!((has_hit(behind), is_parried(behind)), (vec![0, 1], false));
        let expected = 130.0 / weight(front) * facing.sign();
        assert!((front.balance.push - expected).abs() < 1e-5);
        assert_eq!(behind.balance.push, 0.0);
        let met = [(1, ParryResult::Parried), (2, ParryResult::FacesAway)];
        assert_eq!(has_met(&instance.player.creature), met);
    }
}

#[test]
fn each_of_two_that_parry_one_strike_pushes_its_owner() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = face_to_face(Facing::Right, &params);
    let third = with_a_dummy(vec2(24.0, 12.0), &params).dummies.remove(0);
    instance.dummies.push(third);
    let strikes = [wide_strike(10.0), None, None];
    meet(&mut instance, &strikes, &[None, guard(40.0), guard(90.0)]);
    assert_eq!(hps(&instance), [100.0; 3]);
    let player = &instance.player.creature;
    let expected = -130.0 / weight(player);
    assert!((player.balance.push - expected).abs() < 1e-5);
    assert!(!player.balance.was_hit);
}

/// The longest of those that push it, in either order. It is in no move, which could last
/// longer.
#[test]
fn of_the_parries_of_one_strike_the_longest_stumble_counts() {
    assets::init();
    let params = Params::for_tests();
    for [(first, holds), (second, holds_too)] in [
        [(1.0, 50), (1.0, 70)],
        [(1.0, 70), (1.0, 50)],
        // One that pushes nobody holds nobody.
        [(1.0, 70), (0.0, 90)],
        [(0.0, 90), (1.0, 70)],
    ] {
        let mut instance = face_to_face(Facing::Right, &params);
        let third = with_a_dummy(vec2(24.0, 12.0), &params).dummies.remove(0);
        instance.dummies.push(third);
        instance.player.creature.current_move = None;
        let push = heavy_miss(&instance.player.creature, &params);
        let guards = [
            None,
            holding_guard(first * push, holds),
            holding_guard(second * push, holds_too),
        ];
        meet(&mut instance, &[wide_strike(10.0), None, None], &guards);
        let state = instance.player.creature.balance.state;
        assert_eq!(state, BalanceState::Stumbling { left: 70 });
    }
}

/// The hit alone is far too small for one. The one who parries has its back to the third,
/// so it is hit too.
#[test]
fn a_hit_in_the_tick_of_a_parry_makes_a_fall() {
    assets::init();
    let params = Params::for_tests();
    for (parries, falls) in [(true, true), (false, false)] {
        let mut instance = face_to_face(Facing::Right, &params);
        let third = with_a_dummy(vec2(24.0, 12.0), &params).dummies.remove(0);
        instance.dummies.push(third);
        let push = heavy_miss(&instance.player.creature, &params);
        let strikes = [wide_strike(1.0), None, pushing_strike(1.0, 0.1)];
        let guards = [None, guard(push).filter(|_| parries), None];
        meet(&mut instance, &strikes, &guards);
        assert_eq!(instance.player.creature.hp, 99.0);
        let balance = &instance.player.creature.balance;
        assert_eq!(balance.is_down(), falls, "{balance:?}");
    }
}

/// The push waits for the ground, where it still counts as the attacker's own. The ticks
/// that the parry says count from there.
#[test]
fn an_attacker_parried_in_the_air_stumbles_as_it_lands() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = face_to_face(Facing::Right, &params);
    instance.dummies[0].creature.movement.position.y = 6.0;
    step(&mut instance, &Actions::new(), &params);
    let push = heavy_miss(&instance.dummies[0].creature, &params);
    let strikes = [None, wide_strike(10.0)];
    meet(&mut instance, &strikes, &[holding_guard(push, 90), None]);
    let started = instance.dummies[0].creature.balance.push;
    assert!(started > 0.0);
    let mut in_the_air = 0;
    while !instance.dummies[0].creature.movement.is_grounded {
        let balance = &instance.dummies[0].creature.balance;
        assert_eq!(
            (balance.push, balance.state),
            (started, BalanceState::Steady)
        );
        step(&mut instance, &Actions::new(), &params);
        in_the_air += 1;
    }
    assert!(in_the_air > 5);
    let state = instance.dummies[0].creature.balance.state;
    assert_eq!(state, BalanceState::Stumbling { left: 90 });
    assert_eq!(hps(&instance), [100.0, 100.0]);
}

/// The wall's face is at 24, right behind the attacker. In the open the same push is a
/// step.
#[test]
fn a_parry_into_a_wall_makes_a_fall() {
    assets::init();
    let params = Params::for_tests();
    for (scene, falls) in [("wall", true), ("flat", false)] {
        let mut instance = Instance::starting_in(test_scenes::get(scene), &params);
        let start = DummyStart {
            start: vec2(22.0, 12.0),
            facing: Facing::Left,
            weapon: None,
            swings_every: None,
        };
        instance.dummies.push(Dummy::new(&start, &params));
        instance.player.creature.movement.position = vec2(16.0, 12.0);
        step(&mut instance, &Actions::new(), &params);
        let push = 1.2 * params.balance.wall_speed * weight(&instance.dummies[0].creature);
        let strikes = [None, wide_strike(10.0)];
        meet(&mut instance, &strikes, &[guard(push), None]);
        assert!(!instance.dummies[0].creature.balance.is_down());
        step(&mut instance, &Actions::new(), &params);
        let balance = &instance.dummies[0].creature.balance;
        assert_eq!(balance.is_down(), falls, "{scene}: {balance:?}");
    }
}

/// In `brink`: the first steps it to the edge, and the second carries it over and down
/// four blocks. It falls at the wall, whose face is at 24, and gets up in the pit.
#[test]
fn two_hits_send_a_dummy_over_the_edge_and_into_the_wall() {
    assets::init();
    let params = Params::for_tests();
    let scene = test_scenes::get("brink");
    let mut instance = Instance::starting_in(scene, &params);
    step(&mut instance, &Actions::new(), &params);
    let gravity = params.movement.gravity;
    let body = Stability::of(&instance.dummies[0].creature, gravity);
    // Each carries it a block and a half.
    let push = 1.5 * body.omega * body.weight;
    let mut hit = || {
        hit_with(&mut instance, &[pushing_strike(1.0, push), None]);
        let mut fell = false;
        for _ in 0..200 {
            step(&mut instance, &Actions::new(), &params);
            fell |= instance.dummies[0].creature.balance.is_down();
        }
        let dummy = &instance.dummies[0].creature;
        assert_eq!(dummy.balance, Balance::default());
        (dummy.movement.position, fell)
    };
    let (place, fell) = hit();
    assert!(place.abs_diff_eq(vec2(19.5, 12.0), 1e-3), "{place}");
    assert!(!fell);
    let (place, fell) = hit();
    assert_eq!(place.y, 16.0);
    assert!((20.0..=22.0).contains(&place.x), "{place}");
    assert!(fell);
}

/// `pen` with a dummy that doesn't swing. The player is where it starts, near the wall, or has
/// walked past the dummy to the ledge. The two face each other.
fn in_pen(near_the_ledge: bool, params: &Params) -> Instance {
    let mut instance = Instance::starting_in(test_scenes::get("pen"), params);
    instance.dummies[0].swings_every = None;
    if near_the_ledge {
        let player = &mut instance.player.creature;
        player.movement.position.x = 11.0;
        player.face(Facing::Left);
        instance.dummies[0].creature.face(Facing::Right);
    }
    step(&mut instance, &Actions::new(), params);
    instance
}

/// The question of `pen`, with pushes made in the test, so that tuning the axe breaks none of
/// it. A wall close behind makes a fall, and a ledge a drop into the pit. One hit is enough for
/// the player at either end. The dummy starts between them, and a swing, a parry, a swing and a
/// parry take it to the end that the player isn't at.
#[test]
fn a_hit_or_a_parry_in_pen_ends_at_the_wall_or_in_the_pit() {
    assets::init();
    let params = Params::for_tests();
    // Once all is at rest: where this one is, and whether it fell.
    let rest = |instance: &mut Instance, which: usize| {
        let mut fell = false;
        for _ in 0..200 {
            step(instance, &Actions::new(), &params);
            fell |= instance.creatures().nth(which).unwrap().balance.is_down();
        }
        let creature = instance.creatures().nth(which).unwrap();
        assert_eq!(creature.balance, Balance::default());
        (creature.movement.position, fell)
    };
    let at_the_wall = |(at, fell): (Vec2, bool)| fell && at.y == 12.0 && (2.0..4.0).contains(&at.x);
    let in_the_pit = |(at, _): (Vec2, bool)| at.y == 16.0 && (12.0..=14.0).contains(&at.x);

    for near_the_ledge in [false, true] {
        let mut instance = in_pen(near_the_ledge, &params);
        let gravity = params.movement.gravity;
        let body = Stability::of(&instance.player.creature, gravity);
        // What carries a body this far, in blocks.
        let push = |blocks: f32| blocks * body.omega * body.weight;
        hit_with(&mut instance, &[None, pushing_strike(1.0, push(1.5))]);
        let mut end = rest(&mut instance, 0);
        let is_there = if near_the_ledge {
            in_the_pit(end)
        } else {
            at_the_wall(end)
        };
        assert!(is_there, "the player: {end:?}");

        let mut instance = in_pen(near_the_ledge, &params);
        for _ in 0..2 {
            hit_with(&mut instance, &[pushing_strike(1.0, push(1.5)), None]);
            end = rest(&mut instance, 1);
            assert!(!at_the_wall(end) && !in_the_pit(end), "too soon: {end:?}");
            let strikes = [None, wide_strike(1.0)];
            meet(&mut instance, &strikes, &[guard(push(1.32)), None]);
            end = rest(&mut instance, 1);
        }
        let is_there = if near_the_ledge {
            at_the_wall(end)
        } else {
            in_the_pit(end)
        };
        assert!(is_there, "the dummy: {end:?}");
        assert_eq!(instance.player.creature.hp, 100.0);
    }
}

/// Goes on until this creature is up again, and gives how many ticks that took.
fn until_up(instance: &mut Instance, which: usize, params: &Params) -> u32 {
    let mut ticks = 0;
    while instance.creatures().nth(which).unwrap().balance.is_down() {
        step(instance, &Actions::new(), params);
        ticks += 1;
        assert!(ticks < 300, "it never gets up");
    }
    ticks
}

/// Both hits still show in the tick that they land in, and no tick later. So hard a
/// push makes a fall whatever the `reach` of a move.
#[test]
fn in_a_trade_both_fall_and_lose_their_moves_a_tick_later() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = with_a_dummy(vec2(18.0, 12.0), &params);
    step(&mut instance, &Actions::new(), &params);
    in_a_move(&mut instance.player.creature);
    in_a_move(&mut instance.dummies[0].creature);
    let strike = pushing_strike(1.0, 1000.0);
    hit_with(&mut instance, &[strike, strike]);
    assert!(instance.creatures().all(|one| one.balance.is_down()));
    assert_eq!(has_hit(&instance.player.creature), [1]);
    assert_eq!(has_hit(&instance.dummies[0].creature), [0]);
    step(&mut instance, &Actions::new(), &params);
    assert!(instance.creatures().all(|one| one.current_move.is_none()));
}

/// It has none until it is up, and then all of it. The player has 1 left, and
/// only falls if it is pushed.
#[test]
fn a_dummy_out_of_hp_falls_and_gets_up_with_all_of_it() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = with_a_dummy(vec2(18.0, 12.0), &params);
    instance.dummies[0].creature.max_hp = 70.0;
    step(&mut instance, &Actions::new(), &params);
    let deadly = wide_strike(500.0);
    hit_with(&mut instance, &[deadly, deadly]);
    assert_eq!(hps(&instance), [1.0, 0.0]);
    assert_eq!(instance.player.creature.balance, Balance::default());
    let mut states = Vec::new();
    while instance.dummies[0].creature.balance.is_down() {
        assert_eq!(hps(&instance), [1.0, 0.0]);
        states.push(instance.dummies[0].creature.balance.state);
        step(&mut instance, &Actions::new(), &params);
        assert!(states.len() < 300, "it never gets up");
    }
    // It doesn't fall again for having none while it gets up.
    let gets_up = |state: &BalanceState| matches!(state, BalanceState::GettingUp { .. });
    let first = states.iter().position(gets_up).unwrap();
    assert!(states[first..].iter().all(gets_up));
    assert_eq!(states.len() - first, params.fall.get_up as usize - 1);
    assert_eq!(hps(&instance), [1.0, 70.0]);
    let dummy = &instance.dummies[0].creature;
    assert_eq!(dummy.balance, Balance::default());
}

#[test]
fn a_dummy_that_falls_with_hp_left_keeps_what_it_has() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = with_a_dummy(vec2(18.0, 12.0), &params);
    step(&mut instance, &Actions::new(), &params);
    hit_with(&mut instance, &[pushing_strike(30.0, 1000.0), None]);
    assert!(instance.dummies[0].creature.balance.is_down());
    until_up(&mut instance, 1, &params);
    assert_eq!(hps(&instance), [100.0, 70.0]);
}

/// As it lies, and as it gets up: the hit takes `hp`, moves the body and starts its fall
/// again. One that pushes nothing does too.
#[test]
fn a_hit_on_a_creature_that_is_down_keeps_it_down() {
    assets::init();
    let params = Params::for_tests();
    let wait = params.fall.wait;
    type IsNow = fn(&BalanceState) -> bool;
    let lies: IsNow = |state| *state == BalanceState::Falling { left: 1 };
    let gets_up: IsNow = |state| matches!(state, BalanceState::GettingUp { left: 1 });
    for is_now in [lies, gets_up] {
        for push in [600.0, 0.0] {
            let mut instance = with_a_dummy(vec2(18.0, 12.0), &params);
            step(&mut instance, &Actions::new(), &params);
            hit_with(&mut instance, &[pushing_strike(30.0, 1000.0), None]);
            while !is_now(&instance.dummies[0].creature.balance.state) {
                step(&mut instance, &Actions::new(), &params);
                assert!(instance.tick < 300, "it never gets up");
            }
            // As low as a body that lies.
            let low = pushing_strike(30.0, push).map(|strike| Strike {
                from: edge(0.0, 14.0),
                to: edge(40.0, 14.0),
                ..strike
            });
            hit_with(&mut instance, &[low, None]);
            let dummy = &instance.dummies[0].creature;
            assert_eq!(dummy.hp, 40.0);
            assert_eq!(dummy.balance.state, BalanceState::Falling { left: wait });
            let from = dummy.movement.position;
            let ticks = until_up(&mut instance, 1, &params);
            assert!(ticks > wait + params.fall.get_up, "{ticks}");
            let to = instance.dummies[0].creature.movement.position;
            // Further with a push, and the way of it.
            assert_eq!(to.x > from.x + 0.1, push > 0.0, "{from} {to}");
        }
    }
}

/// Everybody falls, lies and gets up, some are hit again on the way, and one falls at a
/// wall.
#[test]
fn the_same_falls_give_the_same_digests() {
    assets::init();
    let params = Params::for_tests();
    let run = || {
        let mut instance = Instance::starting_in(test_scenes::get("wall"), &params);
        for x in [8.0, 20.0] {
            let mut others = with_a_dummy(vec2(x, 12.0), &params).dummies;
            instance.dummies.append(&mut others);
        }
        step(&mut instance, &Actions::new(), &params);
        let mut digests = Vec::new();
        let mut were_down = [false; 3];
        for tick in 0..200 {
            if [0, 25, 60].contains(&tick) {
                let strikes = [2000.0, 1600.0, 200.0].map(|push| pushing_strike(1.0, push));
                hit_with(&mut instance, &strikes);
            }
            step(&mut instance, &Actions::new(), &params);
            for (was, creature) in were_down.iter_mut().zip(instance.creatures()) {
                *was |= creature.balance.is_down();
            }
            digests.push(instance.digest());
        }
        assert_eq!(were_down, [true; 3]);
        assert!(instance.creatures().all(|creature| creature.can_act()));
        digests
    };
    assert_eq!(run(), run());
}

/// Three that one swing knocks down, with the hits of two more on them, in every order,
/// from the hit until they are up.
#[test]
fn creatures_that_fall_together_fall_the_same_in_any_order() {
    assets::init();
    let params = Params::for_tests();
    let dummies = [("a", 14.0, 0.2), ("b", 20.0, 6.6), ("c", 26.0, 61.4)];
    let orders = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let mut ends = orders.map(|order| {
        let mut instance = Instance::starting_in(test_scenes::get("flat"), &params);
        let mut strikes = vec![pushing_strike(1.0, 1200.0)];
        for (name, x, push) in order.map(|i| dummies[i]) {
            let mut dummy = with_a_dummy(vec2(x, 12.0), &params).dummies.remove(0);
            dummy.creature.name = name.to_string();
            instance.dummies.push(dummy);
            strikes.push(pushing_strike(1.0, push));
        }
        step(&mut instance, &Actions::new(), &params);
        hit_with(&mut instance, &strikes);
        let mut states = Vec::new();
        while instance
            .creatures()
            .any(|creature| creature.balance.is_down())
        {
            step(&mut instance, &Actions::new(), &params);
            let mut dummies = instance.dummies.clone();
            dummies.sort_by(|a, b| a.creature.name.cmp(&b.creature.name));
            states.push(dummies);
            assert!(states.len() < 300, "they never get up");
        }
        states
    });
    let (first, others) = ends.split_first_mut().unwrap();
    assert!(first.len() > 40);
    assert!(others.iter().all(|end| end == first));
}

/// Two that go to one end and one to the other, through each other, in two orders.
#[test]
fn creatures_that_crawl_do_the_same_in_any_order() {
    assets::init();
    let params = Params::for_tests();
    let mut ends = [[0, 1, 2], [2, 0, 1]].map(|order| {
        let mut instance = Instance::starting_in(test_scenes::get("crawl"), &params);
        let lying = instance.dummies.remove(0);
        for i in order {
            let mut dummy = lying.clone();
            dummy.creature.name = i.to_string();
            let Some(Fallen::Limp(limp)) = &mut dummy.creature.fallen else {
                panic!("it isn't limp");
            };
            let by = [0.0, -3.0, -9.0][i];
            limp.points.iter_mut().for_each(|point| point.at.x += by);
            instance.dummies.push(dummy);
        }
        let mut states = Vec::new();
        for _ in 0..400 {
            step(&mut instance, &Actions::new(), &params);
            let mut dummies = instance.dummies.clone();
            dummies.sort_by(|a, b| a.creature.name.cmp(&b.creature.name));
            states.push(dummies);
        }
        states
    });
    let (first, others) = ends.split_first_mut().unwrap();
    let last = first.last().unwrap();
    let xs: Vec<f32> = last
        .iter()
        .map(|dummy| dummy.creature.movement.position.x)
        .collect();
    assert_eq!(xs, [32.0, 32.0, 10.0]);
    assert!(others[0] == *first);
}

/// In every scene with a wall, a ledge or a roof where the player starts on their feet, both
/// ways, with an axe to swing at nothing.
#[test]
fn only_a_missed_swing_costs_balance() {
    assets::init();
    let params = Params::for_tests();
    let actions = |direction, vertical| Actions {
        direction,
        vertical,
        ..Actions::new()
    };
    use Direction::{Down, Left, None as Still, Right, Up};
    let script = [
        (actions(Right, Still), 40),
        (actions(Left, Still), 25),
        (actions(Right, Up), 90),
        (actions(Still, Still), 20),
        (actions(Left, Down), 30),
        (actions(Left, Up), 70),
        (actions(Still, Down), 10),
    ];
    let scenes = test_scenes::TEST_SCENES.iter();
    for scene in scenes.filter(|scene| !scene.starts_down) {
        for strikes in [false, true] {
            let mut instance = Instance::in_test_scene(scene, &params);
            instance.dummies.clear();
            for (held, ticks) in &script {
                for tick in 0..*ticks {
                    let asked = Actions {
                        strike: strikes && tick % 9 == 0,
                        ..held.clone()
                    };
                    step(&mut instance, &asked, &params);
                    let player = &mut instance.player.creature;
                    if is_at_the_end_of_active(player) {
                        // It hit nothing. That is all it can cost, so go on as if it hadn't.
                        player.balance = Balance::default();
                        player.kinematics.leg_set.footing = None;
                    }
                    assert_eq!(player.balance, Balance::default(), "{}", scene.name);
                    assert_eq!(player.kinematics.flinch, 0.0);
                    assert_eq!(player.kinematics.leg_set.footing, None);
                }
            }
        }
    }
}

/// The tick in which a strike that has hit nothing is a miss.
fn is_at_the_end_of_active(creature: &Creature) -> bool {
    creature.current_move.as_ref().is_some_and(|current| {
        let phase = |tick| current.schedule().phase(tick);
        phase(current.tick) == Phase::Active && phase(current.tick + 1) != Phase::Active
    })
}

/// Added up in another order, these three round to another sum, of `hp` and of push. One
/// of the dummies parries what comes from its front.
#[test]
fn the_order_of_the_creatures_doesnt_matter() {
    assert_ne!((0.1_f32 + 3.3) + 30.7, (30.7_f32 + 3.3) + 0.1);
    assets::init();
    let params = Params::for_tests();
    let dummies = [("a", 14.0, 0.2), ("b", 20.0, 6.6), ("c", 26.0, 61.4)];
    let orders = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let ends = orders.map(|order| {
        let mut instance = Instance::starting_in(test_scenes::get("flat"), &params);
        let mut strikes = vec![pushing_strike(12.3, 400.0)];
        let mut guards = vec![None];
        in_a_move(&mut instance.player.creature);
        for (name, x, damage) in order.map(|i| dummies[i]) {
            let mut dummy = with_a_dummy(vec2(x, 12.0), &params).dummies.remove(0);
            dummy.creature.name = name.to_string();
            in_a_move(&mut dummy.creature);
            instance.dummies.push(dummy);
            strikes.push(pushing_strike(damage, damage));
            guards.push(holding_guard(0.7, 90).filter(|_| name == "b"));
        }
        meet(&mut instance, &strikes, &guards);

        // By name, since a place is another creature in each order.
        let creatures: Vec<&Creature> = instance.creatures().collect();
        let mut ends: Vec<(String, u32, String, Vec<String>)> = creatures
            .iter()
            .map(|creature| {
                let current = creature.current_move.as_ref().unwrap();
                let name = |i: usize| &creatures[i].name;
                let hits = current.hits.iter();
                let hits = hits.map(|hit| format!("hit {} {:?}", name(hit.creature), hit.part));
                let met = current.met.iter();
                let met = met.map(|met| format!("met {} {:?}", name(met.creature), met.result));
                let mut blows: Vec<String> = hits.chain(met).collect();
                blows.sort();
                // Its text tells any two numbers apart.
                let balance = format!("{:?} {}", creature.balance, current.is_parried);
                let hp = creature.hp.to_bits();
                (creature.name.clone(), hp, balance, blows)
            })
            .collect();
        ends.sort();
        ends
    });
    for end in &ends {
        assert_eq!(end, &ends[0]);
        // Each met the three others, and "b" parried two of them.
        let count = |blows: &[String], what| blows.iter().filter(|b| b.starts_with(what)).count();
        let counts = end
            .iter()
            .map(|(_, _, _, blows)| ["hit", "met"].map(|w| count(blows, w)));
        let counts: Vec<[usize; 2]> = counts.collect();
        assert_eq!(counts, [[2, 0], [2, 0], [3, 3], [3, 0]], "{end:?}");
    }
}

/// What a hit of the axe's strike takes, by the files.
fn axes_damage() -> f32 {
    axes_strike().0
}

fn axe() -> &'static WeaponType {
    match &assets::items::get("test:iron_axe").unwrap().item_type {
        ItemType::Weapon(axe) => axe,
        _ => panic!("the axe isn't a weapon"),
    }
}

/// The first strike of the axe's moveset, and its first parry.
fn axes_moves() -> [&'static str; 2] {
    let moveset = assets::movesets::get(axe().moveset.as_ref().unwrap()).unwrap();
    [&moveset.strikes[0], &moveset.parries[0]]
}

/// The `damage`, the `own_push` and the `push` of the axe's strike, times its weight.
fn axes_strike() -> (f32, f32, f32) {
    let strike = assets::moves::get(axes_moves()[0]).unwrap();
    let weight = axe().weight_index;
    match strike.kind {
        MoveKind::Strike {
            damage, own_push, ..
        } => (damage * weight, own_push * weight, strike.push * weight),
        MoveKind::Parry { .. } => panic!("the axe's strike is a parry"),
    }
}

/// The axe's parry, before its first tick.
fn axes_parry() -> CurrentMove {
    CurrentMove::new(axes_moves()[1], axe().weight_index)
}

/// `flat`, with the player in the middle of it, facing this way with the axe in its
/// stance.
fn ready(facing: Facing, params: &Params) -> Instance {
    let mut instance = Instance::starting_in(test_scenes::get("flat"), params);
    let player = &mut instance.player.creature;
    player.movement.position = vec2(18.0, 12.0);
    player.face(facing);
    player.stand();
    instance
}

/// Where a dummy's corner has to be for its torso to be in the way of the player's
/// swing. It comes from a swing at nothing, so tuning the axe moves the dummy too.
fn in_the_way(facing: Facing, params: &Params) -> Vec2 {
    let mut instance = ready(facing, params);
    let strike = Actions {
        strike: true,
        ..Actions::new()
    };
    step(&mut instance, &strike, params);
    let mut swept = Vec::new();
    while let Some(current) = &instance.player.creature.current_move {
        swept = current.swept.clone();
        step(&mut instance, &Actions::new(), params);
    }
    let dummy = with_a_dummy(vec2(0.0, 12.0), params).dummies.remove(0);
    let torso = dummy
        .creature
        .parts()
        .into_iter()
        .find_map(|drawn| match drawn {
            Drawn::Part(part) if part.which == BodyPart::Torso => Some(part.centre),
            _ => None,
        })
        .unwrap();
    let height = |point: &Vec2| (point.y - 12.0 - torso.y).abs();
    let point = swept
        .windows(2)
        .flat_map(|places| places[0].way(&places[1]))
        .flat_map(|place| {
            let [near, far] = place.ends();
            (0..=10).map(move |i| near.lerp(far, i as f32 / 10.0))
        })
        .min_by(|a, b| height(a).total_cmp(&height(b)))
        .unwrap();
    vec2(point.x - torso.x, 12.0)
}

/// One swing after another. Beside the dummy that is in the way there is one behind
/// the player's back, and one in the same place in another scene. A hit pushes the
/// dummy, so it is put back between the two.
#[test]
fn a_swing_hits_the_dummy_in_its_way_once() {
    assets::init();
    let params = Params::for_tests();
    let damage = axes_damage();
    for facing in [Facing::Right, Facing::Left] {
        let place = in_the_way(facing, &params);
        let mut instance = ready(facing, &params);
        let other = test_scenes::get("flat").unwrap().scene();
        instance.environment.worlds[0].scenes.push(other);
        let behind = vec2(18.0 - 6.0 * facing.sign(), 12.0);
        for (start, scene) in [(place, 0), (behind, 0), (place, 1)] {
            let mut dummy = with_a_dummy(start, &params).dummies.remove(0);
            dummy.creature.scene = scene;
            // Enough for two hits, whatever the axe does.
            dummy.creature.hp = 3.0 * damage + 1.0;
            instance.dummies.push(dummy);
        }
        let start = instance.dummies[0].clone();
        let whole = start.creature.hp;
        let mut expected = whole;
        for swing in 1..=2 {
            instance.dummies[0] = start.clone();
            instance.dummies[0].creature.hp = expected;
            let mut hits = 0;
            let mut asked = Actions {
                strike: true,
                ..Actions::new()
            };
            loop {
                step(&mut instance, &asked, &params);
                asked.strike = false;
                let Some(current) = &instance.player.creature.current_move else {
                    break;
                };
                let new = current.hits.iter().filter(|hit| hit.tick == current.tick);
                let new = new.count();
                hits += new;
                expected -= new as f32 * damage;
                let hp = hps(&instance);
                assert_eq!(hp[1], expected, "{facing:?}, swing {swing}");
                assert_eq!((hp[2], hp[3]), (whole, whole));
            }
            assert_eq!(hits, 1, "{facing:?}, swing {swing}");
        }
        assert_eq!(instance.player.creature.hp, 100.0);
    }
}

/// The dummy stands where the player did, and the other way round.
#[test]
fn a_dummys_swing_hits_the_player() {
    assets::init();
    let params = Params::for_tests();
    let place = in_the_way(Facing::Left, &params);
    let mut instance = with_a_dummy(vec2(18.0, 12.0), &params);
    instance.player.creature.movement.position = place;
    let dummy = &mut instance.dummies[0].creature;
    dummy.hold(Some(HeldWeapon::OneHand("test:iron_axe".to_string())));
    dummy.stand();
    dummy.actions.strike = true;
    step(&mut instance, &Actions::new(), &params);
    instance.dummies[0].creature.actions.strike = false;
    while instance.dummies[0].creature.is_in_a_move() {
        step(&mut instance, &Actions::new(), &params);
    }
    let left = (100.0 - axes_damage()).max(1.0);
    assert_eq!(hps(&instance), [left, 100.0]);
    assert_eq!(has_hit(&instance.dummies[0].creature), [0]);
}

/// In `duel`, with the player out of its reach. A longer swing, or a miss that makes it
/// stumble, can cost it a beat but never shifts one. The player is behind its back in every
/// tick but those in which a swing can start, so one that turned in any other would show.
#[test]
fn the_swinging_dummy_starts_a_swing_on_every_beat_it_can() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = Instance::starting_in(test_scenes::get("duel"), &params);
    let every = instance.dummies[0].swings_every.unwrap();
    use Facing::{Left, Right};
    let sides = [Right, Right, Left, Left, Right];
    let mut started_in = Vec::new();
    while instance.tick < sides.len() as u64 * every {
        let next = instance.tick + 1;
        let dummy = &instance.dummies[0].creature;
        let could_act = dummy.can_act();
        let before = dummy.facing;
        let side = if next.is_multiple_of(every) {
            sides[(next / every) as usize - 1].sign()
        } else {
            -before.sign()
        };
        let x = dummy.movement.position.x + 50.0 * side;
        instance.player.creature.movement.position.x = x;
        step(&mut instance, &Actions::new(), &params);
        let tick = instance.tick;
        let dummy = &instance.dummies[0].creature;
        let current = dummy.current_move.as_ref();
        let starts = current.is_some_and(|current| current.tick == 1);
        assert_eq!(starts, tick.is_multiple_of(every) && could_act, "{tick}");
        if starts {
            assert_eq!(dummy.facing.sign(), side, "{tick}");
            started_in.push(tick);
        } else {
            assert_eq!(dummy.facing, before, "{tick}");
        }
    }
    assert_eq!(started_in[0], every);
    assert!(started_in.len() > 1, "{started_in:?}");
}

/// The player crosses its middle in the very tick of the press. Where both are as the tick
/// begins counts, so it turns to the side that the player comes from.
#[test]
fn the_swinging_dummy_turns_to_where_the_player_was() {
    assets::init();
    let params = Params::for_tests();
    for (from, away, direction) in [
        (Facing::Right, Facing::Left, Direction::Left),
        (Facing::Left, Facing::Right, Direction::Right),
    ] {
        let mut instance = Instance::starting_in(test_scenes::get("duel"), &params);
        let every = instance.dummies[0].swings_every.unwrap();
        while instance.tick < every - 1 {
            step(&mut instance, &Actions::new(), &params);
        }
        let dummy = &mut instance.dummies[0].creature;
        dummy.face(away);
        let middle = dummy.movement.position.x;
        instance.player.creature.movement.position.x = middle + 0.01 * from.sign();
        let walk = Actions {
            direction,
            ..Actions::new()
        };
        step(&mut instance, &walk, &params);
        let dummy = &instance.dummies[0].creature;
        let side = dummy.side_of(&instance.player.creature);
        assert_eq!(side, Some(away), "it has crossed");
        assert_eq!(dummy.facing, from);
    }
}

/// The question of `duel`. The player stands where the dummy's swing goes, on either side
/// of it.
#[test]
fn the_swinging_dummy_hits_a_player_in_its_way() {
    assets::init();
    let params = Params::for_tests();
    for facing in [Facing::Left, Facing::Right] {
        let from_attacker = in_the_way(facing, &params).x - 18.0;
        let mut instance = Instance::starting_in(test_scenes::get("duel"), &params);
        let dummy = &instance.dummies[0];
        let every = dummy.swings_every.unwrap();
        let start = dummy.creature.movement.position.x + from_attacker;
        instance.player.creature.movement.position.x = start;
        while instance.tick < every {
            assert_eq!(hps(&instance), [100.0, 100.0]);
            step(&mut instance, &Actions::new(), &params);
        }
        assert_eq!(instance.dummies[0].creature.facing, facing);
        while instance.dummies[0].creature.is_in_a_move() {
            step(&mut instance, &Actions::new(), &params);
        }
        let left = (100.0 - axes_damage()).max(1.0);
        assert_eq!(hps(&instance), [left, 100.0]);
        assert_eq!(has_hit(&instance.dummies[0].creature), [0]);
        let push = axes_strike().2 * facing.sign();
        let moved = instance.player.creature.movement.position.x - start;
        let as_pushed = if push == 0.0 {
            moved == 0.0
        } else {
            moved * push > 0.0
        };
        assert!(as_pushed, "moved {moved} by a push of {push}");
    }
}

/// `duel` a tick before the dummy starts its first swing, with the player on this side of
/// it, facing it from where the swing goes.
fn before_the_swing(facing: Facing, params: &Params) -> Instance {
    let dummy_faces = match facing {
        Facing::Left => Facing::Right,
        Facing::Right => Facing::Left,
    };
    let from_attacker = in_the_way(dummy_faces, params).x - 18.0;
    let mut instance = Instance::starting_in(test_scenes::get("duel"), params);
    let dummy = &instance.dummies[0];
    let every = dummy.swings_every.unwrap();
    let start = dummy.creature.movement.position.x + from_attacker;
    let player = &mut instance.player.creature;
    player.movement.position.x = start;
    player.face(facing);
    player.stand();
    // Time to come to rest in.
    instance.tick = every - 11;
    for _ in 0..10 {
        step(&mut instance, &Actions::new(), params);
    }
    instance
}

fn axes_parry_press() -> Actions {
    Actions {
        parry: true,
        ..Actions::new()
    }
}

/// The tick in which the dummy's swing hits a player who does nothing.
fn tick_of_the_blow(facing: Facing, params: &Params) -> u64 {
    let mut instance = before_the_swing(facing, params);
    loop {
        step(&mut instance, &Actions::new(), params);
        let swing = instance.dummies[0].creature.current_move.as_ref();
        if !swing.expect("it hits").hits.is_empty() {
            return instance.tick;
        }
    }
}

/// What the rules have to say of the dummy's swing in this tick of the axe's parry, for a
/// player who faces it.
fn expected_result(tick: u32) -> ParryResult {
    let [strike, parry] = axes_moves().map(|key| &assets::moves::get(key).unwrap().kind);
    let (MoveKind::Strike { line, .. }, MoveKind::Parry { lines, .. }) = (strike, parry) else {
        panic!("a strike and a parry change places");
    };
    if !axes_parry().schedule().works(tick) {
        ParryResult::NotWorking
    } else if !lines.contains(line) {
        ParryResult::LineNotCovered
    } else {
        ParryResult::Parried
    }
}

/// Every tick of it, by the files, each met by the dummy's swing: so the first and the last
/// in which it works, and the ones just outside them. The parry is put in that tick as the
/// blow comes, so that how its poses move the body doesn't matter.
#[test]
fn the_axes_parry_works_from_its_first_working_tick_to_its_last() {
    assets::init();
    let params = Params::for_tests();
    for facing in [Facing::Right, Facing::Left] {
        let blow = tick_of_the_blow(facing, &params);
        let end = axes_parry().schedule().end();
        let mut working = Vec::new();
        for tick in 1..=end {
            let mut instance = before_the_swing(facing, &params);
            while instance.tick < blow - 1 {
                step(&mut instance, &Actions::new(), &params);
            }
            if tick > 1 {
                let mut parry = axes_parry();
                parry.tick = tick - 1;
                instance.player.creature.current_move = Some(parry);
                step(&mut instance, &Actions::new(), &params);
            } else {
                step(&mut instance, &axes_parry_press(), &params);
            }
            let expected = expected_result(tick);
            let player = &instance.player.creature;
            assert_eq!(has_met(player), [(1, expected)], "{facing:?}, tick {tick}");
            let is_hit = expected != ParryResult::Parried;
            let left = if is_hit { 100.0 - axes_damage() } else { 100.0 };
            assert_eq!(player.hp, left.max(1.0));
            let dummy = &instance.dummies[0].creature;
            assert_eq!(is_parried(dummy), !is_hit);
            assert_eq!(!has_hit(dummy).is_empty(), is_hit);
            if expected != ParryResult::NotWorking {
                working.push(tick);
            }
        }
        // One stretch of ticks: the ones just outside it were tried too.
        let (first, last) = (working[0], *working.last().unwrap());
        assert_eq!(working, (first..=last).collect::<Vec<_>>());
    }
}

/// With the button, in each tick from too early to too late. A parry that has met nothing
/// is over by then, or the pose took the body out of the way.
#[test]
fn a_parry_pressed_just_before_the_blow_stops_it() {
    assets::init();
    let params = Params::for_tests();
    let schedule = axes_parry().schedule();
    let (end, push) = (schedule.end(), schedule.push());
    for facing in [Facing::Right, Facing::Left] {
        let blow = tick_of_the_blow(facing, &params);
        let mut met_in = Vec::new();
        for press in blow - u64::from(end) - 1..=blow {
            let mut instance = before_the_swing(facing, &params);
            if press <= instance.tick {
                // The swing is shorter than the parry.
                continue;
            }
            let start = instance.dummies[0].creature.movement.position.x;
            let mut met = None;
            let mut dummy_was_parried = false;
            for _ in 0..end + 200 {
                let asked = if instance.tick + 1 == press {
                    axes_parry_press()
                } else {
                    Actions::new()
                };
                step(&mut instance, &asked, &params);
                let current = instance.player.creature.current_move.as_ref();
                let first = current.and_then(|current| current.met.first().copied());
                met = met.or(first);
                let dummy = &instance.dummies[0].creature;
                let swing = dummy.current_move.as_ref();
                dummy_was_parried |= swing.is_some_and(|swing| swing.is_parried);
                if dummy.can_act() && dummy.balance.is_at_rest() && instance.tick > blow {
                    break;
                }
            }
            let Some(met) = met else {
                continue;
            };
            assert_eq!(met.creature, 1);
            assert_eq!(met.result, expected_result(met.tick), "{facing:?}, {press}");
            met_in.push(met.result);
            let is_parried = met.result == ParryResult::Parried;
            assert_eq!(dummy_was_parried, is_parried);
            let hp = instance.player.creature.hp;
            if is_parried {
                assert_eq!(hp, 100.0);
                let moved = instance.dummies[0].creature.movement.position.x - start;
                assert_eq!(moved * facing.sign() > 0.0, push > 0.0, "{moved}");
            } else {
                assert_eq!(hp, (100.0 - axes_damage()).max(1.0));
            }
        }
        // Some press does it, unless the files leave the strike's line out.
        let can_parry = (1..=end).any(|tick| expected_result(tick) == ParryResult::Parried);
        let has_parried = met_in.contains(&ParryResult::Parried);
        assert_eq!(has_parried, can_parry, "{met_in:?}");
    }
}

/// The rules go by the way it faces, which is new at once, and not by its body, which is
/// still on its way round.
#[test]
fn a_parry_pressed_in_the_tick_of_a_turn_works_at_once() {
    assets::init();
    let params = Params::for_tests();
    let schedule = axes_parry().schedule();
    let works = (1..).find(|&tick| schedule.works(tick)).unwrap();
    assert!(works < params.poses.turn);
    for facing in [Facing::Right, Facing::Left] {
        let blow = tick_of_the_blow(facing, &params);
        let mut instance = before_the_swing(facing, &params);
        instance.player.creature.face(facing.other());
        while instance.tick < blow - u64::from(works) {
            step(&mut instance, &Actions::new(), &params);
        }
        let direction = match facing {
            Facing::Left => Direction::Left,
            Facing::Right => Direction::Right,
        };
        let press = Actions {
            direction,
            ..axes_parry_press()
        };
        step(&mut instance, &press, &params);
        while has_met(&instance.player.creature).is_empty() {
            assert!(instance.player.creature.is_in_a_move(), "it meets nothing");
            step(&mut instance, &Actions::new(), &params);
        }
        let player = &instance.player.creature;
        assert_eq!(has_met(player), [(1, ParryResult::Parried)]);
        assert!(player.kinematics.turn.tick > 0, "the turn is over");
        assert_eq!(player.hp, 100.0);
        while instance.player.creature.kinematics.turn.tick > 0 {
            step(&mut instance, &Actions::new(), &params);
        }
        assert!(instance.player.creature.is_in_a_move());
    }
}

/// The sword has the shortest `startup`. Its edge goes where that of a creature does which
/// faced this way all along.
#[test]
fn a_strike_pressed_in_the_tick_of_a_turn_sweeps_as_any_other() {
    assets::init();
    let params = Params::for_tests();
    for (facing, direction) in [
        (Facing::Right, Direction::Right),
        (Facing::Left, Direction::Left),
    ] {
        let swept = [facing, facing.other()].map(|from| {
            let mut instance = with_a_dummy(vec2(30.0, 12.0), &params);
            let sword = Actions {
                pick: Some(1),
                ..Actions::new()
            };
            step(&mut instance, &sword, &params);
            instance.player.creature.face(from);
            instance.player.creature.stand();
            let press = Actions {
                direction: direction.clone(),
                strike: true,
                ..Actions::new()
            };
            step(&mut instance, &press, &params);
            while !is_at_the_end_of_active(&instance.player.creature) {
                step(&mut instance, &Actions::new(), &params);
            }
            instance.player.creature.current_move.unwrap().swept
        });
        assert_eq!(swept[0].len(), 5);
        for (a, b) in swept[0].iter().zip(&swept[1]) {
            assert!(a.grip.abs_diff_eq(b.grip, 1e-4), "{a:?}, not {b:?}");
            assert!((a.angle - b.angle).abs() < 1e-4, "{a:?}, not {b:?}");
        }
    }
}

/// Counted from the blow: as long as the file says, or as its swing had left if that is more.
/// To the last tick of it any hit makes the dummy fall. If the files make it only step, it
/// goes on.
#[test]
fn the_axes_parry_holds_the_dummy_as_long_as_its_file_says() {
    assets::init();
    let params = Params::for_tests();
    let MoveKind::Parry { stumble, .. } = assets::moves::get(axes_moves()[1]).unwrap().kind else {
        panic!("the axe's parry is a strike");
    };
    let stumble = (stumble as f32 * axe().weight_index).round() as u32;
    for facing in [Facing::Right, Facing::Left] {
        let blow = tick_of_the_blow(facing, &params);
        let mut instance = before_the_swing(facing, &params);
        while instance.tick < blow - 1 {
            step(&mut instance, &Actions::new(), &params);
        }
        let mut parry = axes_parry();
        let works = (2..=parry.schedule().end()).find(|&tick| parry.schedule().works(tick));
        parry.tick = works.expect("a tick after the first") - 1;
        instance.player.creature.current_move = Some(parry);
        step(&mut instance, &Actions::new(), &params);

        let dummy = &instance.dummies[0].creature;
        let swing = dummy.current_move.as_ref().unwrap();
        let rest = swing.schedule().end() - swing.tick;
        let BalanceState::Stumbling { left } = dummy.balance.state else {
            assert!(dummy.balance.can_act(), "{:?}", dummy.balance);
            continue;
        };
        assert_eq!(left, stumble.max(rest), "{facing:?}");
        let mut last = dummy.clone();
        let mut ticks = 0;
        while !instance.dummies[0].creature.balance.can_act() {
            last = instance.dummies[0].creature.clone();
            step(&mut instance, &Actions::new(), &params);
            ticks += 1;
        }
        assert!(ticks >= left, "{facing:?}: {ticks}");
        let at = last.movement.position;
        let strike = pushing_strike(1.0, 0.1).map(|strike| Strike {
            from: edge(at.x - 2.0, at.y + 0.8),
            to: edge(at.x + 4.0, at.y + 0.8),
            ..strike
        });
        instance.dummies[0].creature = last;
        in_a_move(&mut instance.player.creature);
        hit_with(&mut instance, &[strike, None]);
        assert!(instance.dummies[0].creature.balance.is_down(), "{facing:?}");
    }
}

/// Once both are at rest again, a swing hits as it does without one.
#[test]
fn a_swing_after_a_parry_hits() {
    assets::init();
    let params = Params::for_tests();
    for facing in [Facing::Right, Facing::Left] {
        let blow = tick_of_the_blow(facing, &params);
        let place = |creature: &Creature| creature.movement.position.x;
        let mut instance = before_the_swing(facing, &params);
        let apart = place(&instance.player.creature) - place(&instance.dummies[0].creature);
        while instance.tick < blow - 1 {
            step(&mut instance, &Actions::new(), &params);
        }
        let mut parry = axes_parry();
        let end = parry.schedule().end();
        let works = (2..=end).find(|&tick| parry.schedule().works(tick));
        parry.tick = works.expect("a tick after the first") - 1;
        instance.player.creature.current_move = Some(parry);
        // Not to swing again.
        instance.dummies[0].swings_every = None;
        instance.dummies[0].creature.actions.strike = false;
        step(&mut instance, &Actions::new(), &params);
        let is_over = |one: &Creature| one.can_act() && one.balance == Balance::default();
        let mut ticks = 0;
        while !instance.creatures().all(is_over) {
            step(&mut instance, &Actions::new(), &params);
            ticks += 1;
            assert!(ticks < 10_000, "a stumble never ends");
        }

        let hp = instance.dummies[0].creature.hp;
        let x = place(&instance.dummies[0].creature) + apart;
        instance.player.creature.movement.position.x = x;
        let strike = Actions {
            strike: true,
            ..Actions::new()
        };
        step(&mut instance, &strike, &params);
        while instance.player.creature.is_in_a_move()
            && has_hit(&instance.player.creature).is_empty()
        {
            step(&mut instance, &Actions::new(), &params);
        }
        assert_eq!(has_hit(&instance.player.creature), [1]);
        assert_eq!(
            instance.dummies[0].creature.hp,
            (hp - axes_damage()).max(0.0)
        );
    }
}

/// Whatever the files say it costs: a step, or a stumble if the owner tunes it to be one.
/// It is never a fall.
#[test]
fn the_axes_miss_recovers() {
    assets::init();
    let params = Params::for_tests();
    let strike = Actions {
        strike: true,
        ..Actions::new()
    };
    for facing in [Facing::Right, Facing::Left] {
        let mut instance = ready(facing, &params);
        let start = instance.player.creature.movement.position.x;
        let body = Stability::of(&instance.player.creature, params.movement.gravity);
        let expected = axes_strike().1 / body.weight * facing.sign();
        step(&mut instance, &strike, &params);
        let end = instance.player.creature.current_move.as_ref();
        let end = end.unwrap().schedule().end();
        let mut has_missed = false;
        for _ in 0..end + 200 {
            let player = &instance.player.creature;
            if !has_missed {
                assert_eq!(player.movement.position.x, start);
                has_missed = is_at_the_end_of_active(player);
                let push = if has_missed { expected } else { 0.0 };
                assert!((player.balance.push - push).abs() < 1e-5);
            }
            assert!(!player.balance.is_down());
            step(&mut instance, &Actions::new(), &params);
        }
        assert!(has_missed);
        let player = &instance.player.creature;
        assert_eq!(player.balance, Balance::default());
        assert_eq!(player.kinematics.leg_set.footing, None);
        assert!(player.can_act());
        let moved = player.movement.position.x - start;
        assert!((moved - body.carries(expected)).abs() < 1e-3, "{moved}");
        step(&mut instance, &strike, &params);
        assert!(instance.player.creature.is_in_a_move());
    }
}

/// In each tick from the miss to the end of the swing, the least hit that makes a fall does
/// so whether its owner has just missed or not. The dummy behind the player's back faces
/// against the player, so its hit pushes against the miss.
#[test]
fn the_axes_miss_doesnt_soften_a_hit_from_the_front() {
    assets::init();
    let params = Params::for_tests();
    let strike = Actions {
        strike: true,
        ..Actions::new()
    };
    for facing in [Facing::Right, Facing::Left] {
        let mut instance = ready(facing, &params);
        let behind = vec2(18.0 - 6.0 * facing.sign(), 12.0);
        let mut dummy = with_a_dummy(behind, &params).dummies.remove(0);
        dummy.creature.face(facing.other());
        instance.dummies.push(dummy);
        step(&mut instance, &strike, &params);
        let schedule = instance.player.creature.current_move.as_ref();
        let end = schedule.unwrap().schedule().end();
        while !is_at_the_end_of_active(&instance.player.creature) {
            step(&mut instance, &Actions::new(), &params);
        }
        let miss = instance.player.creature.current_move.as_ref().unwrap().tick;
        let body = Stability::of(&instance.player.creature, params.movement.gravity);
        for tick in miss..=end {
            let player = instance.player.creature.clone();
            // A miss that the files make a stumble ends the move.
            let reach = player.current_move.as_ref().map_or(1.0, |current| {
                assert_eq!(current.tick, tick);
                current.schedule().reach(tick)
            });
            let least = body.omega * (body.feet + body.step * reach) * body.weight;
            for balance in [Balance::default(), player.balance] {
                instance.player.creature = player.clone();
                instance.player.creature.balance = balance;
                in_a_move(&mut instance.dummies[0].creature);
                hit_with(&mut instance, &[None, pushing_strike(1.0, least * 1.01)]);
                assert_eq!(has_hit(&instance.dummies[0].creature), [0]);
                let now = &instance.player.creature.balance;
                assert!(now.is_down(), "{facing:?} {tick}, {balance:?}");
            }
            instance.player.creature = player;
            step(&mut instance, &Actions::new(), &params);
        }
    }
}

/// It ends the move before the strikes are looked at. A miss would add its push.
#[test]
fn a_fall_at_a_wall_in_the_last_active_tick_isnt_a_miss() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = ready(Facing::Right, &params);
    let mut wall = test_scenes::get("wall").unwrap().scene();
    std::mem::swap(&mut instance.environment.worlds[0].scenes[0], &mut wall);
    // Its face is at 12.
    instance.player.creature.movement.position.x = 22.0;
    let mut asked = Actions {
        strike: true,
        ..Actions::new()
    };
    loop {
        let before = instance.player.creature.clone();
        step(&mut instance, &asked, &params);
        asked.strike = false;
        if is_at_the_end_of_active(&instance.player.creature) {
            // That tick again, with a push.
            instance.player.creature = before;
            break;
        }
    }
    instance.player.creature.balance.push = 10.0;
    step(&mut instance, &Actions::new(), &params);
    let player = &instance.player.creature;
    assert!(player.balance.is_down());
    assert_eq!((player.balance.push, &player.current_move), (0.0, &None));
}

fn press(strike: bool, parry: bool) -> Actions {
    Actions {
        strike,
        parry,
        ..Actions::new()
    }
}

/// `flat`, with the weapon of this hotbar slot in the player's hand.
fn armed(slot: usize, params: &Params) -> Instance {
    let mut instance = Instance::starting_in(test_scenes::get("flat"), params);
    let pick = Actions {
        pick: Some(slot),
        ..Actions::new()
    };
    step(&mut instance, &pick, params);
    instance
}

/// Runs the move that the player is in to its last tick.
fn finish_move(instance: &mut Instance, params: &Params) {
    while instance.player.creature.is_in_a_move() {
        step(instance, &Actions::new(), params);
    }
}

/// By its file and its weapon's weight, in the tick of the press and in no other.
#[test]
fn a_swing_and_a_parry_take_stamina_as_they_start() {
    assets::init();
    let params = Params::for_tests();
    for slot in [0, 1] {
        for actions in [press(true, false), press(false, true)] {
            let mut instance = armed(slot, &params);
            step(&mut instance, &actions, &params);
            let player = &instance.player.creature;
            let current = player.current_move.as_ref().unwrap();
            let file = assets::moves::get(&current.key).unwrap();
            let expected = 100.0 - file.cost * current.weight_index;
            assert!(expected < 100.0, "{slot}: it is free");
            assert_eq!(player.stamina, expected);
            finish_move(&mut instance, &params);
            assert_eq!(instance.player.creature.stamina, expected);
        }
    }
}

/// Then it takes what there is. At 0 the press is refused, for a strike and for a parry, and
/// stops nothing else.
#[test]
fn a_swing_works_with_any_stamina_left_and_not_at_0() {
    assets::init();
    let params = Params::for_tests();
    for actions in [press(true, false), press(false, true)] {
        let mut instance = armed(0, &params);
        instance.player.creature.stamina = 0.5;
        step(&mut instance, &actions, &params);
        assert!(instance.player.creature.is_in_a_move());
        assert_eq!(instance.player.creature.stamina, 0.0);
        assert!(!instance.player.creature.is_refused);
        // A press during a move is dropped, as with stamina left.
        step(&mut instance, &actions, &params);
        assert!(!instance.player.creature.is_refused);
        finish_move(&mut instance, &params);

        let with_a_jump = Actions {
            jump: true,
            ..actions.clone()
        };
        step(&mut instance, &with_a_jump, &params);
        let player = &instance.player.creature;
        assert_eq!(player.current_move, None);
        assert!(player.is_refused && !player.movement.is_grounded);
        step(&mut instance, &Actions::new(), &params);
        assert!(!instance.player.creature.is_refused);
    }
    // With nothing to swing there is nothing to refuse.
    let mut instance = armed(4, &params);
    instance.player.creature.stamina = 0.0;
    step(&mut instance, &press(true, true), &params);
    assert!(!instance.player.creature.is_refused);
}

/// The pause counts from the tick after the move's last, its recovery included.
#[test]
fn stamina_comes_back_after_a_pause_and_stops_at_its_most() {
    assets::init();
    let mut params = Params::for_tests();
    params.player.attributes.stamina_pause = 20;
    params.player.attributes.stamina_regen = 90.0;
    let mut instance = armed(1, &params);
    step(&mut instance, &press(true, false), &params);
    finish_move(&mut instance, &params);
    let left = instance.player.creature.stamina;
    for _ in 0..20 {
        step(&mut instance, &Actions::new(), &params);
        assert_eq!(instance.player.creature.stamina, left);
    }
    for tick in 1..=8_u8 {
        step(&mut instance, &Actions::new(), &params);
        let expected = (left + 1.5 * f32::from(tick)).min(100.0);
        let now = instance.player.creature.stamina;
        assert!((now - expected).abs() < 1e-3, "{tick}: {now}");
    }
    assert_eq!(instance.player.creature.stamina, 100.0);
}

/// Another swing before the pause is over starts it again.
#[test]
fn swings_in_a_row_empty_the_stamina() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = armed(0, &params);
    let mut swings = 0;
    loop {
        step(&mut instance, &press(true, false), &params);
        if instance.player.creature.is_refused {
            break;
        }
        swings += 1;
        assert!(swings < 100, "it never runs out");
        finish_move(&mut instance, &params);
    }
    let axe = CurrentMove::new(axes_moves()[0], axe().weight_index);
    assert_eq!(swings, (100.0 / axe.schedule().cost()).ceil() as u32);
}

#[test]
fn walking_ducking_and_jumping_are_free() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = armed(0, &params);
    for (direction, vertical) in [
        (Direction::Right, Direction::Up),
        (Direction::Left, Direction::None),
        (Direction::Left, Direction::Down),
    ] {
        let actions = Actions {
            direction,
            vertical,
            ..Actions::new()
        };
        for _ in 0..60 {
            step(&mut instance, &actions, &params);
            assert_eq!(instance.player.creature.stamina, 100.0);
        }
    }
}

/// The dummy pays as the player does. By the game's own values it is nearly out after a few
/// swings, and still never misses one. With a move that costs too much it stands still, and
/// doesn't turn to the player either.
#[test]
fn a_dummy_pays_for_its_swings() {
    assets::init();
    let params = Params::embedded().unwrap();
    let mut instance = Instance::starting_in(test_scenes::get("duel"), &params);
    // Out of its way.
    instance.player.creature.movement.position.x -= 4.0;
    let every = instance.dummies[0].swings_every.unwrap();
    for swing in 1..=8 {
        while instance.tick < swing * every {
            step(&mut instance, &Actions::new(), &params);
        }
        let dummy = &instance.dummies[0].creature;
        assert!(dummy.is_in_a_move() && !dummy.is_refused, "{swing}");
        assert!(dummy.stamina < 80.0);
    }

    let mut instance = Instance::starting_in(test_scenes::get("duel"), &params);
    let dummy = &mut instance.dummies[0].creature;
    dummy.stamina = 0.0;
    dummy.stamina_pause = 1000;
    dummy.face(Facing::Right);
    while instance.tick < every {
        step(&mut instance, &Actions::new(), &params);
    }
    let dummy = &instance.dummies[0].creature;
    assert!(dummy.is_refused && !dummy.is_in_a_move());
    assert_eq!(dummy.facing, Facing::Right);
}

/// A stumble ends the move, and the pause counts from there.
#[test]
fn stamina_comes_back_in_a_stumble() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = armed(0, &params);
    step(&mut instance, &press(true, false), &params);
    let player = &mut instance.player.creature;
    player.balance.state = BalanceState::Stumbling { left: 200 };
    player.stamina = 10.0;
    let pause = params.player.attributes.stamina_pause;
    for _ in 0..pause {
        step(&mut instance, &Actions::new(), &params);
        assert_eq!(instance.player.creature.stamina, 10.0);
    }
    step(&mut instance, &Actions::new(), &params);
    assert!(instance.player.creature.stamina > 10.0);
    assert!(!instance.player.creature.balance.can_act());
}
