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
    /// It asks for a strike in each tick whose number this divides. `None` never does.
    pub swings_every: Option<u64>,
}

/// A second creature, with no mind (docs/spec/combat.md#the-dummy). Its
/// `Actions` ask for nothing but a strike now and then. It turns only as it starts one,
/// to face the player.
#[derive(Debug, Clone, PartialEq)]
pub struct Dummy {
    pub creature: Creature,
    pub swings_every: Option<u64>,
}

impl Dummy {
    /// Standing, so that it can be drawn before its first tick.
    pub fn new(start: &DummyStart, params: &Params) -> Self {
        let mut creature = Creature::new("Dummy", start.start, params);
        creature.facing = start.facing;
        let weapon = start.weapon;
        creature.hold(weapon.map(|key| HeldWeapon::OneHand(key.to_string())));
        creature.stand();
        Self {
            creature,
            swings_every: start.swings_every,
        }
    }

    /// The start of a tick: asks for a strike in each tick that `swings_every` divides, and
    /// takes it back in every other. As a swing starts, it turns to the player. After that
    /// the move locks its facing. `tick` is what `Instance::tick` will be after it.
    pub(crate) fn ask(&mut self, tick: u64, player: &Creature) {
        let Some(every) = self.swings_every else {
            return;
        };
        let creature = &mut self.creature;
        creature.actions.strike = tick.is_multiple_of(every);
        if creature.actions.strike && creature.can_act() && creature.shares_scene(player) {
            creature.facing = creature.side_of(player).unwrap_or(creature.facing);
        }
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
