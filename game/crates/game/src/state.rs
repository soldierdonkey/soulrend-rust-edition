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
    /// The keys of the screens that are open, the one on top last. Only that one
    /// is drawn. The first is the main menu, which never closes.
    Menu(Vec<String>),
    InGame(InGameState), // This variant holds the actual game data
}

pub struct InGameState {
    pub instance: Instance,
    /// Every creature one tick ago, in the instance's order, to draw between then
    /// and now. It isn't part of the instance, since it is only for drawing.
    pub previous: Vec<Creature>,
    pub clock: TickClock,
    /// What the next tick is given.
    pub actions: Actions,
    pub tape: Tape,
    /// The middle of the view, in blocks. `None` follows the player.
    pub camera: Option<Vec2>,
    /// The keys of the screens that are open over play, the one on top last. They
    /// aren't part of the instance, since the simulation doesn't know about
    /// screens.
    pub open_screens: Vec<String>,
    /// How many ticks ago the player last had no stamina for a press, if they ever had
    /// none. Only for drawing.
    pub refused: Option<u32>,
}

impl InGameState {
    pub fn new(instance: Instance) -> Self {
        Self {
            previous: instance.creatures().cloned().collect(),
            refused: instance.player.creature.is_refused.then_some(0),
            instance,
            clock: TickClock::default(),
            actions: Actions::new(),
            tape: Tape::Off,
            camera: None,
            open_screens: Vec::new(),
        }
    }
}
