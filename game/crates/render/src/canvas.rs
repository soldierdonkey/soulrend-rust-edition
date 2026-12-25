//! The 2D layer: sprites, rectangles, lines and text, drawn onto a texture in
//! the order they were given.

#[cfg(test)]
mod tests;

use glam::{Vec2, vec2};
use sim::rect::Rect;
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::{
    BindGroup, BufferUsages, LoadOp, Operations, RenderPassColorAttachment, RenderPassDescriptor,
    StoreOp, Texture, VertexBufferLayout, VertexStepMode, vertex_attr_array,
};

use crate::color::{Color, WHITE};
use crate::font::whole_size;
use crate::painter::{Painter, Sprite};

/// One corner of a triangle, as `Canvas::quad` writes it: x and y from -1 to 1,
/// the point of the sprite from 0 to 1, then the colour's bytes.
pub(crate) const VERTEX: VertexBufferLayout = VertexBufferLayout {
    array_stride: 20,
    step_mode: VertexStepMode::Vertex,
    attributes: &vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Unorm8x4],
};

/// One picture being drawn onto a texture. Positions are in the texture's
/// pixels, from its top-left corner. Nothing is drawn until `finish`.
///
/// A pixel is covered when its centre is inside the shape. There are no soft
/// edges: a sprite at 1.25 covers the same pixels as one at 1.
#[must_use = "nothing is drawn until `finish`"]
#[derive(Debug)]
pub struct Canvas<'a> {
    painter: &'a Painter,
    texture: Texture,
    clear: Color,
    /// As `VERTEX` lays them out, six for each quad.
    vertices: Vec<u8>,
    runs: Vec<Run>,
}

/// Quads next to each other in the order, with the same texture: one draw call.
#[derive(Debug)]
struct Run {
    bind_group: BindGroup,
    vertices: u32,
}

/// How to draw a sprite, when it isn't the whole of it, upright and in its own
/// colours.
#[derive(Debug, Clone, Copy)]
pub struct SpriteParams {
    /// The part of the sprite to draw, in its own pixels. `None` is all of it.
    pub source: Option<Rect>,
    /// Multiplies the sprite's colours.
    pub color: Color,
    /// Clockwise, in radians, about `pivot`.
    pub rotation: f32,
    /// A point on the canvas, not on the sprite.
    pub pivot: Vec2,
    /// Mirrors what is drawn left to right within `dest`, before it turns.
    pub flip_x: bool,
}

impl Default for SpriteParams {
    fn default() -> Self {
        Self {
            source: None,
            color: WHITE,
            rotation: 0.0,
            pivot: Vec2::ZERO,
            flip_x: false,
        }
    }
}

impl<'a> Canvas<'a> {
    /// `clear` fills the texture first, whatever it held. If `clear` is
    /// see-through, half-transparent things come out multiplied by their alpha,
    /// so they darken when the result is drawn as a sprite.
    pub fn new(painter: &'a Painter, texture: &Texture, clear: Color) -> Self {
        Self {
            painter,
            texture: texture.clone(),
            clear,
            vertices: Vec::new(),
            runs: Vec::new(),
        }
    }

    /// The texture's width and height.
    pub fn size(&self) -> Vec2 {
        vec2(self.texture.width() as f32, self.texture.height() as f32)
    }

    /// Stretches `sprite` over `dest`, which is where it is before it turns.
    pub fn sprite(&mut self, sprite: &Sprite, dest: Rect, params: SpriteParams) {
        let size = vec2(sprite.width(), sprite.height());
        let source = params.source.unwrap_or(Rect::new(0.0, 0.0, size.x, size.y));
        let mut uvs = corners(source).map(|corner| corner / size);
        if params.flip_x {
            // Each corner shows the point of the one beside it.
            uvs.swap(0, 1);
            uvs.swap(2, 3);
        }
        self.quad(
            sprite,
            corners(dest).map(|corner| turn(corner, params.rotation, params.pivot)),
            uvs,
            params.color,
        );
    }

    pub fn rect(&mut self, rect: Rect, color: Color) {
        let white = &self.painter.white;
        self.quad(white, corners(rect), [Vec2::ZERO; 4], color);
    }

