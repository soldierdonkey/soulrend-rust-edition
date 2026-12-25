//! Moves in play: when each phase and each key pose of one comes
//! (docs/spec/combat.md#moves).

mod sweep;
#[cfg(test)]
mod tests;
pub use self::sweep::*;

use data::assets;
use data::moves::{KeyPose, MoveRegistryData, MovesetRegistryData, Phase};
use serde::Deserialize;

use crate::player::Actions;

/// The move a creature is in. It stays through the move's last tick, and goes as
/// the next one begins.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CurrentMove {
    pub key: String,       //MoveRegistryData
    pub tick: u32,         // Counted from 1, the tick that got the press
    pub weight_index: f32, // Of the weapon it began with
}

impl CurrentMove {
    /// In its first tick.
    pub fn new(key: &str, weight_index: f32) -> Self {
        Self {
            key: key.to_string(),
            tick: 1,
            weight_index,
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

    /// How much of the walk speed is left in this tick.
    pub fn walk(&self, tick: u32) -> f32 {
        let (startup, active, recovery) = self.data.walk;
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
