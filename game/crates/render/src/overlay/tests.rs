use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, SQRT_2};

use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH};
use sim::balance::BalanceState;
use sim::combat::{CurrentMove, Hit, Met, ParryResult};
use sim::dummy::{Dummy, DummyStart};
use sim::kinematics::{BodyPart, Facing, LimbPart};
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

/// With each creature shown where the last tick left it.
fn all(instance: &Instance) -> Vec<Creature> {
    instance.creatures().cloned().collect()
}

/// Puts a dummy in the instance, on the ground.
fn add_dummy(instance: &mut Instance, start: Vec2) -> &mut Creature {
    let start = DummyStart {
        start,
        facing: Facing::Left,
        weapon: None,
        swings_every: None,
    };
    instance
        .dummies
        .push(Dummy::new(&start, &Params::for_tests()));
    let dummy = instance.dummies.last_mut().unwrap();
    dummy.creature.movement.is_grounded = true;
    &mut dummy.creature
}

/// The overlay alone, on a see-through canvas, in a view around the middle of
/// the instance's hitbox.
fn draw(instance: &Instance, shown: &[Creature]) -> Pixels {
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
    let picture = draw(&instance, &all(&instance));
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
    let picture = draw(&instance, &all(&instance));
    assert_eq!(bounds(&picture, TILE_COLOR), Some([768, 440, 1151, 951]));
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn in_the_air_the_hitbox_is_another_colour() {
    let mut instance = standing("flat", Vec2::new(4.0, 6.0));
    instance.player.creature.movement.is_grounded = false;
    let picture = draw(&instance, &all(&instance));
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
        let picture = draw(&instance, &all(&instance));
        assert_eq!(bounds(&picture, VELOCITY_COLOR), Some(expected));
    }
}

/// As long as the velocity's for the same speed, and just under it.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_push_is_a_line_under_the_velocitys() {
    let mut instance = standing("flat", Vec2::new(4.0, 6.0));
    let picture = draw(&instance, &all(&instance));
    assert_eq!(bounds(&picture, PUSH_COLOR), None);
    instance.player.creature.movement.velocity.x = 5.0;
    for (push, expected) in [(5.0, [576, 698, 703, 701]), (-2.5, [512, 698, 575, 701])] {
        instance.player.creature.balance.push = push;
        let picture = draw(&instance, &all(&instance));
        assert_eq!(bounds(&picture, PUSH_COLOR), Some(expected), "{push}");
        let velocity = Some([576, 694, 703, 697]);
        assert_eq!(bounds(&picture, VELOCITY_COLOR), velocity);
    }
}

/// Between two ticks the player is drawn beside where the last tick left it. The
/// tiles are the ones that the tick knows.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_hitbox_is_where_the_player_is_shown() {
    let instance = standing("flat", Vec2::new(4.0, 6.0));
    let mut shown = all(&instance);
    shown[0].movement.position.x += 0.5;
    let picture = draw(&instance, &shown);
    let expected = Some([576, 568, 703, 823]);
    assert_eq!(bounds(&picture, GROUNDED_COLOR), expected);
    assert_eq!(bounds(&picture, TILE_COLOR), GROUND);
}

/// The two hitboxes, each with its own colour, line and place shown. The view's
/// corner is at 0,1.5625.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn each_creature_has_its_hitbox_tiles_and_velocity() {
    let mut instance = standing("flat", Vec2::new(4.0, 6.0));
    add_dummy(&mut instance, Vec2::new(10.0, 6.0));
    let picture = draw(&instance, &all(&instance));
    let tile = TILE_COLOR.to_bytes();
    assert_eq!(
        bounds(&picture, GROUNDED_COLOR),
        Some([512, 568, 1407, 823])
    );
    assert_eq!(bounds(&picture, TILE_COLOR), Some([384, 824, 1535, 951]));
    // Between the two there is nothing.
    for (x, there) in [(767, true), (768, false), (1151, false), (1152, true)] {
        assert_eq!(picture.get(x, 888) == tile, there, "{x}");
    }

    let dummy = &mut instance.dummies[0].creature;
    dummy.movement.is_grounded = false;
    dummy.movement.velocity = Vec2::new(-5.0, 0.0);
    let mut shown = all(&instance);
    shown[1].movement.position.x += 0.5;
    let picture = draw(&instance, &shown);
    assert_eq!(bounds(&picture, GROUNDED_COLOR), HITBOX);
    assert_eq!(
        bounds(&picture, AIRBORNE_COLOR),
        Some([1344, 568, 1471, 823])
    );
    assert_eq!(
        bounds(&picture, VELOCITY_COLOR),
        Some([1280, 694, 1407, 697])
    );
    assert_eq!(bounds(&picture, TILE_COLOR), Some([384, 824, 1535, 951]));
}

