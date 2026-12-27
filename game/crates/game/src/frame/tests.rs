use std::collections::HashSet;
use std::sync::LazyLock;

use super::*;
use crate::replay::Playback;
use crate::runtime::{INSTANCE_MANAGER, MAIN_MENU};
use crate::state::InGameState;
use data::assets;
use data::consts::TILE_SIZE;
use data::params::Params;
use data::ui::SlotBinding;
use glam::{Vec2, vec2};
use render::color::{BLACK, RED, WHITE};
use render::gpu::GpuError;
use render::pixels::Pixels;
use render::scene::draw_scene;
use sim::dummy::{Dummy, DummyStart};
use sim::instance::Instance;
use sim::kinematics::Facing;
use sim::player::{Actions, Inventory};
use sim::scene::{Scene, SceneMap};
use sim::test_scenes;
use sim::tile::Tile;

const RED_BYTES: [u8; 4] = [229, 40, 56, 255];
const BLACK_BYTES: [u8; 4] = [0, 0, 0, 255];
const BACKGROUND_BYTES: [u8; 4] = [20, 20, 25, 255];
const WHITE_BYTES: [u8; 4] = [255; 4];
/// The inner half of a slot's border.
const BORDER_BYTES: [u8; 4] = [48, 48, 48, 255];

/// The middle of the play button. Its screen's file puts it 300 below the
/// middle of the canvas.
/// Where the top of the hitbox of a new instance's player is on the canvas, once it
/// stands: at 17 on the map, in a view whose top is 14.875 blocks above that.
const TOP: u32 = 476;

const PLAY_BUTTON: Vec2 = vec2(960.0, 840.0);
/// The button's first and last columns and rows: 960x240 about its middle, by
/// the same file.
const PLAY_BUTTON_BOUNDS: [u32; 4] = [480, 720, 1439, 959];

/// The middle of the inventory's Close button, by its file.
const CLOSE_BUTTON: Vec2 = vec2(1080.0, 660.0);

/// The middle of the inventory's first hotbar slot, 120x120 by its file. A new
/// player has an axe there.
const AXE_SLOT: Vec2 = vec2(400.0, 870.0);

const GREEN: Color = Color::from_rgba(0, 255, 0, 255);
const BLUE: Color = Color::from_rgba(0, 0, 255, 255);

/// The assets, and a graphics device for the sprites. Needs a GPU or a software
/// driver. With neither, every test that calls this fails with `Gpu`'s message.
/// CI has neither, so mark each one with `#[cfg_attr(no_graphics, ignore = "draws")]`.
fn graphics() -> &'static (Gpu, Painter) {
    static GRAPHICS: LazyLock<Result<(Gpu, Painter), GpuError>> = LazyLock::new(|| {
        assets::init();
        let gpu = Gpu::headless()?;
        let painter = new_painter(&gpu);
        Ok((gpu, painter))
    });
    GRAPHICS.as_ref().unwrap_or_else(|e| panic!("{e}"))
}

/// One frame of `game`, a 60th of a second after the last.
fn frame(game: &mut Runtime, inputs: &Inputs) -> Pixels {
    let (gpu, painter) = graphics();
    let target = new_canvas(painter);
    draw_frame(game, painter, &target, inputs, 1.0 / 60.0);
    gpu.read(&target.texture)
}

fn pressing(key: Key) -> Inputs {
    Inputs {
        keys_down: HashSet::from([key]),
        keys_pressed: HashSet::from([key]),
        ..Default::default()
    }
}

/// The frame in which the left button is let go.
fn click(mouse_position: Vec2) -> Inputs {
    Inputs {
        mouse_position,
        mouse_released: Some(mouse_position),
        ..Default::default()
    }
}

const INSTANCE_CREATOR: &str = "soulrend:instance_creator";

fn menu(screens: &[&str]) -> GameState {
    GameState::Menu(screens.iter().map(|key| key.to_string()).collect())
}

/// The screens that are open outside play.
fn menus(game: &Runtime) -> &[String] {
    assert!(matches!(game.current_state, GameState::Menu(_)));
    game.screens()
}

/// By its key, with no tick.
fn open_inventory(game: &mut Runtime) {
    let GameState::InGame(state) = &mut game.current_state else {
        panic!("not in play");
    };
    state.read_inputs(&pressing(Key::E));
    assert_eq!(state.open_screens, ["soulrend:inventory"]);
}

fn in_game(game: &mut Runtime) -> &mut InGameState {
    let GameState::InGame(state) = &mut game.current_state else {
        panic!("not in play");
    };
    state
}

fn inventory(game: &mut Runtime) -> &mut Inventory {
    &mut in_game(game).instance.player.inventory
}

/// The key of the screen on top, over play.
fn open_screen(game: &Runtime) -> Option<&str> {
    let GameState::InGame(state) = &game.current_state else {
        panic!("play ended");
    };
    state.open_screens.last().map(String::as_str)
}

/// In an instance that has just been made.
fn playing() -> Runtime {
    let mut game = Runtime {
        current_state: menu(&[MAIN_MENU, INSTANCE_MANAGER, INSTANCE_CREATOR]),
        ..Runtime::new(Params::for_tests())
    };
    frame(&mut game, &pressing(Key::Space));
    assert!(matches!(game.current_state, GameState::InGame(_)));
    game
}

