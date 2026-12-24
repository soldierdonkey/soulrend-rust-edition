use serde::Deserialize;

use crate::helper::direction::Direction;

/// What the player asks for this frame. `game` fills it from the keyboard.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Actions {
    pub direction: Direction,
    pub vertical: Direction,
    pub dash: bool,
}

impl Actions {
    pub fn new() -> Self {
        Self {
            direction: Direction::None,
            vertical: Direction::None,
            dash: false,
        }
    }
}
