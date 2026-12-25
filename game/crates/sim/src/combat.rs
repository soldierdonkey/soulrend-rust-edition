//! Moves in play: when each phase and each key pose of one comes
//! (docs/spec/combat.md#moves), and what a strike hits (docs/spec/combat.md#hits).

mod sweep;
#[cfg(test)]
mod tests;
pub use self::sweep::*;

use data::assets;
use data::moves::{KeyPose, MoveKind, MoveRegistryData, MovesetRegistryData, Phase};
use serde::{Deserialize, Serialize};

use crate::creature::Creature;
use crate::kinematics::BodyPart;
use crate::player::Actions;

/// The move a creature is in. It stays through the move's last tick, and goes as
/// the next one begins.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CurrentMove {
    pub key: String,       //MoveRegistryData
    pub tick: u32,         // Counted from 1, the tick that got the press
    pub weight_index: f32, // Of the weapon it began with
    /// Where a strike's weapon has been: at the end of `startup`, and at the end of
    /// each active tick so far.
    pub swept: Vec<EdgePlace>,
    /// What a strike has hit so far, in the order of the ticks.
    pub hits: Vec<Hit>,
}

/// One creature that a strike has hit.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Hit {
    pub creature: usize, // Its place in `Instance::creatures`
    pub part: BodyPart,
    pub tick: u32, // Of the move
}

impl CurrentMove {
    /// In its first tick.
    pub fn new(key: &str, weight_index: f32) -> Self {
        Self {
            key: key.to_string(),
            tick: 1,
            weight_index,
            swept: Vec::new(),
            hits: Vec::new(),
        }
    }

    pub fn schedule(&self) -> Schedule<'static> {
        let key = &self.key;
        let data = assets::moves::get(key).unwrap_or_else(|| data::global_panic!(data moves key));
        Schedule::new(data, self.weight_index)
    }

    pub fn phase(&self) -> Phase {
        self.schedule().phase(self.tick)
    }

    /// It has had its last tick.
    pub fn is_over(&self) -> bool {
        self.tick >= self.schedule().end()
    }

    /// What it sweeps in this tick, if it is a strike in its `active` phase.
    pub(crate) fn strike(&self) -> Option<Strike> {
        let damage = self.schedule().damage(self.tick)?;
        let (to, before) = self.swept.split_last()?;
        Some(Strike {
            // With no `startup` there is no place before the first.
            from: *before.last().unwrap_or(to),
            to: *to,
            damage,
            push: self.schedule().push(),
            own_push: self.schedule().own_push(self.tick),
        })
    }
}

/// What a strike does in one tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Strike {
    pub from: EdgePlace,
    pub to: EdgePlace,
    pub damage: f32,
    pub push: f32, // The way its owner faces
    /// What it does to its owner if it has hit nothing by the end of this tick, the way
    /// that faces. Only the last active tick of a strike has it.
    pub own_push: Option<f32>,
}

/// A hit that was found in this tick. The creatures are places in
/// `Instance::creatures`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Blow {
    pub by: usize,
    pub on: usize,
    pub part: BodyPart,
    pub damage: f32,
    /// To the right, before the weight of `on` divides it.
    pub push: f32,
}

/// Every hit of a tick, with all creatures where they are after their own part of
/// it. It changes nothing, so the order of the creatures doesn't matter. `strikes`
/// are theirs, in the same order.
pub(crate) fn find_blows(strikes: &[Option<Strike>], creatures: &[&Creature]) -> Vec<Blow> {
    let mut blows = Vec::new();
    for (by, (strike, attacker)) in strikes.iter().zip(creatures).enumerate() {
        let Some(strike) = strike else {
            continue;
        };
        let swing = attacker.current_move.as_ref();
        let was_hit =
            |on| swing.is_some_and(|swing| swing.hits.iter().any(|hit| hit.creature == on));
        for (on, target) in creatures.iter().enumerate() {
            if on == by || !attacker.shares_scene(target) || was_hit(on) {
                continue;
            }
            if let Some(part) = first_part(&strike.from, &strike.to, target) {
                blows.push(Blow {
                    by,
                    on,
                    part,
                    damage: strike.damage,
                    push: strike.push * attacker.facing.sign(),
                });
            }
        }
    }
    blows
}

/// The push that each creature gives itself by a strike that ends in this tick with
/// nothing hit: to the right, before its weight divides it. `strikes` are theirs, in the
/// same order, and `blows` are all the hits of the tick.
pub(crate) fn find_misses(
    strikes: &[Option<Strike>],
    creatures: &[&Creature],
    blows: &[Blow],
) -> Vec<Option<f32>> {
    let miss = |(by, (strike, owner)): (usize, (&Option<Strike>, &&Creature))| {
        let own_push = strike.as_ref()?.own_push?;
        let swing = owner.current_move.as_ref();
        let has_hit = swing.is_some_and(|swing| !swing.hits.is_empty())
            || blows.iter().any(|blow| blow.by == by);
        // One of 0 is no push, and would have an older one judged again.
        (!has_hit && own_push != 0.0).then(|| own_push * owner.facing.sign())
    };
    strikes
        .iter()
        .zip(creatures)
        .enumerate()
        .map(miss)
        .collect()
}

