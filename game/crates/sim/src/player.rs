use data::params::Params;
use data::ui::SlotBinding;
use serde::Deserialize;

use crate::creature::Creature;
use crate::item::Item;
use crate::scene::SceneMap;

mod actions;
mod attributes;
mod inventory;
mod stats;
pub use self::actions::*;
pub use self::attributes::*;
pub use self::inventory::*;
pub use self::stats::*;

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Player {
    pub name: String,
    pub attributes: Attributes,
    pub stats: Stats,
    pub actions: Actions,
    pub inventory: Inventory,
    pub creature: Creature,
}
impl Player {
    pub fn new(params: &Params) -> Self {
        Self {
            name: "Player".to_string(),
            stats: Stats::new(&params.player.stats),
            attributes: Attributes::new(&params.player.attributes),
            inventory: Inventory::new(),
            actions: Actions::new(),
            creature: Creature::new(params),
        }
    }

    /// The start of a tick: the slot that is asked for, and then what is in it.
    pub fn take_in_hand(&mut self) {
        if let Some(slot) = self.actions.pick {
            self.inventory.pick(slot);
        }
        self.hold_picked();
    }

    /// Exchanges two slots between two ticks. In an instance, whatever changes a
    /// slot goes through this or `set_slot`, so that the hand is right at once.
    pub fn swap_slots(&mut self, slots: (&SlotBinding, &SlotBinding)) {
        self.inventory.swap_slots_safe(slots);
        self.hold_picked();
    }

    /// Puts an item in a slot between two ticks, over what is there.
    pub fn set_slot(&mut self, slot: &SlotBinding, item: Option<Item>) {
        self.inventory.set_slot(slot, item);
        self.hold_picked();
    }

    /// Holds the weapon in the picked slot, or nothing
    /// (docs/spec/items.md#the-weapon-in-hand).
    fn hold_picked(&mut self) {
        self.creature.hold(self.inventory.picked_weapon());
    }

    pub fn move_player(&mut self, scene: &SceneMap, delta_time: f32, params: &Params) {
        self.creature
            .update(&self.actions, scene, delta_time, params);
    }
}

#[cfg(test)]
mod tests;
