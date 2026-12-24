//! The game's one font: its letters' images and sizes. Nothing here draws or
//! needs a graphics device. `Canvas::text` draws.

#[cfg(test)]
mod tests;

use std::sync::LazyLock;

use data::assets::{self, FONT_PATH};
use fontdue::{FontSettings, Metrics};

static FONT: LazyLock<Font> = LazyLock::new(|| load(assets::file(FONT_PATH)));

/// The font. The first call reads it from the embedded files, and panics if it
/// is missing or broken. `sprites::init` calls this, so that stops the game at
/// start.
pub fn get() -> &'static Font {
    &FONT
}

fn load(bytes: Option<&[u8]>) -> Font {
    let bytes =
        bytes.unwrap_or_else(|| panic!("Registry Error: Could not find font '{FONT_PATH}'."));
    Font::from_bytes(bytes)
        .unwrap_or_else(|e| panic!("Registry Error: Could not decode font '{FONT_PATH}': {e}"))
}

pub struct Font(fontdue::Font);

/// The space a line of text takes, in canvas pixels. Drawn at `x` and `y`, its
/// letters are inside `Rect::new(x, y - offset_y, width, height)`.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct TextDimensions {
    /// Every letter's step to the next, the last one's too. So it includes the
    /// empty space after the last letter.
    pub width: f32,
    /// From the lowest pixel to the highest of these letters, not of the font.
    /// A space counts as a point on the baseline.
    pub height: f32,
    /// From the baseline up to the highest pixel.
    pub offset_y: f32,
}

impl Font {
    fn from_bytes(bytes: &[u8]) -> Result<Self, &'static str> {
        fontdue::Font::from_bytes(bytes, FontSettings::default()).map(Self)
    }

    /// Text with no letters measures 0. A letter the font lacks is an empty
    /// space, half as wide as the font's size.
    pub fn measure_text(&self, text: &str, font_size: f32) -> TextDimensions {
        if text.is_empty() {
            return TextDimensions::default();
        }
        let mut width = 0.0;
        let (mut bottom, mut top) = (i32::MAX, i32::MIN);
        for letter in text.chars() {
            let metrics = self.0.metrics(letter, whole_size(font_size).into());
            width += metrics.advance_width;
            bottom = bottom.min(metrics.ymin);
            top = top.max(metrics.ymin + metrics.height as i32);
        }
        TextDimensions {
            width,
            height: (top - bottom) as f32,
            offset_y: top as f32,
        }
    }

    /// A letter's size and place, and how much of each pixel it covers, in rows
    /// from the top.
    pub(crate) fn rasterize(&self, letter: char, size: u16) -> (Metrics, Vec<u8>) {
        self.0.rasterize(letter, size.into())
    }
}

/// Letters are made at whole sizes only: the fraction of a size is dropped.
pub(crate) fn whole_size(font_size: f32) -> u16 {
    font_size as u16
}
