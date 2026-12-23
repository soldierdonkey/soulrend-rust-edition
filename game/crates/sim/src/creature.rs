use serde::Deserialize;

use crate::helper::direction::Direction;
use crate::kinematics::{Facing, KinematicsData};
use crate::movement::Movement;
use crate::player::Actions;
use crate::scene::SceneMap;

#[derive(Debug, Clone, Deserialize)]
pub struct Creature {
    pub movement: Movement,
    pub world: usize,
    pub scene: usize,
    pub kinematics: KinematicsData,
    pub facing: Facing,
}

impl Creature {
    pub fn new() -> Self {
        let movement = Movement::new(4.0, 10.0, "soulrend:test");
        let kinematics = KinematicsData::new(&movement.kinematics_id);
        Self {
            movement,
            world: 0,
            scene: 0,
            kinematics,
            facing: Facing::Right,
        }
    }

    /// One step: moves the creature, turns it the way it is asked to go, and
    /// poses its limbs.
    pub fn update(&mut self, actions: &Actions, scene_map: &SceneMap, dt: f32) {
        self.movement.update(actions, scene_map, dt);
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

    // /// Draws the creature at top_left_pos in pixel coordinates.
    // pub fn draw(&mut self, top_left_pos: Vec2) {
    //     let leg_targets = self.evaluate_leg_targets();
    //     self.kinematics.draw(top_left_pos, Some(leg_targets));
    // }
}

#[cfg(test)]
mod tests;
