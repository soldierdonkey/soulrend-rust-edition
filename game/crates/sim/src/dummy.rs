use data::items::HeldWeapon;
use data::params::Params;
use glam::Vec2;

use crate::creature::Creature;
use crate::kinematics::Facing;

#[cfg(test)]
mod tests;

/// How a test scene's dummy starts.
#[derive(Debug, PartialEq)]
pub struct DummyStart {
    /// Its hitbox's top-left corner, in blocks.
    pub start: Vec2,
    pub facing: Facing,
    /// The key of the item in its hand.
    pub weapon: Option<&'static str>,
}

/// A second creature, with no mind (docs/spec/combat.md#the-dummy). Its
/// `Actions` ask for nothing, so it never turns.
#[derive(Debug, Clone, PartialEq)]
pub struct Dummy {
    pub creature: Creature,
}

impl Dummy {
    /// Standing, so that it can be drawn before its first tick.
    pub fn new(start: &DummyStart, params: &Params) -> Self {
        let mut creature = Creature::new("Dummy", start.start, params);
        creature.facing = start.facing;
        let weapon = start.weapon;
        creature.hold(weapon.map(|key| HeldWeapon::OneHand(key.to_string())));
        creature.stand();
        Self { creature }
    }

    /// The end of a tick: full `hp` for one that has none and has got up. In the tick in
    /// which it loses the last of it, it falls, so one that stands has just got up.
    pub(crate) fn recover(&mut self) {
        let creature = &mut self.creature;
        if creature.hp <= 0.0 && !creature.balance.is_falling() {
            creature.hp = creature.max_hp;
        }
    }
}
