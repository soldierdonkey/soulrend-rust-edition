use sim::helper::direction::Direction;
use sim::player::Actions;

use crate::runtime::{Inputs, Key};

#[cfg(test)]
mod tests;

pub fn update_controls(actions: &mut Actions, inputs: &Inputs) {
    if inputs.is_down(Key::W) {
        actions.vertical = Direction::Up;
    } else if inputs.is_down(Key::S) {
        actions.vertical = Direction::Down;
    } else {
        actions.vertical = Direction::None;
    }
    if inputs.is_down(Key::A) && inputs.is_down(Key::D) {
        actions.direction = Direction::None;
    } else if inputs.is_down(Key::A) {
        actions.direction = Direction::Left;
    } else if inputs.is_down(Key::D) {
        actions.direction = Direction::Right;
    } else {
        actions.direction = Direction::None;
    }
    actions.dash = inputs.is_pressed(Key::R);
}
