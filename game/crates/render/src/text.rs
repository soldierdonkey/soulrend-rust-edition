//! One line of plain text in the game's font. For wrapping, colours and
//! windows, see `rich_text`.

use macroquad::prelude::{TextParams, draw_text_ex};

use crate::color::Color;
use crate::font::{self, TextDimensions};
use crate::sprites;

/// Draws `text` with its baseline at `y`.
pub fn draw_line_of_text(text: &str, x: f32, y: f32, font_size: f32, color: Color) {
    draw_text_ex(
        text,
        x,
        y,
        TextParams {
            font: sprites::font(),
            font_size: font_size as u16,
            color: color.into(),
            ..Default::default()
        },
    );
}

pub fn measure_line_of_text(text: &str, font_size: f32) -> TextDimensions {
    font::get().measure_text(text, font_size)
}
