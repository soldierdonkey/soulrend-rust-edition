use serde::Deserialize;

use crate::items::AffixList;

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct WeaponData {
    pub affixes: AffixList,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub enum HeldWeapon {
    OneHand(String),
    TwoHand(String),
    DualWield(String, String),
}

impl HeldWeapon {
    /// The key of the one in the front hand.
    pub fn in_front(&self) -> &str {
        match self {
            Self::OneHand(key) | Self::TwoHand(key) | Self::DualWield(key, _) => key,
        }
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct WeaponType {
    pub sprite: String,
    pub weight_index: f32,
    // Damage and attack speed are calculated from here
    // damage_scale * attack_speed_scale = 1
    // Examples
    // 0.5 = dagger, 0.67 = shortsword, 1 = standard sword. 1.5 = longsword. 2 = hammer/bastard sword.
    pub moveset: Option<String>, //MovesetRegistryData, left out for a weapon with no moves
    // How it is held and drawn (docs/spec/items.md#a-weapons-sprite)
    pub length: f32,      // From the grip to the tip, in blocks. More than 0.
    pub grip: (f32, f32), // Where the hand is, as a fraction of the sprite's size
    pub tip: (f32, f32),  // The same, for its far end
    // The stretch that hits, as fractions of the way from the grip to the tip
    pub edge: (f32, f32),
}
