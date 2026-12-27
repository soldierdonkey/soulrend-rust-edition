use std::sync::{LazyLock, Once};

use data::params::Params;

use super::*;
use crate::test_scenes;

const DT: f32 = 1.0 / 60.0;

static PARAMS: LazyLock<MovementParams> = LazyLock::new(|| Params::for_tests().movement);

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
        is_grounded: false,
        friction: PARAMS.friction,
        kinematics_id: String::new(),
        size: Vec2::new(1.0, 2.0),
        press_left: 0,
        ledge_left: 0,
        up_climbed: false,
    }
}

/// A body of the player's size at a test scene's start, and the scene's map.
fn body_in(name: &str) -> (Movement, SceneMap) {
    let start = test_scenes::get(name).unwrap().start;
    let mut body = body_at(start.x, start.y);
    body.size = Vec2::new(2.0, 4.0);
    (body, map(name))
}

fn holding(direction: Direction, vertical: Direction) -> Actions {
    Actions {
        direction,
        vertical,
        ..Actions::new()
    }
}

fn walk(direction: Direction) -> Actions {
    holding(direction, Direction::None)
}

fn run(body: &mut Movement, map: &SceneMap, actions: &Actions, ticks: usize) {
    for _ in 0..ticks {
        body.update(actions, map, DT, &PARAMS, Walk::Free(1.0), 0.0);
    }
}

#[test]
fn falls_and_lands_on_the_ground() {
    let map = map("flat");
    let mut body = body_at(8.0, 4.0);
    run(&mut body, &map, &Actions::new(), 120);
    assert!(body.is_grounded);
    assert_eq!(body.position, Vec2::new(8.0, 14.0));
}

#[test]
fn walks_into_a_wall_and_stops() {
    let map = map("wall");
    let mut body = body_at(16.0, 14.0);
    let mut actions = Actions::new();
    actions.direction = Direction::Right;
    run(&mut body, &map, &actions, 120);
    assert_eq!(body.position, Vec2::new(23.0, 14.0));
}

