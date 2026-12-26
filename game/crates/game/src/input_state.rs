//! The keyboard and mouse between frames: winit's events go in, and an `Inputs`
//! comes out for each frame. It takes plain values, so tests need no window.

#[cfg(test)]
mod tests;

use glam::Vec2;
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

use crate::runtime::{Inputs, key_from_code, window_to_canvas};

#[derive(Debug, Default)]
pub struct InputState {
    /// In the window's pixels, since a resize moves it on the canvas. It is the
    /// top-left corner until the mouse first moves.
    cursor: Vec2,
    /// Where the press that is held began, in the window's pixels.
    pressed: Option<Vec2>,
    /// Where the last press that was let go since the last frame began.
    released: Option<Vec2>,
    /// What the next frame gets. Its places are filled in then.
    inputs: Inputs,
}

impl InputState {
    /// `repeat` is a key that was already held, so it isn't a new press.
    pub fn key(&mut self, code: KeyCode, down: bool, repeat: bool) {
        let Some(key) = key_from_code(code) else {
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

    /// A mouse button went down or up. One that the game has no use for does nothing.
    pub fn mouse_input(&mut self, button: MouseButton, down: bool) {
        match button {
            MouseButton::Left => self.mouse_button(down),
            MouseButton::Right if down => self.right_button_pressed(),
            _ => {}
        }
    }

    /// The left button. Letting go counts only if the press is still held, so
    /// one that `let_go` ended isn't a click.
    pub fn mouse_button(&mut self, down: bool) {
        if down {
            self.pressed = Some(self.cursor);
            self.inputs.mouse_pressed = true;
        } else if let Some(began) = self.pressed.take() {
            self.released = Some(began);
        }
    }

    /// The right button went down. Nothing asks whether it is held.
    pub fn right_button_pressed(&mut self) {
        self.inputs.right_pressed = true;
    }

    /// The window lost focus, and won't hear of keys let go from now on. It
    /// isn't a click.
    pub fn let_go(&mut self) {
        self.inputs.keys_down.clear();
        self.pressed = None;
    }

    /// The inputs for one frame, in a window of this size. Anything that went
    /// down and up since the last frame is in it, and in no later one.
    pub fn frame(&mut self, window: Vec2) -> Inputs {
        // A minimised window can have no size. Everything then stays put.
        if window.min_element() > 0.0 {
            let on_canvas = |point| window_to_canvas(point, window);
            self.inputs.mouse_position = window_to_canvas(self.cursor, window);
            self.inputs.mouse_down = self.pressed.map(on_canvas);
            self.inputs.mouse_released = self.released.take().map(on_canvas);
        }
        let inputs = self.inputs.clone();
        self.inputs.mouse_released = None;
        self.inputs.mouse_pressed = false;
        self.inputs.right_pressed = false;
        self.inputs.keys_pressed.clear();
        inputs
    }
}
