use std::collections::HashSet;

use data::assets;
use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH, TILE_SIZE};
use data::items::ItemType;
use data::params::Params;

use super::*;
use crate::balance::BalanceState;
use crate::creature::Creature;
use crate::helper::direction::Direction;
use crate::instance::Instance;
use crate::movement::Movement;
use crate::player::Actions;
use crate::rect::Rect;

#[test]
fn every_scene_is_well_formed() {
    assets::init();
    let names: HashSet<&str> = TEST_SCENES.iter().map(|scene| scene.name).collect();
    assert_eq!(names.len(), TEST_SCENES.len(), "two scenes share a name");
    for scene in &TEST_SCENES {
        let name = scene.name;
        let map = scene.map();
        assert_eq!(map.tiles.len(), map.height as usize, "{name}");
        for row in scene.rows {
            assert_eq!(row.len(), scene.rows[0].len(), "{name}");
        }
        let view = vec2(LOGICAL_WIDTH, LOGICAL_HEIGHT) / TILE_SIZE;
        assert!(map.width as f32 > view.x, "{name}");
        assert!(map.height as f32 > view.y, "{name}");
    }
}

#[test]
fn a_map_has_the_tiles_its_rows_show() {
    assets::init();
    let map = get("step").unwrap().map();
    for (x, y, solid) in [
        (19, 14, false),
        (20, 14, true),
        (20, 13, false),
        (0, 16, true),
        (39, 19, true),
        // Past its rows' ends, to the right and down.
        (63, 14, true),
        (63, 13, false),
        (0, 35, true),
    ] {
        assert_eq!(map.tiles[y][x].tile_data.is_solid, solid, "({x}, {y})");
    }
}

#[test]
fn a_scene_is_found_by_its_name() {
    for scene in &TEST_SCENES {
        assert_eq!(get(scene.name), Some(scene));
    }
    assert_eq!(get("nope"), None);
    assert_eq!(
        names(),
        "flat, wall, step, gap, ceiling, corner, edge, dummy, brink, duel, pen, crawl, rough, ledge, shaft"
    );
}

#[test]
fn the_player_starts_at_the_scenes_start_and_clear_of_solid_tiles() {
    assets::init();
    let params = Params::for_tests();
    for scene in &TEST_SCENES {
        let name = scene.name;
        let instance = Instance::in_test_scene(scene, &params);
        assert_eq!(instance.scene().scene_id, name);
        assert_eq!(instance.tick, 0);
        let movement = &instance.player.creature.movement;
        assert_eq!(movement.position, scene.start, "{name}");
        // The maps are sized for this body.
        assert_eq!(movement.size, vec2(2.0, 4.0));
        assert_clear(&instance.player.creature, &instance.scene().tiles, name);
    }
}

/// Of one that starts down, only the lower half: its hitbox can be in a roof.
fn assert_clear(creature: &Creature, map: &SceneMap, name: &str) {
    let Movement { position, size, .. } = &creature.movement;
    let (mut position, mut size) = (*position, *size);
    if creature.balance.is_down() {
        size.y /= 2.0;
        position.y += size.y;
    }
    // Touching counts as overlapping, so a little smaller than the body.
    let inside = Rect::new(
        position.x + 0.01,
        position.y + 0.01,
        size.x - 0.02,
        size.y - 0.02,
    );
    for (y, row) in map.tiles.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            let bounds = Rect::new(x as f32, y as f32, 1.0, 1.0);
            let clear = !tile.tile_data.is_solid || !inside.overlaps(&bounds);
            let creature = &creature.name;
            assert!(clear, "{name}: {creature} starts in ({x}, {y})");
        }
    }
}