#[test]
fn jumps_only_from_the_ground() {
    let map = map("flat");
    let mut body = body_at(8.0, 14.0);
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

/// The gap is a shaft two blocks wide between columns 9 and 12. Pushing either
/// side of it neither stops the fall nor moves the body.
#[test]
fn a_body_as_wide_as_a_gap_falls_through_it() {
    let mut map = map("flat");
    for row in &mut map.tiles {
        for x in [9, 12] {
            row[x].update("test:grass".to_string());
        }
    }
    let mut body = body_at(10.0, 4.0);
    body.size = Vec2::new(2.0, 4.0);
    let mut actions = Actions::new();
    for tick in 0..60 {
        actions.direction = if tick % 2 == 0 {
            Direction::Right
        } else {
            Direction::Left
        };
        run(&mut body, &map, &actions, 1);
        assert_eq!(body.position.x, 10.0, "tick {tick}");
    }
    assert!(body.is_grounded);
    assert_eq!(body.position.y, 12.0);
}

/// The gap is columns 10 and 11, with no floor. The starts are spread over the length
/// of one step, so that some walks have a step that ends in line with the gap.
#[test]
fn a_body_as_wide_as_a_gap_walks_over_it() {
    let mut map = map("wall");
    for row in &mut map.tiles {
        for tile in &mut row[10..12] {
            tile.update("utility:air".to_string());
        }
    }
    let mut actions = Actions::new();
    actions.direction = Direction::Right;
    let mut dips = 0;
    for start in 0..12 {
        let mut body = body_at(4.0 + start as f32 * 0.02, 12.0);
        body.size = Vec2::new(2.0, 4.0);
        for _ in 0..180 {
            run(&mut body, &map, &actions, 1);
            if !body.is_grounded {
                dips += 1;
            }
        }
        // Past the gap, and stopped by the wall.
        assert_eq!(body.position, Vec2::new(22.0, 12.0), "start {start}");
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
fn a_jump_rises_over_five_blocks() {
    let (mut body, map) = body_in("flat");
    let start = body.position;
    jump(&mut body, &map, Direction::None);
    let mut highest = body.position.y;
    while !body.is_grounded {
        run(&mut body, &map, &Actions::new(), 1);
        highest = highest.min(body.position.y);
    }
    let rise = start.y - highest;
    assert!((rise - 5.29).abs() < 1e-3, "{rise}");
    assert_eq!(body.position, start);
}

#[test]
fn a_jump_carries_a_walk_seven_blocks() {
    let (mut body, map) = body_in("flat");
    let right = walk(Direction::Right);
    body.velocity.x = PARAMS.walk_speed;
    jump(&mut body, &map, Direction::Right);
    // The tick that jumped has already moved it.
    let step = PARAMS.walk_speed * DT;
    let from = body.position.x - step;
    while !body.is_grounded {
        run(&mut body, &map, &right, 1);
    }
    let length = body.position.x - from;
    // Rounding decides which of two ticks it lands on.
    assert!((length - 7.11).abs() < step + 1e-3, "{length}");
}

#[test]
fn a_body_of_the_players_size_stops_at_a_wall() {
    let (mut body, map) = body_in("wall");
    run(&mut body, &map, &walk(Direction::Right), 60);
    assert_eq!(body.position, Vec2::new(22.0, 12.0));
    assert_eq!(body.velocity, Vec2::ZERO);
    assert!(body.is_grounded);
}

#[test]
fn a_step_stops_a_walk_and_a_jump_gets_onto_it() {
    let (mut body, map) = body_in("step");
    let right = walk(Direction::Right);
    run(&mut body, &map, &right, 60);
    assert_eq!(body.position, Vec2::new(18.0, 12.0));

    jump(&mut body, &map, Direction::Right);
    run(&mut body, &map, &right, 60);
    assert_eq!(body.position.y, 10.0);
    assert!(body.is_grounded && body.position.x > 18.0);
}

/// From beside it, with the key towards it held.
#[test]
fn a_jump_gets_onto_a_rise_of_five_blocks_and_not_of_six() {
    for (rise, gets_up) in [(5, true), (6, false)] {
        let (mut body, mut map) = body_in("flat");
        for row in &mut map.tiles[16 - rise..16] {
            for tile in &mut row[20..] {
                tile.update("test:grass".to_string());
            }
        }
        let right = walk(Direction::Right);
        run(&mut body, &map, &right, 90);
        assert_eq!(body.position, Vec2::new(18.0, 12.0));
        jump(&mut body, &map, Direction::Right);
        run(&mut body, &map, &right, 60);
        let height = if gets_up { rise as f32 } else { 0.0 };
        assert_eq!(body.position.y, 12.0 - height, "{rise}");
        assert_eq!(body.position.x > 18.0, gets_up, "{rise}");
    }
}

#[test]
fn a_walk_falls_into_a_gap() {
    let (mut body, map) = body_in("gap");
    for _ in 0..120 {
        run(&mut body, &map, &walk(Direction::Right), 1);
        // It leaves the ledge a little before its left edge does, by `skin`.
        if body.position.x < 11.8 {
            assert!(body.is_grounded);
        } else if body.position.x > 12.0 {
            assert!(!body.is_grounded);
        }
    }
    assert!(body.position.y > 20.0, "{}", body.position);
}

#[test]
fn a_jump_clears_a_gap() {
    let (mut body, map) = body_in("gap");
    run(&mut body, &map, &walk(Direction::Right), 20);
    jump(&mut body, &map, Direction::Right);
    while !body.is_grounded {
        run(&mut body, &map, &walk(Direction::Right), 1);
        assert!(body.position.y <= 12.0, "fell in: {}", body.position);
    }
    // The far side starts at 19, which its right edge has reached.
    assert_eq!(body.position.y, 12.0);
    assert!(body.position.x > 17.0, "{}", body.position);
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
    assert_eq!(body.position.y, 10.0);
    assert_eq!(body.velocity.y, 0.0);
    assert!(!body.is_grounded);
    let mut fall = 0;
    while !body.is_grounded {
        run(&mut body, &map, &Actions::new(), 1);
        assert!(body.velocity.y > 0.0 || body.is_grounded);
        fall += 1;
    }
    assert!(fall < 20, "{fall}");
    assert_eq!(body.position, Vec2::new(18.0, 12.0));
}

/// Nor do the seams between its tiles.
#[test]
fn a_low_roof_doesnt_slow_a_walk() {
    let (mut body, map) = body_in("ceiling");
    body.velocity.x = PARAMS.walk_speed;
    let mut touched = false;
    for _ in 0..40 {
        let before = body.position.x;
        let actions = holding(Direction::Right, Direction::Up);
        run(&mut body, &map, &actions, 1);
        assert_eq!(body.velocity.x, PARAMS.walk_speed);
        assert!(body.position.x > before);
        touched |= body.position.y == 10.0;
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
        assert_eq!(body.is_grounded, body.position.y == 12.0, "tick {tick}");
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
            body.position.x = 6.0;
        }
        run(&mut body, &map, &walk(direction), 120);
        let x = body.position.x;
        assert!(
            if right {
                x > map.width as f32
            } else {
                x < -2.0
            },
            "{x}"
        );
        assert!(!body.is_grounded && body.position.y > 20.0);
    }
}

/// The same map with left and right swapped.
fn mirrored(mut map: SceneMap) -> SceneMap {
    for row in &mut map.tiles {
        row.reverse();
    }
    map
}

/// A tick that carries a body on by its velocity and puts it back by less than
/// `skin`, give or take rounding. A snap to a tile's far side is much more.
fn small_tick(body: &mut Movement, map: &SceneMap, actions: &Actions) {
    let before = body.clone();
    run(body, map, actions, 1);
    let fall = (before.velocity.y + PARAMS.gravity * DT) * DT;
    let put_back = body.position.y - before.position.y - fall;
    let on_a_face = put_back.abs() < PARAMS.skin + 1e-4;
    assert!(on_a_face || body.is_grounded, "{before:?} to {body:?}");
    let moved = (body.position.y - before.position.y).abs();
    assert!(moved < 1.0, "{before:?} to {body:?}");
    // The x pass didn't push it back, either.
    let along = (body.position.x - before.position.x) * body.velocity.x;
    assert!(along > 0.0, "{before:?} to {body:?}");
}

/// The sizes are a small body, the player, and one wider and taller than a tile.
const SIZES: [Vec2; 3] = [
    Vec2::new(1.0, 2.0),
    Vec2::new(2.0, 4.0),
    Vec2::new(5.0, 5.0),
];

/// The x pass lets a body into the ledge's column while its feet are below the
/// ledge's top by less than `skin`. docs/spec/movement.md#collision
#[test]
fn a_body_rising_beside_a_ledge_is_put_on_it() {
    for direction in [Direction::Right, Direction::Left] {
        let right = direction == Direction::Right;
        let map = if right {
            map("step")
        } else {
            mirrored(map("step"))
        };
        for size in SIZES {
            // Touching the ledge, whose top is at 14.
            let x = if right { 20.0 - size.x } else { 20.0 };
            let mut body = body_at(x, 14.0 - size.y + 0.015);
            body.size = size;
            body.velocity.y = -1.2;
            small_tick(&mut body, &map, &walk(direction.clone()));
            assert_eq!(body.position.y, 14.0 - size.y, "{direction:?} {size}");
            // Still on its way up, so it isn't standing there.
            assert!(body.velocity.y < 0.0 && !body.is_grounded);

            // It rises a little further, and lands.
            let mut landed = 0;
            for _ in 0..30 {
                small_tick(&mut body, &map, &walk(direction.clone()));
                assert!(landed == 0 || body.is_grounded, "it bounced");
                landed += usize::from(body.is_grounded);
            }
            assert!(landed > 25, "{landed}");
            assert_eq!(body.position.y, 14.0 - size.y);
        }
    }
}

/// The same under a roof, whose underside is at 10.
#[test]
fn a_body_falling_beside_a_roof_is_put_under_it() {
    let map = map("ceiling");
    for direction in [Direction::Right, Direction::Left] {
        for size in SIZES {
            // Touching the roof, which is columns 6 to 13.
            let right = direction == Direction::Right;
            let x = if right { 12.0 - size.x } else { 28.0 };
            let mut body = body_at(x, 9.983);
            body.size = size;
            body.velocity.y = -0.3;
            small_tick(&mut body, &map, &walk(direction.clone()));
            assert_eq!(body.position.y, 10.0, "{direction:?} {size}");
            // Still on its way down: the roof doesn't hold it up.
            assert!(body.velocity.y > 0.0 && !body.is_grounded);

            while !body.is_grounded {
                let before = body.position.y;
                small_tick(&mut body, &map, &walk(direction.clone()));
                assert!(body.position.y > before);
            }
            assert_eq!(body.position.y, 16.0 - size.y);
        }
    }
}

/// A corridor just as high as the body, so both faces are touched in one tick.
#[test]
fn a_body_that_just_fits_goes_into_a_corridor() {
    // The roof's underside is at 10, and the floor is at 14 below it.
    let mut map = map("ceiling");
    for row in &mut map.tiles[14..16] {
        for tile in &mut row[12..28] {
            tile.update("test:grass".to_string());
        }
    }
    for (y, velocity) in [(10.015, -1.2), (9.985, 0.0)] {
        let mut body = body_at(10.0, y);
        body.size = Vec2::new(2.0, 4.0);
        body.velocity.y = velocity;
        for _ in 0..90 {
            small_tick(&mut body, &map, &walk(Direction::Right));
            assert_eq!(body.position.y, 10.0, "from {y}");
        }
        assert!(body.is_grounded && body.position.x > 22.0);
    }
}

/// Every shallow overlap and slow speed, not only the two above.
#[test]
fn no_slow_body_snaps_past_a_tile() {
    let (step, ceiling) = (map("step"), map("ceiling"));
    for overlap in 0..=24 {
        let overlap = overlap as f32 * 0.001;
        for speed in -30..=30 {
            let speed = speed as f32 * 0.05;
            for (map, x, y) in [
                (&step, 18.0, 10.0 + overlap),
                (&ceiling, 10.0, 10.0 - overlap),
            ] {
                let mut body = body_at(x, y);
                body.size = Vec2::new(2.0, 4.0);
                body.velocity.y = speed;
                for _ in 0..10 {
                    let from = body.position.y;
                    let furthest =
                        (body.velocity.y.abs() + PARAMS.gravity * DT) * DT + PARAMS.skin + 1e-4;
                    run(&mut body, map, &walk(Direction::Right), 1);
                    let moved = (body.position.y - from).abs();
                    assert!(moved <= furthest, "{overlap} {speed}: {from} to {body:?}");
                }
            }
        }
    }
}

/// The y pass lets a body fall beside a ledge while its side is in the ledge's by
/// less than `skin`. docs/spec/movement.md#collision
#[test]
fn a_body_drifting_off_a_ledges_side_stays_beside_it() {
    let map = map("gap");
    // Away from the ledge that ends at 12, and from the one that starts at 19.
    for direction in [Direction::Right, Direction::Left] {
        let right = direction == Direction::Right;
        for size in SIZES {
            // Beside the ledge's first row, and beside both.
            for feet in [17.0, 19.0] {
                let (face, start, speed) = if right {
                    (12.0, 12.0 - 0.018, 1.0)
                } else {
                    (19.0 - size.x, 19.0 - size.x + 0.018, -1.0)
                };
                let mut body = body_at(start, feet - size.y);
                body.size = size;
                body.velocity.x = speed;
                let mut free = body.clone();
                free.position.x = 15.5 - size.x / 2.0;

                // No key: friction leaves it too slow to come clear in a tick.
                run(&mut body, &map, &Actions::new(), 1);
                run(&mut free, &map, &Actions::new(), 1);
                assert_eq!(body.position.x, face, "{direction:?} {size} {feet}");
                // Still on its way, across and down.
                assert!(body.velocity.x * speed > 0.0);
                assert_eq!(body.velocity, free.velocity);
                assert_eq!(body.position.y, free.position.y);
                assert!(!body.is_grounded);

                for _ in 0..10 {
                    run(&mut body, &map, &Actions::new(), 1);
                    run(&mut free, &map, &Actions::new(), 1);
                    let away = (body.position.x - face) * speed;
                    assert!((0.0..0.1).contains(&away), "{body:?}");
                    assert_eq!(body.position.y, free.position.y);
                }
                assert_eq!(body.velocity.x, 0.0);
            }
        }
    }
}

/// Every shallow overlap of a side, at slow speeds both ways, beside a ledge and
/// at its corner, where the body overlaps the top by less than `skin` too.
#[test]
fn no_slow_body_snaps_sideways_past_a_tile() {
    let map = map("gap");
    let furthest = |speed: f32| speed.abs() * DT + PARAMS.skin + 1e-4;
    for overlap in 0..20 {
        let overlap = overlap as f32 * 0.001;
        // How far the feet are below the ledge's top.
        for feet in [0.0, 0.005, 0.015, 0.019, 0.021, 0.024, 1.0, 3.0] {
            for across in -13..=13 {
                let across = across as f32 * 0.1;
                for down in [-2.0, -1.2, -0.6, 0.0, 1.2] {
                    for x in [12.0 - overlap, 17.0 + overlap] {
                        let mut body = body_at(x, 12.0 + feet);
                        body.size = Vec2::new(2.0, 4.0);
                        body.velocity = Vec2::new(across, down);
                        for _ in 0..10 {
                            let from = body.clone();
                            run(&mut body, &map, &Actions::new(), 1);
                            let moved = (body.position - from.position).abs();
                            let fall = from.velocity.y.abs() + PARAMS.gravity * DT;
                            assert!(
                                moved.x <= furthest(from.velocity.x) && moved.y <= furthest(fall),
                                "{from:?} to {body:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

/// Its side is deeper in the ledge than `skin`, so its velocity decides, as it
/// does on y. docs/spec/movement.md#edge-cases
#[test]
fn a_body_that_starts_deep_in_a_ledges_side_goes_where_its_velocity_leads() {
    let map = map("gap");
    for (speed, goes_to) in [(2.0, 9.0), (-2.0, 12.0)] {
        let mut body = body_at(11.9, 13.0);
        body.size = Vec2::new(2.0, 4.0);
        body.velocity.x = speed;
        run(&mut body, &map, &Actions::new(), 1);
        assert_eq!(body.position.x, goes_to);
        assert_eq!(body.velocity.x, 0.0);
    }
}

/// Deeper in than `skin` it is on neither side, and its velocity decides.
/// docs/spec/movement.md#edge-cases
#[test]
fn a_body_that_starts_inside_the_ledge_comes_out_on_top() {
    let map = map("step");
    for (y, velocity) in [(11.0, 0.0), (12.0, 0.0), (11.0, -1.2)] {
        let mut body = body_at(26.0, y);
        body.size = Vec2::new(2.0, 4.0);
        body.velocity.y = velocity;
        run(&mut body, &map, &Actions::new(), 3);
        assert_eq!(body.position.y, 10.0);
        assert!(body.is_grounded);
    }
}

/// A body whose side overlaps the ledge's column by 0.03 lands on it if `skin` is
/// less than that, and falls past it if it is more.
#[test]
fn skin_is_how_far_a_body_can_reach_over_a_ledge_and_fall() {
    let map = map("step");
    for (skin, lands_at) in [(0.02, 10.0), (0.05, 12.0)] {
        let params = MovementParams {
            skin,
            ..PARAMS.clone()
        };
        let mut body = body_at(18.03, 8.0);
        body.size = Vec2::new(2.0, 4.0);
        for _ in 0..60 {
            body.update(&Actions::new(), &map, DT, &params, Walk::Free(1.0), 0.0);
        }
        assert!(body.is_grounded);
        assert_eq!(body.position, Vec2::new(18.03, lands_at), "{skin}");
    }
}

/// One tick of a move with this much of the walk speed left.
fn move_tick(body: &mut Movement, map: &SceneMap, actions: &Actions, part: f32) {
    body.update(actions, map, DT, &PARAMS, Walk::InMove(part), 0.0);
}

/// On the ground at a scene's start, with this speed.
fn sliding(name: &str, speed: f32) -> (Movement, SceneMap) {
    let (mut body, map) = body_in(name);
    run(&mut body, &map, &Actions::new(), 2);
    assert!(body.is_grounded);
    body.velocity.x = speed;
    (body, map)
}

/// From a run, from rest and from a run the other way, with each way held and
/// nothing. A step of `friction` at a time, and no further than its speed.
#[test]
fn a_walk_in_a_move_goes_towards_its_part_by_friction() {
    const PART: f32 = 0.4;
    let slow = PARAMS.walk_speed * PART;
    let step = PARAMS.friction * DT;
    for (held, towards) in [
        (Direction::Left, -slow),
        (Direction::None, 0.0),
        (Direction::Right, slow),
    ] {
        for start in [-PARAMS.walk_speed, 0.0, PARAMS.walk_speed] {
            let (mut body, map) = sliding("flat", start);
            let mut speed = start;
            for tick in 0..60 {
                move_tick(&mut body, &map, &walk(held.clone()), PART);
                let change = body.velocity.x - speed;
                let left = (towards - speed).abs();
                assert!(
                    (change.abs() - step.min(left)).abs() < 1e-4,
                    "{held:?} {start} {tick}: {change}"
                );
                assert!(change * (towards - speed) >= 0.0);
                speed = body.velocity.x;
            }
            assert_eq!(speed, towards, "{held:?} from {start}");
        }
    }
}

#[test]
fn a_move_with_no_walk_roots_its_owner() {
    let (mut body, map) = sliding("flat", 0.0);
    let start = body.position;
    for _ in 0..30 {
        move_tick(&mut body, &map, &walk(Direction::Right), 0.0);
    }
    assert_eq!(body.position, start);
}

/// By a held W and by the press. The first tick after the move jumps.
#[test]
fn no_jump_starts_in_a_move() {
    let (mut body, map) = sliding("flat", 0.0);
    let asks = [
        holding(Direction::None, Direction::Up),
        Actions {
            jump: true,
            ..Actions::new()
        },
    ];
    for actions in &asks {
        move_tick(&mut body, &map, actions, 1.0);
        assert!(body.is_grounded && body.velocity.y == 0.0, "{actions:?}");
    }
    run(&mut body, &map, &asks[0], 1);
    assert!(body.velocity.y < 0.0);
}

/// Then, from the tick after it lands, it goes by its part of the walk.
#[test]
fn a_move_in_the_air_keeps_its_speed_until_it_lands() {
    const PART: f32 = 0.4;
    for held in [Direction::Left, Direction::None, Direction::Right] {
        let (mut body, map) = body_in("flat");
        body.velocity.x = PARAMS.walk_speed;
        jump(&mut body, &map, Direction::Right);
        let speed = body.velocity.x;
        assert_eq!(speed, PARAMS.walk_speed);
        // As a jump that is steered on, and as high.
        let mut steered = body.clone();
        let mut ticks = 0;
        while !body.is_grounded {
            move_tick(&mut body, &map, &walk(held.clone()), PART);
            run(&mut steered, &map, &walk(Direction::Right), 1);
            assert_eq!(body, steered, "{held:?} {ticks}");
            ticks += 1;
        }
        assert!(ticks > 30, "{ticks}");
        move_tick(&mut body, &map, &walk(held.clone()), PART);
        assert!(body.velocity.x < speed);
    }
}

/// `gap`'s ledge is 4 blocks from the start.
#[test]
fn a_move_that_leaves_the_ground_keeps_the_speed_it_left_with() {
    let (mut body, map) = sliding("gap", PARAMS.walk_speed);
    while body.is_grounded {
        move_tick(&mut body, &map, &walk(Direction::Right), 0.4);
        assert!(body.position.x < 18.0, "it is still on the ledge");
    }
    let speed = body.velocity.x;
    assert!(speed > 0.0);
    for held in [Direction::Left, Direction::None, Direction::Right] {
        move_tick(&mut body, &map, &walk(held.clone()), 0.4);
        assert!(!body.is_grounded);
        assert_eq!(body.velocity.x, speed, "{held:?}");
    }
}

/// On the ground and in the air.
#[test]
fn a_wall_stops_a_creature_in_a_move() {
    for jumps in [false, true] {
        let (mut body, map) = sliding("wall", PARAMS.walk_speed);
        if jumps {
            jump(&mut body, &map, Direction::Right);
        }
        for _ in 0..60 {
            move_tick(&mut body, &map, &walk(Direction::Right), 1.0);
        }
        // The wall's face is at 24.
        assert_eq!((body.position.x, body.velocity.x), (22.0, 0.0), "{jumps}");
    }
}

/// One tick on or over the ground in which nothing slows the walk.
fn pushed_tick(body: &mut Movement, map: &SceneMap, push: f32) -> Option<Direction> {
    body.friction = 0.0;
    let walk = Walk::InMove(0.0);
    body.update(&Actions::new(), map, DT, &PARAMS, walk, push)
        .wall
}

/// The scene and its mirror, each with the way that is right in the scene, and where
/// a body two blocks wide is that has its left side at `x` there.
fn both_ways(name: &str) -> [(SceneMap, f32, impl Fn(f32) -> f32); 2] {
    let width = map(name).width as f32;
    let place = move |sign: f32| move |x: f32| if sign > 0.0 { x } else { width - 2.0 - x };
    [
        (map(name), 1.0, place(1.0)),
        (mirrored(map(name)), -1.0, place(-1.0)),
    ]
}

fn standing_at(x: f32) -> Movement {
    let mut body = body_at(x, 12.0);
    body.size = Vec2::new(2.0, 4.0);
    body.is_grounded = true;
    body
}

/// The wall's face is at 24, so the body touches it at 22.
#[test]
fn at_a_wall_what_leads_into_it_becomes_0_and_the_rest_stays() {
    for (map, sign, at) in both_ways("wall") {
        let wall = if sign > 0.0 {
            Direction::Right
        } else {
            Direction::Left
        };
        // (walk, push, whether the wall stops it, the walk after it)
        for (own, push, stops, left) in [
            (4.0, 6.0, true, 0.0),
            (0.0, 6.0, true, 0.0),
            (4.0, -2.0, true, 0.0),
            (-2.0, 4.0, true, -2.0),
            (-4.0, 2.0, false, -4.0),
            (2.0, -4.0, false, 2.0),
            (4.0, -4.0, false, 4.0),
        ] {
            let case = format!("{own} and {push}, {sign}");
            let mut body = standing_at(at(22.0));
            body.velocity.x = own * sign;
            let stopped = pushed_tick(&mut body, &map, push * sign);
            assert_eq!(stopped, stops.then(|| wall.clone()), "{case}");
            assert_eq!(body.velocity.x, left * sign, "{case}");
            let moved = if stops { 0.0 } else { own + push };
            let expected = at(22.0 + moved * DT);
            assert!((body.position.x - expected).abs() < 1e-5, "{case}");
            assert!(body.is_grounded);
        }
    }
}

/// The last tick before it goes less far than the push would.
#[test]
fn a_push_ends_beside_the_wall() {
    for (map, sign, at) in both_ways("wall") {
        let mut body = standing_at(at(21.95));
        assert!(pushed_tick(&mut body, &map, 12.0 * sign).is_some());
        assert_eq!(body.position.x, at(22.0));
    }
}

/// Inside the wall's face by less than `skin`, it goes back beside it, and that
/// isn't being stopped.
#[test]
fn a_push_away_from_a_wall_isnt_stopped_by_it() {
    for (map, sign, at) in both_ways("wall") {
        let mut body = standing_at(at(22.0 + PARAMS.skin / 2.0));
        body.velocity.x = 0.4 * sign;
        assert_eq!(pushed_tick(&mut body, &map, -0.6 * sign), None);
        assert_eq!(body.position.x, at(22.0));
        assert_eq!(body.velocity.x, 0.4 * sign);
    }
}

/// Over a ledge, up to a step and a wall, and across a gap, on the ground and in the
/// air: as a walk of the sum of the two, which is the sum that tiles know.
#[test]
fn a_push_and_a_walk_move_a_body_as_one_walk_does() {
    for name in ["wall", "step", "gap", "flat"] {
        for (own, push) in [(0.0, 14.0), (6.0, 8.0), (-4.0, 8.0), (10.0, -14.0)] {
            let start = test_scenes::get(name).unwrap().start;
            let mut pushed = standing_at(start.x);
            let mut walking = pushed.clone();
            pushed.velocity.x = own;
            walking.velocity.x = own + push;
            let map = map(name);
            for tick in 0..90 {
                let stopped = pushed_tick(&mut pushed, &map, push);
                assert_eq!(stopped, pushed_tick(&mut walking, &map, 0.0));
                assert_eq!(pushed.position, walking.position, "{name} {own} {tick}");
                assert_eq!(pushed.is_grounded, walking.is_grounded);
                if stopped.is_some() {
                    assert_eq!(walking.velocity.x, 0.0);
                    break;
                }
                assert_eq!(pushed.velocity.x, own);
            }
        }
    }
}

/// `gap`'s ledge ends at 12. The tick that carries it past the edge finds no ground.
#[test]
fn a_push_carries_a_body_off_a_ledge() {
    let map = map("gap");
    let mut body = standing_at(11.8);
    pushed_tick(&mut body, &map, 6.0);
    assert!(body.is_grounded, "still over the edge");
    pushed_tick(&mut body, &map, 6.0);
    // Within `skin` of the edge or past it.
    assert!(!body.is_grounded, "{}", body.position.x);
    assert!(body.position.x > 12.0 - PARAMS.skin);
}

/// `flat` with the ground of each column from `from` on raised by this many blocks.
fn raised(from: usize, heights: &[usize]) -> SceneMap {
    let mut map = map("flat");
    for (column, height) in heights.iter().enumerate() {
        for row in &mut map.tiles[16 - height..16] {
            row[from + column].update("test:grass".to_string());
        }
    }
    map
}

/// Up ten one-block steps from column 10 and down again: a column for each step, and with
/// `wide` two.
fn stair(wide: bool) -> SceneMap {
    let each = if wide { 2 } else { 1 };
    let heights: Vec<usize> = (1..=10).chain((1..10).rev()).collect();
    let columns: Vec<usize> = heights
        .iter()
        .flat_map(|height| vec![*height; each])
        .collect();
    raised(10, &columns)
}

/// Each way a creature on the ground moves: a walk, a move, and a push alone.
fn on_foot(body: &mut Movement, map: &SceneMap, sign: f32, how: usize) -> Moved {
    let held = if sign < 0.0 {
        Direction::Left
    } else {
        Direction::Right
    };
    let (actions, way, push) = match how {
        0 => (walk(held), Walk::Free(1.0), 0.0),
        1 => (walk(held), Walk::InMove(0.6), 0.0),
        _ => (Actions::new(), Walk::InMove(0.0), 11.0 * sign),
    };
    body.update(&actions, map, DT, &PARAMS, way, push)
}

/// docs/spec/movement.md#one-block-steps
#[test]
fn a_creature_goes_up_and_down_a_stair_on_the_ground_in_every_tick() {
    for wide in [false, true] {
        let map = stair(wide);
        for (from, sign) in [(4.0, 1.0), (52.0, -1.0)] {
            for how in 0..3 {
                let mut body = standing_at(from);
                let (mut highest, mut climbed) = (0.0_f32, 0.0);
                for tick in 0..700 {
                    let moved = on_foot(&mut body, &map, sign, how);
                    assert_eq!(moved.wall, None, "{wide} {sign} {how} {tick}");
                    assert!(body.is_grounded, "{wide} {sign} {how} {tick}");
                    climbed += moved.climbed;
                    assert_eq!(climbed, 12.0 - body.position.y);
                    highest = highest.max(climbed);
                    if (body.position.x - from) * sign > 47.0 {
                        break;
                    }
                }
                assert_eq!((highest, climbed), (10.0, 0.0), "{wide} {sign} {how}");
                assert!((body.position.x - from) * sign > 47.0);
            }
        }
    }
}

#[test]
fn a_jump_starts_in_the_middle_of_a_stair() {
    let map = stair(false);
    for (from, direction) in [(4.0, Direction::Right), (40.0, Direction::Left)] {
        for ticks in 45..110 {
            let mut body = standing_at(from);
            run(&mut body, &map, &walk(direction.clone()), ticks);
            let y = body.position.y;
            run(
                &mut body,
                &map,
                &holding(direction.clone(), Direction::Up),
                1,
            );
            assert!(!body.is_grounded && body.velocity.y < 0.0, "{ticks}");
            assert!(body.position.y < y);
        }
    }
}

/// A step of one is walked over, both ways. A rise of two is a wall, and a drop of two a
/// fall.
#[test]
fn a_step_of_two_stops_a_creature_and_a_drop_of_two_is_a_fall() {
    for how in 0..3 {
        let map = raised(20, &[2; 10]);
        let mut body = standing_at(10.0);
        for _ in 0..200 {
            on_foot(&mut body, &map, 1.0, how);
        }
        assert_eq!(body.position, Vec2::new(18.0, 12.0), "{how}");
        assert_eq!(
            on_foot(&mut body, &map, 1.0, 2).wall,
            Some(Direction::Right)
        );

        for (height, falls) in [(1, false), (2, true)] {
            let map = raised(20, &[height; 10]);
            let mut body = standing_at(24.0);
            body.position.y -= height as f32;
            let mut fell = false;
            for _ in 0..90 {
                on_foot(&mut body, &map, 1.0, how);
                fell |= !body.is_grounded;
            }
            assert_eq!(fell, falls, "{how}, {height}");
            assert_eq!(body.position.y, 12.0);
        }
    }
}

/// With room for the body, and with a block less.
#[test]
fn a_step_under_a_low_roof_is_a_wall() {
    for (underside, goes_up) in [(11, true), (12, false)] {
        for column in [20, 19] {
            let mut map = raised(20, &[1; 10]);
            // Over the step, or already before it.
            for tile in &mut map.tiles[underside - 1][column..30] {
                tile.update("test:grass".to_string());
            }
            let mut body = standing_at(14.0);
            run(&mut body, &map, &walk(Direction::Right), 90);
            let past = body.position.x > 18.0;
            assert_eq!(past, goes_up, "{underside} {column}: {}", body.position);
            assert!(body.is_grounded);
        }
    }
}

/// In the air it meets the side of a step as that of any wall.
#[test]
fn a_creature_in_the_air_doesnt_go_up_a_step() {
    let map = raised(20, &[1; 10]);
    let mut body = standing_at(17.9);
    body.is_grounded = false;
    body.position.y -= 0.5;
    body.velocity.x = PARAMS.walk_speed;
    let moved = body.update(
        &walk(Direction::Right),
        &map,
        DT,
        &PARAMS,
        Walk::Free(1.0),
        0.0,
    );
    assert_eq!(moved.wall, Some(Direction::Right));
    assert_eq!(moved.climbed, 0.0);
}

/// In 6 ticks from rest and 12 from a run the other way, on the ground and in the air.
#[test]
fn a_walk_takes_time_to_change_its_speed() {
    let map = map("flat");
    let full = PARAMS.walk_speed;
    for in_the_air in [false, true] {
        for (from, ticks) in [(0.0, 6), (-full, 12)] {
            let mut body = standing_at(20.0);
            if in_the_air {
                body.is_grounded = false;
                body.position.y = 2.0;
            }
            body.velocity.x = from;
            for tick in 1..=ticks {
                assert!(body.velocity.x < full - 1e-3, "{from} {tick}");
                run(&mut body, &map, &walk(Direction::Right), 1);
            }
            assert!((body.velocity.x - full).abs() < 1e-3, "{from}");
        }
    }
}

/// How many times it jumps in 200 ticks with one press, in this tick.
fn jumps_with_a_press_in(body: &Movement, map: &SceneMap, press: usize) -> usize {
    let mut body = body.clone();
    let mut jumps = 0;
    for tick in 1..=200 {
        let actions = Actions {
            jump: tick == press,
            ..Actions::new()
        };
        let before = body.velocity.y;
        run(&mut body, map, &actions, 1);
        jumps += usize::from(before >= 0.0 && body.velocity.y < 0.0);
    }
    jumps
}

#[test]
fn a_press_just_before_landing_jumps_once() {
    let map = map("flat");
    let mut body = standing_at(20.0);
    body.is_grounded = false;
    body.position.y = 4.0;
    let mut falling = body.clone();
    let mut landing = 0;
    while !falling.is_grounded {
        run(&mut falling, &map, &Actions::new(), 1);
        landing += 1;
    }
    let early = PARAMS.jump_early as usize;
    for before in 0..12 {
        let jumps = jumps_with_a_press_in(&body, &map, landing - before);
        assert_eq!(jumps, usize::from(before <= early), "{before}");
    }
}

/// Off a drop too far to land on in that time.
#[test]
fn a_press_just_after_leaving_a_ledge_jumps_once() {
    let map = raised(0, &[10; 20]);
    let mut body = standing_at(19.9);
    body.position.y = 2.0;
    body.velocity.x = PARAMS.walk_speed;
    let mut leaving = 0;
    let mut walking = body.clone();
    while walking.is_grounded {
        run(&mut walking, &map, &Actions::new(), 1);
        leaving += 1;
    }
    let late = PARAMS.jump_late as usize;
    for after in 1..12 {
        let jumps = jumps_with_a_press_in(&body, &map, leaving + after);
        assert_eq!(jumps, usize::from(after <= late), "{after}");
    }
    // A second press, once it has jumped, does nothing.
    let mut jumped = walking;
    let press = Actions {
        jump: true,
        ..Actions::new()
    };
    run(&mut jumped, &map, &press, 1);
    let rising = jumped.velocity.y;
    run(&mut jumped, &map, &press, 1);
    assert!(rising < 0.0 && jumped.velocity.y > rising);
}

/// It is dropped, as any press in a move is.
#[test]
fn a_press_in_a_move_isnt_kept() {
    let map = map("flat");
    let mut body = standing_at(20.0);
    let press = Actions {
        jump: true,
        ..Actions::new()
    };
    move_tick(&mut body, &map, &press, 0.0);
    run(&mut body, &map, &Actions::new(), 3);
    assert!(body.is_grounded && body.press_left == 0);
}

/// Every place that a body can stand in `rough` when it starts at `x`, by walks and jumps.
fn reached_in_rough(x: f32) -> std::collections::HashSet<(i32, i32)> {
    let map = map("rough");
    let mut start = standing_at(x);
    start.position.y = 0.0;
    run(&mut start, &map, &Actions::new(), 200);
    let place = |body: &Movement| {
        (
            body.position.x.round() as i32,
            body.position.y.round() as i32,
        )
    };
    let mut reached = std::collections::HashSet::from([place(&start)]);
    let mut open = vec![start];
    while let Some(from) = open.pop() {
        for direction in [Direction::Left, Direction::Right] {
            // How long it runs up, and how long it holds the key in the air.
            for (run_up, jumps, held) in
                [(6, false, 0), (0, true, 60), (8, true, 60), (0, true, 24)]
            {
                let mut body = from.clone();
                run(&mut body, &map, &walk(direction.clone()), run_up);
                if jumps && body.is_grounded {
                    run(
                        &mut body,
                        &map,
                        &holding(direction.clone(), Direction::Up),
                        1,
                    );
                    let mut ticks = 0;
                    while !body.is_grounded && ticks < 200 {
                        let actions = if ticks < held {
                            walk(direction.clone())
                        } else {
                            Actions::new()
                        };
                        run(&mut body, &map, &actions, 1);
                        ticks += 1;
                    }
                }
                run(&mut body, &map, &Actions::new(), 60);
                if body.is_grounded && reached.insert(place(&body)) {
                    open.push(body);
                }
            }
        }
    }
    reached
}

/// So that a ledge there is a choice, and never the only way.
#[test]
fn jumps_alone_cross_rough_both_ways() {
    let has = |places: &std::collections::HashSet<(i32, i32)>, columns: std::ops::Range<i32>| {
        places.iter().any(|(x, _)| columns.contains(x))
    };
    let from_the_left = reached_in_rough(4.0);
    assert!(has(&from_the_left, 192..198));
    let from_the_right = reached_in_rough(194.0);
    assert!(
        has(&from_the_right, 1..8),
        "{:?}",
        from_the_right.iter().min()
    );
    // The bottom of the valley's pit and of the other, and each platform.
    for (x, y) in [
        (86, 33),
        (138, 23),
        (82, 11),
        (91, 11),
        (87, 18),
        (95, 14),
        (109, 6),
        (125, 7),
    ] {
        let near = |places: &std::collections::HashSet<(i32, i32)>| {
            places.iter().any(|at| (at.0 - x).abs() <= 2 && at.1 == y)
        };
        assert!(near(&from_the_left) || near(&from_the_right), "({x}, {y})");
    }
}
