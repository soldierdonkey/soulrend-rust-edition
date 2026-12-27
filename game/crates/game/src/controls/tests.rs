use super::*;

fn inputs(down: &[Key], pressed: &[Key]) -> Inputs {
    Inputs {
        keys_down: down.iter().copied().collect(),
        keys_pressed: pressed.iter().copied().collect(),
        ..Default::default()
    }
}

/// The actions after one frame with these keys held.
fn holding(down: &[Key]) -> Actions {
    let mut actions = Actions::new();
    update_controls(&mut actions, &inputs(down, &[]));
    actions
}

#[test]
fn w_is_up_and_beats_s() {
    assert_eq!(holding(&[Key::W]).vertical, Direction::Up);
    assert_eq!(holding(&[Key::S]).vertical, Direction::Down);
    assert_eq!(holding(&[Key::W, Key::S]).vertical, Direction::Up);
    assert_eq!(holding(&[]).vertical, Direction::None);
}

#[test]
fn a_and_d_cancel_out() {
    assert_eq!(holding(&[Key::A]).direction, Direction::Left);
    assert_eq!(holding(&[Key::D]).direction, Direction::Right);
    assert_eq!(holding(&[Key::A, Key::D]).direction, Direction::None);
    assert_eq!(holding(&[]).direction, Direction::None);
}

#[test]
fn left_shift_grabs_while_it_is_held() {
    let mut actions = holding(&[Key::ShiftLeft, Key::D]);
    assert!(actions.grab);
    assert_eq!(actions.direction, Direction::Right);
    actions.clear_presses();
    assert!(actions.grab);
    update_controls(&mut actions, &inputs(&[], &[]));
    assert_eq!(actions, Actions::new());
    // Down and up again between two frames is nothing to hold on with.
    update_controls(&mut actions, &inputs(&[], &[Key::ShiftLeft]));
    assert_eq!(actions, Actions::new());
}

#[test]
fn r_dashes_once_for_each_press() {
    let mut actions = Actions::new();
    update_controls(&mut actions, &inputs(&[Key::R], &[Key::R]));
    assert!(actions.dash);
    // Another frame before the tick, with R let go.
    update_controls(&mut actions, &inputs(&[], &[]));
    assert!(actions.dash);
    actions.clear_presses();
    assert!(!actions.dash);
    // Holding it isn't another press.
    update_controls(&mut actions, &inputs(&[Key::R], &[]));
    assert!(!actions.dash);
}

#[test]
fn each_mouse_button_asks_for_its_move_once_for_each_press() {
    let left = Inputs {
        mouse_pressed: true,
        mouse_down: Some(glam::Vec2::ZERO),
        ..Default::default()
    };
    let right = Inputs {
        right_pressed: true,
        ..Default::default()
    };
    let asked = |strike, parry| Actions {
        strike,
        parry,
        ..Actions::new()
    };
    for (press, expected) in [(&left, asked(true, false)), (&right, asked(false, true))] {
        let mut actions = Actions::new();
        update_controls(&mut actions, press);
        // Another frame before the tick, with the button let go.
        update_controls(&mut actions, &inputs(&[], &[]));
        assert_eq!(actions, expected);
        actions.clear_presses();
        assert_eq!(actions, Actions::new());
    }
    // Holding it isn't another press, and neither is letting go.
    let mut actions = Actions::new();
    let held = Inputs {
        mouse_pressed: false,
        ..left
    };
    update_controls(&mut actions, &held);
    let let_go = Inputs {
        mouse_released: Some(glam::Vec2::ZERO),
        ..Default::default()
    };
    update_controls(&mut actions, &let_go);
    assert_eq!(actions, Actions::new());
}

#[test]
fn a_tap_on_w_jumps_once_and_isnt_held() {
    let mut actions = Actions::new();
    // Down and up again between two frames.
    update_controls(&mut actions, &inputs(&[], &[Key::W]));
    assert!(actions.jump);
    assert_eq!(actions.vertical, Direction::None);
    // Another frame before the tick, with S held.
    update_controls(&mut actions, &inputs(&[Key::S], &[Key::S]));
    assert!(actions.jump);
    assert_eq!(actions.vertical, Direction::Down);
    actions.clear_presses();
    assert!(!actions.jump);
    // Holding it isn't another press.
    update_controls(&mut actions, &inputs(&[Key::W], &[]));
    assert!(!actions.jump);
}

#[test]
fn a_tick_uses_up_presses_and_not_held_keys() {
    let mut actions = holding(&[Key::W, Key::A]);
    actions.clear_presses();
    assert_eq!(actions.vertical, Direction::Up);
    assert_eq!(actions.direction, Direction::Left);
}

#[test]
fn letting_go_of_a_key_clears_its_direction() {
    let mut actions = Actions::new();
    update_controls(&mut actions, &inputs(&[Key::W, Key::A], &[]));
    update_controls(&mut actions, &inputs(&[], &[]));
    assert_eq!(actions.vertical, Direction::None);
    assert_eq!(actions.direction, Direction::None);
}

#[test]
fn each_number_key_picks_its_slot_once_for_each_press() {
    let keys = [
        Key::Digit1,
        Key::Digit2,
        Key::Digit3,
        Key::Digit4,
        Key::Digit5,
        Key::Digit6,
        Key::Digit7,
        Key::Digit8,
        Key::Digit9,
    ];
    for (slot, key) in keys.into_iter().enumerate() {
        let mut actions = Actions::new();
        update_controls(&mut actions, &inputs(&[key], &[key]));
        // Another frame before the tick, with it let go.
        update_controls(&mut actions, &inputs(&[], &[]));
        assert_eq!(actions.pick, Some(slot), "{key:?}");
        actions.clear_presses();
        // Holding it isn't another press.
        update_controls(&mut actions, &inputs(&[key], &[]));
        assert_eq!(actions, Actions::new(), "{key:?}");
    }
}

#[test]
fn one_of_two_number_keys_counts() {
    let mut actions = Actions::new();
    // In one frame, the lower number.
    let both = [Key::Digit7, Key::Digit3];
    update_controls(&mut actions, &inputs(&both, &both));
    assert_eq!(actions.pick, Some(2));
    // In two frames before a tick, the later one.
    update_controls(&mut actions, &inputs(&both, &[Key::Digit7]));
    assert_eq!(actions.pick, Some(6));
}
