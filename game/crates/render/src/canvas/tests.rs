use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::LazyLock;

use super::*;
use crate::color::{BLACK, BLANK, RED};
use crate::gpu::{Gpu, GpuError};
use crate::pixels::Pixels;
use wgpu::{TextureDescriptor, TextureFormat, TextureUsages};

const R: [u8; 4] = [255, 0, 0, 255];
const G: [u8; 4] = [0, 255, 0, 255];
const B: [u8; 4] = [0, 0, 255, 255];
const W: [u8; 4] = [255, 255, 255, 255];
const BLUE: Color = Color::new(0.0, 0.0, 1.0, 1.0);

/// Needs a GPU or a software driver. With neither, every test that calls this
/// fails with `Gpu`'s message. CI has neither, so mark each one with
/// `#[cfg_attr(no_graphics, ignore = "draws")]`.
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

fn turned(rotation: f32, x: f32, y: f32) -> SpriteParams {
    SpriteParams {
        rotation,
        pivot: vec2(x, y),
        ..Default::default()
    }
}

// What is sent to the graphics device.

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
#[cfg_attr(no_graphics, ignore = "draws")]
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
#[cfg_attr(no_graphics, ignore = "draws")]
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

// What comes back. The expected pixels follow from which pixel centres are
// inside each shape, and which of the sprite's pixels each centre falls in.

fn draw(width: u32, height: u32, draw: impl FnOnce(&mut Canvas)) -> Pixels {
    let target = painter().target(width, height);
    let mut canvas = Canvas::new(painter(), &target.texture, BLACK);
    draw(&mut canvas);
    canvas.finish();
    painter().gpu.read(&target.texture)
}

/// A letter for each pixel: `.` is black, and `?` is any colour not named.
fn letters(pixels: &Pixels) -> Vec<String> {
    let letter = |x, y| match pixels.get(x, y) {
        R => 'R',
        G => 'G',
        B => 'B',
        W => 'W',
        [0, 0, 0, 255] => '.',
        _ => '?',
    };
    (0..pixels.height)
        .map(|y| (0..pixels.width).map(|x| letter(x, y)).collect())
        .collect()
}

