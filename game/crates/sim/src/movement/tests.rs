use std::sync::Once;

use super::*;
use crate::test_scenes;

const DT: f32 = 1.0 / 60.0;

/// The map of a test scene.
fn map(name: &str) -> SceneMap {
    static ASSETS: Once = Once::new();
    ASSETS.call_once(|| {
        assets::init();
    });
    test_scenes::get(name).unwrap().map()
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

/// A body of the player's size at a test scene's start, and the scene's map.
fn body_in(name: &str) -> (Movement, SceneMap) {
    let start = test_scenes::get(name).unwrap().start;
    let mut body = body_at(start.x, start.y);
    body.size = Vec2::new(1.0, 2.0);
    (body, map(name))
}

fn holding(direction: Direction, vertical: Direction) -> Actions {
    Actions {
        direction,
        vertical,
        jump: false,
        dash: false,
    }
}

fn walk(direction: Direction) -> Actions {
    holding(direction, Direction::None)
}

fn run(body: &mut Movement, map: &SceneMap, actions: &Actions, ticks: usize) {
    for _ in 0..ticks {
        body.update(actions, map, DT);
    }
}

#[test]
fn falls_and_lands_on_the_ground() {
    let map = map("flat");
    let mut body = body_at(4.0, 2.0);
    run(&mut body, &map, &Actions::new(), 120);
    assert!(body.is_grounded);
    assert_eq!(body.position, Vec2::new(4.0, 7.0));
}

#[test]
fn walks_into_a_wall_and_stops() {
    let map = map("wall");
    let mut body = body_at(8.0, 7.0);
    let mut actions = Actions::new();
    actions.direction = Direction::Right;
    run(&mut body, &map, &actions, 120);
    assert_eq!(body.position, Vec2::new(11.5, 7.0));
}

#[test]
fn jumps_only_from_the_ground() {
    let map = map("flat");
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

#[test]
fn a_jump_press_jumps_whatever_is_held_and_only_from_the_ground() {
    let map = map("flat");
    let (mut standing, _) = body_in("flat");
    run(&mut standing, &map, &Actions::new(), 5);
    let mut held = standing.clone();
    run(&mut held, &map, &holding(Direction::None, Direction::Up), 1);
    for vertical in [Direction::None, Direction::Down, Direction::Up] {
        let mut pressed = standing.clone();
        let actions = Actions {
            jump: true,
            ..holding(Direction::None, vertical)
        };
        run(&mut pressed, &map, &actions, 1);
        assert_eq!(pressed, held);
        run(&mut pressed, &map, &actions, 1);
        assert!(pressed.velocity.y > held.velocity.y, "a jump in the air");
    }
}

/// The gap is a shaft one block wide between columns 4 and 6. Pushing either
/// side of it neither stops the fall nor moves the body.
#[test]
fn a_body_as_wide_as_a_gap_falls_through_it() {
    let mut map = map("flat");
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
    let mut map = map("wall");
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

/// One tick to find the ground, as a body starts without knowing it is on it,
/// then one that jumps.
fn jump(body: &mut Movement, map: &SceneMap, direction: Direction) {
    run(body, map, &walk(direction.clone()), 1);
    assert!(body.is_grounded);
    run(body, map, &holding(direction, Direction::Up), 1);
    assert!(!body.is_grounded);
}

#[test]
fn a_body_with_no_input_stays_put() {
    let (mut body, map) = body_in("flat");
    let start = body.position;
    run(&mut body, &map, &Actions::new(), 60);
    assert_eq!(body.position, start);
    assert!(body.is_grounded);
}

/// The test scenes are sized from this and the next: look at them again if
/// either changes.
#[test]
fn a_jump_rises_over_two_and_a_half_blocks() {
    let (mut body, map) = body_in("flat");
    let start = body.position;
    jump(&mut body, &map, Direction::None);
    let mut highest = body.position.y;
    while !body.is_grounded {
        run(&mut body, &map, &Actions::new(), 1);
        highest = highest.min(body.position.y);
    }
    let rise = start.y - highest;
    assert!((rise - 2.658).abs() < 1e-3, "{rise}");
    assert_eq!(body.position, start);
}

#[test]
fn a_jump_carries_a_walk_almost_seven_blocks() {
    let (mut body, map) = body_in("flat");
    let right = walk(Direction::Right);
    jump(&mut body, &map, Direction::Right);
    // The tick that jumped has already moved it.
    let step = 7.0 * DT;
    let from = body.position.x - step;
    while !body.is_grounded {
        run(&mut body, &map, &right, 1);
    }
    let length = body.position.x - from;
    // Rounding decides which of two ticks it lands on.
    assert!((length - 6.883).abs() < step + 1e-3, "{length}");
}

#[test]
fn a_body_of_the_players_size_stops_at_a_wall() {
    let (mut body, map) = body_in("wall");
    run(&mut body, &map, &walk(Direction::Right), 60);
    assert_eq!(body.position, Vec2::new(11.0, 6.0));
    assert_eq!(body.velocity, Vec2::ZERO);
    assert!(body.is_grounded);
}

#[test]
fn a_step_stops_a_walk_and_a_jump_gets_onto_it() {
    let (mut body, map) = body_in("step");
    let right = walk(Direction::Right);
    run(&mut body, &map, &right, 60);
    assert_eq!(body.position, Vec2::new(9.0, 6.0));

    jump(&mut body, &map, Direction::Right);
    run(&mut body, &map, &right, 60);
    assert_eq!(body.position.y, 5.0);
    assert!(body.is_grounded && body.position.x > 9.0);
}

#[test]
fn a_walk_falls_into_a_gap() {
    let (mut body, map) = body_in("gap");
    for _ in 0..120 {
        run(&mut body, &map, &walk(Direction::Right), 1);
        // It leaves the ledge a little before its left edge does, by `skin`.
        if body.position.x < 5.9 {
            assert!(body.is_grounded);
        } else if body.position.x > 6.0 {
            assert!(!body.is_grounded);
        }
    }
    assert!(body.position.y > 10.0, "{}", body.position);
}

#[test]
fn a_jump_clears_a_gap() {
    let (mut body, map) = body_in("gap");
    jump(&mut body, &map, Direction::Right);
    while !body.is_grounded {
        run(&mut body, &map, &walk(Direction::Right), 1);
        assert!(body.position.y <= 6.0, "fell in: {}", body.position);
    }
    // The far side starts at 11, which its right edge has reached.
    assert_eq!(body.position.y, 6.0);
    assert!(body.position.x > 10.0, "{}", body.position);
}

/// Down again in less than half the time of a jump in the open.
#[test]
fn a_low_roof_cuts_a_jump_short() {
    let (mut body, map) = body_in("ceiling");
    jump(&mut body, &map, Direction::None);
    while body.velocity.y < 0.0 {
        run(&mut body, &map, &Actions::new(), 1);
    }
    // Against the roof's underside, which isn't ground.
    assert_eq!(body.position.y, 5.0);
    assert_eq!(body.velocity.y, 0.0);
    assert!(!body.is_grounded);
    let mut fall = 0;
    while !body.is_grounded {
        run(&mut body, &map, &Actions::new(), 1);
        assert!(body.velocity.y > 0.0 || body.is_grounded);
        fall += 1;
    }
    assert!(fall < 20, "{fall}");
    assert_eq!(body.position, Vec2::new(9.0, 6.0));
}

/// Nor do the seams between its tiles.
#[test]
fn a_low_roof_doesnt_slow_a_walk() {
    let (mut body, map) = body_in("ceiling");
    let mut touched = false;
    for _ in 0..40 {
        let before = body.position.x;
        let actions = holding(Direction::Right, Direction::Up);
        run(&mut body, &map, &actions, 1);
        assert_eq!(body.velocity.x, 7.0);
        assert!(body.position.x > before);
        touched |= body.position.y == 5.0;
    }
    assert!(touched);
}

#[test]
fn a_wall_neither_slows_a_fall_nor_grounds_it() {
    let (mut body, corner) = body_in("corner");
    let start = body.position;
    let flat = map("flat");
    let mut free = body.clone();
    for tick in 0..60 {
        run(&mut body, &corner, &walk(Direction::Left), 1);
        run(&mut free, &flat, &Actions::new(), 1);
        assert_eq!(body.position, Vec2::new(start.x, free.position.y));
        assert_eq!(body.is_grounded, body.position.y == 6.0, "tick {tick}");
    }
    assert!(body.is_grounded);
}

/// docs/spec/movement.md#edge-cases
#[test]
fn a_body_walks_off_either_end_of_the_map() {
    for direction in [Direction::Right, Direction::Left] {
        let (mut body, map) = body_in("edge");
        let right = direction == Direction::Right;
        if !right {
            // As far from the left end as the start is from the right.
            body.position.x = 3.0;
        }
        run(&mut body, &map, &walk(direction), 120);
        let x = body.position.x;
        assert!(if right { x > 20.0 } else { x < -1.0 }, "{x}");
        assert!(!body.is_grounded && body.position.y > 10.0);
    }
}