/// Clear of solid tiles, on the ground, facing the player, and in view with it. In `crawl`
/// it lies.
#[test]
fn a_scenes_dummy_stands_across_from_the_player() {
    assets::init();
    let params = Params::for_tests();
    let mut with_a_dummy = Vec::new();
    for scene in &TEST_SCENES {
        let name = scene.name;
        let mut instance = Instance::in_test_scene(scene, &params);
        assert_eq!(instance.dummies.len(), usize::from(scene.dummy.is_some()));
        let Some(start) = &scene.dummy else {
            continue;
        };
        with_a_dummy.push(name);
        let dummy = &instance.dummies[0].creature;
        assert_clear(dummy, &instance.scene().tiles, name);
        let to_player = scene.start.x - start.start.x;
        assert!(to_player.abs() < 28.0, "{name}: too far to see");
        let towards = if to_player < 0.0 {
            Facing::Left
        } else {
            Facing::Right
        };
        assert_eq!(dummy.facing, towards, "{name}");
        if scene.starts_down {
            continue;
        }
        crate::step(&mut instance, &Actions::new(), &params);
        let movement = &instance.dummies[0].creature.movement;
        assert!(movement.is_grounded, "{name}");
        assert_eq!(movement.position, start.start, "{name}");
    }
    assert_eq!(
        with_a_dummy,
        ["dummy", "brink", "duel", "pen", "crawl", "shaft"]
    );
}

/// With a weapon that has a strike, or it would ask for one in vain.
#[test]
fn only_the_dummies_in_duel_pen_and_shaft_swing() {
    assets::init();
    for scene in &TEST_SCENES {
        let Some(dummy) = &scene.dummy else {
            continue;
        };
        let swings = ["duel", "pen", "shaft"].contains(&scene.name);
        let expected = swings.then_some(SWING_EVERY);
        assert_eq!(dummy.swings_every, expected, "{}", scene.name);
        if expected.is_some() {
            let weapon = &assets::items::get(dummy.weapon.unwrap()).unwrap().item_type;
            let ItemType::Weapon(weapon) = weapon else {
                panic!("{}: not a weapon", scene.name);
            };
            let moveset = assets::movesets::get(weapon.moveset.as_ref().unwrap()).unwrap();
            assert!(!moveset.strikes.is_empty(), "{}", scene.name);
        }
    }
}

/// The dummy in `duel` goes a long way in a few minutes, and would walk off the map. So would
/// a player who still holds the key that they crawled out with. In `pen` the wall is part of
/// the question.
#[test]
fn some_scenes_have_a_wall_at_each_end() {
    assets::init();
    for name in ["duel", "pen", "crawl", "rough", "shaft"] {
        for row in &get(name).unwrap().map().tiles {
            for end in [row.first(), row.last()] {
                assert!(end.unwrap().tile_data.is_solid, "{name}");
            }
        }
    }
}

/// The dummy gets out at the right end by itself, and the player only by a key, either way.
/// The same run twice gives the same digest in every tick.
#[test]
fn everyone_in_crawl_crawls_out() {
    assets::init();
    let params = Params::for_tests();
    let scene = get("crawl").unwrap();
    let run = |direction: Direction| {
        let mut instance = Instance::in_test_scene(scene, &params);
        // With its whole wait to come.
        let left = params.fall.wait;
        let lies = BalanceState::Falling { left };
        assert!(instance.creatures().all(|one| one.balance.state == lies));
        let actions = Actions {
            direction,
            ..Actions::new()
        };
        let mut digests = Vec::new();
        for _ in 0..500 {
            crate::step(&mut instance, &actions, &params);
            digests.push(instance.digest());
        }
        let dummy = &instance.dummies[0].creature;
        assert!(dummy.can_act());
        assert_eq!(dummy.movement.position, vec2(32.0, 12.0));
        let player = &instance.player.creature;
        let x = player.can_act().then_some(player.movement.position.x);
        (x, digests)
    };
    // On to the walls.
    for (direction, x) in [
        (Direction::None, None),
        (Direction::Left, Some(2.0)),
        (Direction::Right, Some(44.0)),
    ] {
        let (found, digests) = run(direction.clone());
        assert_eq!(found, x, "{direction:?}");
        assert_eq!(run(direction).1, digests);
    }
}

/// `corner` is about a fall, so it starts in the air. In `crawl` nobody stands.
#[test]
fn the_player_starts_on_the_ground_except_in_corner_and_crawl() {
    assets::init();
    let params = Params::for_tests();
    for scene in TEST_SCENES.iter().filter(|scene| !scene.starts_down) {
        let mut instance = Instance::in_test_scene(scene, &params);
        crate::step(&mut instance, &Actions::new(), &params);
        let movement = &instance.player.creature.movement;
        let falls = scene.name == "corner";
        assert_eq!(movement.is_grounded, !falls, "{}", scene.name);
        assert_eq!(movement.position != scene.start, falls, "{}", scene.name);
    }
}
