//! What pushes have done to a creature, and how well it stands
//! (docs/spec/combat.md#push).

#[cfg(test)]
mod tests;

use data::assets;
use data::params::Params;
use serde::{Deserialize, Serialize};

use crate::creature::Creature;
use crate::helper::sum::sum_in_order;
use crate::kinematics::Limb;

/// No push is more, in blocks per second. At a block in a tick no body can miss a
/// tile.
pub(crate) const MOST: f32 = 60.0;
/// A push that dies away counts as none below this, so that a creature comes fully
/// to rest.
const LEAST: f32 = 0.02;

/// One creature's balance. The default is that of one at rest.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Balance {
    pub push: f32, // In blocks per second, positive to the right
    pub state: BalanceState,
    /// One of its last pushes was a hit: of those of the last tick that had any, or of
    /// all since it left the ground.
    pub was_hit: bool,
    /// How many ticks a stumble from those pushes lasts at least, by the parries among
    /// them.
    pub stumble: u32,
    pub flight: Flight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BalanceState {
    Steady,
    /// One foot steps to catch it.
    Perturbed,
    /// `left` is how many ticks it still lasts at least.
    Stumbling {
        left: u32,
    },
    /// `left` is how many ticks it still has to lie. At 0 it gets up as soon as it has
    /// room.
    Falling {
        left: u32,
    },
    /// `left` is how many ticks it still takes to get up.
    GettingUp {
        left: u32,
    },
}

/// What has pushed a creature since it left the ground, where a push waits for the
/// landing to be judged.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub enum Flight {
    /// It is on the ground, or at rest.
    None,
    /// Nothing, but it brought a push or a state with it.
    Unpushed,
    /// `without_hits` is what its push would be without the hits among them.
    Pushed { without_hits: f32 },
}

/// What a body's files say about its balance (docs/spec/combat.md#push).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stability {
    pub weight: f32,
    /// How fast a push dies away, per second. 0 if nothing pulls the body down.
    pub omega: f32,
    /// How far its feet reach from its middle, in blocks.
    pub feet: f32,
    /// How much further a step reaches, in blocks.
    pub step: f32,
}

/// What the state of a creature is read from, beside its pushes.
#[derive(Debug, Clone, Copy)]
pub struct Now<'a> {
    pub body: Stability,
    /// After its move in this tick.
    pub is_grounded: bool,
    /// How much of a step can catch it. All of it, at 1, outside a move.
    pub reach: f32,
    /// How many ticks its move has left.
    pub move_left: u32,
    /// How long a stumble lasts at least by the parries of this tick. 0 without one.
    pub stumble: u32,
    /// It has fallen, and its body has come to rest.
    pub is_lying: bool,
    /// It has no `hp` left, and falls for that alone.
    pub out_of_hp: bool,
    pub params: &'a Params,
}

impl Default for Balance {
    fn default() -> Self {
        Self {
            push: 0.0,
            state: BalanceState::Steady,
            was_hit: false,
            stumble: 0,
            flight: Flight::None,
        }
    }
}

impl Balance {
    /// Whether it does what it is asked for.
    pub fn can_act(&self) -> bool {
        matches!(self.state, BalanceState::Steady | BalanceState::Perturbed)
    }

    /// It has fallen, and isn't up yet.
    pub fn is_down(&self) -> bool {
        matches!(
            self.state,
            BalanceState::Falling { .. } | BalanceState::GettingUp { .. }
        )
    }

    /// Neither pushed nor out of balance.
    pub fn is_at_rest(&self) -> bool {
        self.push == 0.0 && self.state == BalanceState::Steady
    }

    /// The push's part of a creature's move in a tick: the speed it moves at. On the
    /// ground the push dies away by as much as it carries the creature.
    pub fn slide(&mut self, body: &Stability, on_ground: bool, dt: f32) -> f32 {
        let began = self.push;
        if !on_ground || began == 0.0 || body.omega == 0.0 {
            return began;
        }
        self.push = body.fade(began, dt);
        within(body.carries(began - self.push) / dt)
    }

    /// A wall ends the push that led into it. `began` is what that was as the tick
    /// began.
    pub fn stop_at_wall(&mut self, began: f32, params: &Params) {
        self.push = 0.0;
        // Nothing of those pushes is left to judge.
        if let Flight::Pushed { .. } = self.flight {
            self.flight = Flight::Unpushed;
        }
        if began.abs() >= params.balance.wall_speed && !self.is_down() {
            self.fall(params);
        }
    }

