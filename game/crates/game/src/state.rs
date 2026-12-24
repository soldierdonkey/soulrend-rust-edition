use sim::instance::Instance;
use sim::player::Actions;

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
    /// What the player asks for, from the keyboard.
    pub actions: Actions,
}

impl InGameState {
    pub fn new(instance: Instance) -> Self {
        Self {
            instance,
            actions: Actions::new(),
        }
    }
}
