//! One line of plain text in the game's font. For wrapping, colours and
//! windows, see `rich_text`.

use crate::canvas::Canvas;
use crate::color::Color;
use crate::font::{self, TextDimensions};

/// Draws `text` with its baseline at `y`.
pub fn draw_line_of_text(
    canvas: &mut Canvas,
    text: &str,
    x: f32,
    y: f32,
    font_size: f32,
    color: Color,
) {
    canvas.text(text, x, y, font_size, color);
}

pub fn measure_line_of_text(text: &str, font_size: f32) -> TextDimensions {
    font::get().measure_text(text, font_size)
}
