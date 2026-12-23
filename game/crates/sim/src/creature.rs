use serde::Deserialize;

use crate::kinematics::KinematicsData;
use crate::movement::Movement;
use crate::player::Actions;
use crate::scene::SceneMap;

#[derive(Debug, Clone, Deserialize)]
pub struct Creature {
    pub movement: Movement,
    pub world: usize,
    pub scene: usize,
    pub kinematics: KinematicsData,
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
        }
    }

    /// Primary tick called every frame to update position, collisions, animations, and leg IK.
    pub fn update(&mut self, actions: &Actions, scene_map: &SceneMap, dt: f32) {
        // 1. Physics and movement update
        self.movement.update(actions, scene_map, dt);

        // 2. Skeletal spring decay update
        // self.kinematics.update(dt);
    }

    // /// Draws the creature at top_left_pos in pixel coordinates.
    // pub fn draw(&mut self, top_left_pos: Vec2) {
    //     let leg_targets = self.evaluate_leg_targets();
    //     self.kinematics.draw(top_left_pos, Some(leg_targets));
    // }
}