/// The rows and columns that hold every pixel for which `test` is true.
fn bounds(pixels: &Pixels, test: impl Fn(u32, u32) -> bool) -> Option<[u32; 4]> {
    let all = (0..pixels.height).flat_map(|y| (0..pixels.width).map(move |x| (x, y)));
    all.filter(|&(x, y)| test(x, y))
        .fold(None, |found, (x, y)| {
            let [left, top, right, bottom] = found.unwrap_or([x, y, x, y]);
            Some([left.min(x), top.min(y), right.max(x), bottom.max(y)])
        })
}

fn colours(pixels: &Pixels) -> HashSet<[u8; 4]> {
    // Runs of one colour are long, and looking up each pixel would be slow.
    let runs = pixels.bytes.as_chunks().0.chunk_by(|a, b| a == b);
    runs.map(|run| run[0]).collect()
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn every_state_draws_on_the_whole_canvas() {
    let states = [
        menu(&[MAIN_MENU]),
        menu(&[MAIN_MENU, INSTANCE_MANAGER]),
        menu(&[MAIN_MENU, INSTANCE_MANAGER, INSTANCE_CREATOR]),
        playing().current_state,
    ];
    for current_state in states {
        let mut game = Runtime {
            current_state,
            ..Runtime::new(Params::for_tests())
        };
        let picture = frame(&mut game, &Inputs::default());
        assert_eq!((picture.width, picture.height), (1920, 1080));
        let colours = colours(&picture);
        assert!(colours.len() > 1, "nothing was drawn");
        assert!(colours.iter().all(|colour| colour[3] == 255));
    }
    // The main menu's file gives it a background, which reaches every corner.
    let menu = frame(&mut Runtime::new(Params::for_tests()), &Inputs::default());
    for (x, y) in [(0, 0), (1919, 0), (0, 1079), (1919, 1079)] {
        assert_ne!(menu.get(x, y), BACKGROUND_BYTES, "{x}, {y}");
    }
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_prompts_are_red_and_near_the_top() {
    let mut game = Runtime {
        current_state: menu(&[MAIN_MENU, INSTANCE_MANAGER]),
        ..Runtime::new(Params::for_tests())
    };
    let picture = frame(&mut game, &Inputs::default());
    let [_, top, _, bottom] = bounds(&picture, |x, y| picture.get(x, y) == RED_BYTES).unwrap();
    assert_eq!((top, bottom), (16, 167));
}

/// A size that is still written in the code, or read in place of another, would
/// give the same picture.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn each_prompt_and_tooltip_size_changes_a_picture() {
    type Change = fn(&mut Params);
    let (gpu, painter) = graphics();
    // Play with the inventory open, and the mouse on the axe in it.
    let play = |params: Params| {
        let mut game = Runtime::new(params);
        game.start(None);
        open_inventory(&mut game);
        let inputs = Inputs {
            mouse_position: AXE_SLOT,
            ..Default::default()
        };
        let target = new_canvas(painter);
        draw_frame(&mut game, painter, &target, &inputs, 0.0);
        gpu.read(&target.texture)
    };
    let usual = play(Params::for_tests());
    let changes: [(&str, Change); 4] = [
        ("size", |params| params.prompts.size = 48.0),
        ("play_x", |params| params.prompts.play_x = 5.0),
        ("y", |params| params.prompts.y = 70.0),
        ("max_width", |params| params.tooltip.max_width = 100.0),
    ];
    for (name, change) in changes {
        let mut params = Params::for_tests();
        change(&mut params);
        assert!(play(params) != usual, "{name}");
    }
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_play_button_follows_the_mouse_and_opens_the_manager() {
    let mut game = Runtime::new(Params::for_tests());
    let mut picture = |mouse_position, mouse_down: bool| {
        let inputs = Inputs {
            mouse_position,
            mouse_down: mouse_down.then_some(mouse_position),
            ..Default::default()
        };
        frame(&mut game, &inputs)
    };
    let away = picture(vec2(10.0, 10.0), false);
    // Held somewhere else, the button of the mouse changes nothing.
    assert!(away == picture(vec2(10.0, 10.0), true));
    let hovered = picture(PLAY_BUTTON, false);
    let pressed = picture(PLAY_BUTTON, true);
    let changed = |a: &Pixels, b: &Pixels| bounds(a, |x, y| a.get(x, y) != b.get(x, y));
    // Pressing changes the button's border too, so it shows where the edges are.
    // Hovering changes only what is inside the border.
    assert_eq!(changed(&hovered, &pressed), Some(PLAY_BUTTON_BOUNDS));
    let [left, top, right, bottom] = changed(&away, &hovered).unwrap();
    let [first_x, first_y, last_x, last_y] = PLAY_BUTTON_BOUNDS;
    assert!(first_x < left && right < last_x);
    assert!(first_y < top && bottom < last_y);

    frame(&mut game, &click(vec2(10.0, 10.0)));
    assert_eq!(menus(&game), [MAIN_MENU]);
    frame(&mut game, &click(PLAY_BUTTON));
    assert_eq!(menus(&game), [MAIN_MENU, INSTANCE_MANAGER]);
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn space_and_escape_move_one_state_at_a_time() {
    let mut game = Runtime {
        current_state: menu(&[MAIN_MENU, INSTANCE_MANAGER]),
        ..Runtime::new(Params::for_tests())
    };
    frame(&mut game, &pressing(Key::Space));
    assert_eq!(
        menus(&game),
        [MAIN_MENU, INSTANCE_MANAGER, INSTANCE_CREATOR]
    );
    frame(&mut game, &pressing(Key::Space));
    assert!(matches!(game.current_state, GameState::InGame(_)));
    frame(&mut game, &pressing(Key::Escape));
    assert_eq!(menus(&game), [MAIN_MENU, INSTANCE_MANAGER]);
    frame(&mut game, &pressing(Key::Escape));
    assert_eq!(menus(&game), [MAIN_MENU]);
}

/// Each does what its key does. They are 560x120, one above the other in the middle
/// of the canvas.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_instance_screens_buttons_do_what_their_keys_do() {
    let (forward, back) = (vec2(960.0, 470.0), vec2(960.0, 610.0));
    let at = |screens: &[&str], inputs: &Inputs| {
        let mut game = Runtime {
            current_state: menu(screens),
            ..Runtime::new(Params::for_tests())
        };
        frame(&mut game, inputs);
        let in_play = matches!(game.current_state, GameState::InGame(_));
        (in_play, game.screens().to_vec())
    };
    for screens in [
        &[MAIN_MENU, INSTANCE_MANAGER][..],
        &[MAIN_MENU, INSTANCE_MANAGER, INSTANCE_CREATOR],
    ] {
        let stay = at(screens, &Inputs::default());
        for (button, key) in [(forward, Key::Space), (back, Key::Escape)] {
            let clicked = at(screens, &click(button));
            assert_eq!(clicked, at(screens, &pressing(key)), "{key:?}");
            assert_ne!(clicked, stay, "{key:?}");
        }
        // Between the two.
        assert_eq!(at(screens, &click(vec2(960.0, 540.0))), stay);
    }
}

/// A tap on W, or a click, belongs to the state whose frame it is in.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_press_in_a_menu_doesnt_reach_a_new_instance() {
    let mut game = Runtime {
        current_state: menu(&[MAIN_MENU, INSTANCE_MANAGER, INSTANCE_CREATOR]),
        ..Runtime::new(Params::for_tests())
    };
    let mut inputs = pressing(Key::Space);
    inputs.keys_pressed.insert(Key::W);
    inputs.mouse_pressed = true;
    inputs.right_pressed = true;
    frame(&mut game, &inputs);
    // The first tick puts the player on the ground, and the rest could jump.
    for _ in 0..5 {
        frame(&mut game, &Inputs::default());
        let GameState::InGame(state) = &game.current_state else {
            panic!("play hasn't started");
        };
        assert_eq!(state.instance.player.creature.actions, Actions::new());
        assert!(state.instance.player.creature.movement.velocity.y >= 0.0);
    }
}

/// As `--test-scene` starts the window.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_test_scene_starts_in_play_and_escape_leaves_it() {
    graphics();
    let mut game = Runtime::new(Params::for_tests());
    game.start(test_scenes::get("wall"));
    let picture = frame(&mut game, &Inputs::default());
    assert!(matches!(game.current_state, GameState::InGame(_)));
    // The view is from the map's left end, and the wall is columns 24 and 25.
    // These rows are below the prompt and above the player.
    let wall = bounds(&picture, |x, y| {
        (200..380).contains(&y) && picture.get(x, y) != BACKGROUND_BYTES
    });
    assert_eq!(wall, Some([768, 200, 831, 379]));
    frame(&mut game, &pressing(Key::Escape));
    assert_eq!(menus(&game), [MAIN_MENU, INSTANCE_MANAGER]);
}

