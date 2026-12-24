use data::assets;
use glam::Vec2;
use serde::Deserialize;

use crate::helper::Vec2Def;
use crate::helper::approach::approach;
use crate::helper::direction::Direction;
use crate::player::Actions;
use crate::rect::Rect;
use crate::scene::SceneMap;

// Position Struct
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Movement {
    #[serde(with = "Vec2Def")]
    pub position: Vec2,
    #[serde(with = "Vec2Def")]
    pub velocity: Vec2,
    pub acceleration: f32,
    pub is_grounded: bool,
    pub friction: f32,
    pub kinematics_id: String,
    #[serde(with = "Vec2Def")]
    pub size: Vec2,
}
impl Movement {
    pub fn new(start_x: f32, start_y: f32, kinematics_id: &str) -> Self {
        let kinematics_data = assets::kinematics::get(kinematics_id)
            .unwrap_or_else(|| data::global_panic!(data kinematics kinematics_id));
        Self {
            position: Vec2::new(start_x, start_y),
            velocity: Vec2::new(0.0, 0.0),
            acceleration: 50.0,
            is_grounded: false,
            friction: 25.0,
            kinematics_id: kinematics_id.to_string(),
            size: Vec2::new(kinematics_data.width, kinematics_data.height),
        }
    }

    pub fn update(&mut self, actions: &Actions, scene_map: &SceneMap, dt: f32) {
        let gravity = 22.0; // Blocks per second downward acceleration
        let walk_speed = 7.0; // Run velocity limit in blocks
        let jump_force = -11.0; // Immediate negative vertical impulse

        // --- Horizontal Input Handling ---
        match actions.direction {
            Direction::Left => self.velocity.x = -walk_speed,
            Direction::Right => self.velocity.x = walk_speed,
            Direction::None => {
                self.velocity.x = approach(self.velocity.x, 0.0, self.friction * dt);
            }
            _ => {}
        }

        // --- Jump Input Handling ---
        let wants_to_jump = actions.jump || actions.vertical == Direction::Up;
        if wants_to_jump && self.is_grounded {
            self.velocity.y = jump_force;
            self.is_grounded = false;
        }

        // --- Apply Ambient Gravity ---
        self.velocity.y += gravity * dt;

        // --- Move & Resolve Collision: X-Axis ---
        let before = self.hitbox();
        self.position.x += self.velocity.x * dt;
        self.handle_collisions(scene_map, before, true);

        // --- Move & Resolve Collision: Y-Axis ---
        let before = self.hitbox();
        self.position.y += self.velocity.y * dt;
        self.is_grounded = false;
        self.handle_collisions(scene_map, before, false);
    }

    /// Its box, in blocks.
    pub fn hitbox(&self) -> Rect {
        Rect::new(self.position.x, self.position.y, self.size.x, self.size.y)
    }

    fn handle_collisions(&mut self, scene_map: &SceneMap, before: Rect, checking_x: bool) {
        let mut bounds = self.hitbox();
        let is_grounded = Some(&mut self.is_grounded);
        scene_map.handle_collisions(
            &mut bounds,
            before,
            &mut self.velocity,
            checking_x,
            is_grounded,
        );
        self.position = Vec2::new(bounds.x, bounds.y);
    }
}

#[cfg(test)]
mod tests;
