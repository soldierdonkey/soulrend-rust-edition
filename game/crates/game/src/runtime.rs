use std::collections::HashSet;

use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH};
use glam::{Vec2, vec2};
use sim::instance::Instance;
use sim::test_scenes::TestScene;
use winit::keyboard::KeyCode;

use crate::state::{GameState, InGameState};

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

    /// In play from the first frame, with no menu before it.
    pub fn in_test_scene(scene: &TestScene) -> Self {
        Runtime {
            current_state: GameState::InGame(InGameState::new(Instance::in_test_scene(scene))),
        }
    }
}

/// Makes `Key` and `Key::from_code` from one list, so that a key can't be added
/// without saying where it is.
macro_rules! keys {
    ($($key:ident => $code:ident,)*) => {
        /// A key the game uses, named by its place on a US keyboard.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Key {
            $($key,)*
        }
        impl Key {
            /// From winit's name for the place. `None` if the game has no use
            /// for the key.
            pub fn from_code(code: KeyCode) -> Option<Self> {
                match code {
                    $(KeyCode::$code => Some(Self::$key),)*
                    _ => None,
                }
            }
        }
    };
}
keys! {
    W => KeyW,
    A => KeyA,
    S => KeyS,
    D => KeyD,
    R => KeyR,
    Space => Space,
    Escape => Escape,
    Period => Period,
}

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