/// The keyboard's other keys do nothing, but this one is the game's.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn escape_leaves_a_script() {
    graphics();
    let mut game = Runtime::new(Params::for_tests());
    game.play(Playback::of("(version: 1, scene: \"flat\", ticks: 60)"));
    frame(&mut game, &pressing(Key::D));
    let GameState::InGame(state) = &game.current_state else {
        panic!("the script hasn't started");
    };
    assert_eq!(state.instance.player.creature.movement.position.x, 8.0);
    frame(&mut game, &pressing(Key::Escape));
    assert_eq!(menus(&game), [MAIN_MENU, INSTANCE_MANAGER]);
    assert!(!game.script_is_over());
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn escape_ends_a_recording() {
    let mut game = Runtime {
        current_state: menu(&[MAIN_MENU, INSTANCE_MANAGER, INSTANCE_CREATOR]),
        recording: true,
        ..Runtime::new(Params::for_tests())
    };
    frame(&mut game, &pressing(Key::Space));
    frame(&mut game, &pressing(Key::D));
    assert!(game.finished.is_none());
    // The frame of the Escape has a tick too.
    frame(&mut game, &pressing(Key::Escape));
    assert_eq!(menus(&game), [MAIN_MENU, INSTANCE_MANAGER]);
    assert_eq!(game.finished.unwrap().ticks(), 2);
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_player_walks_only_when_time_passes() {
    /// Where the player is after `frames` frames of holding D.
    fn walk(frames: usize, frame_time: f32) -> f32 {
        let mut game = playing();
        let (_, painter) = graphics();
        let target = new_canvas(painter);
        for _ in 0..frames {
            let inputs = pressing(Key::D);
            draw_frame(&mut game, painter, &target, &inputs, frame_time);
        }
        let GameState::InGame(state) = &game.current_state else {
            panic!("play ended");
        };
        state.instance.player.creature.movement.position.x
    }
    let start = walk(0, 0.0);
    assert_eq!(walk(30, 0.0), start);
    assert!(walk(30, 1.0 / 60.0) > start);
}

/// By the end of the second the player has landed. Near the map's left edge the
/// view doesn't follow the player across, but it does down.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_player_is_drawn_in_play() {
    let mut game = playing();
    for _ in 0..60 {
        frame(&mut game, &Inputs::default());
    }
    let picture = frame(&mut game, &Inputs::default());
    let GameState::InGame(state) = &game.current_state else {
        panic!("play ended");
    };
    // The middle of the head, 32 and 18 pixels from the hitbox's corner.
    let left = (state.instance.player.creature.movement.position.x * TILE_SIZE).round();
    let head = picture.get(left as u32 + 32, TOP + 18);
    assert_ne!(head, BACKGROUND_BYTES);
}