/// In the same place, in other colours.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_players_hitbox_is_over_a_dummys_and_both_over_the_tiles() {
    let mut instance = standing("wall", Vec2::new(11.0, 6.0));
    add_dummy(&mut instance, Vec2::new(11.0, 6.0))
        .movement
        .is_grounded = false;
    let picture = draw(&instance, &all(&instance));
    assert_eq!(bounds(&picture, AIRBORNE_COLOR), None);

    // Half a block into the wall, whose outlines it crosses.
    let mut shown = all(&instance);
    shown[1].movement.position.x += 0.5;
    let picture = draw(&instance, &shown);
    assert_eq!(
        bounds(&picture, AIRBORNE_COLOR),
        Some([960, 568, 1087, 823])
    );
    assert_eq!(picture.get(1026, 570), AIRBORNE_COLOR.to_bytes());
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_creature_in_another_scene_isnt_outlined_or_listed() {
    let mut instance = standing("flat", Vec2::new(4.0, 6.0));
    let alone = draw(&instance, &all(&instance));
    add_dummy(&mut instance, Vec2::new(8.0, 6.0)).scene = 1;
    add_dummy(&mut instance, Vec2::new(10.0, 6.0)).world = 1;
    assert!(draw(&instance, &all(&instance)) == alone);
}

#[test]
fn a_dummys_numbers_come_after_the_players_under_its_name() {
    let mut instance = standing("flat", Vec2::new(4.0, 6.0));
    let dummy = add_dummy(&mut instance, Vec2::new(10.0, 5.5));
    dummy.movement.velocity = Vec2::new(0.0, 0.25);
    dummy.hp = 69.54;
    assert_eq!(
        numbers(&instance),
        [
            "tick: 0, hp: 100.0",
            "position: 4.000, 6.000",
            "velocity: 0.000, 0.000",
            "push: 0.000, Steady",
            "move: none",
            "Dummy, hp: 69.5",
            "position: 10.000, 5.500",
            "velocity: 0.000, 0.250",
            "push: 0.000, Steady",
            "move: none",
        ]
    );
}

#[test]
fn the_numbers_are_the_ticks() {
    let mut instance = standing("flat", Vec2::new(4.12345, 6.0));
    instance.tick = 42;
    instance.player.creature.hp = 1.0;
    instance.player.creature.movement.velocity = Vec2::new(-7.0, 0.36666);
    assert_eq!(
        numbers(&instance),
        [
            "tick: 42, hp: 1.0",
            "position: 4.123, 6.000",
            "velocity: -7.000, 0.367",
            "push: 0.000, Steady",
            "move: none",
        ]
    );
}

#[test]
fn the_numbers_say_how_a_creature_is_pushed_and_how_it_stands() {
    let mut instance = standing("flat", Vec2::new(4.0, 6.0));
    for (push, state, line) in [
        (0.25, BalanceState::Steady, "push: 0.250, Steady"),
        (-3.9231, BalanceState::Perturbed, "push: -3.923, Perturbed"),
        (
            0.5,
            BalanceState::Stumbling { left: 33 },
            "push: 0.500, Stumbling 33",
        ),
        (
            0.0,
            BalanceState::Falling { left: 16 },
            "push: 0.000, Falling 16",
        ),
        (
            0.0,
            BalanceState::GettingUp { left: 9 },
            "push: 0.000, Getting up 9",
        ),
    ] {
        let balance = &mut instance.player.creature.balance;
        balance.push = push;
        balance.state = state;
        assert_eq!(numbers(&instance)[3], line);
    }
}

/// The last tick of each phase of the axe's strike, by the same schedule as play.
#[test]
fn the_numbers_say_which_part_of_a_move_a_creature_is_in() {
    let mut instance = standing("flat", Vec2::new(4.0, 6.0));
    let mut current = CurrentMove::new("soulrend:axe/overhead", 1.5);
    let line = |instance: &Instance| numbers(instance)[4].clone();
    let mut phases = Vec::new();
    for tick in 1..=current.schedule().end() {
        current.tick = tick;
        instance.player.creature.current_move = Some(current.clone());
        let line = line(&instance);
        let phase = line.strip_prefix("move: ").unwrap();
        let phase = phase.strip_suffix(&format!(" {tick}")).unwrap();
        phases.push(phase.to_string());
    }
    phases.dedup();
    assert_eq!(phases, ["Startup", "Active", "Recovery"]);
}

