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
    pub moveset: String, // Lookup for ID
    // How it is held and drawn (docs/spec/items.md#a-weapons-sprite)
    pub length: f32,      // From the grip to the tip, in blocks. More than 0.
    pub grip: (f32, f32), // Where the hand is, as a fraction of the sprite's size
    pub tip: (f32, f32),  // The same, for its far end
}
pub struct WeaponMoveset {
    pub main_moves: Vec<WeaponMove>,
    pub current_move: usize, // Index of the currently selected move
    pub innate_skill: Option<WeaponMove>, // A special move that can be used regardless of the current moveset, if the weapon has one
    pub end_skill: Option<WeaponMove>, // A powerful finisher move that can only be used when the player has built up enough momentum (e.g., by landing successful hits or dodges). This is meant to encourage aggressive play and reward skillful combat.
}
pub enum WeaponMove {
    Slash(WeaponMoveData),
    Thrust(WeaponMoveData),
    HeavyAttack(WeaponMoveData),
    SpecialMove(WeaponMoveData),
}
pub struct WeaponMoveData {
    pub damage_mult: f32,  // Multiplier for the base weapon damage
    pub range: f32,        // How far the attack reaches (for hit detection)
    pub attack_speed: f32, // Multiplier for the base weapon attack speed (for animation timing)
}
