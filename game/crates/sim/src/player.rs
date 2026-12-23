use serde::Deserialize;

use crate::creature::Creature;
use crate::scene::SceneMap;

mod actions;
mod attributes;
mod inventory;
mod stats;
pub use self::actions::*;
pub use self::attributes::*;
pub use self::inventory::*;
pub use self::stats::*;

#[derive(Debug, Clone, Deserialize)]
pub struct Player {
    pub name: String,
    pub attributes: Attributes,
    pub stats: Stats,
    pub actions: Actions,
    pub inventory: Inventory,
    pub creature: Creature,
}
impl Player {
    pub fn new() -> Self {
        Self {
            name: "Player".to_string(),
            stats: Stats::new(),
            attributes: Attributes::new(),
            inventory: Inventory::new(),
            actions: Actions::new(),
            creature: Creature::new(),
        }
    }

    pub fn move_player(&mut self, scene: &SceneMap, delta_time: f32) {
        self.creature
            .movement
            .update(&self.actions, scene, delta_time);
    }
}

#[cfg(test)]
mod tests;
