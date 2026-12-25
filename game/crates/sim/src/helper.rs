pub mod approach;
pub mod direction;
pub mod sum;

use serde::{Deserialize, Serialize};

use glam::Vec2;

// The remote structure matching Vec2
#[derive(Serialize, Deserialize)]
#[serde(remote = "Vec2")]
pub struct Vec2Def {
    x: f32,
    y: f32,
}
