use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH};
use data::params::Params;
use sim::kinematics::Facing;
use sim::player::Player;

use super::*;
use crate::color::BLANK;
use crate::pixels::Pixels;
use crate::threepatch::tests::graphics;

/// The hitbox's top-left corner on the canvas, for a `player` at 8,6 in a view
/// around the middle of its hitbox.
const CORNER: (u32, u32) = (896, 412);

/// Standing, with the hitbox's corner at 8,6 on the map.
fn player(facing: Facing) -> Player {
    graphics();
    let mut player = Player::new(&Params::for_tests());
    let creature = &mut player.creature;
    creature.movement.position = vec2(8.0, 6.0);
    let height = creature.movement.size.y;
    creature.kinematics.update(0.0, height, facing, 1.0 / 60.0);
    player
}

/// The player alone, on a see-through canvas.
fn draw(player: &Player) -> Pixels {
    let (gpu, painter) = graphics();
    let target = painter.target(LOGICAL_WIDTH as u32, LOGICAL_HEIGHT as u32);
    let mut canvas = Canvas::new(painter, &target.texture, BLANK);
    let mut terrain = Params::for_tests().terrain;
    terrain.size = (20, 12);
    let scene = Scene::new("a".into(), "b".into(), "c".into(), &terrain);
    draw_player(&mut canvas, &player.creature, &scene, (8.5, 7.0));
    canvas.finish();
    gpu.read(&target.texture)
}

/// The first and last column and row that hold anything, as left, top, right
/// and bottom.
fn bounds(picture: &Pixels) -> [u32; 4] {
    let all = (0..picture.height).flat_map(|y| (0..picture.width).map(move |x| (x, y)));
    all.filter(|&(x, y)| picture.get(x, y) != [0; 4])
        .map(|(x, y)| [x, y, x, y])
        .reduce(|a, b| [a[0].min(b[0]), a[1], a[2].max(b[2]), b[3]])
        .expect("nothing was drawn")
}

/// The body's textures by their colours. They share none, so a pixel's colour
/// says which one it is from.
fn textures() -> HashMap<[u8; 4], String> {
    let names = ["test:basalt_top", "test:acacia_log", "test:deepslate"];
    let mut colours = HashMap::new();
    for (key, bytes) in assets::files_with_extension("png") {
        if !names.contains(&key.as_str()) {
            continue;
        }
        for colour in Pixels::from_png(bytes).unwrap().bytes.as_chunks().0 {
            let other = colours.insert(*colour, key.clone());
            assert!(other.is_none_or(|other| other == key), "{key}: {colour:?}");
        }
    }
    colours
}

/// The soles are on the hitbox's last row, 667, and the knees stick out of it to
/// the front.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_standing_player_covers_the_right_pixels() {
    let right = draw(&player(Facing::Right));
    assert_eq!(bounds(&right), [894, 416, 1048, 667]);
    let left = draw(&player(Facing::Left));
    assert_eq!(bounds(&left), [871, 416, 1025, 667]);
}

/// Pixels are from the hitbox's corner. A turn the wrong way leaves the ones
/// marked * bare.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn every_part_is_in_its_place_and_order() {
    const STONE: Option<&str> = Some("test:basalt_top");
    const WOOD: Option<&str> = Some("test:acacia_log");
    const SLATE: Option<&str> = Some("test:deepslate");
    let picture = draw(&player(Facing::Right));
    let textures = textures();
    for (x, y, expected, part) in [
        (64, 20, STONE, "head"),
        (64, 120, STONE, "torso"),
        (8, 80, WOOD, "upper arm"),
        (8, 160, WOOD, "forearm"),
        (8, 128, STONE, "elbow, over the arm"),
        (8, 188, STONE, "hand, over the arm"),
        (102, 150, SLATE, "right thigh, over the torso *"),
        (114, 242, SLATE, "right shin *"),
        (140, 200, STONE, "right knee"),
        (94, 252, STONE, "right foot"),
        (116, 188, STONE, "right hand, over the right thigh"),
        (8, 118, STONE, "elbow, near its top"),
        (8, 198, STONE, "hand, near its bottom"),
        (0, 100, WOOD, "upper arm, at its left edge"),
        (64, 2, None, "above the head"),
        (8, 202, None, "below the hand"),
    ] {
        let colour = picture.get(CORNER.0 + x, CORNER.1 + y);
        let found = textures.get(&colour).map(String::as_str);
        assert_eq!(found, expected, "{part}: {colour:?}");
        assert_eq!(colour == [0; 4], expected.is_none(), "{part}: {colour:?}");
    }
}

/// Standing, the only joint under a later limb is a knee behind a hand, and they
/// share a texture. So this lifts the left thigh until its knee is behind the right
/// thigh.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_limb_is_drawn_over_the_joints_of_the_one_before() {
    let mut player = player(Facing::Right);
    let left = &mut player.creature.kinematics.leg_set.legs[0];
    left.upper.angle = -FRAC_PI_2;
    left.lower.angle = 0.0;
    let picture = draw(&player);
    let colour = picture.get(CORNER.0 + 96, CORNER.1 + 160);
    assert_eq!(textures()[&colour], "test:deepslate");
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_player_between_pixels_is_drawn_at_the_nearest_whole_one() {
    let mut player = player(Facing::Right);
    let whole = draw(&player);
    player.creature.movement.position.x = 8.0 + 0.3 / TILE_SIZE;
    // Not `assert_eq`, which would print every byte.
    assert!(draw(&player) == whole);
    player.creature.movement.position.x = 8.0 + 0.6 / TILE_SIZE;
    assert_eq!(bounds(&draw(&player)), [895, 416, 1049, 667]);
}

/// Offsets both ways and none: the player's torso has only a small one, up.
#[test]
fn a_torsos_offset_moves_it_up() {
    for (vertical_offset, y) in [(0.5, 0.0), (0.0, 1.5), (-0.5, 3.0)] {
        let torso = TorsoRegistryData {
            width: 1.0,
            height: 0.5,
            vertical_offset,
            sprite: String::new(),
        };
        assert_eq!(torso_centre(&torso, vec2(2.0, 3.0)), vec2(1.0, y));
    }
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
#[should_panic(expected = "Could not find kinematics blueprint 'soulrend:missing'")]
fn a_body_that_isnt_registered_panics() {
    let mut player = player(Facing::Right);
    player.creature.movement.kinematics_id = "soulrend:missing".to_string();
    draw(&player);
}