    /// The end of a tick: adds its pushes, those of `hits` and those that the creature
    /// gave itself or was parried with, and reads the state once
    /// (docs/spec/combat.md#the-states). A hit counts at least as much as it would
    /// alone. Gives whether a creature that still stands was pushed in this tick, or
    /// has landed with a push.
    pub fn settle(&mut self, hits: &[f32], own: &[f32], now: &Now) -> bool {
        let is_pushed = !hits.is_empty() || !own.is_empty();
        let in_flight = matches!(self.flight, Flight::Pushed { .. });
        // What the push would be without the hits that are judged now.
        let mut without_hits = match self.flight {
            Flight::Pushed { without_hits } => without_hits,
            Flight::None | Flight::Unpushed => self.push,
        };
        if is_pushed {
            let sum = |pushes: &[f32]| sum_in_order(pushes.iter().map(|push| within(*push)));
            let own = sum(own);
            without_hits = within(without_hits + own);
            self.push = within(self.push + sum(hits) + own);
            self.was_hit = !hits.is_empty() || (in_flight && self.was_hit);
            let before = if in_flight { self.stumble } else { 0 };
            self.stumble = before.max(now.stumble);
            assert!(self.push.is_finite(), "Balance Error: a push that is NaN");
        }

        if now.out_of_hp && !self.is_down() {
            self.fall(now.params);
            return false;
        }
        match &mut self.state {
            BalanceState::Falling { .. } | BalanceState::GettingUp { .. } if !hits.is_empty() => {
                self.fall(now.params);
                return false;
            }
            BalanceState::Falling { left } => {
                if now.is_lying {
                    *left = left.saturating_sub(1);
                }
                return false;
            }
            BalanceState::GettingUp { left } => {
                *left = left.saturating_sub(1);
                if *left == 0 {
                    *self = Self::default();
                }
                return false;
            }
            BalanceState::Stumbling { left } => *left = left.saturating_sub(1),
            BalanceState::Steady | BalanceState::Perturbed => {}
        }
        // There are no feet to stand on.
        if !now.is_grounded {
            if is_pushed || in_flight {
                self.flight = Flight::Pushed { without_hits };
            } else if !self.is_at_rest() {
                self.flight = Flight::Unpushed;
            }
            return false;
        }

        let Stability { feet, step, .. } = now.body;
        let carries = |push| now.body.carries(push).abs();
        // The hits by themselves are what `push` has beyond `without_hits`. Nothing else
        // that pushes the creature softens them.
        let distance = carries(self.push).max(carries(self.push - without_hits));
        let is_judged = is_pushed || self.flight != Flight::None;
        self.flight = Flight::None;
        if is_judged {
            let limit = feet + step * now.reach;
            let is_stumbling = matches!(self.state, BalanceState::Stumbling { .. });
            let would_stumble = carries(without_hits) > limit;
            if self.was_hit && (is_stumbling || distance > limit || would_stumble) {
                self.fall(now.params);
                return false;
            }
            if !is_stumbling && distance > limit {
                let left = now.move_left.max(self.stumble);
                self.state = BalanceState::Stumbling { left };
            } else if !is_stumbling && distance > feet {
                self.state = BalanceState::Perturbed;
            }
        }
        let can_steady = match self.state {
            BalanceState::Perturbed => true,
            BalanceState::Stumbling { left } => left == 0,
            BalanceState::Steady
            | BalanceState::Falling { .. }
            | BalanceState::GettingUp { .. } => false,
        };
        if can_steady && distance <= now.params.balance.leave * feet {
            self.state = BalanceState::Steady;
        }
        if self.is_at_rest() {
            *self = Self::default();
        }
        is_judged
    }

    fn fall(&mut self, params: &Params) {
        let left = params.fall.wait;
        self.state = BalanceState::Falling { left };
    }
}

impl Stability {
    /// From the files of its body, as that stands: a pose changes none of it.
    /// `gravity` is in blocks per second, each second.
    pub fn of(creature: &Creature, gravity: f32) -> Self {
        let key = &creature.movement.kinematics_id;
        let body = assets::kinematics::get(key)
            .unwrap_or_else(|| data::global_panic!(data kinematics key));
        let key = &body.torso;
        let torso = assets::torso::get(key).unwrap_or_else(|| data::global_panic!(data torso key));
        let head = body.head.as_ref().map_or(0.0, |key| {
            let head = assets::head::get(key).unwrap_or_else(|| data::global_panic!(data head key));
            head.weight
        });
        let limbs: f32 = creature.kinematics.limbs().map(|limb| limb.weight()).sum();

        let size = creature.movement.size;
        let leg_set = &creature.kinematics.leg_set;
        let legs = &leg_set.legs;
        let mut stability = Self {
            weight: torso.weight + head + limbs,
            omega: 0.0,
            // With no legs, it stands on its hitbox and can't step.
            feet: size.x / 2.0,
            step: 0.0,
        };
        let mut hips = size.y / 2.0;
        if !legs.is_empty() {
            let height = |leg: &Limb| (1.0 - leg.blueprint().connection_point.1) * size.y;
            hips = legs.iter().map(height).sum::<f32>() / legs.len() as f32;
            let reach = |leg: &Limb| {
                let hip = (leg.blueprint().connection_point.0 - 0.5).abs() * size.x;
                hip + leg.connection.blueprint().width / 2.0
            };
            stability.feet = legs.iter().map(reach).fold(0.0, f32::max);
            stability.step = leg_set.blueprint().stride / 2.0;
        }
        stability.omega = (gravity.max(0.0) / hips).sqrt();
        stability
    }

    /// How far a push still carries the body on the ground, in blocks, the way of the
    /// push. It has no end if nothing pulls the body down.
    pub fn carries(&self, push: f32) -> f32 {
        if push == 0.0 { 0.0 } else { push / self.omega }
    }

    /// What is left of a push after a tick in which the body has something to brake it.
    pub fn fade(&self, push: f32, dt: f32) -> f32 {
        let after = push * (-self.omega * dt).exp();
        if after.abs() < LEAST { 0.0 } else { after }
    }

    /// The largest push that a whole step can catch.
    pub fn most_caught(&self) -> f32 {
        self.omega * (self.feet + self.step)
    }
}

pub(crate) fn within(push: f32) -> f32 {
    push.clamp(-MOST, MOST)
}
