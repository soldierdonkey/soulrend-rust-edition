use std::iter;

use data::params::Params;

use crate::combat::{Blow, Hit, find_blows};
use crate::creature::Creature;
use crate::instance::Instance;
use crate::player::{Actions, Player};

#[cfg(test)]
mod tests;

/// How long one tick is, in seconds: 60 a second (docs/spec/main-loop.md#the-tick).
pub const TICK_TIME: f32 = 1.0 / 60.0;

/// One tick, in which each creature acts in turn, the player first, and then every
/// strike hits what it met (docs/spec/combat.md#a-tick). `actions` are the player's.
/// It reads no clock and nothing random, so the same instance and actions always
/// give the same result, with the same params.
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
    hit(instance);
}

/// All that the strikes of this tick meet is found before any of it is applied. So
/// two creatures can hit each other, and their order doesn't matter.
fn hit(instance: &mut Instance) {
    let creatures: Vec<&Creature> = instance.creatures().collect();
    let strikes: Vec<_> = creatures
        .iter()
        .map(|creature| creature.current_move.as_ref()?.strike())
        .collect();
    let blows = find_blows(&strikes, &creatures);
    apply(instance, &blows);
}

/// `blows` are all those of one tick.
fn apply(instance: &mut Instance, blows: &[Blow]) {
    for (i, creature) in instance.creatures_mut().enumerate() {
        let on_it = blows.iter().filter(|blow| blow.on == i);
        let mut damage: Vec<f32> = on_it.map(|blow| blow.damage).collect();
        // Adding in another order can round to another sum.
        damage.sort_by(f32::total_cmp);
        let is_player = i == 0;
        let least = if is_player { Player::LEAST_HP } else { 0.0 };
        creature.lose_hp(damage.iter().sum(), least);

        if let Some(current) = &mut creature.current_move {
            let tick = current.tick;
            let by_it = blows.iter().filter(|blow| blow.by == i);
            current.hits.extend(by_it.map(|blow| Hit {
                creature: blow.on,
                part: blow.part,
                tick,
            }));
        }
    }
}
