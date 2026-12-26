use std::iter;

use data::params::Params;

use crate::combat::{Blow, Guard, Hit, Met, Strike, find_blows, find_misses};
use crate::creature::Creature;
use crate::helper::sum::sum_in_order;
use crate::instance::Instance;
use crate::player::{Actions, Player};

#[cfg(test)]
mod tests;

/// How long one tick is, in seconds: 60 a second (docs/spec/main-loop.md#the-tick).
pub const TICK_TIME: f32 = 1.0 / 60.0;

/// One tick, in which each creature acts in turn, the player first, then every strike
/// hits what it met, is parried or misses, and each creature keeps its balance or loses it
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
    for dummy in dummies.iter_mut() {
        dummy.ask(*tick + 1, &player.creature);
    }
    let dummies = dummies.iter_mut().map(|dummy| &mut dummy.creature);
    for creature in iter::once(&mut player.creature).chain(dummies) {
        let scene = environment.scene_of(creature);
        creature.update(&scene.tiles, TICK_TIME, params);
    }
    *tick += 1;
    hit(instance, params);
}

/// What each creature's strike and parry do in this tick.
fn hit(instance: &mut Instance, params: &Params) {
    let creatures: Vec<&Creature> = instance.creatures().collect();
    let strikes: Vec<_> = creatures
        .iter()
        .map(|creature| creature.current_move.as_ref()?.strike())
        .collect();
    let guards: Vec<_> = creatures
        .iter()
        .map(|creature| creature.current_move.as_ref()?.guard())
        .collect();
    land(instance, &strikes, &guards, params);
}

/// All that the strikes meet or miss is found before any of it is applied. So two
/// creatures can hit each other, and their order doesn't matter.
fn land(
    instance: &mut Instance,
    strikes: &[Option<Strike>],
    guards: &[Option<Guard>],
    params: &Params,
) {
    let creatures: Vec<&Creature> = instance.creatures().collect();
    let blows = find_blows(strikes, guards, &creatures);
    let misses = find_misses(strikes, &creatures, &blows);
    apply(instance, &blows, &misses, params);
}

/// The end of a tick. `blows` are all of its hits and parries, and `misses` what each
/// creature does to itself.
fn apply(instance: &mut Instance, blows: &[Blow], misses: &[Option<f32>], params: &Params) {
    for (i, creature) in instance.creatures_mut().enumerate() {
        let on_it = || blows.iter().filter(|blow| blow.on == i && blow.is_hit());
        let by_it = || blows.iter().filter(|blow| blow.by == i);
        let is_player = i == 0;
        let least = if is_player { Player::LEAST_HP } else { 0.0 };
        creature.lose_hp(sum_in_order(on_it().map(|blow| blow.damage)), least);
        let pushes: Vec<f32> = on_it().map(|blow| blow.push).collect();
        // The player's `hp` never ends, so it falls by its pushes alone.
        let out_of_hp = !is_player && creature.hp <= 0.0;
        // One of 0 is no push, as for a miss.
        let pushed_back = by_it()
            .filter_map(|blow| blow.pushed_back)
            .filter(|push| *push != 0.0);
        let own: Vec<f32> = misses[i].into_iter().chain(pushed_back).collect();
        creature.settle(&pushes, &own, out_of_hp, params);

        if let Some(current) = &mut creature.current_move {
            let tick = current.tick;
            let hits = by_it().filter(|blow| blow.is_hit());
            current.hits.extend(hits.map(|blow| Hit {
                creature: blow.on,
                part: blow.part,
                tick,
            }));
            current.is_parried |= by_it().any(|blow| !blow.is_hit());
            let met = blows.iter().filter(|blow| blow.on == i);
            current.met.extend(met.filter_map(|blow| {
                Some(Met {
                    creature: blow.by,
                    tick,
                    result: blow.parry?,
                })
            }));
        }
    }
    for dummy in &mut instance.dummies {
        dummy.recover();
    }
}
