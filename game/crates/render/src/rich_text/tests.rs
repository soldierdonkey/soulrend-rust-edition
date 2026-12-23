use std::sync::LazyLock;

use super::*;
use crate::color::BLANK;
use crate::gpu::{Gpu, GpuError};
use crate::painter::Painter;

/// `soulrend:crimson`'s `main` and `highlight`.
const MAIN: [u8; 4] = [255, 0, 0, 255];
const HIGHLIGHT: [u8; 4] = [255, 156, 156, 255];

/// The colours, and a graphics device. Needs a GPU or a software driver. With
/// neither, every test that calls this fails with `Gpu`'s message.
fn graphics() -> &'static (Gpu, Painter) {
    static GRAPHICS: LazyLock<Result<(Gpu, Painter), GpuError>> = LazyLock::new(|| {
        assets::init();
        let gpu = Gpu::headless()?;
        let painter = Painter::new(&gpu);
        Ok((gpu, painter))
    });
    GRAPHICS.as_ref().unwrap_or_else(|e| panic!("{e}"))
}

/// Draws the lines at 10,10, up to 100 wide. Returns the first and last column
/// and row that have this colour, as left, top, right and bottom.
fn bounds(lines: &[&str], colour: [u8; 4]) -> [u32; 4] {
    let (gpu, painter) = graphics();
    let target = painter.target(128, 128);
    let mut canvas = Canvas::new(painter, &target.texture, BLANK);
    let palette = assets::palette::get("soulrend:crimson").unwrap();
    draw_rich_text(&mut canvas, lines, 10.0, 10.0, 100.0, &None, palette);
    canvas.finish();
    let picture = gpu.read(&target.texture);
    let all = (0..128).flat_map(|y| (0..128).map(move |x| (x, y)));
    all.filter(|&(x, y)| picture.get(x, y) == colour)
        .map(|(x, y)| [x, y, x, y])
        .reduce(|a, b| [a[0].min(b[0]), a[1], a[2].max(b[2]), b[3]])
        .expect("the colour isn't there")
}

/// An M is 28 pixels high, and as wide without the gap after it. The top line's
/// baseline is that far down.
#[test]
fn text_is_drawn_from_its_corner_in_its_colour() {
    assert_eq!(bounds(&["§color:main§M"], MAIN), [10, 10, 37, 37]);
    let two = ["§color:main§M", "M§color:highlight§M"];
    assert_eq!(bounds(&two, MAIN), [10, 10, 37, 37]);
    assert_eq!(bounds(&two, HIGHLIGHT), [42, 50, 69, 77]);
}

/// A space draws nothing itself, and is 16 wide.
#[test]
fn lines_through_and_under_text_are_two_pixels_thick() {
    let under = ["M§color:main§§underline§ "];
    assert_eq!(bounds(&under, MAIN), [42, 41, 57, 42]);
    let through = ["M§color:main§§strikethrough§ "];
    assert_eq!(bounds(&through, MAIN), [42, 23, 57, 24]);
}

#[test]
fn a_rule_is_four_pixels_thick_and_as_wide_as_fits() {
    assert_eq!(bounds(&["§hr:main§"], MAIN), [10, 22, 109, 25]);
}