/// On the line of the move, after its tick: of a parry, what the last strike that met it
/// came to.
#[test]
fn the_numbers_say_what_came_of_a_parry() {
    let mut instance = standing("flat", Vec2::new(4.0, 6.0));
    let mut line = |results: &[ParryResult], is_parried| {
        let mut current = CurrentMove::new("soulrend:axe/overhead", 1.5);
        let met = |&result: &ParryResult| Met {
            creature: 1,
            tick: 1,
            result,
        };
        current.met = results.iter().map(met).collect();
        current.is_parried = is_parried;
        instance.player.creature.current_move = Some(current);
        numbers(&instance)[4].clone()
    };
    use ParryResult::{FacesAway, LineNotCovered, NotWorking, Parried};
    assert_eq!(line(&[], false), "move: Startup 1");
    assert_eq!(line(&[Parried], false), "move: Startup 1, Parried");
    assert_eq!(line(&[NotWorking], false), "move: Startup 1, NotWorking");
    assert_eq!(line(&[FacesAway], false), "move: Startup 1, FacesAway");
    let last = line(&[Parried, LineNotCovered], false);
    assert_eq!(last, "move: Startup 1, LineNotCovered");
    assert_eq!(line(&[], true), "move: Startup 1, is parried");
}

/// A strike that has been in these places, with the edge from a quarter of a block to
/// three quarters from the grip.
fn strike_in(places: &[(f32, f32)]) -> CurrentMove {
    let mut current = CurrentMove::new("soulrend:axe/overhead", 1.5);
    let place = |&(x, angle): &(f32, f32)| EdgePlace {
        grip: Vec2::new(x, 7.0),
        angle,
        stretch: (0.25, 0.75),
    };
    current.swept = places.iter().map(place).collect();
    current
}

/// The view's corner is at 0,1.5625, so the grip at 5,7 is at 640,696.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_area_a_strike_has_swept_is_outlined() {
    let ahead = -FRAC_PI_2;
    let mut instance = standing("flat", Vec2::new(4.0, 6.0));
    for (places, expected) in [
        (&[][..], None),
        (&[(5.0, ahead)], Some([672, 694, 735, 697])),
        // A block on. Its two ends go along the same line.
        (&[(5.0, ahead), (6.0, ahead)], Some([672, 694, 863, 697])),
        // From straight up. Half of the line is outside the outer end's way.
        (&[(5.0, -PI), (5.0, ahead)], Some([638, 598, 737, 697])),
    ] {
        instance.player.creature.current_move = Some(strike_in(places));
        let picture = draw(&instance, &all(&instance));
        assert_eq!(bounds(&picture, SWEPT_COLOR), expected, "{places:?}");
    }
    // The last one: half way round, 96 and 32 pixels from the grip, and not between.
    let picture = draw(&instance, &all(&instance));
    let diagonal = |far: f32| {
        let along = (far * 0.5_f32.sqrt()) as u32;
        picture.get(640 + along, 696 - along)
    };
    let swept = SWEPT_COLOR.to_bytes();
    assert_eq!([96.0, 32.0].map(diagonal), [swept; 2]);
    assert_ne!(diagonal(64.0), swept);
    // It stays where it was while the creature is drawn elsewhere.
    let before = bounds(&picture, SWEPT_COLOR);
    let mut shown = all(&instance);
    shown[0].movement.position.x += 0.5;
    assert_eq!(bounds(&draw(&instance, &shown), SWEPT_COLOR), before);
}

/// The head is half a block wide, and starts a quarter of a block into the hitbox.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_part_that_was_hit_is_outlined_where_it_is_shown() {
    let mut instance = standing("flat", Vec2::new(4.0, 6.0));
    add_dummy(&mut instance, Vec2::new(10.0, 6.0));
    let mut current = strike_in(&[]);
    current.hits.push(Hit {
        creature: 1,
        part: BodyPart::Head,
        tick: 33,
    });
    instance.player.creature.current_move = Some(current);
    // As `draw_creature` places it: 0.28125 blocks below the corner, at 1280,568.
    let picture = draw(&instance, &all(&instance));
    assert_eq!(bounds(&picture, HIT_COLOR), Some([1312, 572, 1375, 635]));
    assert_ne!(picture.get(1344, 604), HIT_COLOR.to_bytes(), "the middle");

    let mut shown = all(&instance);
    shown[1].movement.position.x += 0.5;
    let picture = draw(&instance, &shown);
    assert_eq!(bounds(&picture, HIT_COLOR), Some([1376, 572, 1439, 635]));

    // A leaning head's outline leans with it: its corners reach further out.
    shown[1].kinematics.pose.now.lean = FRAC_PI_4;
    let [left, top, right, bottom] = bounds(&draw(&instance, &shown), HIT_COLOR).unwrap();
    let across = 64.0 * SQRT_2;
    for size in [right - left, bottom - top] {
        assert!((size as f32 - across).abs() < 3.0, "{size}, not {across}");
    }
}

