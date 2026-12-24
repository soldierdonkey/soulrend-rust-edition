use serde::Deserialize;

#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct AffixList {
    pub affix_list: Vec<Affix>, //What affixes are in the list.
}
#[derive(Debug, Deserialize, Clone, PartialEq)]
pub enum Affix {
    // Weapon
    Damage,
    AttackSpeed,
    Omnivamp,
    // Armor
    Armor,
    Health,
    HealthRegen,
}
