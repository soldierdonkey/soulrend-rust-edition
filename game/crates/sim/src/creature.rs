use data::params::{MovementParams, Params};
use serde::Deserialize;

use crate::helper::direction::Direction;
use crate::kinematics::{Drawn, Facing, KinematicsData, parts};
use crate::movement::Movement;
use crate::player::Actions;
use crate::scene::SceneMap;

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Creature {
    pub movement: Movement,
    pub world: usize,
    pub scene: usize,
    pub kinematics: KinematicsData,
    pub facing: Facing,
}

impl Creature {
    pub fn new(params: &Params) -> Self {
        let (x, y) = params.player.start;
        let movement = Movement::new(x, y, "soulrend:test", params.movement.friction);
        let kinematics = KinematicsData::new(&movement.kinematics_id);
        Self {
            movement,
            world: 0,
            scene: 0,
            kinematics,
            facing: Facing::Right,
        }
    }

    /// Poses it standing. A new creature's limbs hang straight down until its
    /// first step, and it can be drawn before that.
    pub fn stand(&mut self) {
        self.kinematics
            .update(0.0, self.movement.size.y, self.facing, 0.0);
    }

    /// One step: moves the creature, turns it the way it is asked to go, and
    /// poses its limbs.
    pub fn update(
        &mut self,
        actions: &Actions,
        scene_map: &SceneMap,
        dt: f32,
        params: &MovementParams,
    ) {
        self.movement.update(actions, scene_map, dt, params);
        match actions.direction {
            Direction::Left => self.facing = Facing::Left,
            Direction::Right => self.facing = Facing::Right,
            _ => {}
        }
        // In the air there is no ground to walk along.
        let velocity = if self.movement.is_grounded {
            self.movement.velocity.x
        } else {
            0.0
        };
        self.kinematics
            .update(velocity, self.movement.size.y, self.facing, dt);
    }

    /// Every part of its body and its weapon where they are now, from back to
    /// front. Drawing reads it, and so will hits
    /// (docs/spec/kinematics.md#drawing).
    pub fn parts(&self) -> Vec<Drawn<'_>> {
        parts(self)
    }

    /// How it looks `t` of the way, from 0 to 1, from `previous` to `current`,
    /// one tick later. Only for drawing
    /// (docs/spec/kinematics.md#between-two-ticks).
    pub fn between(previous: &Creature, current: &Creature, t: f32) -> Creature {
        let mut shown = current.clone();
        shown.movement.position = previous
            .movement
            .position
            .lerp(current.movement.position, t);
        shown
            .kinematics
            .move_back(&previous.kinematics, current.facing, t);
        shown
    }
}

#[cfg(test)]
mod tests;
