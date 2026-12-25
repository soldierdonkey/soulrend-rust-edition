#[cfg(test)]
mod tests;

use data::kinematics::LegSetRegistryData;
use glam::{Vec2, vec2};
use serde::Deserialize;

use super::{Facing, swing};

/// The steps that catch a push: the foot on the side it is pushed to goes first, and
/// then the others, to where they stand once the push is over
/// (docs/spec/kinematics.md#under-a-push). Places are along x, from where a foot is
/// without a push.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub struct Footing {
    pub towards: Facing,
    pub first: f32, // Where the feet were as the steps began, which stays put on the map
    pub others: f32,
    pub to: f32,
    pub tick: u32,
    pub ticks: u32, // Of each of the two steps
}

impl Footing {
    /// From below the hips.
    pub(super) fn new(to: f32, towards: Facing, ticks: u32) -> Self {
        Self {
            towards,
            first: 0.0,
            others: 0.0,
            to,
            tick: 0,
            ticks,
        }
    }

    /// New steps, from where the feet are now.
    pub(super) fn go(&mut self, to: f32, towards: Facing, ticks: u32) {
        let (first, others) = (self.along(true), self.along(false));
        let (first, others) = if towards == self.towards {
            (first, others)
        } else {
            (others, first)
        };
        *self = Self {
            first,
            others,
            ..Self::new(to, towards, ticks)
        };
    }

    /// One tick, after which the push still carries the body `left` blocks. The body
    /// has moved by the rest, and the ground hasn't.
    pub(super) fn follow(&mut self, left: f32) {
        // Steps home go along with the body.
        if self.to != 0.0 {
            let moved = self.to - left;
            self.first -= moved;
            self.others -= moved;
            self.to = left;
        }
        self.tick += 1;
    }

    /// Every foot is back below its hip.
    pub(super) fn is_over(&self) -> bool {
        self.to == 0.0 && self.progress(false) >= 1.0
    }

    /// Where a foot is from its place without a push. Its lift is that of the walk's
    /// step over as much ground.
    pub(super) fn place(&self, is_first: bool, leg_set: &LegSetRegistryData) -> Vec2 {
        self.lifted(is_first, leg_set.step_height / leg_set.stride)
    }

    fn along(&self, is_first: bool) -> f32 {
        self.lifted(is_first, 0.0).x
    }

    /// `lift` is how high a step goes for each block of its length.
    fn lifted(&self, is_first: bool, lift: f32) -> Vec2 {
        let from = if is_first { self.first } else { self.others };
        let s = self.progress(is_first);
        if s >= 1.0 {
            // Exactly there, with no rounding.
            vec2(self.to, 0.0)
        } else {
            swing(from, self.to, lift * (self.to - from).abs(), s)
        }
    }

    /// How much of its step a foot has done, from 0 to 1.
    fn progress(&self, is_first: bool) -> f32 {
        let before = if is_first { 0 } else { self.ticks };
        let tick = self.tick.saturating_sub(before);
        if tick >= self.ticks {
            1.0
        } else {
            tick as f32 / self.ticks as f32
        }
    }
}
