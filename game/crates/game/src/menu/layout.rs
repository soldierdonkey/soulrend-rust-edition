//! Where a widget or a window goes on the canvas.

use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH};
use data::ui::{Centering, UiSliceConfig};
use macroquad::prelude::*;

use crate::runtime::get_mouse_position;

pub fn centering_to_coordinates(centering: &Centering, size: Vec2, position: Vec2) -> Vec2 {
    match centering {
        Centering::Center => Vec2::new(
            LOGICAL_WIDTH / 2.0 - size.x / 2.0,
            LOGICAL_HEIGHT / 2.0 - size.y / 2.0,
        ),
        Centering::Coordinates(x, y) => Vec2::new(*x, *y) - size / 2.0 + position,
        Centering::Mouse => get_mouse_position() - size / 2.0,
    }
}

/// The window's top-left corner.
pub fn window_position(window: &UiSliceConfig) -> Vec2 {
    centering_to_coordinates(
        &window.centering,
        vec2(window.w, window.h),
        vec2(LOGICAL_WIDTH / 2.0, LOGICAL_HEIGHT / 2.0),
    )
}

pub fn window_rect(window: &UiSliceConfig) -> Rect {
    let position = window_position(window);
    Rect::new(position.x, position.y, window.w, window.h)
}