/// `flat` before its first tick, with the player at `x` and these dummies, in a
/// view that doesn't follow the player.
fn in_flat(x: f32, dummies: Vec<Dummy>) -> Runtime {
    graphics();
    let mut game = Runtime::new(Params::for_tests());
    let mut instance = Instance::starting_in(test_scenes::get("flat"), &game.params);
    instance.player.creature.movement.position.x = x;
    instance.dummies = dummies;
    let mut state = InGameState::new(instance);
    state.camera = Some(vec2(30.0, 16.0));
    game.current_state = GameState::InGame(state);
    game
}

/// On the ground of `flat`, facing left, with an axe.
fn dummy_at(x: f32) -> Dummy {
    graphics();
    let start = DummyStart {
        start: vec2(x, 12.0),
        facing: Facing::Left,
        weapon: Some("test:iron_axe"),
        swings_every: None,
    };
    Dummy::new(&start, &Params::for_tests())
}

/// One frame with no tick, as a headless run draws it.
fn still(mut game: Runtime) -> Pixels {
    let (gpu, painter) = graphics();
    let target = new_canvas(painter);
    draw_frame(&mut game, painter, &target, &Inputs::default(), 0.0);
    gpu.read(&target.texture)
}

/// It looks as the player would there. The hitbox is at 640 to 703.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_dummy_is_drawn_where_it_stands() {
    let without = still(in_flat(8.0, Vec::new()));
    let with = still(in_flat(8.0, vec![dummy_at(20.0)]));
    let mut player = in_flat(20.0, Vec::new());
    let GameState::InGame(state) = &mut player.current_state else {
        panic!("play hasn't started");
    };
    let creature = &mut state.instance.player.creature;
    creature.face(Facing::Left);
    creature.stand();
    creature.hold(
        dummy_at(20.0).creature.kinematics.arm_pairs[0]
            .weapon
            .clone(),
    );
    state.previous = vec![creature.clone()];
    let player = still(player);
    for (x, y) in (0..with.height).flat_map(|y| (0..with.width).map(move |x| (x, y))) {
        let expected = if x < 450 { &without } else { &player };
        assert_eq!(with.get(x, y), expected.get(x, y), "{x}, {y}");
    }
    assert!((450..1920).any(|x| with.get(x, 450) != without.get(x, 450)));
}

/// The dummy is a block to the right, with its axe across the player.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_player_is_drawn_over_a_dummy() {
    let nobody = still(in_flat(24.0, Vec::new()));
    let player = still(in_flat(8.0, Vec::new()));
    let dummy = still(in_flat(24.0, vec![dummy_at(9.0)]));
    let both = still(in_flat(8.0, vec![dummy_at(9.0)]));
    let (mut over, mut beside) = (0, 0);
    // Left of where the player is moved out of the way to.
    for (x, y) in (0..both.height).flat_map(|y| (0..700).map(move |x| (x, y))) {
        let is_player = player.get(x, y) != nobody.get(x, y);
        let top = if is_player { &player } else { &dummy };
        assert_eq!(both.get(x, y), top.get(x, y), "{x}, {y}");
        let is_dummy = dummy.get(x, y) != nobody.get(x, y);
        over += u32::from(is_player && is_dummy && player.get(x, y) != dummy.get(x, y));
        beside += u32::from(is_dummy && !is_player);
    }
    assert!(over > 60 && beside > 60, "{over}, {beside}");
}

/// It has a scene number that isn't there: nothing here may look for it.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_dummy_in_another_scene_or_world_isnt_drawn() {
    let mut without = in_flat(8.0, Vec::new());
    without.overlay = true;
    let mut elsewhere = [dummy_at(16.0), dummy_at(20.0)];
    elsewhere[0].creature.scene = 1;
    elsewhere[1].creature.world = 1;
    let mut with = in_flat(8.0, elsewhere.into());
    with.overlay = true;
    assert!(still(with) == still(without));
}

/// The map is 320 blocks wide and the view 60, so it has room to follow either.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_view_follows_the_player_and_not_a_dummy() {
    graphics();
    let params = Params::for_tests();
    let instance = || Instance::starting_in(test_scenes::get("duel"), &params);
    let picture = |camera: Option<Vec2>| {
        let mut state = InGameState::new(instance());
        state.camera = camera;
        still(Runtime {
            current_state: GameState::InGame(state),
            ..Runtime::new(params.clone())
        })
    };
    let middles: Vec<Vec2> = instance()
        .creatures()
        .map(|creature| creature.movement.position + creature.movement.size / 2.0)
        .collect();
    let [player, dummy] = middles[..] else {
        panic!("not two creatures: {middles:?}");
    };
    let followed = picture(None);
    assert!(followed == picture(Some(player)));
    assert!(followed != picture(Some(dummy)));
}

