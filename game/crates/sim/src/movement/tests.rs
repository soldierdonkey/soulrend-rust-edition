use std::sync::Once;

use super::*;

const DT: f32 = 1.0 / 60.0;

/// A 20 x 10 map with solid ground from row 8 and a wall at column 12.
fn arena() -> SceneMap {
    static ASSETS: Once = Once::new();
    ASSETS.call_once(|| {
        assets::init();
    });
    let mut map = SceneMap::new(20, 10);
    for (y, row) in map.tiles.iter_mut().enumerate() {
        for (x, tile) in row.iter_mut().enumerate() {
            if y >= 8 || x == 12 {
                tile.update("test:grass".to_string());
            }
        }
    }
    map
}

/// Built by hand: `Movement::new` reads `soulrend:test`, which doesn't parse
/// yet (docs/todo/kinematics-rework.md).
fn body_at(x: f32, y: f32) -> Movement {
    Movement {
        position: Vec2::new(x, y),
        velocity: Vec2::ZERO,
        acceleration: 50.0,
        is_grounded: false,
        friction: 25.0,
        kinematics_id: String::new(),
        size: Vec2::new(0.5, 1.0),
    }
}

fn run(body: &mut Movement, map: &SceneMap, actions: &Actions, ticks: usize) {
    for _ in 0..ticks {
        body.update(actions, map, DT);
    }
}

#[test]
fn falls_and_lands_on_the_ground() {
    let map = arena();
    let mut body = body_at(4.0, 2.0);
    run(&mut body, &map, &Actions::new(), 120);
    assert!(body.is_grounded);
    assert_eq!(body.position, Vec2::new(4.0, 7.0));
}

#[test]
fn walks_into_a_wall_and_stops() {
    let map = arena();
    let mut body = body_at(8.0, 7.0);
    let mut actions = Actions::new();
    actions.direction = Direction::Right;
    run(&mut body, &map, &actions, 120);
    assert_eq!(body.position, Vec2::new(11.5, 7.0));
}

#[test]
fn jumps_only_from_the_ground() {
    let map = arena();
    let mut body = body_at(4.0, 7.0);
    run(&mut body, &map, &Actions::new(), 5);
    let mut actions = Actions::new();
    actions.vertical = Direction::Up;
    run(&mut body, &map, &actions, 1);
    assert!(body.velocity.y < 0.0 && !body.is_grounded);
    let rising = body.velocity.y;
    run(&mut body, &map, &actions, 1);
    assert!(
        body.velocity.y > rising,
        "a held jump in the air adds nothing"
    );
}
