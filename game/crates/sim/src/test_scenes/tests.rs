use std::collections::HashSet;

use data::assets;
use data::items::ItemType;
use data::params::Params;

use super::*;
use crate::creature::Creature;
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
        assert_eq!(map.tiles.len(), scene.rows.len(), "{name}");
        for row in scene.rows {
            assert_eq!(row.len(), map.width as usize, "{name}");
        }
        // The view is 15 blocks wide and a little over 8 high.
        assert!(map.width >= 15 && map.height >= 9, "{name}");
    }
}

#[test]
fn a_map_has_the_tiles_its_rows_show() {
    assets::init();
    let map = get("step").unwrap().map();
    for (x, y, solid) in [
        (9, 7, false),
        (10, 7, true),
        (10, 6, false),
        (0, 8, true),
        (19, 9, true),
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
        "flat, wall, step, gap, ceiling, corner, edge, dummy, brink, duel"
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
        assert_eq!(movement.size, vec2(1.0, 2.0));
        assert_clear(&instance.player.creature, &instance.scene().tiles, name);
    }
}

fn assert_clear(creature: &Creature, map: &SceneMap, name: &str) {
    let Movement { position, size, .. } = &creature.movement;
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

/// Clear of solid tiles, on the ground, facing the player, and in view with it.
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
        assert!(to_player.abs() < 7.0, "{name}: too far to see");
        let towards = if to_player < 0.0 {
            Facing::Left
        } else {
            Facing::Right
        };
        assert_eq!(dummy.facing, towards, "{name}");
        crate::step(&mut instance, &Actions::new(), &params);
        let movement = &instance.dummies[0].creature.movement;
        assert!(movement.is_grounded, "{name}");
        assert_eq!(movement.position, start.start, "{name}");
    }
    assert_eq!(with_a_dummy, ["dummy", "brink", "duel"]);
}

/// With a weapon that has a strike, or it would ask for one in vain.
#[test]
fn only_the_dummy_in_duel_swings() {
    assets::init();
    for scene in &TEST_SCENES {
        let Some(dummy) = &scene.dummy else {
            continue;
        };
        let expected = (scene.name == "duel").then_some(120);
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

/// The swinging dummy goes a long way in a few minutes, and would walk off the map.
#[test]
fn duel_has_a_wall_at_each_end() {
    assets::init();
    for row in &get("duel").unwrap().map().tiles {
        for end in [row.first(), row.last()] {
            assert!(end.unwrap().tile_data.is_solid);
        }
    }
}

/// `corner` is about a fall, so it starts in the air.
#[test]
fn the_player_starts_on_the_ground_except_in_corner() {
    assets::init();
    let params = Params::for_tests();
    for scene in &TEST_SCENES {
        let mut instance = Instance::in_test_scene(scene, &params);
        crate::step(&mut instance, &Actions::new(), &params);
        let movement = &instance.player.creature.movement;
        let falls = scene.name == "corner";
        assert_eq!(movement.is_grounded, !falls, "{}", scene.name);
        assert_eq!(movement.position != scene.start, falls, "{}", scene.name);
    }
}