/// Walking, jumping and dashing for a second, at a frame a tick and at more than
/// two. Behind a `&` the overlay can't change the instance, and this shows it.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_overlay_changes_the_picture_and_not_the_state() {
    let (gpu, painter) = graphics();
    let target = new_canvas(painter);
    let keys = [Some(Key::D), Some(Key::W), Some(Key::R), None];
    for frame_time in [1.0 / 60.0, 1.0 / 144.0] {
        let mut games = [false, true].map(|overlay| Runtime {
            overlay,
            ..playing()
        });
        for frame in 0..60 {
            let inputs = keys[frame / 5 % 4].map(pressing).unwrap_or_default();
            let [without, with] = games.each_mut().map(|game| {
                draw_frame(game, painter, &target, &inputs, frame_time);
                let GameState::InGame(state) = &game.current_state else {
                    panic!("play ended");
                };
                state.instance.digest()
            });
            assert_eq!(without, with, "frame {frame}");
        }
        let [without, with] = games.each_mut().map(|game| {
            draw_frame(game, painter, &target, &Inputs::default(), 0.0);
            gpu.read(&target.texture)
        });
        assert!(without != with, "no overlay");
    }
}

/// In a script as in play, since only its `Actions` come from the file.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn comma_turns_the_overlay_on_and_off_in_play() {
    graphics();
    let script = || {
        let mut game = Runtime::new(Params::for_tests());
        game.play(Playback::of("(version: 1, scene: \"flat\", ticks: 60)"));
        game
    };
    for mut game in [playing(), script()] {
        let has_overlay = |game: &mut Runtime, inputs: &Inputs| {
            let picture = frame(game, inputs);
            // The panel darkens the background here.
            picture.get(310, 200) != BACKGROUND_BYTES
        };
        let mut held = pressing(Key::Comma);
        held.keys_pressed.clear();
        assert!(!has_overlay(&mut game, &Inputs::default()));
        assert!(has_overlay(&mut game, &pressing(Key::Comma)));
        assert!(has_overlay(&mut game, &held));
        assert!(!has_overlay(&mut game, &pressing(Key::Comma)));
        assert!(has_overlay(&mut game, &pressing(Key::Comma)));

        // The menus have no use for the key, and the next instance has the overlay.
        frame(&mut game, &pressing(Key::Escape));
        frame(&mut game, &pressing(Key::Comma));
        assert_eq!(menus(&game), [MAIN_MENU, INSTANCE_MANAGER]);
        frame(&mut game, &pressing(Key::Space));
        frame(&mut game, &pressing(Key::Space));
        assert!(has_overlay(&mut game, &Inputs::default()));
    }
}

/// The input is recorded, and what is looked at isn't.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn comma_isnt_recorded() {
    let record = |key| {
        let mut game = Runtime {
            recording: true,
            ..playing()
        };
        game.start(None);
        for _ in 0..3 {
            frame(&mut game, &pressing(key));
        }
        game.open_instance_manager();
        game.finished.unwrap()
    };
    // Space does nothing in play.
    assert!(record(Key::Comma) == record(Key::Space));
}

/// The hitbox is around the body between two ticks too.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_overlay_moves_with_the_drawn_player() {
    let (gpu, painter) = graphics();
    let target = new_canvas(painter);
    let mut game = Runtime {
        overlay: true,
        ..playing()
    };
    let mut left = |frame_time: f32| {
        draw_frame(&mut game, painter, &target, &pressing(Key::D), frame_time);
        let picture = gpu.read(&target.texture);
        // A row beside the head, below the hitbox's top edge.
        (0..1920).find(|&x| picture.get(x, TOP + 10) == GREEN.to_bytes())
    };
    // One tick of walking, then half of the next. At full speed a tick is 5 pixels.
    assert_eq!(left(1.0 / 60.0), Some(256));
    (0..8).for_each(|_| _ = left(1.0 / 60.0));
    let before = left(1.0 / 60.0).unwrap();
    let half = left(1.0 / 120.0).unwrap() - before;
    assert!((2..=3).contains(&half), "{half}");
}

/// Half a tick after the first tick of holding D, the head is halfway along what
/// the tick moved it.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_frame_between_two_ticks_draws_the_player_between_them() {
    let (gpu, painter) = graphics();
    let mut game = playing();
    let GameState::InGame(state) = &mut game.current_state else {
        panic!("not in play");
    };
    // With an empty hand it stands upright.
    let player = &mut state.instance.player;
    player.set_slot(&SlotBinding::Hotbar(0), None);
    player.creature.stand();
    state.previous = vec![player.creature.clone()];
    let inputs = pressing(Key::D);
    let mut head = |frame_time: f32| {
        let target = new_canvas(painter);
        draw_frame(&mut game, painter, &target, &inputs, frame_time);
        let picture = gpu.read(&target.texture);
        // A row through the head, which nothing else is on near the player.
        (250..350).find(|&x| picture.get(x, TOP + 10) != BACKGROUND_BYTES)
    };
    // The hitbox is at 8 blocks, and the head 16 pixels into it.
    assert_eq!(head(0.0), Some(272));
    // One tick, and none of the next: still where it was before the tick.
    assert_eq!(head(1.0 / 60.0), Some(272));
    // Once it walks at 9 blocks a second, a tick is 5 pixels.
    (0..8).for_each(|_| _ = head(1.0 / 60.0));
    let before = head(1.0 / 60.0).unwrap();
    let half = head(1.0 / 120.0).unwrap() - before;
    assert!((2..=3).contains(&half), "{half}");
}

