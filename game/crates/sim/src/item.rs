use data::items::WeaponData;
use serde::Deserialize;

/// One item a player holds. What it is comes from its registry entry.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Item {
    pub id: String,
    pub item_data: ItemData,
    // Other item properties (e.g., stats, rarity) can be added here
}
impl Item {
    pub fn new(id: String) -> Self {
        Self {
            id,
            item_data: ItemData::Armor,
        }
    }
    pub fn get_sprite(&self) -> String {
        format!("{}/inventory", self.id) // TODO Check out if this is too complex
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub enum ItemData {
    Weapon(WeaponData),
    Armor,
}
