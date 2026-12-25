use super::*;
use data::assets;
use data::ui::UiAction;

const INVENTORY: &str = "soulrend:inventory";
const INSTANCE_CREATOR: &str = "soulrend:instance_creator";

fn new_game() -> Runtime {
    assets::init();
    Runtime::new(Params::for_tests())
}

fn open(game: &mut Runtime, screen: &str) {
    game.process_ui_action(&UiAction::OpenMenu(screen.to_string()));
}

fn in_play(game: &Runtime) -> bool {
    matches!(game.current_state, GameState::InGame(_))
}

/// By Close or by Escape, to the screen below each time. The main menu stays.
#[test]
fn going_back_outside_play_ends_at_the_main_menu() {
    type Back = fn(&mut Runtime);
    let ways: [Back; 2] = [
        |game| game.escape(),
        |game| game.process_ui_action(&UiAction::CloseCurrentMenu),
    ];
    for back in ways {
        let mut game = new_game();
        open(&mut game, INSTANCE_MANAGER);
        open(&mut game, INSTANCE_CREATOR);
        assert_eq!(
            game.screens(),
            [MAIN_MENU, INSTANCE_MANAGER, INSTANCE_CREATOR]
        );
        back(&mut game);
        assert_eq!(game.screens(), [MAIN_MENU, INSTANCE_MANAGER]);
        for _ in 0..2 {
            back(&mut game);
            assert_eq!(game.screens(), [MAIN_MENU]);
        }
        assert!(!in_play(&game));
    }
}

#[test]
fn escape_in_play_closes_one_screen_at_a_time_and_then_leaves() {
    let mut game = new_game();
    game.start(None);
    open(&mut game, INVENTORY);
    open(&mut game, INSTANCE_MANAGER);
    game.escape();
    assert_eq!(game.screens(), [INVENTORY]);
    game.escape();
    assert!(game.screens().is_empty() && in_play(&game));
    // Close never leaves the instance.
    game.process_ui_action(&UiAction::CloseCurrentMenu);
    assert!(in_play(&game));
    game.escape();
    assert!(!in_play(&game));
    assert_eq!(game.screens(), [MAIN_MENU, INSTANCE_MANAGER]);
}

#[test]
#[should_panic(expected = "'soulrend:inventory' uses the player's inventory, so it opens only in")]
fn a_screen_that_needs_an_instance_doesnt_open_outside_play() {
    open(&mut new_game(), INVENTORY);
}

#[test]
#[should_panic(expected = "Did you mean: soulrend:inventory")]
fn a_screen_that_isnt_there_is_named() {
    open(&mut new_game(), "soulrend:inventry");
}

/// As a screen over play could.
#[test]
fn a_new_instance_ends_the_recording_of_the_last() {
    let mut game = new_game();
    game.recording = true;
    game.process_ui_action(&UiAction::StartInstance);
    assert!(in_play(&game) && game.finished.is_none());
    open(&mut game, INVENTORY);
    game.process_ui_action(&UiAction::StartInstance);
    assert!(in_play(&game) && game.finished.is_some());
    assert!(game.screens().is_empty());
}

#[test]
fn a_window_of_the_canvas_size_maps_to_itself() {
    let window = vec2(1920.0, 1080.0);
    assert_eq!(
        window_to_canvas(vec2(400.0, 210.0), window),
        vec2(400.0, 210.0)
    );
}

#[test]
fn a_window_twice_the_size_halves_the_position() {
    let window = vec2(3840.0, 2160.0);
    assert_eq!(
        window_to_canvas(vec2(800.0, 420.0), window),
        vec2(400.0, 210.0)
    );
}

#[test]
fn bars_above_and_below_are_outside_the_canvas() {
    let window = vec2(1920.0, 1200.0);
    assert_eq!(window_to_canvas(vec2(0.0, 60.0), window), vec2(0.0, 0.0));
    assert_eq!(
        window_to_canvas(vec2(1920.0, 1140.0), window),
        vec2(1920.0, 1080.0)
    );
    assert_eq!(
        window_to_canvas(vec2(960.0, 0.0), window),
        vec2(960.0, -60.0)
    );
}

#[test]
fn bars_at_the_sides_are_outside_the_canvas() {
    let window = vec2(2560.0, 1080.0);
    assert_eq!(window_to_canvas(vec2(320.0, 0.0), window), vec2(0.0, 0.0));
    assert_eq!(
        window_to_canvas(vec2(0.0, 540.0), window),
        vec2(-320.0, 540.0)
    );
}

#[test]
fn a_smaller_window_shrinks_the_canvas_and_centres_it() {
    assert_eq!(letterbox(vec2(960.0, 600.0)), (0.5, vec2(0.0, 30.0)));
}