/// The screen alone, with no play behind it.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_inventory_draws_the_axe_and_its_tooltip() {
    let (gpu, painter) = graphics();
    let mut game = playing();
    // Neither of the two slots below has the mark of the picked one.
    inventory(&mut game).pick(8);
    let draw = |mouse_position: Vec2| {
        let target = new_canvas(painter);
        let mut canvas = Canvas::new(painter, &target.texture, BLACK);
        let inputs = Inputs {
            mouse_position,
            ..Default::default()
        };
        game.draw_screen(&mut canvas, "soulrend:inventory", &inputs);
        canvas.finish();
        gpu.read(&target.texture)
    };
    let (away, over) = (draw(vec2(1900.0, 1070.0)), draw(AXE_SLOT));
    // An empty slot is the same as the next one, which is 140 to the right.
    let slot = |x, y| away.get(x, y) != away.get(x + 140, y);
    assert!(
        (340..460).any(|x| (810..930).any(|y| slot(x, y))),
        "no axe in the slot"
    );
    // The tooltip reaches out of the slot, to the right of the mouse.
    let changed = bounds(&over, |x, y| x >= 460 && over.get(x, y) != away.get(x, y));
    assert!(changed.is_some(), "no tooltip");
}

/// By each slot's bottom border, right of its middle, which neither item reaches.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn play_shows_the_hotbar_and_marks_the_picked_slot() {
    let borders =
        |picture: &Pixels| [0, 1, 2, 3, 4, 5, 6, 7, 8].map(|i| picture.get(552 + 108 * i, 1053));
    let marked = |slot: usize| {
        let mut expected = [BORDER_BYTES; 9];
        expected[slot] = WHITE_BYTES;
        expected
    };
    let mut game = playing();
    let first = frame(&mut game, &Inputs::default());
    assert_eq!(borders(&first), marked(0));
    let second = frame(&mut game, &pressing(Key::Digit2));
    assert_eq!(borders(&second), marked(1));
    // The mouse does nothing to it.
    let clicked = frame(&mut game, &click(vec2(528.0, 1020.0)));
    assert_eq!(borders(&clicked), marked(1));
    assert!(inventory(&mut game).hotbar[0].is_some());
    let differs = bounds(&clicked, |x, y| {
        y > 960 && clicked.get(x, y) != second.get(x, y)
    });
    assert_eq!(differs, None);

    // It isn't under a screen, and is back when that closes.
    let open = frame(&mut game, &pressing(Key::E));
    assert_eq!(open_screen(&game), Some("soulrend:inventory"));
    for colour in borders(&open) {
        assert!(![WHITE_BYTES, BORDER_BYTES].contains(&colour), "{colour:?}");
    }
    let closed = frame(&mut game, &pressing(Key::E));
    assert_eq!(borders(&closed), marked(1));
}

/// By a point near the left end of each bar and one near the right.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn play_shows_how_much_hp_and_stamina_is_left() {
    let mut game = playing();
    let points = |picture: &Pixels| {
        [(20, 1020), (404, 1020), (20, 1056), (404, 1056)].map(|(x, y)| picture.get(x, y))
    };
    let full = points(&frame(&mut game, &Inputs::default()));
    assert_eq!((full[0], full[2]), (full[1], full[3]));
    assert_ne!(full[0], full[2]);
    let player = &mut in_game(&mut game).instance.player.creature;
    (player.hp, player.stamina) = (50.0, 50.0);
    let half = points(&frame(&mut game, &Inputs::default()));
    assert_eq!((half[0], half[2]), (full[0], full[2]));
    assert!(half[1] != full[1] && half[3] != full[3]);

    // A press with none left lights up the whole of the stamina's.
    in_game(&mut game).refused = Some(0);
    let lit = points(&frame(&mut game, &Inputs::default()));
    assert_eq!(lit[..2], half[..2]);
    let is_bright = |colour: &[u8; 4]| colour.iter().all(|part| *part > 220);
    assert!(lit[2..].iter().all(is_bright), "{lit:?}");
    in_game(&mut game).refused = Some(1000);
    assert_eq!(points(&frame(&mut game, &Inputs::default())), half);

    // Not under a screen.
    let open = points(&frame(&mut game, &pressing(Key::E)));
    assert!(open[0] != half[0] && open[2] != half[2]);
}

/// By the bottom borders of the first two hotbar slots.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_inventory_marks_the_picked_slot() {
    let mut game = playing();
    open_inventory(&mut game);
    let mut borders = |picked: usize, mouse_position: Vec2| {
        inventory(&mut game).pick(picked);
        let inputs = Inputs {
            mouse_position,
            ..Default::default()
        };
        let picture = frame(&mut game, &inputs);
        [370, 510].map(|x| picture.get(x, 915))
    };
    let away = vec2(10.0, 1070.0);
    assert_eq!(borders(0, away), [WHITE_BYTES, BORDER_BYTES]);
    assert_eq!(borders(1, away), [BORDER_BYTES, WHITE_BYTES]);
    assert_eq!(borders(8, away), [BORDER_BYTES; 2]);
    // The mark stays with the mouse on the slot. The tooltip covers the second.
    assert_eq!(borders(0, AXE_SLOT)[0], WHITE_BYTES);
}

