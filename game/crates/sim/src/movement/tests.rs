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

/// Built by hand, so a change to a body's file doesn't move these tests.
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

/// The gap is a shaft one block wide between columns 4 and 6. Pushing either
/// side of it neither stops the fall nor moves the body.
#[test]
fn a_body_as_wide_as_a_gap_falls_through_it() {
    let mut map = arena();
    for row in &mut map.tiles {
        for x in [4, 6] {
            row[x].update("test:grass".to_string());
        }
    }
    let mut body = body_at(5.0, 2.0);
    body.size = Vec2::new(1.0, 2.0);
    let mut actions = Actions::new();
    for tick in 0..60 {
        actions.direction = if tick % 2 == 0 {
            Direction::Right
        } else {
            Direction::Left
        };
        run(&mut body, &map, &actions, 1);
        assert_eq!(body.position.x, 5.0, "tick {tick}");
    }
    assert!(body.is_grounded);
    assert_eq!(body.position.y, 6.0);
}

/// The gap is column 5, with no floor. The starts are spread over the length
/// of one step, so that some walks have a step that ends in line with the gap.
#[test]
fn a_body_as_wide_as_a_gap_walks_over_it() {
    let mut map = arena();
    for row in &mut map.tiles {
        row[5].update("utility:air".to_string());
    }
    let mut actions = Actions::new();
    actions.direction = Direction::Right;
    let mut dips = 0;
    for start in 0..12 {
        let mut body = body_at(2.0 + start as f32 * 0.01, 6.0);
        body.size = Vec2::new(1.0, 2.0);
        for _ in 0..120 {
            run(&mut body, &map, &actions, 1);
            if !body.is_grounded {
                dips += 1;
            }
        }
        // Past the gap, and stopped by the wall.
        assert_eq!(body.position, Vec2::new(11.0, 6.0), "start {start}");
    }
    assert!(dips > 0, "no step ended in line with the gap");
}
