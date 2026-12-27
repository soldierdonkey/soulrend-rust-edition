use super::*;
use crate::runtime::Key;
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
    assert!(first.mouse_down.is_none() && first.mouse_released.is_some());

    let second = state.frame(WINDOW);
    assert!(!second.is_pressed(Key::Space) && second.mouse_released.is_none());
}

#[test]
fn each_mouse_button_is_pressed_for_one_frame() {
    let presses = |inputs: &Inputs| (inputs.mouse_pressed, inputs.right_pressed);
    let mut state = InputState::default();
    // Held through two frames, and let go.
    state.mouse_button(true);
    assert_eq!(presses(&state.frame(WINDOW)), (true, false));
    assert_eq!(presses(&state.frame(WINDOW)), (false, false));
    state.mouse_button(false);
    assert_eq!(presses(&state.frame(WINDOW)), (false, false));
    // Down and up again within one frame.
    state.mouse_button(true);
    state.mouse_button(false);
    assert_eq!(presses(&state.frame(WINDOW)), (true, false));

    state.right_button_pressed();
    let inputs = state.frame(WINDOW);
    assert_eq!(presses(&inputs), (false, true));
    // It isn't a click on a screen.
    assert!(inputs.mouse_down.is_none() && inputs.mouse_released.is_none());
    assert_eq!(presses(&state.frame(WINDOW)), (false, false));

    // Pressed before the window lost focus, as a key is.
    state.mouse_button(true);
    state.right_button_pressed();
    state.let_go();
    assert_eq!(presses(&state.frame(WINDOW)), (true, true));
    assert_eq!(presses(&state.frame(WINDOW)), (false, false));
}

/// Left strikes and right parries, once `controls` has turned the presses into `Actions`.
#[test]
fn each_mouse_button_asks_for_its_own() {
    let mut state = InputState::default();
    let mut frame = |button, down| {
        state.mouse_input(button, down);
        let inputs = state.frame(WINDOW);
        let is_a_click = inputs.mouse_released.is_some();
        (inputs.mouse_pressed, inputs.right_pressed, is_a_click)
    };
    assert_eq!(frame(MouseButton::Left, true), (true, false, false));
    assert_eq!(frame(MouseButton::Left, false), (false, false, true));
    assert_eq!(frame(MouseButton::Right, true), (false, true, false));
    assert_eq!(frame(MouseButton::Right, false), (false, false, false));
    use MouseButton::{Back, Forward, Middle, Other};
    for button in [Middle, Back, Forward, Other(7)] {
        for down in [true, false] {
            assert_eq!(frame(button, down), (false, false, false), "{button:?}");
        }
    }
}

#[test]
fn losing_focus_lets_go_of_everything_and_is_not_a_click() {
    let mut state = InputState::default();
    state.key(KeyCode::KeyA, true, false);
    state.mouse_button(true);
    state.frame(WINDOW);
    state.let_go();
    let inputs = state.frame(WINDOW);
    assert!(inputs.keys_down.is_empty() && inputs.mouse_down.is_none());
    assert!(inputs.mouse_released.is_none());

    // The button is let go over the window after all.
    state.mouse_button(false);
    assert!(state.frame(WINDOW).mouse_released.is_none());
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
        (KeyCode::ShiftLeft, Key::ShiftLeft),
        (KeyCode::Digit1, Key::Digit1),
        (KeyCode::Digit2, Key::Digit2),
        (KeyCode::Digit3, Key::Digit3),
        (KeyCode::Digit4, Key::Digit4),
        (KeyCode::Digit5, Key::Digit5),
        (KeyCode::Digit6, Key::Digit6),
        (KeyCode::Digit7, Key::Digit7),
        (KeyCode::Digit8, Key::Digit8),
        (KeyCode::Digit9, Key::Digit9),
    ];
    assert_eq!(places.len(), Key::ALL.len());
    for (code, key) in places {
        assert_eq!(key_from_code(code), Some(key));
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

#[test]
fn a_press_stays_where_it_began() {
    let (began, end) = (vec2(400.0, 210.0), vec2(900.0, 500.0));
    let mut state = InputState::default();
    state.mouse_moved(began);
    state.mouse_button(true);
    state.mouse_moved(end);
    for _ in 0..2 {
        let held = state.frame(WINDOW);
        assert_eq!((held.mouse_position, held.mouse_down), (end, Some(began)));
        assert_eq!(held.mouse_released, None);
    }
    // In canvas pixels, whatever the window's size is by now.
    assert_eq!(state.frame(WINDOW / 2.0).mouse_down, Some(began * 2.0));
    state.mouse_button(false);
    let let_go = state.frame(WINDOW);
    assert_eq!(
        (let_go.mouse_down, let_go.mouse_released),
        (None, Some(began))
    );
}

/// So neither of two quick clicks on two widgets is taken for the other.
#[test]
fn a_new_press_in_the_frame_of_a_release_keeps_both_places() {
    let (first, second) = (vec2(400.0, 210.0), vec2(900.0, 500.0));
    let mut state = InputState::default();
    state.mouse_moved(first);
    state.mouse_button(true);
    state.mouse_button(false);
    state.mouse_moved(second);
    state.mouse_button(true);
    let inputs = state.frame(WINDOW);
    assert_eq!(inputs.mouse_released, Some(first));
    assert_eq!(inputs.mouse_down, Some(second));
}
