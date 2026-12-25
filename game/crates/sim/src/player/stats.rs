use data::params::StatParams;
use serde::Deserialize;

use super::attributes::Attributes;

/// What only the player has. `hp` is every creature's (`Creature`).
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Stats {
    pub mp: f32,
    pub stamina: f32,
}
impl Stats {
    pub fn new(params: &StatParams) -> Self {
        Self {
            mp: params.mp,
            stamina: params.stamina,
        }
    }
    pub fn update(&mut self, delta_time: f32, attributes: &Attributes) {
        // Regenerate stamina
        self.stamina += attributes.stamina_regen * delta_time;
        if self.stamina > attributes.max_stamina {
            self.stamina = attributes.max_stamina;
        }
    }
}
