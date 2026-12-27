//! How the body follows its facing round (docs/spec/kinematics.md#the-turn).

#[cfg(test)]
mod tests;

use serde::Deserialize;

use super::Facing;
use crate::helper::approach::approach;

/// How long after the group before it each group starts, as a share of the whole turn. So
/// each takes the five eighths that are left after three such waits.
const WAIT: f32 = 0.125;

/// The way each group of parts looks: from 1, to the right, through 0, towards the viewer,
/// to -1, to the left. It multiplies how far forward the group's parts and joints are.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub struct Sides {
    pub head: f32,
    pub torso: f32, // And the legs, and the other limbs
    pub arms: f32,
    pub weapon: f32,
}

/// The turn that a body is in, or the way it looks after its last one.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub struct Turn {
    pub to: Facing,
    pub tick: u32, // Since it began. 0 when none is under way
    pub sides: Sides,
}

impl Sides {
    pub fn all(facing: Facing) -> Self {
        let side = facing.sign();
        Self {
            head: side,
            torso: side,
            arms: side,
            weapon: side,
        }
    }

    pub(super) fn mix(self, to: Self, t: f32) -> Self {
        let mix = |from: f32, to: f32| from + (to - from) * t;
        Self {
            head: mix(self.head, to.head),
            torso: mix(self.torso, to.torso),
            arms: mix(self.arms, to.arms),
            weapon: mix(self.weapon, to.weapon),
        }
    }
}

impl Turn {
    /// Looking this way, with no turn under way.
    pub fn new(facing: Facing) -> Self {
        Self {
            to: facing,
            tick: 0,
            sides: Sides::all(facing),
        }
    }

    /// One tick of the turn to `facing`, of `ticks` for a whole one. A turn back during a
    /// turn starts anew from where each group is.
    pub fn step(&mut self, facing: Facing, ticks: u32) {
        if self.to != facing {
            self.to = facing;
            self.tick = 0;
        }
        if self.sides == Sides::all(facing) {
            self.tick = 0;
            return;
        }
        self.tick += 1;
        if self.tick >= ticks {
            *self = Self::new(facing);
            return;
        }
        let Sides {
            head,
            torso,
            arms,
            weapon,
        } = &mut self.sides;
        let whole = ticks as f32;
        let most = 2.0 / ((1.0 - 3.0 * WAIT) * whole);
        for (place, side) in [head, torso, arms, weapon].into_iter().enumerate() {
            // Less than a tick of it in the one in which its wait ends.
            let moves = (self.tick as f32 - place as f32 * WAIT * whole).clamp(0.0, 1.0);
            *side = approach(*side, facing.sign(), most * moves);
        }
    }
}

/// The angle of a weapon that `side` has turned, from one written for a body facing right.
/// Its length stays, so one that points up goes round by straight up.
pub(super) fn turned(angle: f32, side: f32) -> f32 {
    if side.abs() == 1.0 {
        return angle * side;
    }
    let (sin, cos) = angle.sin_cos();
    (side * sin).atan2(cos)
}
