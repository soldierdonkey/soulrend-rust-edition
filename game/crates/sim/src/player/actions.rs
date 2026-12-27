use std::ops::Not;

use serde::{Deserialize, Serialize};

use crate::helper::direction::Direction;

/// What a creature is asked for in one tick. `game` fills the player's from the
/// keyboard or from a replay, whose file leaves out what isn't asked for
/// (docs/spec/debug-tools.md#replays).
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Actions {
    #[serde(skip_serializing_if = "Direction::is_none")]
    pub direction: Direction,
    /// `Up` jumps for as long as it is held, again on each landing. `Down` ducks
    /// on the ground.
    #[serde(skip_serializing_if = "Direction::is_none")]
    pub vertical: Direction,
    /// Holds on to what the hands reach, for as long as it is held.
    #[serde(skip_serializing_if = "Not::not")]
    pub grab: bool,
    /// The jump key went down. It jumps even if the key is up again by now.
    #[serde(skip_serializing_if = "Not::not")]
    pub jump: bool,
    #[serde(skip_serializing_if = "Not::not")]
    pub dash: bool,
    /// Asks for the first strike of the weapon in hand, and `parry` for its first
    /// parry (docs/spec/combat.md#moves).
    #[serde(skip_serializing_if = "Not::not")]
    pub strike: bool,
    #[serde(skip_serializing_if = "Not::not")]
    pub parry: bool,
    /// The hotbar slot to pick, which only the player has, counted from 0 as `SlotBinding::Hotbar` is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pick: Option<usize>,
}

impl Actions {
    pub fn new() -> Self {
        Self::default()
    }

    /// For after a tick has had these: a press counts for one tick. Directions
    /// and `grab` are held, so they stay.
    pub fn clear_presses(&mut self) {
        self.jump = false;
        self.dash = false;
        self.strike = false;
        self.parry = false;
        self.pick = None;
    }
}
