use std::f32::consts::FRAC_PI_2;
use std::sync::LazyLock;

use super::*;
use crate::color::{BLACK, RED};
use crate::gpu::{Gpu, GpuError};
use crate::pixels::Pixels;
use wgpu::{TextureDescriptor, TextureFormat, TextureUsages};

const R: [u8; 4] = [255, 0, 0, 255];
const G: [u8; 4] = [0, 255, 0, 255];
const B: [u8; 4] = [0, 0, 255, 255];
const W: [u8; 4] = [255, 255, 255, 255];

/// Needs a GPU or a software driver. With neither, every test that calls this
/// fails with `Gpu`'s message.
fn painter() -> &'static Painter {
    static PAINTER: LazyLock<Result<Painter, GpuError>> =
        LazyLock::new(|| Gpu::headless().map(|gpu| Painter::new(&gpu)));
    PAINTER.as_ref().unwrap_or_else(|e| panic!("{e}"))
}

/// Red and green, over blue and white.
fn four_colours() -> Sprite {
    painter().sprite(&Pixels::new(2, 2, [R, G, B, W].concat()))
}

fn at(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x, y, w, h)
}

fn whole() -> SpriteParams {
    SpriteParams::default()
}

#[test]
fn a_turn_is_clockwise_about_the_pivot() {
    let point = turn(vec2(15.0, 7.0), FRAC_PI_2, vec2(5.0, 7.0));
    assert!(point.abs_diff_eq(vec2(5.0, 17.0), 1e-5), "{point}");
}

#[test]
fn a_line_has_half_its_thickness_on_each_side() {
    let corners = line_corners(vec2(1.0, 3.0), vec2(5.0, 3.0), 2.0).unwrap();
    let expected = [
        vec2(1.0, 4.0),
        vec2(5.0, 4.0),
        vec2(5.0, 2.0),
        vec2(1.0, 2.0),
    ];
    assert_eq!(corners, expected);
    assert_eq!(line_corners(Vec2::ONE, Vec2::ONE, 2.0), None);
}

#[test]
fn neighbours_with_one_texture_are_one_draw_call() {
    let target = painter().target(8, 8);
    let (a, b) = (four_colours(), four_colours());
    let mut canvas = Canvas::new(painter(), &target.texture, BLACK);
    let dest = at(0.0, 0.0, 2.0, 2.0);
    canvas.sprite(&a, dest, whole());
    canvas.sprite(&a, dest, whole());
    canvas.sprite(&b, dest, whole());
    canvas.sprite(&a, dest, whole());
    canvas.rect(dest, RED);
    canvas.line(Vec2::ZERO, Vec2::ONE, 1.0, RED);
    let runs: Vec<u32> = canvas.runs.iter().map(|run| run.vertices).collect();
    assert_eq!(runs, [12, 6, 6, 12]);
    canvas.finish();
}

/// wgpu panics if the pipeline doesn't suit the texture. A window's is BGRA.
#[test]
fn a_bgra_texture_can_be_drawn_onto() {
    let gpu = &painter().gpu;
    let texture = gpu.device.create_texture(&TextureDescriptor {
        label: None,
        size: painter().target(4, 4).texture.size(),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: TextureFormat::Bgra8Unorm,
        usage: TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let mut canvas = Canvas::new(painter(), &texture, BLACK);
    canvas.rect(at(0.0, 0.0, 2.0, 2.0), RED);
    canvas.finish();
}

#[test]
#[should_panic(expected = "wrong number of bytes")]
fn an_image_needs_four_bytes_a_pixel() {
    Pixels::new(2, 2, vec![0; 15]);
}
