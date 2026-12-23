use macroquad::prelude::*;
use sim::helper::direction::Direction;
use sim::player::Actions;

pub fn update_controls(actions: &mut Actions) {
    if is_key_down(KeyCode::W) {
        actions.vertical = Direction::Up;
    } else if is_key_down(KeyCode::S) {
        actions.vertical = Direction::Down;
    } else {
        actions.vertical = Direction::None;
    }
    if is_key_down(KeyCode::A) && is_key_down(KeyCode::D) {
        actions.direction = Direction::None;
    } else if is_key_down(KeyCode::A) {
        actions.direction = Direction::Left;
    } else if is_key_down(KeyCode::D) {
        actions.direction = Direction::Right;
    } else {
        actions.direction = Direction::None;
    }
    actions.dash = is_key_pressed(KeyCode::R);
}
