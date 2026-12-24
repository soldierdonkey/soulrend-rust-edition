use serde::Deserialize;

use crate::helper::direction::Direction;

/// What the player asks for in one tick. `game` fills it from the keyboard.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Actions {
    pub direction: Direction,
    /// `Up` jumps for as long as it is held, again on each landing.
    pub vertical: Direction,
    /// The jump key went down. It jumps even if the key is up again by now.
    pub jump: bool,
    pub dash: bool,
}

impl Actions {
    pub fn new() -> Self {
        Self {
            direction: Direction::None,
            vertical: Direction::None,
            jump: false,
            dash: false,
        }
    }

    /// For after a tick has had these: a press counts for one tick. Directions
    /// are held, so they stay.
    pub fn clear_presses(&mut self) {
        self.jump = false;
        self.dash = false;
    }
}
