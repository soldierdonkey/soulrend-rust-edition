use data::assets;
use data::items::HeldWeapon;
use data::params::{MovementParams, Params};
use glam::{Vec2, vec2};

use super::*;
use crate::dummy::{Dummy, DummyStart};
use crate::helper::direction::Direction;
use crate::kinematics::Facing;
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
/// give the same run. `skin` has its own test in `movement/tests.rs`.
#[test]
fn each_movement_value_changes_a_run() {
    type Change = fn(&mut MovementParams);
    let changes: [(&str, Change); 4] = [
        ("gravity", |params| params.gravity *= 1.5),
        ("walk_speed", |params| params.walk_speed *= 1.5),
        ("jump_speed", |params| params.jump_speed *= 1.5),
        ("friction", |params| params.friction *= 1.5),
    ];
    assets::init();
    /// The highest that the player gets, how fast it walks, and where it stops,
    /// 12 ticks after it lets go.
    fn run(params: &Params) -> [f32; 3] {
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
        step(&mut instance, &actions, params);
        let speed = instance.player.creature.movement.velocity.x;
        for _ in 0..12 {
            step(&mut instance, &Actions::new(), params);
        }
        [top, speed, instance.player.creature.movement.position.x]
    }
    let usual = run(&Params::for_tests());
    for (name, change) in changes {
        let mut params = Params::for_tests();
        change(&mut params.movement);
        let changed = run(&params);
        let differs: Vec<bool> = usual.iter().zip(changed).map(|(a, b)| *a != b).collect();
        let expected = match name {
            "gravity" | "jump_speed" => [true, false, false],
            "walk_speed" => [false, true, true],
            _ => [false, false, true],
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
    };
    instance.dummies.push(Dummy::new(&start, params));
    instance
}

/// With the player walking the other way, whose `Actions` aren't the dummy's.
#[test]
fn a_dummy_in_the_air_falls_and_keeps_facing_its_way() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = with_a_dummy(vec2(10.0, 3.0), &params);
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
    assert_eq!(dummy.movement.position, vec2(10.0, 6.0));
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
    for _ in 0..59 {
        step(&mut instance, &right, &params);
        step(&mut alone, &right, &params);
    }
    assert!(instance.player == alone.player);
    assert!(instance.player.creature.movement.position.x > 11.0);
    assert!(instance.dummies[0] == standing);
    assert_eq!(standing.creature.movement.position, vec2(10.0, 6.0));
}

/// By its own `actions`, as the swinging dummy will.
#[test]
fn an_armed_dummy_strikes_and_the_player_doesnt() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = with_a_dummy(vec2(7.0, 6.0), &params);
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

/// The dummy's scene has its ground 5 blocks further down than the player's.
#[test]
fn a_dummy_in_another_scene_stands_on_that_scenes_ground() {
    assets::init();
    let params = Params::for_tests();
    let mut instance = with_a_dummy(vec2(7.0, 6.0), &params);
    let mut lower = test_scenes::get("flat").unwrap().scene();
    let air = lower.tiles.tiles[0].clone();
    lower.tiles.tiles.splice(0..0, vec![air; 5]);
    lower.tiles.height += 5;
    instance.environment.worlds[0].scenes.push(lower);
    instance.dummies[0].creature.scene = 1;
    for _ in 0..120 {
        step(&mut instance, &Actions::new(), &params);
    }
    let heights: Vec<f32> = instance
        .creatures()
        .map(|creature| creature.movement.position.y)
        .collect();
    assert_eq!(heights, [6.0, 11.0]);
}
