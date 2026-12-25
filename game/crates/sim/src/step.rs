use std::iter;

use data::params::Params;

use crate::instance::Instance;
use crate::player::Actions;

#[cfg(test)]
mod tests;

/// How long one tick is, in seconds: 60 a second (docs/spec/main-loop.md#the-tick).
pub const TICK_TIME: f32 = 1.0 / 60.0;

/// One tick, in which each creature acts in turn, the player first. `actions` are
/// the player's. It reads no clock and nothing random, so the same instance and
/// actions always give the same result, with the same params.
pub fn step(instance: &mut Instance, actions: &Actions, params: &Params) {
    // Apart, since the scenes are read while the creatures change.
    let Instance {
        player,
        dummies,
        environment,
        tick,
    } = instance;
    player.creature.actions = actions.clone();
    player.take_in_hand();
    let dummies = dummies.iter_mut().map(|dummy| &mut dummy.creature);
    for creature in iter::once(&mut player.creature).chain(dummies) {
        let scene = environment.scene_of(creature);
        creature.update(&scene.tiles, TICK_TIME, params);
    }
    *tick += 1;
}
