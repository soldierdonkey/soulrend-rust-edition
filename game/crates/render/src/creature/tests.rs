use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

use data::assets;
use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH};
use data::items::{HeldWeapon, WeaponType};
use data::params::Params;
use data::poses::PoseRegistryData;
use sim::kinematics::{Facing, Pose};
use sim::player::Player;

use super::*;
use crate::canvas::turn;
use crate::color::BLANK;
use crate::pixels::Pixels;
use crate::threepatch::tests::graphics;

/// The hitbox's top-left corner on the canvas, for a `player` at 16,12 in the
/// view of the top left corner of a map.
const CORNER: (u32, u32) = (512, 384);

/// Standing, with the hitbox's corner at 16,12 on the map.
fn player(facing: Facing) -> Player {
    graphics();
    let mut player = Player::new(&Params::for_tests());
    let creature = &mut player.creature;
    creature.movement.position = vec2(16.0, 12.0);
    creature.face(facing);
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
    terrain.size = (64, 36);
    let scene = Scene::new("a".into(), "b".into(), "c".into(), &terrain);
    draw_creature(&mut canvas, &player.creature, &scene, (17.0, 14.0));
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

/// The soles are on the hitbox's last row, 511, and the knees stick out of it to
/// the front.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_standing_player_covers_the_right_pixels() {
    let right = draw(&player(Facing::Right));
    assert_eq!(bounds(&right), [511, 386, 587, 511]);
    let left = draw(&player(Facing::Left));
    assert_eq!(bounds(&left), [500, 386, 576, 511]);
}

/// Its sprites are drawn for a creature that faces right. The legs keep their order, so
/// where they cross they aren't the mirror of each other.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_player_facing_left_is_mirrored_with_its_sprites() {
    let [right, left] = [Facing::Right, Facing::Left].map(|facing| draw(&player(facing)));
    for (x, y) in (0..64).flat_map(|x| (4..70).map(move |y| (x, y))) {
        let (y, mirrored) = (CORNER.1 + y, CORNER.0 + 63 - x);
        assert_eq!(left.get(CORNER.0 + x, y), right.get(mirrored, y), "{x},{y}");
    }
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
        (32, 10, STONE, "head"),
        (32, 60, STONE, "torso"),
        (4, 40, WOOD, "upper arm"),
        (4, 80, WOOD, "forearm"),
        (4, 64, STONE, "elbow, over the arm"),
        (4, 94, STONE, "hand, over the arm"),
        (51, 75, SLATE, "right thigh, over the torso *"),
        (58, 117, SLATE, "right shin *"),
        (70, 100, STONE, "right knee"),
        (47, 126, STONE, "right foot"),
        (58, 94, STONE, "right hand, over the right thigh"),
        (4, 59, STONE, "elbow, near its top"),
        (4, 99, STONE, "hand, near its bottom"),
        (0, 50, WOOD, "upper arm, at its left edge"),
        (32, 1, None, "above the head"),
        (4, 101, None, "below the hand"),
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
    let colour = picture.get(CORNER.0 + 48, CORNER.1 + 80);
    assert_eq!(textures()[&colour], "test:deepslate");
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_player_between_pixels_is_drawn_at_the_nearest_whole_one() {
    let mut player = player(Facing::Right);
    let whole = draw(&player);
    player.creature.movement.position.x = 16.0 + 0.3 / TILE_SIZE;
    // Not `assert_eq`, which would print every byte.
    assert!(draw(&player) == whole);
    player.creature.movement.position.x = 16.0 + 0.6 / TILE_SIZE;
    assert_eq!(bounds(&draw(&player)), [512, 386, 588, 511]);
}

/// A sprite 32 pixels wide and 16 tall, whose line from grip to tip goes 12
/// right and 5 up: 13 pixels, which `length` makes 2 blocks.
#[test]
fn a_weapons_grip_is_in_the_hand_and_its_tip_along_its_angle() {
    let weapon = WeaponType {
        sprite: String::new(),
        weight_index: 1.0,
        moveset: None,
        length: 2.0,
        grip: (0.25, 0.75),
        tip: (0.625, 0.4375),
        edge: (0.0, 1.0),
    };
    let size = vec2(32.0, 16.0);
    let scale = 2.0 * TILE_SIZE / 13.0;
    let origin = vec2(100.0, 200.0);
    let hand = vec2(100.0, 200.0) + vec2(0.5, 1.5) * TILE_SIZE;
    for (facing, sign) in [(Facing::Right, 1.0), (Facing::Left, -1.0)] {
        for angle in [0.0, -FRAC_PI_2, -2.6, 1.0].map(|angle| angle * sign) {
            let held = WeaponInHand {
                weapon: &weapon,
                grip: vec2(0.5, 1.5),
                angle,
                facing,
            };
            let (dest, params) = place_weapon(&held, size, origin);
            assert_eq!(params.flip_x, facing == Facing::Right);
            assert_eq!(params.pivot, hand);
            assert!((dest.w - 32.0 * scale).abs() < 1e-2, "{dest:?}");
            assert!((dest.h - 16.0 * scale).abs() < 1e-2, "{dest:?}");
            // Where a point of the sprite, as a fraction of it, is drawn.
            let drawn = |x: f32, y: f32| {
                let x = if params.flip_x { 1.0 - x } else { x };
                let point = vec2(dest.x + x * dest.w, dest.y + y * dest.h);
                turn(point, params.rotation, params.pivot)
            };
            let forward = vec2(-angle.sin(), angle.cos());
            let grip = drawn(0.25, 0.75);
            assert!(grip.abs_diff_eq(hand, 1e-2), "{facing:?} {angle}: {grip}");
            let tip = drawn(0.625, 0.4375);
            let expected = hand + forward * 2.0 * TILE_SIZE;
            assert!(tip.abs_diff_eq(expected, 1e-2), "{facing:?} {angle}: {tip}");
            // The sprite's top left is on the left of the line. It leads: it is
            // ahead of the line in a swing forward, clockwise facing right.
            let ahead = forward.perp() * sign;
            let side = (drawn(0.0, 0.0) - hand).dot(ahead);
            assert!(side > 0.0, "{facing:?} {angle}: {side}");
        }
    }
}

/// The hand is in front of the torso, and the axe hangs down from it.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_weapon_is_over_the_torso_and_under_the_hand() {
    let mut player = player(Facing::Right);
    let creature = &mut player.creature;
    creature.kinematics.pose.now = Pose::of(&PoseRegistryData {
        front_hand: Some((-0.8, -0.6)),
        weapon: Some(0.0),
        ..Default::default()
    });
    creature.stand();
    let without = draw(&player);
    let axe = HeldWeapon::OneHand("test:iron_axe".to_string());
    player.creature.kinematics.arm_pairs[0].weapon = Some(axe);
    let with = draw(&player);
    let changed = |x: u32, y: u32| {
        let (x, y) = (CORNER.0 + x, CORNER.1 + y);
        with.get(x, y) != without.get(x, y)
    };
    // The hand is 12 x 12 pixels around 33,53, and the torso ends at 80.
    for (x, y) in (28..38).flat_map(|x| (48..58).map(move |y| (x, y))) {
        assert!(!changed(x, y), "{x},{y} is the hand");
    }
    for y in [63, 70, 77] {
        assert!(changed(33, y), "{y} is the shaft, over the torso");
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
