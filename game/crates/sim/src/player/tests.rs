use data::assets;
use glam::Vec2;

use super::*;
use crate::helper::direction::Direction;
use crate::scene::Scene;

#[test]
fn a_new_player_is_one_block_wide_and_two_tall() {
    assets::init();
    let player = Player::new();
    assert_eq!(player.creature.movement.size, Vec2::new(1.0, 2.0));
}

/// In the instance creator's scene. A body that starts inside solid tiles is
/// moved out of them in its first step.
#[test]
fn a_new_player_starts_on_the_ground_and_not_in_it() {
    const DT: f32 = 1.0 / 60.0;
    assets::init();
    let map = Scene::new("a".into(), "b".into(), "c".into(), (100, 50)).tiles;
    for direction in [Direction::None, Direction::Right, Direction::Left] {
        let mut player = Player::new();
        let start = player.creature.movement.position;
        let walks = !matches!(direction, Direction::None);
        player.actions.direction = direction;
        player.move_player(&map, DT);
        let movement = &player.creature.movement;
        assert!(movement.is_grounded);
        assert_eq!(movement.velocity.x != 0.0, walks);
        let expected = Vec2::new(start.x + movement.velocity.x * DT, start.y);
        assert_eq!(movement.position, expected);
    }
}

/// Posing the creature's limbs leaves its movement alone.
#[test]
fn moving_the_player_moves_only_as_movement_does() {
    assets::init();
    let mut map = SceneMap::new(20, 10);
    for tile in map.tiles.iter_mut().skip(8).flatten() {
        tile.update("test:grass".to_string());
    }
    let mut player = Player::new();
    player.creature.movement.position = Vec2::new(4.0, 5.0);
    let mut movement = player.creature.movement.clone();

    // (direction, vertical, steps)
    let script = [
        (Direction::None, Direction::None, 40),
        (Direction::Right, Direction::None, 40),
        (Direction::Right, Direction::Up, 30),
        (Direction::Left, Direction::None, 40),
        (Direction::None, Direction::None, 30),
        (Direction::None, Direction::Up, 60),
    ];
    let mut jumped = false;
    for (direction, vertical, steps) in script {
        player.actions.direction = direction;
        player.actions.vertical = vertical;
        for _ in 0..steps {
            player.move_player(&map, 1.0 / 60.0);
            movement.update(&player.actions, &map, 1.0 / 60.0);
            let moved = &player.creature.movement;
            assert_eq!(moved.position, movement.position);
            assert_eq!(moved.velocity, movement.velocity);
            assert_eq!(moved.is_grounded, movement.is_grounded);
            jumped |= movement.velocity.y < 0.0;
        }
    }
    assert!(jumped && movement.position.x != 4.0, "the script moves it");
}
