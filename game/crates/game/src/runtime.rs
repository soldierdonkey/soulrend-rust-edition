use std::collections::HashSet;

use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH};
use glam::{Vec2, vec2};
use macroquad::prelude::{
    KeyCode, MouseButton, is_key_down, is_key_pressed, is_mouse_button_down,
    is_mouse_button_released, mouse_position, screen_height, screen_width,
};

use crate::state::GameState;

#[cfg(test)]
mod tests;

pub struct Runtime {
    pub current_state: GameState,
}
impl Runtime {
    pub fn new() -> Self {
        Runtime {
            current_state: GameState::MainMenu,
        }
    }
}

/// A key the game uses, named by its place on a US keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    W,
    A,
    S,
    D,
    R,
    Space,
    Escape,
    Period,
}

/// Each key and macroquad's name for it. A new key needs a row here.
const KEYS: [(Key, KeyCode); 8] = [
    (Key::W, KeyCode::W),
    (Key::A, KeyCode::A),
    (Key::S, KeyCode::S),
    (Key::D, KeyCode::D),
    (Key::R, KeyCode::R),
    (Key::Space, KeyCode::Space),
    (Key::Escape, KeyCode::Escape),
    (Key::Period, KeyCode::Period),
];

/// The keyboard and mouse for one frame. Every read in a frame sees the same
/// values: nothing uses up a press or a click.
#[derive(Clone, Debug, Default)]
pub struct Inputs {
    /// In canvas pixels. Over a black bar it is outside the canvas.
    pub mouse_position: Vec2,
    /// The left button is held.
    pub mouse_down: bool,
    /// The left button was let go since the last frame.
    pub mouse_released: bool,
    pub keys_down: HashSet<Key>,
    /// Went down since the last frame. Holding a key doesn't repeat it.
    pub keys_pressed: HashSet<Key>,
}
impl Inputs {
    /// The only place that asks macroquad for input.
    pub fn from_macroquad() -> Self {
        let keys = |test: fn(KeyCode) -> bool| {
            KEYS.iter()
                .filter(|(_, code)| test(*code))
                .map(|(key, _)| *key)
                .collect()
        };
        Self {
            mouse_position: window_to_canvas(
                mouse_position().into(),
                vec2(screen_width(), screen_height()),
            ),
            mouse_down: is_mouse_button_down(MouseButton::Left),
            mouse_released: is_mouse_button_released(MouseButton::Left),
            keys_down: keys(is_key_down),
            keys_pressed: keys(is_key_pressed),
        }
    }
    pub fn is_down(&self, key: Key) -> bool {
        self.keys_down.contains(&key)
    }
    pub fn is_pressed(&self, key: Key) -> bool {
        self.keys_pressed.contains(&key)
    }
}

/// How the canvas sits in a window of this size: its scale, and its top-left
/// corner. It is as large as fits, centred, with black bars.
pub fn letterbox(window: Vec2) -> (f32, Vec2) {
    let canvas = vec2(LOGICAL_WIDTH, LOGICAL_HEIGHT);
    let scale = (window.x / canvas.x).min(window.y / canvas.y);
    (scale, (window - canvas * scale) / 2.0)
}

/// A point in the window, in canvas pixels.
pub fn window_to_canvas(point: Vec2, window: Vec2) -> Vec2 {
    let (scale, offset) = letterbox(window);
    (point - offset) / scale
}