/// An upper arm, since a square head looks the same turned either way.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_hit_parts_outline_turns_the_way_the_part_does() {
    let mut instance = standing("flat", Vec2::new(4.0, 6.0));
    add_dummy(&mut instance, Vec2::new(10.0, 6.0));
    let arm = BodyPart::Limb(2, LimbPart::Upper);
    let mut current = strike_in(&[]);
    current.hits.push(Hit {
        creature: 1,
        part: arm,
        tick: 33,
    });
    instance.player.creature.current_move = Some(current);
    let mut shown = all(&instance);
    let angle: f32 = 0.5;
    shown[1].kinematics.arm_pairs[0].arms.0.upper.angle = angle;
    let picture = draw(&instance, &shown);

    let parts = shown[1].parts();
    let is_the_arm = |drawn: &Drawn| matches!(drawn, Drawn::Part(part) if part.which == arm);
    let Some(Drawn::Part(part)) = parts.into_iter().find(is_the_arm) else {
        panic!("no arm");
    };
    assert_eq!(part.angle, angle);
    // Clockwise on screen, so its lower end goes to the left. The view's corner is at
    // 0,1.5625, and the dummy's at 10,6.
    let centre = (Vec2::new(10.0, 6.0 - 1.5625) + part.centre) * TILE_SIZE;
    let corner = part.size * TILE_SIZE / 2.0 - LINE / 2.0;
    let (sin, cos) = angle.sin_cos();
    let across = -corner.x * cos - corner.y * sin;
    let down = -corner.x * sin + corner.y * cos;
    let is_red = |x: f32, y: f32| {
        let at = centre + Vec2::new(x, y);
        picture.get(at.x as u32, at.y as u32) == HIT_COLOR.to_bytes()
    };
    assert!(is_red(across, down) && is_red(-across, -down));
    assert!(!is_red(-across, down) && !is_red(across, -down));
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_strike_in_another_scene_isnt_drawn() {
    let mut instance = standing("flat", Vec2::new(4.0, 6.0));
    add_dummy(&mut instance, Vec2::new(10.0, 6.0));
    let mut current = strike_in(&[(5.0, -FRAC_PI_2)]);
    current.hits.push(Hit {
        creature: 0,
        part: BodyPart::Head,
        tick: 33,
    });
    let dummy = &mut instance.dummies[0].creature;
    dummy.current_move = Some(current);
    let colors = [SWEPT_COLOR, HIT_COLOR];
    let picture = draw(&instance, &all(&instance));
    assert!(
        colors
            .iter()
            .all(|&color| bounds(&picture, color).is_some())
    );
    instance.dummies[0].creature.scene = 1;
    let picture = draw(&instance, &all(&instance));
    assert!(
        colors
            .iter()
            .all(|&color| bounds(&picture, color).is_none())
    );
}

/// Clear of the bodies in the test scenes, whose hitboxes start at row 568.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_panel_grows_with_each_creature() {
    let mut instance = standing("flat", Vec2::new(4.0, 6.0));
    add_dummy(&mut instance, Vec2::new(10.0, 6.0));
    let picture = draw(&instance, &all(&instance));
    assert_eq!(bounds(&picture, PANEL_COLOR), Some([0, 96, 599, 515]));
}

/// The prompt's last row is 87. The panel is as wide for a fast fall, a long stumble
/// and the end of a move as for a player who stands.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_numbers_are_on_a_panel_under_the_prompt() {
    let mut instance = standing("flat", Vec2::new(4.0, 6.0));
    let movement = &mut instance.player.creature.movement;
    movement.velocity = Vec2::new(-7.0, -11.0);
    movement.is_grounded = false;
    // Harder than any hit so far, and a longer stumble than any move's.
    instance.player.creature.balance.push = -9.999;
    let stumbling = BalanceState::Stumbling { left: 99 };
    instance.player.creature.balance.state = stumbling;
    let mut current = CurrentMove::new("soulrend:axe/overhead", 1.5);
    current.tick = current.schedule().end();
    instance.player.creature.current_move = Some(current);
    instance.tick = 99_999;
    let picture = draw(&instance, &all(&instance));
    let panel = bounds(&picture, PANEL_COLOR).unwrap();
    assert_eq!(panel, [0, 96, 599, 315]);
    let [left, top, right, bottom] = bounds(&picture, WHITE).unwrap();
    assert!(left >= 10 && right < 590, "{left} to {right}");
    assert!(top >= 106 && bottom < 306, "{top} to {bottom}");

    // What came of a parry can make it wider, up to less than half the canvas.
    let current = instance.player.creature.current_move.as_mut().unwrap();
    current.met.push(Met {
        creature: 1,
        tick: 69,
        result: ParryResult::LineNotCovered,
    });
    let picture = draw(&instance, &all(&instance));
    let [left, top, right, bottom] = bounds(&picture, PANEL_COLOR).unwrap();
    assert_eq!([left, top, bottom], [0, 96, 315]);
    assert!(right > 599 && right < 960, "{right}");
}
