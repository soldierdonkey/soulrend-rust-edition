use data::params::StatParams;
use serde::Deserialize;

/// What only the player has. `hp` and `stamina` are every creature's (`Creature`).
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Stats {
    pub mp: f32,
}
impl Stats {
    pub fn new(params: &StatParams) -> Self {
        Self { mp: params.mp }
    }
}
