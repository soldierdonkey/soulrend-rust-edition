use data::assets;
use data::params::MovementParams;
use glam::Vec2;
use serde::Deserialize;

use crate::helper::Vec2Def;
use crate::helper::approach::approach;
use crate::helper::direction::Direction;
use crate::player::Actions;
use crate::rect::Rect;
use crate::scene::SceneMap;

/// What a creature's own feet can do in a tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Walk {
    /// It walks the way that is held at once, with this much of the walk speed,
    /// and can jump.
    Free(f32),
    /// It is in a move. On the ground its speed goes towards this much of the walk
    /// speed by `friction`, and in the air it stays as it is. It can't jump
    /// (docs/spec/combat.md#moving-during-a-move).
    InMove(f32),
}

// Position Struct
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Movement {
    #[serde(with = "Vec2Def")]
    pub position: Vec2,
    #[serde(with = "Vec2Def")]
    pub velocity: Vec2,
    pub is_grounded: bool,
    pub friction: f32,
    pub kinematics_id: String,
    #[serde(with = "Vec2Def")]
    pub size: Vec2,
}
impl Movement {
    pub fn new(start_x: f32, start_y: f32, kinematics_id: &str, friction: f32) -> Self {
        let kinematics_data = assets::kinematics::get(kinematics_id)
            .unwrap_or_else(|| data::global_panic!(data kinematics kinematics_id));
        Self {
            position: Vec2::new(start_x, start_y),
            velocity: Vec2::new(0.0, 0.0),
            is_grounded: false,
            friction,
            kinematics_id: kinematics_id.to_string(),
            size: Vec2::new(kinematics_data.width, kinematics_data.height),
        }
    }

    /// One step. `push` is the speed at which a push moves it in this tick, on top of
    /// its walk (docs/spec/combat.md#push). Gives the side of the wall that stopped
    /// it, if one did. A walk that leads into that wall is 0 then. What becomes of the
    /// push is for the caller.
    pub fn update(
        &mut self,
        actions: &Actions,
        scene_map: &SceneMap,
        dt: f32,
        params: &MovementParams,
        walk: Walk,
        push: f32,
    ) -> Option<Direction> {
        // --- Horizontal Input Handling ---
        match walk {
            Walk::Free(part) => {
                let walk_speed = params.walk_speed * part;
                match actions.direction {
                    Direction::Left => self.velocity.x = -walk_speed,
                    Direction::Right => self.velocity.x = walk_speed,
                    Direction::None => {
                        self.velocity.x = approach(self.velocity.x, 0.0, self.friction * dt);
                    }
                    _ => {}
                }
            }
            Walk::InMove(part) if self.is_grounded => {
                let walk_speed = params.walk_speed * part;
                let towards = match actions.direction {
                    Direction::Left => -walk_speed,
                    Direction::Right => walk_speed,
                    _ => 0.0,
                };
                self.velocity.x = approach(self.velocity.x, towards, self.friction * dt);
            }
            Walk::InMove(_) => {}
        }

        // --- Jump Input Handling ---
        let wants_to_jump = actions.jump || actions.vertical == Direction::Up;
        let can_jump = matches!(walk, Walk::Free(_)) && self.is_grounded;
        if wants_to_jump && can_jump {
            self.velocity.y = params.jump_speed;
            self.is_grounded = false;
        }

        // --- Apply Ambient Gravity ---
        self.velocity.y += params.gravity * dt;

        // --- Move & Resolve Collision: X-Axis ---
        // The walls go by the sum of the two, and without a push by the walk alone,
        // to the bit.
        let own = self.velocity.x;
        if push != 0.0 {
            self.velocity.x = own + push;
        }
        let speed = self.velocity.x;
        let before = self.hitbox();
        self.position.x += speed * dt;
        self.handle_collisions(scene_map, before, true, params.skin);
        let wall = match self.velocity.x {
            0.0 if speed > 0.0 => Some(Direction::Right),
            0.0 if speed < 0.0 => Some(Direction::Left),
            _ => None,
        };
        if push != 0.0 {
            let leads_into_it = wall.is_some() && own * speed > 0.0;
            self.velocity.x = if leads_into_it { 0.0 } else { own };
        }

        // --- Move & Resolve Collision: Y-Axis ---
        let before = self.hitbox();
        self.position.y += self.velocity.y * dt;
        self.is_grounded = false;
        self.handle_collisions(scene_map, before, false, params.skin);
        wall
    }

    /// Its box, in blocks.
    pub fn hitbox(&self) -> Rect {
        Rect::new(self.position.x, self.position.y, self.size.x, self.size.y)
    }

    fn handle_collisions(
        &mut self,
        scene_map: &SceneMap,
        before: Rect,
        checking_x: bool,
        skin: f32,
    ) {
        let mut bounds = self.hitbox();
        let is_grounded = Some(&mut self.is_grounded);
        scene_map.handle_collisions(
            &mut bounds,
            before,
            &mut self.velocity,
            checking_x,
            is_grounded,
            skin,
        );
        self.position = Vec2::new(bounds.x, bounds.y);
    }
}

#[cfg(test)]
mod tests;
