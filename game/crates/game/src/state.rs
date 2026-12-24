use glam::Vec2;
use sim::creature::Creature;
use sim::instance::Instance;
use sim::player::Actions;

use crate::replay::Tape;
use crate::tick_clock::TickClock;

// The enum must be public, and its variants are automatically public
// One exists at a time, so the size difference costs nothing.
#[allow(clippy::large_enum_variant)]
pub enum GameState {
    MainMenu,
    InstanceManager,
    InstanceCreator,
    InGame(InGameState), // This variant holds the actual game data
}

pub struct InGameState {
    pub instance: Instance,
    /// The player's creature one tick ago, to draw between it and now. It isn't
    /// part of the instance, since it is only for drawing.
    pub previous: Creature,
    pub clock: TickClock,
    /// What the next tick is given.
    pub actions: Actions,
    pub tape: Tape,
    /// The middle of the view, in blocks. `None` follows the player.
    pub camera: Option<Vec2>,
}

impl InGameState {
    pub fn new(instance: Instance) -> Self {
        Self {
            previous: instance.player.creature.clone(),
            instance,
            clock: TickClock::default(),
            actions: Actions::new(),
            tape: Tape::Off,
            camera: None,
        }
    }
}
