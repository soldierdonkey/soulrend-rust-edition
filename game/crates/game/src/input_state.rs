//! The keyboard and mouse between frames: winit's events go in, and an `Inputs`
//! comes out for each frame. It takes plain values, so tests need no window.

#[cfg(test)]
mod tests;

use glam::Vec2;
use winit::keyboard::KeyCode;

use crate::runtime::{Inputs, Key, window_to_canvas};

#[derive(Debug, Default)]
pub struct InputState {
    /// In the window's pixels, since a resize moves it on the canvas. It is the
    /// top-left corner until the mouse first moves.
    cursor: Vec2,
    /// What the next frame gets.
    inputs: Inputs,
}

impl InputState {
    /// `repeat` is a key that was already held, so it isn't a new press.
    pub fn key(&mut self, code: KeyCode, down: bool, repeat: bool) {
        let Some(key) = Key::from_code(code) else {
            return;
        };
        if down {
            self.inputs.keys_down.insert(key);
            if !repeat {
                self.inputs.keys_pressed.insert(key);
            }
        } else {
            self.inputs.keys_down.remove(&key);
        }
    }

    /// In the window's pixels.
    pub fn mouse_moved(&mut self, cursor: Vec2) {
        self.cursor = cursor;
    }

    /// The left button. Letting go counts only if the press is still held, so
    /// one that `let_go` ended isn't a click.
    pub fn mouse_button(&mut self, down: bool) {
        if self.inputs.mouse_down && !down {
            self.inputs.mouse_released = true;
        }
        self.inputs.mouse_down = down;
    }

    /// The window lost focus, and won't hear of keys let go from now on. It
    /// isn't a click.
    pub fn let_go(&mut self) {
        self.inputs.keys_down.clear();
        self.inputs.mouse_down = false;
    }

    /// The inputs for one frame, in a window of this size. Anything that went
    /// down and up since the last frame is in it, and in no later one.
    pub fn frame(&mut self, window: Vec2) -> Inputs {
        // A minimised window can have no size. The mouse then stays put.
        if window.min_element() > 0.0 {
            self.inputs.mouse_position = window_to_canvas(self.cursor, window);
        }
        let inputs = self.inputs.clone();
        self.inputs.mouse_released = false;
        self.inputs.keys_pressed.clear();
        inputs
    }
}
