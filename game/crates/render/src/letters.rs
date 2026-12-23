//! The atlas: each letter of the font, made once per size and kept in a
//! texture, so that `Canvas` can draw it as part of a sprite.

#[cfg(test)]
mod tests;

use std::collections::HashMap;

use glam::{Vec2, vec2};
use sim::rect::Rect;
use wgpu::{Extent3d, Origin3d, TexelCopyBufferLayout, TexelCopyTextureInfo, TextureAspect};

use crate::font;
use crate::painter::{Painter, Sprite};
use crate::pixels::Pixels;

/// The sides of a page, in pixels. A bigger letter gets a page of its size.
const PAGE_SIZE: u32 = 512;

/// The letters made so far. When a page is full, the next letter starts a new
/// one. Nothing is ever moved or dropped, so a letter that a `Canvas` has
/// already recorded stays right.
#[derive(Debug, Default)]
pub(crate) struct Letters {
    letters: HashMap<(char, u16), Letter>,
    /// The one being filled. The letters hold on to the full ones.
    page: Option<Page>,
}

#[derive(Debug)]
pub(crate) struct Letter {
    /// The page and the part of it to draw. `None` for a space.
    pub image: Option<(Sprite, Rect)>,
    /// From the point on the baseline to the image's top-left corner.
    pub offset: Vec2,
    /// From this letter's point on the baseline to the next one's.
    pub advance: f32,
}

#[derive(Debug)]
struct Page {
    sprite: Sprite,
    rows: Rows,
}

impl Letters {
    /// Makes the letter if this is the first time it is needed. It can be drawn
    /// at once, also by a `Canvas` that was started earlier: what is written to
    /// a texture is there before anything submitted later.
    pub fn get(&mut self, painter: &Painter, letter: char, size: u16) -> &Letter {
        // Not `entry`, which would keep `self` borrowed while `add` runs.
        if !self.letters.contains_key(&(letter, size)) {
            let made = self.make(painter, letter, size);
            self.letters.insert((letter, size), made);
        }
        &self.letters[&(letter, size)]
    }

    fn make(&mut self, painter: &Painter, letter: char, size: u16) -> Letter {
        let (metrics, coverage) = font::get().rasterize(letter, size);
        let (width, height) = (metrics.width as u32, metrics.height as u32);
        // A space has no pixels, so there is nothing to keep or draw.
        let image = (!coverage.is_empty()).then(|| {
            // White, so that the text's colour is the colour drawn.
            let white = coverage.iter().flat_map(|alpha| [255, 255, 255, *alpha]);
            self.add(painter, &Pixels::new(width, height, white.collect()))
        });
        Letter {
            image,
            offset: vec2(
                metrics.xmin as f32,
                -(metrics.ymin as f32) - metrics.height as f32,
            ),
            advance: metrics.advance_width,
        }
    }

    fn add(&mut self, painter: &Painter, image: &Pixels) -> (Sprite, Rect) {
        let (width, height) = (image.width, image.height);
        let found = self
            .page
            .as_mut()
            .and_then(|page| Some((page.sprite.clone(), page.rows.place(width, height)?)));
        let (sprite, (x, y)) = found.unwrap_or_else(|| {
            let side = PAGE_SIZE.max(width + 2).max(height + 2);
            let empty = Pixels::new(side, side, vec![0; (side * side * 4) as usize]);
            let sprite = painter.sprite(&empty);
            let mut rows = Rows::new(side);
            let place = rows.place(width, height).expect("a page fits its letter");
            self.page = Some(Page {
                sprite: sprite.clone(),
                rows,
            });
            (sprite, place)
        });
        painter.gpu.queue.write_texture(
            TexelCopyTextureInfo {
                texture: &sprite.texture,
                mip_level: 0,
                origin: Origin3d { x, y, z: 0 },
                aspect: TextureAspect::All,
            },
            &image.bytes,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: None,
            },
            Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        let source = Rect::new(x as f32, y as f32, width as f32, height as f32);
        (sprite, source)
    }
}

/// Finds places in a square page: left to right in rows, each row as tall as
/// its tallest image. There is an empty pixel on every side of an image, so
/// that rounding at its edge never shows part of another.
#[derive(Debug)]
struct Rows {
    side: u32,
    x: u32,
    y: u32,
    height: u32,
}

impl Rows {
    fn new(side: u32) -> Self {
        Self {
            side,
            x: 1,
            y: 1,
            height: 0,
        }
    }

    /// The top-left corner for an image, or `None` when the page is full.
    fn place(&mut self, width: u32, height: u32) -> Option<(u32, u32)> {
        if self.x + width + 1 > self.side {
            self.x = 1;
            self.y += self.height + 1;
            self.height = 0;
        }
        if self.x + width + 1 > self.side || self.y + height + 1 > self.side {
            return None;
        }
        let place = (self.x, self.y);
        self.x += width + 1;
        self.height = self.height.max(height);
        Some(place)
    }
}
