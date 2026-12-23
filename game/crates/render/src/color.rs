//! Colours, as four numbers from 0 to 1.

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

pub const WHITE: Color = Color::new(1.0, 1.0, 1.0, 1.0);
pub const BLACK: Color = Color::new(0.0, 0.0, 0.0, 1.0);
/// Fully transparent.
pub const BLANK: Color = Color::new(0.0, 0.0, 0.0, 0.0);
pub const RED: Color = Color::new(0.90, 0.16, 0.22, 1.0);
pub const MAGENTA: Color = Color::new(1.0, 0.0, 1.0, 1.0);

impl Color {
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }
    pub const fn from_rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self::new(
            r as f32 / 255.0,
            g as f32 / 255.0,
            b as f32 / 255.0,
            a as f32 / 255.0,
        )
    }
    /// Drops the fraction rather than rounding, as macroquad did: `RED` is
    /// 229, 40, 56. A colour made by `from_rgba` gives its own bytes back.
    pub fn to_bytes(self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a].map(|channel| (channel * 255.0) as u8)
    }
}

/// For the drawing calls that are still macroquad's. Goes away with them.
impl From<Color> for macroquad::color::Color {
    fn from(color: Color) -> Self {
        Self::new(color.r, color.g, color.b, color.a)
    }
}