/// By the screen itself, as a player's click would.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_click_on_a_slot_is_recorded() {
    let (_, painter) = graphics();
    let mut game = Runtime {
        recording: true,
        ..Runtime::new(Params::for_tests())
    };
    game.start(None);
    open_inventory(&mut game);
    let target = new_canvas(painter);
    draw_frame(&mut game, painter, &target, &click(AXE_SLOT), 0.0);
    let GameState::InGame(state) = &game.current_state else {
        panic!("play ended");
    };
    let end = state.instance.digest();
    assert!(state.instance.player.inventory.mouse_slot.is_some());
    game.open_instance_manager();
    let mut playback = Playback::new(game.finished.unwrap(), None);
    assert_eq!(playback.instance(&Params::for_tests()).digest(), end);
}

/// The frame of the click still shows the inventory, and the next one is play as
/// it was before.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_click_on_close_closes_the_inventory_and_play_goes_on() {
    let (gpu, painter) = graphics();
    let target = new_canvas(painter);
    let mut game = playing();
    let picture = |game: &mut Runtime, inputs: &Inputs| {
        draw_frame(game, painter, &target, inputs, 0.0);
        gpu.read(&target.texture)
    };
    let state = |game: &Runtime| {
        let GameState::InGame(state) = &game.current_state else {
            panic!("play ended");
        };
        let instance = &state.instance;
        (state.open_screens.len(), instance.tick, instance.digest())
    };
    let play = picture(&mut game, &Inputs::default());
    let (_, tick, digest) = state(&game);

    open_inventory(&mut game);
    assert!(picture(&mut game, &click(vec2(10.0, 1070.0))) != play);
    assert!(state(&game).0 == 1, "a click beside it closed it");
    assert!(picture(&mut game, &click(CLOSE_BUTTON)) != play);
    assert_eq!(state(&game), (0, tick, digest));
    assert!(picture(&mut game, &Inputs::default()) == play);
    // With nothing open, a click there does nothing.
    assert!(picture(&mut game, &click(CLOSE_BUTTON)) == play);
    frame(&mut game, &Inputs::default());
    assert_eq!(state(&game).1, tick + 1);
}

/// Pressed in one frame and let go in the next, or both in one.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_click_on_close_is_never_a_strike() {
    let press = Inputs {
        mouse_position: CLOSE_BUTTON,
        mouse_down: Some(CLOSE_BUTTON),
        mouse_pressed: true,
        ..Default::default()
    };
    let quick = Inputs {
        mouse_pressed: true,
        ..click(CLOSE_BUTTON)
    };
    for frames in [&[press, click(CLOSE_BUTTON)][..], &[quick]] {
        let mut game = playing();
        open_inventory(&mut game);
        for inputs in frames {
            assert!(open_screen(&game).is_some());
            frame(&mut game, inputs);
        }
        assert_eq!(open_screen(&game), None);
        frame(&mut game, &Inputs::default());
        let GameState::InGame(state) = &game.current_state else {
            panic!("play ended");
        };
        assert_eq!(state.instance.tick, frames.len() as u64 + 1);
        assert_eq!(state.instance.player.creature.actions, Actions::new());
    }
}

/// For the frame log. How long they take depends on the machine, so only what has
/// no time at all is certain.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn play_and_menus_are_timed_apart() {
    let (_, painter) = graphics();
    let target = new_canvas(painter);
    let parts =
        |game: &mut Runtime| draw_frame(game, painter, &target, &Inputs::default(), 1.0 / 60.0).1;
    let menu = parts(&mut Runtime::new(Params::for_tests()));
    assert!(menu.ticks.is_zero() && menu.scene.is_zero(), "{menu:?}");
    assert!(!menu.screen.is_zero());
    let play = parts(&mut playing());
    assert!(!play.ticks.is_zero() && !play.scene.is_zero(), "{play:?}");
}

/// It is on top from the frame of the press, and gone from the frame of the next.
/// Holding E is no press.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn e_shows_the_inventory_and_hides_it() {
    let (gpu, painter) = graphics();
    let target = new_canvas(painter);
    let mut game = playing();
    let mut picture = |inputs: &Inputs| {
        draw_frame(&mut game, painter, &target, inputs, 0.0);
        gpu.read(&target.texture)
    };
    let mut held = pressing(Key::E);
    held.keys_pressed.clear();
    let play = picture(&Inputs::default());
    let open = picture(&pressing(Key::E));
    // The prompt says something else, above the screen, whose window is from
    // 310,120.
    let changed = |rows: std::ops::Range<u32>| {
        bounds(&play, |x, y| {
            rows.contains(&y) && play.get(x, y) != open.get(x, y)
        })
    };
    assert!(changed(0..100).is_some(), "the same prompt");
    assert!(changed(120..960).is_some(), "no inventory");
    assert!(picture(&held) == open);
    assert!(picture(&pressing(Key::E)) == play);
    assert!(picture(&held) == play);
}

/// In play, and in a script, where the clicks do nothing.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn escape_closes_the_inventory_before_it_leaves() {
    graphics();
    let (slot, away) = (AXE_SLOT, vec2(10.0, 1070.0));
    for script in [false, true] {
        for (mouse, clicked) in [
            (away, false),
            (away, true),
            (CLOSE_BUTTON, true),
            (slot, true),
        ] {
            let mut game = Runtime::new(Params::for_tests());
            if script {
                game.play(Playback::of("(version: 1, scene: \"flat\", ticks: 60)"));
            } else {
                game.start(None);
            }
            open_inventory(&mut game);
            let inputs = Inputs {
                mouse_position: mouse,
                mouse_released: clicked.then_some(mouse),
                ..pressing(Key::Escape)
            };
            frame(&mut game, &inputs);
            assert_eq!(open_screen(&game), None);
            let GameState::InGame(state) = &game.current_state else {
                unreachable!();
            };
            // The click was carried out, and what the mouse holds stays there.
            let held = state.instance.player.inventory.mouse_slot.is_some();
            assert_eq!(held, clicked && mouse == slot && !script);
            // Still held, it does nothing more.
            let mut still_down = pressing(Key::Escape);
            still_down.keys_pressed.clear();
            frame(&mut game, &still_down);
            assert_eq!(open_screen(&game), None);
            frame(&mut game, &pressing(Key::Escape));
            assert_eq!(menus(&game), [MAIN_MENU, INSTANCE_MANAGER]);
        }
    }
}

