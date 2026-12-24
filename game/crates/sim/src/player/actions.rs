use serde::Deserialize;

use crate::helper::direction::Direction;

/// What the player asks for in one tick. `game` fills it from the keyboard.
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

    /// For after a tick has had these: a press counts for one tick. Directions
    /// are held, so they stay.
    pub fn clear_presses(&mut self) {
        self.dash = false;
    }
}
