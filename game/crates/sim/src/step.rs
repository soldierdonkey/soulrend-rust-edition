use std::iter;

use data::params::Params;

use crate::combat::{Blow, Hit, find_blows};
use crate::creature::Creature;
use crate::helper::sum::sum_in_order;
use crate::instance::Instance;
use crate::player::{Actions, Player};

#[cfg(test)]
mod tests;

/// How long one tick is, in seconds: 60 a second (docs/spec/main-loop.md#the-tick).
pub const TICK_TIME: f32 = 1.0 / 60.0;

/// One tick, in which each creature acts in turn, the player first, then every strike
/// hits what it met, and each creature keeps its balance or loses it
/// (docs/spec/combat.md#a-tick). `actions` are the player's.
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
    hit(instance, params);
}

/// All that the strikes of this tick meet is found before any of it is applied. So
/// two creatures can hit each other, and their order doesn't matter.
fn hit(instance: &mut Instance, params: &Params) {
    let creatures: Vec<&Creature> = instance.creatures().collect();
    let strikes: Vec<_> = creatures
        .iter()
        .map(|creature| creature.current_move.as_ref()?.strike())
        .collect();
    let blows = find_blows(&strikes, &creatures);
    apply(instance, &blows, params);
}

/// The end of a tick. `blows` are all of its hits.
fn apply(instance: &mut Instance, blows: &[Blow], params: &Params) {
    for (i, creature) in instance.creatures_mut().enumerate() {
        let on_it = || blows.iter().filter(|blow| blow.on == i);
        let is_player = i == 0;
        let least = if is_player { Player::LEAST_HP } else { 0.0 };
        creature.lose_hp(sum_in_order(on_it().map(|blow| blow.damage)), least);
        let pushes: Vec<f32> = on_it().map(|blow| blow.push).collect();
        // The player's `hp` never ends, so it falls by its pushes alone.
        let out_of_hp = !is_player && creature.hp <= 0.0;
        creature.settle(&pushes, out_of_hp, params);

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
    for dummy in &mut instance.dummies {
        dummy.recover();
    }
}