/// E is taken first and Escape last, so E in the same frame opens a screen for
/// Escape to close.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn e_and_escape_in_one_frame_stay_in_play() {
    let mut game = playing();
    let mut inputs = pressing(Key::Escape);
    inputs.keys_pressed.insert(Key::E);
    frame(&mut game, &inputs);
    assert_eq!(open_screen(&game), None);
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn comma_works_under_the_inventory() {
    graphics();
    let mut game = playing();
    open_inventory(&mut game);
    frame(&mut game, &pressing(Key::Comma));
    assert!(game.overlay);
    assert!(open_screen(&game).is_some());
}

/// So a click on Close and Escape in one frame close one screen, not two.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn escape_isnt_for_the_screen_below_the_one_that_a_click_closed() {
    let mut game = playing();
    for _ in 0..2 {
        game.open_screen("soulrend:inventory");
    }
    let inputs = Inputs {
        keys_pressed: HashSet::from([Key::Escape]),
        ..click(CLOSE_BUTTON)
    };
    frame(&mut game, &inputs);
    assert_eq!(game.screens().len(), 1);
}

/// Only the top one, or the play button would be under the text.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_screens_below_the_top_one_arent_drawn_or_clicked() {
    let mut game = Runtime {
        current_state: menu(&[MAIN_MENU, INSTANCE_MANAGER]),
        ..Runtime::new(Params::for_tests())
    };
    let picture = frame(&mut game, &click(PLAY_BUTTON));
    assert_eq!(picture.get(960, 840), BACKGROUND_BYTES);
    assert_eq!(menus(&game), [MAIN_MENU, INSTANCE_MANAGER]);
}

/// The view is 60 blocks wide and 33.75 high, and stays on the map.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_tile_is_drawn_at_its_place_in_the_view() {
    let (gpu, painter) = graphics();
    let terrain = Params::for_tests().terrain;
    let mut scene = Scene::new("a".into(), "b".into(), "c".into(), &terrain);
    scene.tiles = SceneMap::new(80, 45);
    scene.tiles.tiles[12][10] = Tile::new("test:grass".into(), 10, 12, TILE_SIZE);
    for (centre, expected) in [
        ((34.0, 20.0), [192, 284, 223, 315]),
        ((0.0, 0.0), [320, 384, 351, 415]),
    ] {
        let target = new_canvas(painter);
        let mut canvas = Canvas::new(painter, &target.texture, BLACK);
        draw_scene(&mut canvas, &scene, centre);
        canvas.finish();
        let picture = gpu.read(&target.texture);
        let found = bounds(&picture, |x, y| picture.get(x, y) != BLACK_BYTES);
        assert_eq!(found, Some(expected), "{centre:?}");
    }
}

/// Red and green, over blue and white, in quarters of a canvas; then the pixels
/// of a window that shows it.
fn quarters_in_a_window(width: u32, height: u32) -> Pixels {
    let (gpu, painter) = graphics();
    let quarters = new_canvas(painter);
    let mut canvas = Canvas::new(painter, &quarters.texture, WHITE);
    canvas.rect(Rect::new(0.0, 0.0, 960.0, 540.0), RED);
    canvas.rect(Rect::new(960.0, 0.0, 960.0, 540.0), GREEN);
    canvas.rect(Rect::new(0.0, 540.0, 960.0, 540.0), BLUE);
    canvas.finish();

    let target = painter.target(width, height);
    let mut window = Canvas::new(painter, &target.texture, BLACK);
    draw_canvas_on_window(&mut window, &quarters);
    window.finish();
    gpu.read(&target.texture)
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_canvas_is_upright_and_centred_between_black_bars() {
    let (green, blue) = (GREEN.to_bytes(), BLUE.to_bytes());
    // Bars above and below; at the sides; and larger than the canvas, as on a
    // high-density display.
    for (size, [left, top, right, bottom]) in [
        ((960, 600), [0, 30, 959, 569]),
        ((2560, 1080), [320, 0, 2239, 1079]),
        ((2560, 1664), [0, 112, 2559, 1551]),
    ] {
        let picture = quarters_in_a_window(size.0, size.1);
        let found = bounds(&picture, |x, y| picture.get(x, y) != BLACK_BYTES);
        assert_eq!(found, Some([left, top, right, bottom]), "{size:?}");
        assert_eq!(picture.get(left, top), RED_BYTES, "{size:?}");
        assert_eq!(picture.get(right, top), green, "{size:?}");
        assert_eq!(picture.get(left, bottom), blue, "{size:?}");
        assert_eq!(picture.get(right, bottom), [255; 4], "{size:?}");
        // The middle of the canvas is the middle of the window.
        let (x, y) = (size.0 / 2, size.1 / 2);
        assert_eq!(picture.get(x - 1, y - 1), RED_BYTES, "{size:?}");
        assert_eq!(picture.get(x, y), [255; 4], "{size:?}");
    }
}
