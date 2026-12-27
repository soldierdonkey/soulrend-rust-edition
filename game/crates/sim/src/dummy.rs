use data::items::HeldWeapon;
use data::params::Params;
use glam::Vec2;

use crate::creature::Creature;
use crate::helper::direction::Direction;
use crate::kinematics::Facing;
use crate::scene::SceneMap;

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
/// `Actions` ask for nothing but a strike now and then, and the way out where it has no
/// room to get up. It turns only as it starts a strike, to face the player, and in a
/// crawl.
#[derive(Debug, Clone, PartialEq)]
pub struct Dummy {
    pub creature: Creature,
    pub swings_every: Option<u64>,
}

impl Dummy {
    /// Standing, so that it can be drawn before its first tick.
    pub fn new(start: &DummyStart, params: &Params) -> Self {
        let mut creature = Creature::new("Dummy", start.start, params);
        creature.face(start.facing);
        let weapon = start.weapon;
        creature.hold(weapon.map(|key| HeldWeapon::OneHand(key.to_string())));
        creature.stand();
        Self {
            creature,
            swings_every: start.swings_every,
        }
    }

    /// The start of a tick: asks for a strike in each tick that `swings_every` divides, and
    /// takes it back in every other. As a swing starts, it turns to the player, but not if it
    /// has no stamina for one. After that the move locks its facing. `tick` is what
    /// `Instance::tick` will be after it. One that is down asks to go to the nearest room on
    /// its `map`.
    pub(crate) fn ask(&mut self, tick: u64, player: &Creature, map: &SceneMap) {
        let creature = &mut self.creature;
        if creature.balance.is_down() {
            creature.actions.direction = match creature.way_out(map) {
                Some(Facing::Left) => Direction::Left,
                Some(Facing::Right) => Direction::Right,
                None => Direction::None,
            };
        }
        let Some(every) = self.swings_every else {
            return;
        };
        creature.actions.strike = tick.is_multiple_of(every);
        if creature.actions.strike
            && creature.can_act()
            && creature.shares_scene(player)
            && creature.stamina > 0.0
        {
            creature.facing = creature.side_of(player).unwrap_or(creature.facing);
        }
    }

    /// The end of a tick: full `hp` for one that has none and has got up. In the tick in
    /// which it loses the last of it, it falls, so one that stands has just got up.
    pub(crate) fn recover(&mut self) {
        let creature = &mut self.creature;
        if creature.hp <= 0.0 && !creature.balance.is_down() {
            creature.hp = creature.max_hp;
        }
    }
}