/// Blending may round either way on another graphics device.
fn assert_near(actual: [u8; 4], expected: [u8; 4]) {
    let near = (0..4).all(|i| actual[i].abs_diff(expected[i]) <= 1);
    assert!(near, "{actual:?} isn't {expected:?}");
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_sprite_keeps_its_pixels() {
    let pixels = draw(4, 4, |canvas| {
        canvas.sprite(&four_colours(), at(1.0, 1.0, 2.0, 2.0), whole());
    });
    assert_eq!(letters(&pixels), ["....", ".RG.", ".BW.", "...."]);
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_stretched_sprite_has_hard_edges() {
    let pixels = draw(6, 4, |canvas| {
        canvas.sprite(&four_colours(), at(0.0, 0.0, 6.0, 4.0), whole());
    });
    assert_eq!(letters(&pixels), ["RRRGGG", "RRRGGG", "BBBWWW", "BBBWWW"]);
}

/// Placed as a three-patch window's corners are.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn quarter_turns_point_each_corner_outwards() {
    let corner = four_colours();
    let pixels = draw(4, 4, |canvas| {
        canvas.sprite(&corner, at(0.0, 0.0, 2.0, 2.0), whole());
        canvas.sprite(&corner, at(4.0, 0.0, 2.0, 2.0), turned(FRAC_PI_2, 4.0, 0.0));
        canvas.sprite(&corner, at(4.0, 4.0, 2.0, 2.0), turned(PI, 4.0, 4.0));
        let turn = turned(FRAC_PI_2 * 3.0, 0.0, 4.0);
        canvas.sprite(&corner, at(0.0, 4.0, 2.0, 2.0), turn);
    });
    assert_eq!(letters(&pixels), ["RGBR", "BWWG", "GWWB", "RBGR"]);
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_flipped_sprite_is_mirrored_before_it_turns() {
    let sprite = four_colours();
    let pixels = draw(4, 2, |canvas| {
        let flipped = SpriteParams {
            flip_x: true,
            ..Default::default()
        };
        canvas.sprite(&sprite, at(0.0, 0.0, 2.0, 2.0), flipped);
        let turned = SpriteParams {
            flip_x: true,
            ..turned(FRAC_PI_2, 4.0, 0.0)
        };
        canvas.sprite(&sprite, at(4.0, 0.0, 2.0, 2.0), turned);
    });
    // Turned first, the second would be GW over RB.
    assert_eq!(letters(&pixels), ["GRWG", "WBBR"]);
}

/// The part is inside the sprite, away from every edge, so that drawing any
/// other part gives other pixels.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn part_of_a_sprite_in_a_colour() {
    let rows = [[R, R, R, R], [R, G, W, B], [R, R, R, R]];
    let sprite = painter().sprite(&Pixels::new(4, 3, rows.concat().concat()));
    let pixels = draw(5, 3, |canvas| {
        let green_and_white = SpriteParams {
            source: Some(at(1.0, 1.0, 2.0, 1.0)),
            color: Color::new(0.0, 1.0, 1.0, 1.0),
            ..Default::default()
        };
        canvas.sprite(&sprite, at(0.0, 0.0, 4.0, 2.0), green_and_white);
    });
    // Green stays green, and white takes the colour.
    assert_eq!(letters(&pixels), ["GG??.", "GG??.", "....."]);
    assert_eq!(pixels.get(2, 0), [0, 255, 255, 255]);
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_line_is_as_thick_as_asked() {
    let line = |y: f32, thickness: f32| {
        let pixels = draw(4, 6, |canvas| {
            canvas.line(vec2(1.0, y), vec2(3.0, y), thickness, WHITE);
        });
        letters(&pixels).concat()
    };
    let rows = |rows: [&str; 6]| rows.concat();
    assert_eq!(
        line(3.0, 2.0),
        rows(["....", "....", ".WW.", ".WW.", "....", "...."])
    );
    assert_eq!(
        line(3.0, 4.0),
        rows(["....", ".WW.", ".WW.", ".WW.", ".WW.", "...."])
    );
    // From 1.25 to 3.25, then from 1.75 to 3.75.
    assert_eq!(
        line(2.25, 2.0),
        rows(["....", ".WW.", ".WW.", "....", "....", "...."])
    );
    assert_eq!(
        line(2.75, 2.0),
        rows(["....", "....", ".WW.", ".WW.", "....", "...."])
    );
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn an_upright_line_is_thick_to_the_sides() {
    let pixels = draw(5, 4, |canvas| {
        canvas.line(vec2(2.0, 1.0), vec2(2.0, 3.0), 2.0, WHITE);
    });
    assert_eq!(letters(&pixels), [".....", ".WW..", ".WW..", "....."]);
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn between_pixels_the_centres_decide() {
    // x starts after pixel 1's centre, and y before it.
    let pixels = draw(5, 4, |canvas| {
        canvas.sprite(&four_colours(), at(1.75, 1.25, 2.0, 2.0), whole());
    });
    assert_eq!(letters(&pixels), [".....", "..RG.", "..BW.", "....."]);
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn shapes_that_meet_on_a_centre_share_no_pixel() {
    let half_white = Color::new(1.0, 1.0, 1.0, 0.5);
    let pixels = draw(5, 1, |canvas| {
        canvas.rect(at(0.0, 0.0, 2.5, 1.0), half_white);
        canvas.rect(at(2.5, 0.0, 2.5, 1.0), half_white);
    });
    for x in 0..5 {
        assert_near(pixels.get(x, 0), [127, 127, 127, 255]);
    }
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn later_things_cover_earlier_ones() {
    let pixels = draw(4, 4, |canvas| {
        canvas.rect(at(0.0, 0.0, 4.0, 4.0), Color::new(1.0, 0.0, 0.0, 1.0));
        canvas.sprite(&four_colours(), at(1.0, 1.0, 2.0, 2.0), whole());
        canvas.rect(at(2.0, 2.0, 2.0, 2.0), BLUE);
    });
    assert_eq!(letters(&pixels), ["RRRR", "RRGR", "RBBB", "RRBB"]);
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn half_transparent_is_half_of_each() {
    let see_through = painter().sprite(&Pixels::new(2, 1, [[255, 0, 0, 0], W].concat()));
    let pixels = draw(3, 1, |canvas| {
        canvas.rect(at(0.0, 0.0, 3.0, 1.0), BLUE);
        // An alpha of 0.5 is the byte 127: 127 of red, and 128 of blue stays.
        canvas.rect(at(0.0, 0.0, 1.0, 1.0), Color::new(1.0, 0.0, 0.0, 0.5));
        canvas.sprite(&see_through, at(1.0, 0.0, 2.0, 1.0), whole());
    });
    // The canvas stays opaque.
    assert_near(pixels.get(0, 0), [127, 0, 128, 255]);
    assert_eq!(pixels.get(1, 0), B);
    assert_eq!(pixels.get(2, 0), W);
}

/// `RED`'s green is 40.8 of 255: drawn it is 40, and as the clear colour 41.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn drawn_colours_drop_the_fraction_and_the_clear_colour_rounds() {
    let target = painter().target(2, 1);
    let mut canvas = Canvas::new(painter(), &target.texture, RED);
    canvas.rect(at(0.0, 0.0, 1.0, 1.0), RED);
    canvas.finish();
    let pixels = painter().gpu.read(&target.texture);
    assert_eq!(pixels.get(0, 0), [229, 40, 56, 255]);
    assert_eq!(pixels.get(1, 0)[1], 41);
}

/// Copied rows are padded to 256 bytes, which is 64 pixels.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn rows_come_back_without_padding() {
    for width in [1, 63, 64, 65, 1920] {
        let pixels = draw(width, 3, |canvas| {
            canvas.rect(at(width as f32 - 1.0, 1.0, 1.0, 1.0), WHITE);
        });
        assert_eq!((pixels.width, pixels.height), (width, 3));
        let white: Vec<usize> = pixels
            .bytes
            .chunks_exact(4)
            .enumerate()
            .filter(|(_, pixel)| *pixel == W)
            .map(|(i, _)| i)
            .collect();
        assert_eq!(white, [width as usize * 2 - 1], "{width} wide");
    }
}

/// As the window shows the game: one picture is drawn, then another shows it,
/// larger, with a bar on each side.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_finished_canvas_can_be_drawn_onto_another() {
    let small = painter().target(2, 2);
    let mut canvas = Canvas::new(painter(), &small.texture, BLANK);
    canvas.sprite(&four_colours(), at(0.0, 0.0, 2.0, 2.0), whole());
    canvas.finish();
    let pixels = draw(6, 4, |canvas| {
        canvas.sprite(&small, at(1.0, 0.0, 4.0, 4.0), whole());
    });
    assert_eq!(letters(&pixels), [".RRGG.", ".RRGG.", ".BBWW.", ".BBWW."]);
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn each_canvas_clears_what_was_there() {
    let target = painter().target(2, 1);
    let mut canvas = Canvas::new(painter(), &target.texture, BLACK);
    canvas.rect(at(0.0, 0.0, 2.0, 1.0), WHITE);
    canvas.finish();
    Canvas::new(painter(), &target.texture, BLUE).finish();
    assert_eq!(letters(&painter().gpu.read(&target.texture)), ["BB"]);
}

// Text. At size 8, a square of the font is one pixel.

/// The picture as rows of `#` for red, and `.` for the black behind it.
fn letters_drawn(target: &Sprite) -> Vec<String> {
    let pixels = painter().gpu.read(&target.texture);
    let square = |pixel: &[u8]| match pixel {
        // `RED`, with the fraction dropped.
        [229, 40, 56, 255] => '#',
        [0, 0, 0, 255] => '.',
        other => panic!("{other:?} is neither the text nor what is behind it"),
    };
    let row = |row: &[u8]| row.chunks_exact(4).map(square).collect();
    let rows = pixels.bytes.chunks_exact(pixels.width as usize * 4);
    rows.map(row).collect()
}

/// The baseline is under row 7. A step to the next letter is 7 for the g, and 4
/// for the space and for the i.
const GI: [&str; 11] = [
    "................",
    "..............#.",
    "................",
    "...#####.....##.",
    "..#...#.......#.",
    "..#...#.......#.",
    "..#...#.......#.",
    "...####......###",
    "......#.........",
    "..####..........",
    "................",
];

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn text_stands_on_its_baseline() {
    let target = painter().target(16, 11);
    let mut canvas = Canvas::new(painter(), &target.texture, BLACK);
    canvas.text("g i", 2.0, 8.0, 8.0, RED);
    canvas.finish();
    assert_eq!(letters_drawn(&target), GI);
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn text_grows_in_whole_squares() {
    let target = painter().target(64, 44);
    let mut canvas = Canvas::new(painter(), &target.texture, BLACK);
    canvas.text("g i", 8.0, 32.0, 32.0, RED);
    canvas.finish();
    let four_times = |row: &str| row.chars().flat_map(|c| [c; 4]).collect::<String>();
    let expected: Vec<String> = GI
        .iter()
        .flat_map(|row| std::iter::repeat_n(four_times(row), 4))
        .collect();
    assert_eq!(letters_drawn(&target), expected);
}

/// What `measure_text` promises: the pixels fill the height exactly, and stay
/// inside the width. The 1 is there because it starts a square, 6 pixels, after
/// its own left edge.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn text_is_inside_its_measured_rectangle() {
    let target = painter().target(256, 96);
    let mut canvas = Canvas::new(painter(), &target.texture, BLACK);
    canvas.text("1Égj-", 8.0, 64.0, 48.0, RED);
    canvas.finish();
    let size = crate::font::get().measure_text("1Égj-", 48.0);
    let rows = letters_drawn(&target);
    let drawn: Vec<usize> = (0..rows.len()).filter(|&y| rows[y].contains('#')).collect();
    let top = 64 - size.offset_y as usize;
    assert_eq!(drawn.first(), Some(&top));
    assert_eq!(drawn.last(), Some(&(top + size.height as usize - 1)));
    let left = rows.iter().filter_map(|row| row.find('#')).min();
    assert_eq!(left, Some(8 + 6));
    let right = rows.iter().filter_map(|row| row.rfind('#')).max().unwrap();
    assert!(right < 8 + size.width as usize, "{right}");
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn half_transparent_text_is_half_of_each() {
    let pixels = draw(6, 9, |canvas| {
        canvas.rect(at(0.0, 0.0, 6.0, 9.0), BLUE);
        canvas.text("M", 0.0, 8.0, 8.0, Color::new(1.0, 0.0, 0.0, 0.5));
    });
    // The M's left stroke, and the gap between its strokes.
    assert_near(pixels.get(1, 5), [127, 0, 128, 255]);
    assert_eq!(pixels.get(2, 5), B);
}

#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_line_of_text_is_one_draw_call_and_spaces_are_none() {
    let target = painter().target(8, 8);
    let mut canvas = Canvas::new(painter(), &target.texture, BLACK);
    canvas.text(" \t漢", 0.0, 8.0, 8.0, RED);
    assert_eq!(canvas.runs.len(), 0);
    canvas.text("a b", 0.0, 8.0, 8.0, RED);
    let runs: Vec<u32> = canvas.runs.iter().map(|run| run.vertices).collect();
    assert_eq!(runs, [12]);
    canvas.finish();
}

/// Letters already recorded stay right when later ones need more room. The first
/// two of these fill most of a page. The É is too tall for a normal one, and the
/// dash too wide.
#[test]
#[cfg_attr(no_graphics, ignore = "draws")]
fn a_full_page_doesnt_disturb_the_letters_on_it() {
    // Its own, so that no other test has made these letters.
    let gpu = &painter().gpu;
    let painter = Painter::new(gpu);
    let target = painter.target(16, 11);
    let mut canvas = Canvas::new(&painter, &target.texture, BLACK);
    canvas.text("g", 2.0, 8.0, 8.0, RED);
    for (letter, size) in [("M", 400.0), ("M", 408.0), ("É", 640.0), ("—", 640.0)] {
        // Below the picture.
        canvas.text(letter, 0.0, 2000.0, size, RED);
    }
    canvas.text(" i", 9.0, 8.0, 8.0, RED);
    let runs: Vec<u32> = canvas.runs.iter().map(|run| run.vertices).collect();
    // The g and the first M share a page, and the i fits under the dash.
    assert_eq!(runs, [12, 6, 6, 12]);
    canvas.finish();
    assert_eq!(letters_drawn(&target), GI);
}
