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
fn r_dashes_only_in_the_frame_it_goes_down() {
    let mut actions = Actions::new();
    update_controls(&mut actions, &inputs(&[Key::R], &[Key::R]));
    assert!(actions.dash);
    update_controls(&mut actions, &inputs(&[Key::R], &[]));
    assert!(!actions.dash);
}

#[test]
fn letting_go_of_a_key_clears_its_direction() {
    let mut actions = Actions::new();
    update_controls(&mut actions, &inputs(&[Key::W, Key::A], &[]));
    update_controls(&mut actions, &inputs(&[], &[]));
    assert_eq!(actions.vertical, Direction::None);
    assert_eq!(actions.direction, Direction::None);
}
