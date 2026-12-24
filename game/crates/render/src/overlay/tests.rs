use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH};
use sim::test_scenes;

use super::*;
use crate::color::BLANK;
use crate::pixels::Pixels;
use crate::sprites::tests::init_assets;
use crate::threepatch::tests::graphics;

/// A player who has just been put at `position` in a test scene, on the ground.
fn standing(scene: &str, position: Vec2) -> Instance {
    init_assets();
    let mut instance =
        Instance::in_test_scene(test_scenes::get(scene).unwrap(), &Params::for_tests());
    let movement = &mut instance.player.creature.movement;
    movement.position = position;
    movement.is_grounded = true;
    instance
}

/// The overlay alone, on a see-through canvas, in a view around the middle of
/// the instance's hitbox.
fn draw(instance: &Instance, shown: &Creature) -> Pixels {
    let (gpu, painter) = graphics();
    let target = painter.target(LOGICAL_WIDTH as u32, LOGICAL_HEIGHT as u32);
    let mut canvas = Canvas::new(painter, &target.texture, BLANK);
    let movement = &instance.player.creature.movement;
    let centre = movement.position + movement.size / 2.0;
    draw_overlay(
        &mut canvas,
        instance,
        shown,
        centre.into(),
        &Params::for_tests(),
    );
    canvas.finish();
    gpu.read(&target.texture)
}

/// The first and last column and row that hold `color`, as left, top, right and
/// bottom.
fn bounds(picture: &Pixels, color: Color) -> Option<[u32; 4]> {
    let color = color.to_bytes();
    let all = (0..picture.height).flat_map(|y| (0..picture.width).map(move |x| (x, y)));
    all.filter(|&(x, y)| picture.get(x, y) == color)
        .map(|(x, y)| [x, y, x, y])
        .reduce(|a, b| [a[0].min(b[0]), a[1], a[2].max(b[2]), b[3]])
}

/// Where the hitbox is in `flat` for a player at 4,6, and the three tiles under
/// it. The view's corner is at 0,1.5625.
const HITBOX: Option<[u32; 4]> = Some([512, 568, 639, 823]);
const GROUND: Option<[u32; 4]> = Some([384, 824, 767, 951]);

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_standing_players_hitbox_and_ground_are_outlined() {
    let instance = standing("flat", Vec2::new(4.0, 6.0));
    let picture = draw(&instance, &instance.player.creature);
    assert_eq!(bounds(&picture, GROUNDED_COLOR), HITBOX);
    assert_eq!(bounds(&picture, TILE_COLOR), GROUND);
    assert_eq!(bounds(&picture, AIRBORNE_COLOR), None);
    assert_eq!(bounds(&picture, VELOCITY_COLOR), None);
    // Only outlines: the middles are bare.
    for (x, y) in [(516, 572), (576, 696), (635, 819), (576, 888)] {
        assert_eq!(picture.get(x, y), [0; 4], "{x}, {y}");
    }
    // Each tile has its own, side by side with the next one's.
    for (x, colour) in [
        (507, [0; 4]),
        (508, TILE_COLOR.to_bytes()),
        (515, TILE_COLOR.to_bytes()),
        (516, [0; 4]),
    ] {
        assert_eq!(picture.get(x, 888), colour, "{x}");
    }
}

/// The view's corner is at 4,1.5625, the wall is column 12, and the search goes
/// up to row 5.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_wall_beside_the_player_is_outlined() {
    let instance = standing("wall", Vec2::new(11.0, 6.0));
    let picture = draw(&instance, &instance.player.creature);
    assert_eq!(bounds(&picture, TILE_COLOR), Some([768, 440, 1151, 951]));
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn in_the_air_the_hitbox_is_another_colour() {
    let mut instance = standing("flat", Vec2::new(4.0, 6.0));
    instance.player.creature.movement.is_grounded = false;
    let picture = draw(&instance, &instance.player.creature);
    assert_eq!(bounds(&picture, AIRBORNE_COLOR), HITBOX);
    assert_eq!(bounds(&picture, GROUNDED_COLOR), None);
}

/// 5 blocks a second is 128 canvas pixels in the line's 0.2 s.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_velocity_is_a_line_from_the_middle() {
    for (velocity, expected) in [
        (Vec2::new(5.0, 0.0), [576, 694, 703, 697]),
        (Vec2::new(0.0, -5.0), [574, 568, 577, 695]),
    ] {
        let mut instance = standing("flat", Vec2::new(4.0, 6.0));
        instance.player.creature.movement.velocity = velocity;
        let picture = draw(&instance, &instance.player.creature);
        assert_eq!(bounds(&picture, VELOCITY_COLOR), Some(expected));
    }
}

/// Between two ticks the player is drawn beside where the last tick left it. The
/// tiles are the ones that the tick knows.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_hitbox_is_where_the_player_is_shown() {
    let instance = standing("flat", Vec2::new(4.0, 6.0));
    let mut shown = instance.player.creature.clone();
    shown.movement.position.x += 0.5;
    let picture = draw(&instance, &shown);
    let expected = Some([576, 568, 703, 823]);
    assert_eq!(bounds(&picture, GROUNDED_COLOR), expected);
    assert_eq!(bounds(&picture, TILE_COLOR), GROUND);
}

#[test]
fn the_numbers_are_the_ticks() {
    let mut instance = standing("flat", Vec2::new(4.12345, 6.0));
    instance.tick = 42;
    instance.player.creature.movement.velocity = Vec2::new(-7.0, 0.36666);
    assert_eq!(
        numbers(&instance),
        [
            "tick: 42",
            "position: 4.123, 6.000",
            "velocity: -7.000, 0.367",
            "is_grounded: true",
        ]
    );
}

/// The prompt's last row is 87. The panel is as wide for a fast fall as for a
/// player who stands.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_numbers_are_on_a_panel_under_the_prompt() {
    let mut instance = standing("flat", Vec2::new(4.0, 6.0));
    let movement = &mut instance.player.creature.movement;
    movement.velocity = Vec2::new(-7.0, -11.0);
    movement.is_grounded = false;
    let picture = draw(&instance, &instance.player.creature);
    let panel = bounds(&picture, PANEL_COLOR).unwrap();
    assert_eq!(panel, [0, 96, 559, 275]);
    let [left, top, right, bottom] = bounds(&picture, WHITE).unwrap();
    assert!(left >= 10 && right < 550, "{left} to {right}");
    assert!(top >= 106 && bottom < 266, "{top} to {bottom}");
}
