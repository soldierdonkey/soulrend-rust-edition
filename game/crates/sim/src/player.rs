use data::params::Params;
use data::ui::SlotBinding;
use serde::Deserialize;

use crate::creature::Creature;
use crate::item::Item;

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
    pub attributes: Attributes,
    pub stats: Stats,
    pub inventory: Inventory,
    pub creature: Creature,
}
impl Player {
    /// Nothing takes its `hp` below this: it can't die yet.
    pub(crate) const LEAST_HP: f32 = 1.0;

    pub fn new(params: &Params) -> Self {
        let mut creature = Creature::new("Player", params.player.start.into(), params);
        creature.hp = params.player.stats.hp;
        creature.stamina = params.player.stats.stamina;
        Self {
            stats: Stats::new(&params.player.stats),
            attributes: Attributes::new(&params.player.attributes),
            inventory: Inventory::new(),
            creature,
        }
    }

    /// The start of a tick: the slot that is asked for, and then what is in it.
    /// One that can't act drops the pick and keeps its weapon.
    pub fn take_in_hand(&mut self) {
        if !self.creature.can_act() {
            return;
        }
        if let Some(slot) = self.creature.actions.pick {
            self.inventory.pick(slot);
        }
        self.hold_picked();
    }

    /// Exchanges two slots between two ticks. In an instance, whatever changes a
    /// slot goes through this or `set_slot`, so that the hand is right at once, or as
    /// soon as the creature can act again.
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
        if !self.creature.can_act() {
            return;
        }
        self.creature.hold(self.inventory.picked_weapon());
    }
}

#[cfg(test)]
mod tests;
