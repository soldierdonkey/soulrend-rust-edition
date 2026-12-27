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
    /// Its speed goes towards this much of the walk speed, the way that is held, by
    /// `walk_change` on the ground and `air_change` in the air. It can jump.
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
    /// In how many ticks from the next on a jump press in the air still counts.
    pub press_left: u32,
    /// In how many ticks from the next on it can still jump, off the ground that it left
    /// without a jump.
    pub ledge_left: u32,
    /// Up has been held since it climbed a ledge, so it doesn't jump until it is let go.
    pub up_climbed: bool,
}

/// What one step came to, for its caller.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Moved {
    /// The side of the wall that stopped it.
    pub wall: Option<Direction>,
    /// How many blocks it went up one-block steps, and less than 0 for down.
    pub climbed: f32,
}

/// The height of a step that a creature goes up and down by itself, in blocks: one tile.
const STEP: f32 = 1.0;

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
            press_left: 0,
            ledge_left: 0,
            up_climbed: false,
        }
    }

    /// One step. `push` is the speed at which a push moves it in this tick, on top of
    /// its walk (docs/spec/combat.md#push). A walk that leads into the wall that stopped
    /// it is 0 then. What becomes of the push is for the caller.
    pub fn update(
        &mut self,
        actions: &Actions,
        scene_map: &SceneMap,
        dt: f32,
        params: &MovementParams,
        walk: Walk,
        push: f32,
    ) -> Moved {
        let was_grounded = self.is_grounded;
        // --- Horizontal Input Handling ---
        match walk {
            Walk::Free(part) => {
                let walk_speed = params.walk_speed * part;
                let change = if was_grounded {
                    params.walk_change
                } else {
                    params.air_change
                };
                let (towards, change) = match actions.direction {
                    Direction::Left => (-walk_speed, change),
                    Direction::Right => (walk_speed, change),
                    _ => (0.0, self.friction),
                };
                self.velocity.x = approach(self.velocity.x, towards, change * dt);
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
        let jumps = self.jumps(actions, params, walk);
        if jumps {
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
        let to = self.position.x + speed * dt;
        self.position.x = to;
        self.handle_collisions(scene_map, before, true, params.skin);
        let stays = was_grounded && !jumps;
        let mut climbed = 0.0;
        while stays
            && self.velocity.x == 0.0
            && speed != 0.0
            && self.has_step(scene_map, speed, params.skin)
        {
            let before = Rect {
                y: self.position.y - STEP,
                ..self.hitbox()
            };
            // Far enough over the step for its ground to hold the body.
            let least = 2.0 * params.skin;
            let way = (to - self.position.x).abs().max(least) * speed.signum();
            self.position += Vec2::new(way, -STEP);
            self.velocity.x = speed;
            climbed += STEP;
            self.handle_collisions(scene_map, before, true, params.skin);
        }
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
        if stays && !self.is_grounded && self.is_over_step(scene_map, before, params.skin) {
            self.position.y = before.y + STEP;
            self.velocity.y = 0.0;
            self.is_grounded = true;
            climbed -= STEP;
        }
        self.ledge_left = if self.is_grounded || jumps {
            0
        } else if was_grounded {
            params.jump_late
        } else {
            self.ledge_left.saturating_sub(1)
        };
        Moved { wall, climbed }
    }

    /// Whether it jumps in this tick: by a key that is held or pressed on the ground, by a
    /// press just before it landed, or by one just after it left a ledge
    /// (docs/spec/movement.md#a-jump). A press counts for one jump.
    fn jumps(&mut self, actions: &Actions, params: &MovementParams, walk: Walk) -> bool {
        self.up_climbed &= actions.vertical == Direction::Up;
        if let Walk::InMove(_) = walk {
            self.press_left = 0;
            return false;
        }
        let is_pressed = actions.jump || self.press_left > 0;
        let is_held = actions.vertical == Direction::Up && !self.up_climbed;
        let jumps = if self.is_grounded {
            is_pressed || is_held
        } else {
            actions.jump && self.ledge_left > 0
        };
        self.press_left = if jumps {
            0
        } else if actions.jump {
            // The tick it lands in is the last of these, and it jumps in the next.
            params.jump_early.saturating_add(1)
        } else {
            self.press_left.saturating_sub(1)
        };
        jumps
    }

    /// Whether what stopped it on its way along x is a step of one block, with room for the
    /// body on top.
    fn has_step(&self, scene_map: &SceneMap, speed: f32, skin: f32) -> bool {
        let raised = Rect {
            y: self.position.y - STEP,
            ..self.hitbox()
        };
        let onto_it = Rect {
            x: raised.x + 2.0 * skin * speed.signum(),
            ..raised
        };
        [raised, onto_it]
            .into_iter()
            .all(|place| scene_map.is_clear(place.shrunk(skin)))
    }

    /// Whether the ground is one block below where it was `before` it fell in this tick.
    fn is_over_step(&self, scene_map: &SceneMap, before: Rect, skin: f32) -> bool {
        // The row under the body is clear, or it would have landed.
        let under = Rect::new(before.x, before.bottom() + STEP, before.w, STEP);
        !scene_map.is_clear(under.shrunk(skin))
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
