use sim::environment::Environment;
use sim::player::Player;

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
    pub player: Player,
    pub environment: Environment,
}

impl InGameState {
    // The constructor must be public too
    pub fn new() -> Self {
        Self {
            player: Player::new(),
            environment: Environment::new(),
        }
    }
}
