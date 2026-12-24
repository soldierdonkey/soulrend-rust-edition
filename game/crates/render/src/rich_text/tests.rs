use data::consts::{LOGICAL_HEIGHT, LOGICAL_WIDTH};
use data::params::Params;
use glam::Vec2;

use super::*;
use crate::color::BLANK;
use crate::pixels::Pixels;
use crate::threepatch::tests::graphics;

/// `soulrend:crimson`'s `main` and `highlight`.
const MAIN: [u8; 4] = [255, 0, 0, 255];
const HIGHLIGHT: [u8; 4] = [255, 156, 156, 255];

/// Draws the lines at 10,10, up to 100 wide. Returns the first and last column
/// and row that have this colour, as left, top, right and bottom.
fn bounds(lines: &[&str], colour: [u8; 4]) -> [u32; 4] {
    let (gpu, painter) = graphics();
    let target = painter.target(128, 128);
    let mut canvas = Canvas::new(painter, &target.texture, BLANK);
    let palette = assets::palette::get("soulrend:crimson").unwrap();
    let corner = vec2(10.0, 10.0);
    let style = Params::for_tests().text;
    draw_rich_text(&mut canvas, lines, corner, 100.0, &None, palette, &style);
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
#[cfg_attr(no_graphics, ignore = "draws")]
fn text_is_drawn_from_its_corner_in_its_colour() {
    assert_eq!(bounds(&["§color:main§M"], MAIN), [10, 10, 37, 37]);
    let two = ["§color:main§M", "M§color:highlight§M"];
    assert_eq!(bounds(&two, MAIN), [10, 10, 37, 37]);
    assert_eq!(bounds(&two, HIGHLIGHT), [42, 50, 69, 77]);
}

/// A space draws nothing itself, and is 16 wide.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn lines_through_and_under_text_are_two_pixels_thick() {
    let under = ["M§color:main§§underline§ "];
    assert_eq!(bounds(&under, MAIN), [42, 41, 57, 42]);
    let through = ["M§color:main§§strikethrough§ "];
    assert_eq!(bounds(&through, MAIN), [42, 23, 57, 24]);
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_rule_is_four_pixels_thick_and_as_wide_as_fits() {
    assert_eq!(bounds(&["§hr:main§"], MAIN), [10, 22, 109, 25]);
}

/// A size that is still written in the code, or read in place of another, would
/// give the same picture.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn each_text_size_changes_the_picture() {
    type Change = fn(&mut TextParams);
    let changes: [(&str, Change); 7] = [
        ("size", |style| style.size = 24.0),
        ("line_height", |style| style.line_height = 30.0),
        ("rule_width", |style| style.rule_width = 60.0),
        ("inline_rule_width", |style| style.inline_rule_width = 30.0),
        ("rule_thickness", |style| style.rule_thickness = 6.0),
        ("line_thickness", |style| style.line_thickness = 4.0),
        ("underline_offset", |style| style.underline_offset = 6.0),
    ];
    let (gpu, painter) = graphics();
    let draw = |style: &TextParams| {
        let target = painter.target(256, 256);
        let mut canvas = Canvas::new(painter, &target.texture, BLANK);
        let palette = assets::palette::get("soulrend:crimson").unwrap();
        let lines = ["§underline§M", "§hr:main§", "M§hr:main§"];
        let corner = vec2(10.0, 10.0);
        draw_rich_text(&mut canvas, &lines, corner, 200.0, &None, palette, style);
        canvas.finish();
        gpu.read(&target.texture)
    };
    // Narrow enough for both rules to fit.
    let mut style = Params::for_tests().text;
    (style.rule_width, style.inline_rule_width) = (50.0, 20.0);
    let usual = draw(&style);
    for (name, change) in changes {
        let mut style = style.clone();
        change(&mut style);
        assert!(draw(&style) != usual, "{name}");
    }
}

/// A tooltip as an item's is: a centred name, a rule and a line of text, over
/// the palette's window. On a picture as big as the canvas, since how a tie is
/// rounded depends on the size.
fn tooltip(corner: Vec2) -> Pixels {
    let (gpu, painter) = graphics();
    let target = painter.target(LOGICAL_WIDTH as u32, LOGICAL_HEIGHT as u32);
    let mut canvas = Canvas::new(painter, &target.texture, BLANK);
    let palette = assets::palette::get("soulrend:crimson").unwrap();
    let lines = ["§centered§§color:main§Iron Axe", "§hr:dark§", "Weight: 1.5"];
    let window = &palette.background;
    let style = Params::for_tests().text;
    draw_rich_text(&mut canvas, &lines, corner, 960.0, window, palette, &style);
    canvas.finish();
    gpu.read(&target.texture)
}

/// At half a pixel, rows and columns of the letters would be uneven.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_tooltip_between_pixels_is_drawn_at_the_nearest_whole_one() {
    for (between, whole) in [
        (vec2(400.5, 210.5), vec2(401.0, 211.0)),
        (vec2(400.5, 210.0), vec2(401.0, 210.0)),
        (vec2(400.0, 210.5), vec2(400.0, 211.0)),
        (vec2(1033.5, 617.5), vec2(1034.0, 618.0)),
        (vec2(400.25, 210.75), vec2(400.0, 211.0)),
        (vec2(400.75, 210.25), vec2(401.0, 210.0)),
        (vec2(400.49, 210.51), vec2(400.0, 211.0)),
        // So close to a half that the GPU takes it for one.
        (vec2(400.499, 210.501), vec2(400.0, 211.0)),
    ] {
        assert!(tooltip(between) == tooltip(whole), "{between}");
    }
}