    /// Half of `thickness` is on each side. The ends are square, and stop at
    /// `from` and `to`. A line with no length draws nothing.
    pub fn line(&mut self, from: Vec2, to: Vec2, thickness: f32, color: Color) {
        if let Some(corners) = line_corners(from, to, thickness) {
            let white = &self.painter.white;
            self.quad(white, corners, [Vec2::ZERO; 4], color);
        }
    }

    /// One line in the game's font, starting at `x` with its baseline at `y`.
    /// `Font::measure_text` gives its size.
    pub fn text(&mut self, text: &str, x: f32, y: f32, font_size: f32, color: Color) {
        let painter = self.painter;
        let mut letters = painter.letters.lock().unwrap();
        let mut advance = 0.0;
        for letter in text.chars() {
            let letter = letters.get(painter, letter, whole_size(font_size));
            if let Some((page, source)) = &letter.image {
                let dest = Rect::new(
                    letter.offset.x + advance + x,
                    letter.offset.y + y,
                    source.w,
                    source.h,
                );
                let params = SpriteParams {
                    source: Some(*source),
                    color,
                    ..Default::default()
                };
                self.sprite(page, dest, params);
            }
            advance += letter.advance;
        }
    }

    /// Sends the picture to the graphics device. It is done by the time
    /// anything sent later uses the texture.
    pub fn finish(self) {
        let gpu = &self.painter.gpu;
        let view = self.texture.create_view(&Default::default());
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("canvas"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Clear(wgpu::Color {
                        r: self.clear.r.into(),
                        g: self.clear.g.into(),
                        b: self.clear.b.into(),
                        a: self.clear.a.into(),
                    }),
                    store: StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        if !self.runs.is_empty() {
            let buffer = gpu.device.create_buffer_init(&BufferInitDescriptor {
                label: Some("canvas"),
                contents: &self.vertices,
                usage: BufferUsages::VERTEX,
            });
            pass.set_pipeline(self.painter.pipeline(self.texture.format()));
            pass.set_vertex_buffer(0, buffer.slice(..));
            let mut start = 0;
            for run in &self.runs {
                pass.set_bind_group(0, &run.bind_group, &[]);
                pass.draw(start..start + run.vertices, 0..1);
                start += run.vertices;
            }
        }
        drop(pass);
        gpu.queue.submit([encoder.finish()]);
    }

    /// The corners go around the quad, and so do the points of the sprite they
    /// show, from 0 to 1.
    fn quad(&mut self, sprite: &Sprite, corners: [Vec2; 4], uvs: [Vec2; 4], color: Color) {
        let size = self.size();
        let color = color.to_bytes();
        for i in [0, 1, 2, 0, 2, 3] {
            // -1 to 1, with 1 at the top.
            let position = vec2(
                corners[i].x * 2.0 / size.x - 1.0,
                1.0 - corners[i].y * 2.0 / size.y,
            );
            for number in [position.x, position.y, uvs[i].x, uvs[i].y] {
                self.vertices.extend(number.to_ne_bytes());
            }
            self.vertices.extend(color);
        }
        match self.runs.last_mut() {
            Some(run) if run.bind_group == sprite.bind_group => run.vertices += 6,
            _ => self.runs.push(Run {
                bind_group: sprite.bind_group.clone(),
                vertices: 6,
            }),
        }
    }
}

/// Clockwise from the top left.
fn corners(rect: Rect) -> [Vec2; 4] {
    [
        vec2(rect.left(), rect.top()),
        vec2(rect.right(), rect.top()),
        vec2(rect.right(), rect.bottom()),
        vec2(rect.left(), rect.bottom()),
    ]
}

/// Clockwise, in radians.
pub(crate) fn turn(point: Vec2, rotation: f32, pivot: Vec2) -> Vec2 {
    if rotation == 0.0 {
        return point;
    }
    let (sin, cos) = rotation.sin_cos();
    let p = point - pivot;
    vec2(p.x * cos - p.y * sin, p.x * sin + p.y * cos) + pivot
}

fn line_corners(from: Vec2, to: Vec2, thickness: f32) -> Option<[Vec2; 4]> {
    let side = (to - from).perp().try_normalize()? * (thickness / 2.0);
    Some([from + side, to + side, to - side, from - side])
}
