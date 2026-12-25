use data::params::Params;

use crate::instance::Instance;
use crate::player::Actions;

#[cfg(test)]
mod tests;

/// How long one tick is, in seconds: 60 a second (docs/spec/main-loop.md#the-tick).
pub const TICK_TIME: f32 = 1.0 / 60.0;

/// One tick. It reads no clock and nothing random, so the same instance and
/// actions always give the same result, with the same params.
pub fn step(instance: &mut Instance, actions: &Actions, params: &Params) {
    let player = &mut instance.player;
    let scene = instance.environment.scene_of(&player.creature);
    player.actions = actions.clone();
    if let Some(slot) = actions.pick {
        player.inventory.pick(slot);
    }
    player.move_player(&scene.tiles, TICK_TIME, params);
    instance.tick += 1;
}