/// When each part of a move comes, in ticks of play: those in its file, times the
/// weapon's `weight_index`.
#[derive(Debug, Clone, Copy)]
pub struct Schedule<'a> {
    data: &'a MoveRegistryData,
    weight_index: f32,
    ends: [u32; 3], // The last tick of each phase
}

impl<'a> Schedule<'a> {
    /// The last tick of each phase is what is scaled and rounded, and not the
    /// phase's length. A phase that isn't 0 lasts at least one tick.
    pub fn new(data: &'a MoveRegistryData, weight_index: f32) -> Self {
        let mut ends = [0; 3];
        let (mut written_before, mut before) = (0, 0_u32);
        for (end, written) in ends.iter_mut().zip(data.last_ticks()) {
            *end = if written == written_before {
                before
            } else {
                scale(written, weight_index).max(before.saturating_add(1))
            };
            (written_before, before) = (written, *end);
        }
        Self {
            data,
            weight_index,
            ends,
        }
    }

    /// The last tick of the move.
    pub fn end(&self) -> u32 {
        self.ends[2]
    }

    pub fn phase(&self, tick: u32) -> Phase {
        let [startup, active, _] = self.ends;
        if tick <= startup {
            Phase::Startup
        } else if tick <= active {
            Phase::Active
        } else {
            Phase::Recovery
        }
    }

    /// Whether the weapon's edge counts in this tick: in the active ones of a strike,
    /// and in the one before them, where the first sweep starts.
    pub(crate) fn sweeps(&self, tick: u32) -> bool {
        self.damage(tick).is_some() || self.damage(tick + 1).is_some()
    }

    /// The `hp` that a hit in this tick takes. `None` if the move can't hit then.
    pub(crate) fn damage(&self, tick: u32) -> Option<f32> {
        match self.data.kind {
            MoveKind::Strike { damage, .. } if self.phase(tick) == Phase::Active => {
                Some(damage * self.weight_index)
            }
            _ => None,
        }
    }

    /// How hard it pushes, before the weight of whoever takes it.
    pub fn push(&self) -> f32 {
        self.data.push * self.weight_index
    }

    /// What a miss does to its owner, before the weight of that. `None` but in the last
    /// active tick of a strike, in which it is counted.
    pub(crate) fn own_push(&self, tick: u32) -> Option<f32> {
        match self.data.kind {
            MoveKind::Strike { own_push, .. } if tick == self.ends[1] => {
                Some(own_push * self.weight_index)
            }
            _ => None,
        }
    }

    /// How much of the walk speed is left in this tick.
    pub fn walk(&self, tick: u32) -> f32 {
        self.in_phase(self.data.walk, tick)
    }

    /// How much of a step can catch its owner in this tick
    /// (docs/spec/combat.md#the-states).
    pub fn reach(&self, tick: u32) -> f32 {
        self.in_phase(self.data.reach, tick)
    }

    /// The one of a number for each phase that counts in this tick.
    fn in_phase(&self, (startup, active, recovery): (f32, f32, f32), tick: u32) -> f32 {
        match self.phase(tick) {
            Phase::Startup => startup,
            Phase::Active => active,
            Phase::Recovery => recovery,
        }
    }

    /// The tick of play for one in the file. It stays in its phase, and the last
    /// tick of a phase stays the last.
    pub(crate) fn scaled(&self, written: u32) -> u32 {
        let last_ticks = self.data.last_ticks();
        let Some(phase) = last_ticks.iter().position(|&last| last >= written) else {
            return self.end();
        };
        let before = if phase == 0 { 0 } else { self.ends[phase - 1] };
        // Not `clamp`, which panics for a tick 0 in a move with no `startup`.
        scale(written, self.weight_index)
            .max(before.saturating_add(1))
            .min(self.ends[phase])
    }

    /// The key pose to start towards in this tick, and in how many ticks to be
    /// there. `None` in a tick that starts nothing: the body goes on towards the
    /// last one, or holds it.
    pub(crate) fn next_pose(&self, tick: u32) -> Option<(&'a str, u32)> {
        let before = tick.saturating_sub(1);
        let poses = &self.data.poses;
        let at = |key_pose: &KeyPose| self.scaled(key_pose.tick);
        if before != 0 && !poses.iter().any(|key_pose| at(key_pose) == before) {
            return None;
        }
        let next = poses.iter().map(at).find(|&tick| tick > before)?;
        // Two can be scaled to one tick. The later one is where the body ends up.
        let key_pose = poses.iter().rfind(|key_pose| at(key_pose) == next)?;
        Some((&key_pose.pose, next - before))
    }
}

/// The move that `actions` ask for, of those a weapon has: a parry before a strike,
/// and for now the first of each.
pub(crate) fn asked_for<'a>(
    moveset: &'a MovesetRegistryData,
    actions: &Actions,
) -> Option<&'a str> {
    let parry = moveset.parries.first().filter(|_| actions.parry);
    let strike = moveset.strikes.first().filter(|_| actions.strike);
    parry.or(strike).map(String::as_str)
}

/// To the nearest tick, and a half up.
fn scale(ticks: u32, weight_index: f32) -> u32 {
    (ticks as f32 * weight_index).round() as u32
}
