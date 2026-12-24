use std::collections::HashSet;
use std::sync::LazyLock;

use super::*;
use crate::color::BLANK;
use crate::gpu::{Gpu, GpuError};
use crate::painter::Painter;
use crate::pixels::Pixels;

/// The assets, and a graphics device for the sprites. Needs a GPU or a software
/// driver. With neither, every test that calls this fails with `Gpu`'s message.
/// CI has neither, so mark each one with `#[cfg_attr(no_graphics, ignore = "draws")]`.
/// Every test that draws a sprite by its key has to use this one: the sprites
/// can only be drawn by the `Painter` that made them.
pub(crate) fn graphics() -> &'static (Gpu, Painter) {
    static GRAPHICS: LazyLock<Result<(Gpu, Painter), GpuError>> = LazyLock::new(|| {
        assets::init();
        let gpu = Gpu::headless()?;
        let painter = Painter::new(&gpu);
        sprites::init(&painter);
        Ok((gpu, painter))
    });
    GRAPHICS.as_ref().unwrap_or_else(|e| panic!("{e}"))
}

/// A `soulrend:dark` window at `rect`, on a see-through 240x240 picture.
fn window(rect: Rect) -> Pixels {
    let (gpu, painter) = graphics();
    let target = painter.target(240, 240);
    let mut canvas = Canvas::new(painter, &target.texture, BLANK);
    draw_3_patch_window(&mut canvas, "soulrend:dark", rect);
    canvas.finish();
    gpu.read(&target.texture)
}

/// Its corners can be see-through, so they aren't looked at.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_window_reaches_the_edges_of_its_rectangle_and_no_further() {
    let picture = window(Rect::new(20.0, 30.0, 200.0, 120.0));
    let drawn = |x: u32, y: u32| picture.get(x, y) != [0; 4];
    for y in 0..240 {
        for x in 0..240 {
            let (across, down) = ((20..220).contains(&x), (30..150).contains(&y));
            assert!(!drawn(x, y) || (across && down), "{x},{y}");
            let in_a_corner = !(40..200).contains(&x) && !(50..130).contains(&y);
            assert!(drawn(x, y) || !(across && down) || in_a_corner, "{x},{y}");
        }
    }
}

/// Every corner and side is the same sprite, turned to face outwards. So the
/// border of a square window looks the same after a quarter turn.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn the_border_is_the_same_on_every_side() {
    let picture = window(Rect::new(20.0, 20.0, 200.0, 200.0));
    let border = assets::threepatch::get("soulrend:dark")
        .unwrap()
        .border_size as u32;
    let mut colours = HashSet::new();
    for y in 0..border {
        for x in 0..200 - border {
            let top = picture.get(20 + x, 20 + y);
            colours.insert(top);
            assert_eq!(picture.get(219 - y, 20 + x), top, "right of {x},{y}");
            assert_eq!(picture.get(219 - x, 219 - y), top, "bottom of {x},{y}");
            assert_eq!(picture.get(20 + y, 219 - x), top, "left of {x},{y}");
        }
    }
    assert!(
        colours.len() > 1,
        "one colour would look the same any way up"
    );
}
