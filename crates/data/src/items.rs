use serde::Deserialize;

use crate::palette::ModularSprite;

mod affixes;
mod armor;
mod rarity;
mod weapons;
pub use self::affixes::*;
pub use self::armor::*;
pub use self::rarity::*;
pub use self::weapons::*;

#[derive(Debug, Deserialize, Clone)]
pub struct ItemRegistryData {
    pub name: String,
    pub sprite: String,
    pub integrated_sprite: Option<ModularSprite>,
    pub item_type: ItemType,
    pub rarity: Rarity,
    pub palette: String,
}

#[derive(Debug, Deserialize, Clone)]
pub enum ItemType {
    Weapon(WeaponType),
    Armor(ArmorType),
    Material,
    // Add more item types as needed
}
