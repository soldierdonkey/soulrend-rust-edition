use data::consts::HOTBAR_SLOTS;
use sim::helper::direction::Direction;
use sim::player::Actions;

use crate::runtime::{Inputs, Key};

#[cfg(test)]
mod tests;

/// The keys that pick a hotbar slot, in the order of the slots.
const PICKS: [Key; HOTBAR_SLOTS] = [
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

/// Held keys as they are now. A press stays until a tick has had it
/// (`Actions::clear_presses`), since a frame can have no tick.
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
    actions.grab = inputs.is_down(Key::ShiftLeft);
    actions.jump |= inputs.is_pressed(Key::W);
    actions.dash |= inputs.is_pressed(Key::R);
    actions.strike |= inputs.mouse_pressed;
    actions.parry |= inputs.right_pressed;
    // Of two in one frame, the lower number: which came last isn't known.
    let picked = PICKS.iter().position(|&key| inputs.is_pressed(key));
    actions.pick = picked.or(actions.pick);
}
