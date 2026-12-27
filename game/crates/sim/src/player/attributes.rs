use data::params::AttributeParams;
use serde::Deserialize;

/// What only the player has. `max_hp` and `max_stamina` are every creature's (`Creature`).
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Attributes {
    pub max_mp: f32,
}
impl Attributes {
    pub fn new(params: &AttributeParams) -> Self {
        Self {
            max_mp: params.max_mp,
        }
    }
}
