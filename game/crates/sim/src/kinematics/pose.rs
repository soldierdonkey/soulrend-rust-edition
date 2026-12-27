use std::f32::consts::{PI, TAU};

use data::assets;
use data::poses::{PoseRegistryData, WEAPON_AHEAD};
use glam::{Vec2, vec2};
use serde::Deserialize;

use super::Facing;

/// A pose, or a blend of some, as if the creature faced right. It is mirrored
/// where it is used, so a turn mirrors a blend that is under way
/// (docs/spec/kinematics.md#poses).
#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub struct Pose {
    pub hips: f32, // How far they are lowered, in blocks
    pub lean: f32, // In radians, clockwise
    pub hands: Ends,
    pub weapon: f32, // In radians, as a segment's angle
    pub feet: Ends,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub struct Ends {
    pub front: End,
    pub back: End,
}

/// How far a pose holds a hand or a foot. `share` is 0 when it does what it does
/// without a pose, and 1 when the pose alone places it. A walking foot has a new
/// place each tick, so a blend can't start from a stored one.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub struct End {
    pub share: f32,
    pub forward: f32, // In blocks, already multiplied by `share`
    pub up: f32,      // The same
}

impl Pose {
    /// What a creature does without one. A weapon points straight ahead.
    pub const NONE: Self = Self {
        hips: 0.0,
        lean: 0.0,
        hands: Ends::FREE,
        weapon: WEAPON_AHEAD,
        feet: Ends::FREE,
    };

    pub fn of(data: &PoseRegistryData) -> Self {
        Self {
            hips: data.hips,
            lean: data.lean,
            hands: Ends::of(data.front_hand, data.back_hand),
            weapon: data.weapon.unwrap_or(Self::NONE.weapon),
            feet: Ends::of(data.front_foot, data.back_foot),
        }
    }

    /// `t` of the way, from 0 to 1, from here to `to`.
    pub fn mix(&self, to: &Self, t: f32) -> Self {
        // So a pose mixed with itself is exactly itself.
        if self == to {
            return *self;
        }
        Self {
            hips: mix(self.hips, to.hips, t),
            lean: self.lean + short_way(self.lean, to.lean) * t,
            hands: self.hands.mix(to.hands, t),
            weapon: self.weapon + short_way(self.weapon, to.weapon) * t,
            feet: self.feet.mix(to.feet, t),
        }
    }
}

impl Ends {
    pub const FREE: Self = Self {
        front: End::FREE,
        back: End::FREE,
    };

    fn of(front: Option<(f32, f32)>, back: Option<(f32, f32)>) -> Self {
        Self {
            front: End::of(front),
            back: End::of(back),
        }
    }

    fn mix(self, to: Self, t: f32) -> Self {
        Self {
            front: self.front.mix(to.front, t),
            back: self.back.mix(to.back, t),
        }
    }
}

impl End {
    pub const FREE: Self = Self {
        share: 0.0,
        forward: 0.0,
        up: 0.0,
    };

    fn of(place: Option<(f32, f32)>) -> Self {
        place.map_or(Self::FREE, |(forward, up)| Self {
            share: 1.0,
            forward,
            up,
        })
    }

    pub(crate) fn mix(self, to: Self, t: f32) -> Self {
        Self {
            share: mix(self.share, to.share, t),
            forward: mix(self.forward, to.forward, t),
            up: mix(self.up, to.up, t),
        }
    }

    /// One that a limp body puts at `place`, measured as in `place` below.
    pub(crate) fn at(place: Vec2, facing: Facing) -> Self {
        Self {
            share: 1.0,
            forward: place.x * facing.sign(),
            up: -place.y,
        }
    }

    /// Where the hand or foot is, when it would be at `own` without a pose. Both
    /// are measured from the same point, with y down. `side` is how far the body has turned,
    /// as in `Sides`.
    pub(crate) fn place(self, own: Vec2, side: f32) -> Vec2 {
        // Not even added to, which could change the sign of a 0.
        if self == Self::FREE {
            return own;
        }
        own * (1.0 - self.share) + vec2(self.forward * side, -self.up)
    }
}

fn mix(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

/// The turn from one angle to another, of at most half a circle. At exactly half
/// it is clockwise.
pub(crate) fn short_way(from: f32, to: f32) -> f32 {
    let turn = to - from;
    if turn > -PI && turn <= PI {
        return turn;
    }
    let turn = turn.rem_euclid(TAU);
    if turn > PI { turn - TAU } else { turn }
}

/// The pose a creature is in, or on its way to.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct PoseBlend {
    pub to: Option<String>, //PoseRegistryData. `None` is no pose
    pub now: Pose,
    pub from: Pose, // Where the change began
    pub tick: u32,  // Of `ticks`. Both are 0 when no change is under way
    pub ticks: u32,
}

impl PoseBlend {
    /// No pose, and not on the way to one.
    pub fn new() -> Self {
        Self {
            to: None,
            now: Pose::NONE,
            from: Pose::NONE,
            tick: 0,
            ticks: 0,
        }
    }

    /// `start`, unless `to` is where the body already goes. So it can be asked for
    /// in every tick.
    pub fn aim(&mut self, to: Option<&str>, ticks: u32) {
        if self.to.as_deref() != to {
            self.start(to, ticks);
        }
    }

    /// Starts a change from where the body is now, which takes `ticks` ticks.
    /// With 0 it is done at once.
    pub fn start(&mut self, to: Option<&str>, ticks: u32) {
        self.to = to.map(str::to_string);
        self.from = self.now;
        self.tick = 0;
        self.ticks = ticks;
        if ticks == 0 {
            self.arrive();
        }
    }

    /// Puts the body in a pose that no file has, on the way to nowhere.
    pub fn set(&mut self, pose: Pose) {
        *self = Self {
            now: pose,
            from: pose,
            ..Self::new()
        };
    }

    /// One tick of the change.
    pub fn step(&mut self) {
        if self.ticks == 0 {
            return;
        }
        self.tick += 1;
        if self.tick >= self.ticks {
            self.arrive();
        } else {
            let t = self.tick as f32 / self.ticks as f32;
            self.now = self.from.mix(&self.target(), t);
        }
    }

    /// Leaves nothing of the change behind, so that two creatures in one pose
    /// are equal.
    fn arrive(&mut self) {
        self.now = self.target();
        self.from = self.now;
        self.tick = 0;
        self.ticks = 0;
    }

    fn target(&self) -> Pose {
        self.to.as_ref().map_or(Pose::NONE, |key| {
            Pose::of(assets::pose::get(key).unwrap_or_else(|| data::global_panic!(data pose key)))
        })
    }
}

impl Default for PoseBlend {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
