use data::assets;

use super::*;
use crate::helper::direction::Direction;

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
    let mut instance = Instance::new();
    for (direction, vertical, dash, ticks) in script {
        let actions = Actions {
            direction,
            vertical,
            jump: false,
            dash,
        };
        for _ in 0..ticks {
            step(&mut instance, &actions);
        }
    }
    instance
}

#[test]
fn the_same_actions_give_equal_states() {
    assets::init();
    let (a, b) = (after_600_ticks(), after_600_ticks());
    assert_eq!(a.tick, 600);
    // Without printing them: an instance has 5000 tiles.
    assert!(a == b);
    assert!(a != Instance::new(), "the script changes it");
}

/// One tick apart, so equal states above mean something.
#[test]
fn one_different_tick_gives_a_different_state() {
    assets::init();
    let (mut a, mut b) = (Instance::new(), Instance::new());
    let mut right = Actions::new();
    right.direction = Direction::Right;
    step(&mut a, &right);
    step(&mut b, &Actions::new());
    // The actions themselves are part of the state, so make them the same.
    step(&mut a, &Actions::new());
    step(&mut b, &Actions::new());
    assert!(a != b);
}

#[test]
fn a_step_moves_the_player_by_one_tick() {
    assets::init();
    let mut stepped = Instance::new();
    let mut right = Actions::new();
    right.direction = Direction::Right;
    step(&mut stepped, &right);

    let mut moved = Instance::new();
    moved.player.actions = right;
    let scene = moved.environment.scene_of(&moved.player.creature);
    moved.player.move_player(&scene.tiles, 1.0 / 60.0);
    assert!(stepped.player == moved.player);
    assert_eq!((stepped.tick, moved.tick), (1, 0));
}
