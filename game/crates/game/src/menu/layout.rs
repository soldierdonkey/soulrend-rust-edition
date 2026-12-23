//! Where a widget or a window goes on the canvas.

use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH};
use data::ui::{Centering, UiSliceConfig};
use glam::{Vec2, vec2};
use sim::rect::Rect;

pub fn centering_to_coordinates(
    centering: &Centering,
    size: Vec2,
    position: Vec2,
    mouse: Vec2,
) -> Vec2 {
    match centering {
        Centering::Center => Vec2::new(
            LOGICAL_WIDTH / 2.0 - size.x / 2.0,
            LOGICAL_HEIGHT / 2.0 - size.y / 2.0,
        ),
        Centering::Coordinates(x, y) => Vec2::new(*x, *y) - size / 2.0 + position,
        Centering::Mouse => mouse - size / 2.0,
    }
}

/// The window's top-left corner.
pub fn window_position(window: &UiSliceConfig, mouse: Vec2) -> Vec2 {
    centering_to_coordinates(
        &window.centering,
        vec2(window.w, window.h),
        vec2(LOGICAL_WIDTH / 2.0, LOGICAL_HEIGHT / 2.0),
        mouse,
    )
}

pub fn window_rect(window: &UiSliceConfig, mouse: Vec2) -> Rect {
    let position = window_position(window, mouse);
    Rect::new(position.x, position.y, window.w, window.h)
}
