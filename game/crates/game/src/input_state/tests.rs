use super::*;
use glam::vec2;

/// The canvas's size, so that positions are the same in both.
const WINDOW: Vec2 = vec2(1920.0, 1080.0);

#[test]
fn a_held_key_is_pressed_for_one_frame() {
    let mut state = InputState::default();
    state.key(KeyCode::KeyD, true, false);
    let first = state.frame(WINDOW);
    assert!(first.is_down(Key::D) && first.is_pressed(Key::D));

    // The keyboard repeats it while it is held.
    state.key(KeyCode::KeyD, true, true);
    let second = state.frame(WINDOW);
    assert!(second.is_down(Key::D) && !second.is_pressed(Key::D));

    state.key(KeyCode::KeyD, false, false);
    assert!(!state.frame(WINDOW).is_down(Key::D));
}

#[test]
fn a_key_already_held_when_the_window_gets_it_is_not_a_press() {
    let mut state = InputState::default();
    state.key(KeyCode::KeyD, true, true);
    let inputs = state.frame(WINDOW);
    assert!(inputs.is_down(Key::D) && !inputs.is_pressed(Key::D));
}

#[test]
fn a_tap_between_two_frames_counts_once() {
    let mut state = InputState::default();
    state.key(KeyCode::Space, true, false);
    state.key(KeyCode::Space, false, false);
    state.mouse_button(true);
    state.mouse_button(false);
    let first = state.frame(WINDOW);
    assert!(!first.is_down(Key::Space) && first.is_pressed(Key::Space));
    assert!(!first.mouse_down && first.mouse_released);

    let second = state.frame(WINDOW);
    assert!(!second.is_pressed(Key::Space) && !second.mouse_released);
}

#[test]
fn losing_focus_lets_go_of_everything_and_is_not_a_click() {
    let mut state = InputState::default();
    state.key(KeyCode::KeyA, true, false);
    state.mouse_button(true);
    state.frame(WINDOW);
    state.let_go();
    let inputs = state.frame(WINDOW);
    assert!(inputs.keys_down.is_empty() && !inputs.mouse_down);
    assert!(!inputs.mouse_released);

    // The button is let go over the window after all.
    state.mouse_button(false);
    assert!(!state.frame(WINDOW).mouse_released);
}

#[test]
fn keys_go_by_their_place_on_a_us_keyboard() {
    let places = [
        (KeyCode::KeyW, Key::W),
        (KeyCode::KeyA, Key::A),
        (KeyCode::KeyS, Key::S),
        (KeyCode::KeyD, Key::D),
        (KeyCode::KeyR, Key::R),
        (KeyCode::KeyE, Key::E),
        (KeyCode::Space, Key::Space),
        (KeyCode::Escape, Key::Escape),
        (KeyCode::Comma, Key::Comma),
        (KeyCode::Period, Key::Period),
    ];
    for (code, key) in places {
        assert_eq!(Key::from_code(code), Some(key));
    }
}

#[test]
fn a_key_the_game_has_no_use_for_changes_nothing() {
    let mut state = InputState::default();
    state.key(KeyCode::F1, true, false);
    let inputs = state.frame(WINDOW);
    assert!(inputs.keys_down.is_empty() && inputs.keys_pressed.is_empty());
}

#[test]
fn a_resize_moves_a_still_mouse_on_the_canvas() {
    let mut state = InputState::default();
    assert_eq!(state.frame(WINDOW).mouse_position, Vec2::ZERO);
    state.mouse_moved(vec2(400.0, 210.0));
    assert_eq!(state.frame(WINDOW).mouse_position, vec2(400.0, 210.0));
    let half = state.frame(WINDOW / 2.0).mouse_position;
    assert_eq!(half, vec2(800.0, 420.0));
    // Minimised: there is nowhere for the mouse to be.
    assert_eq!(state.frame(Vec2::ZERO).mouse_position, half);
}
