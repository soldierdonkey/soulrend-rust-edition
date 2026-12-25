use data::params::AttributeParams;
use serde::Deserialize;

/// What only the player has. `max_hp` is every creature's (`Creature`).
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Attributes {
    pub max_mp: f32,
    pub max_stamina: f32,
    pub stamina_regen: f32,
}
impl Attributes {
    pub fn new(params: &AttributeParams) -> Self {
        Self {
            max_mp: params.max_mp,
            max_stamina: params.max_stamina,
            stamina_regen: params.stamina_regen,
        }
    }
}
