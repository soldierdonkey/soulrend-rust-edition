use data::assets;
use data::consts::{HOTBAR_SLOTS, INVENTORY_SLOTS};
use data::debug::debug_frame;
use data::items::{ArmorSlot, HeldWeapon, ItemType, slot_to_index};
use data::ui::SlotBinding;
use serde::Deserialize;

use crate::item::Item;

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Inventory {
    pub hotbar: [Option<Item>; HOTBAR_SLOTS],
    pub hotbar_selected: usize, // The picked slot, counted from 0
    pub inventory: [Option<Item>; INVENTORY_SLOTS],
    pub armor: [Option<Item>; 4],
    pub mouse_slot: Option<Item>, //What is currently stored in the mouse
}
impl Inventory {
    pub fn new() -> Self {
        Self {
            hotbar: Default::default(),
            hotbar_selected: 0,
            inventory: Default::default(),
            armor: Default::default(),
            mouse_slot: Default::default(),
        }
    }
    /// Every slot there is.
    pub fn slots(&self) -> Vec<SlotBinding> {
        let armor = [
            ArmorSlot::Head,
            ArmorSlot::Chest,
            ArmorSlot::Legs,
            ArmorSlot::Feet,
        ];
        let mut slots: Vec<SlotBinding> = armor.map(SlotBinding::Armor).into();
        slots.extend((0..self.hotbar.len()).map(SlotBinding::Hotbar));
        slots.extend((0..self.inventory.len()).map(SlotBinding::Inventory));
        slots.push(SlotBinding::Mouse);
        slots
    }
    /// Picks a hotbar slot, counted from 0. One that isn't there changes nothing.
    pub fn pick(&mut self, index: usize) {
        if index < self.hotbar.len() {
            self.hotbar_selected = index;
        }
    }
    pub fn get_selected_hotbar_item(&self) -> &Option<Item> {
        &self.hotbar[self.hotbar_selected]
    }
    /// The item in the picked slot, as it is held. `None` if there is none, or it
    /// isn't a weapon.
    pub fn picked_weapon(&self) -> Option<HeldWeapon> {
        let key = &self.get_selected_hotbar_item().as_ref()?.id;
        let entry = assets::items::get(key).unwrap_or_else(|| data::global_panic!(data items key));
        as_weapon(key, &entry.item_type)
    }
    pub fn read_slot(&self, slot: &SlotBinding) -> &Option<Item> {
        match slot {
            SlotBinding::Armor(armor_slot) => &self.armor[slot_to_index(armor_slot)],
            SlotBinding::Hotbar(index) => &self.hotbar[*index],
            SlotBinding::Inventory(index) => &self.inventory[*index],
            SlotBinding::Mouse => &self.mouse_slot,
        }
    }
    pub fn get_slot(&mut self, slot: &SlotBinding) -> &mut Option<Item> {
        match slot {
            SlotBinding::Armor(armor_slot) => &mut self.armor[slot_to_index(armor_slot)],
            SlotBinding::Hotbar(index) => &mut self.hotbar[*index],
            SlotBinding::Inventory(index) => &mut self.inventory[*index],
            SlotBinding::Mouse => &mut self.mouse_slot,
        }
    }
    pub fn set_slot(&mut self, slot: &SlotBinding, item: Option<Item>) {
        match slot {
            SlotBinding::Armor(armor_slot) => self.armor[slot_to_index(armor_slot)] = item,
            SlotBinding::Hotbar(index) => self.hotbar[*index] = item,
            SlotBinding::Inventory(index) => self.inventory[*index] = item,
            SlotBinding::Mouse => self.mouse_slot = item,
        }
    }
    pub fn swap_slots_safe(&mut self, slots: (&SlotBinding, &SlotBinding)) {
        // This is safer but slightly more complex because you must handle
        // moving values out of the enum/array fields.
        // Although this is slower, this function will likely only be run a couple times per hour
        self.print_slots(slots);
        let val_a = self.get_slot(slots.0).take();
        let val_b = self.get_slot(slots.1).take();

        self.set_slot(slots.0, val_b);
        self.set_slot(slots.1, val_a);
        self.print_slots(slots);
    }

    /// Part of the debug printout.
    fn print_slots(&self, slots: (&SlotBinding, &SlotBinding)) {
        if debug_frame() {
            println!(
                "{:#?}, {:#?}",
                self.read_slot(slots.0),
                self.read_slot(slots.1)
            );
        }
    }
}

/// How an item is held in the hand, if it is one to hold.
pub(super) fn as_weapon(key: &str, item_type: &ItemType) -> Option<HeldWeapon> {
    match item_type {
        ItemType::Weapon(_) => Some(HeldWeapon::OneHand(key.to_string())),
        ItemType::Armor(_) | ItemType::Material => None,
    }
}
