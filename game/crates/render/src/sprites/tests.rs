use std::sync::Once;

use super::*;
use crate::canvas::{Canvas, SpriteParams};
use crate::color::BLANK;
use crate::gpu::Gpu;
use crate::painter::{Painter, Sprite};
use data::palette::ModularSpriteLayer;
use macroquad::prelude::{Image, ImageFormat};
use sim::rect::Rect;

const CRIMSON: &str = "soulrend:crimson";

/// Baking looks palettes and colours up in the registries.
fn init_assets() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        assets::init();
    });
}

/// Greys as bright as given, each with its alpha, in rows of `width`.
fn greys(width: u32, pixels: &[(u8, u8)]) -> Pixels {
    let bytes = pixels.iter().flat_map(|&(grey, a)| [grey, grey, grey, a]);
    Pixels::new(width, pixels.len() as u32 / width, bytes.collect())
}

/// Bakes one crimson layer for each base, named `0`, `1` and so on.
fn bake_crimson(bases: &[Pixels]) -> Pixels {
    init_assets();
    let layer = |i: usize| ModularSpriteLayer {
        base: i.to_string(),
        palette: CRIMSON.to_string(),
    };
    let sprite = ModularSprite {
        layers: (0..bases.len()).map(layer).collect(),
    };
    let named = |(i, base): (usize, &Pixels)| (i.to_string(), base.clone());
    bake(&sprite, &bases.iter().enumerate().map(named).collect())
}

/// A colour of the crimson palette, as an opaque pixel.
fn crimson(name: &str) -> [u8; 4] {
    let palette = assets::palette::get(CRIMSON).unwrap();
    let [_, r, g, b] = palette.get_color(name).hex.to_be_bytes();
    [r, g, b, 255]
}

// Baking. None of these needs a graphics adapter.

/// Crimson's thresholds are 0.9, 0.5, 0.2 and 0, so a byte is above them from
/// 230, 128, 52 and 1. Changing them in crimson.json changes this test.
#[test]
fn brightness_picks_the_colour() {
    let grey = [255, 230, 229, 128, 127, 52, 51, 1, 0].map(|grey| (grey, 255));
    let baked = bake_crimson(&[greys(3, &grey)]);
    let names = [
        ["highlight", "highlight", "main"],
        ["main", "shadow", "shadow"],
        ["dark", "dark", "dark"],
    ];
    let expected = names.map(|row| row.map(crimson));
    assert_eq!((baked.width, baked.height), (3, 3));
    assert_eq!(baked.bytes, expected.concat().concat());
}

#[test]
fn brightness_is_the_red_channel() {
    let coloured = Pixels::new(2, 1, vec![255, 0, 0, 255, 0, 255, 255, 255]);
    let baked = bake_crimson(&[coloured]);
    assert_eq!(baked.get(0, 0), crimson("highlight"));
    assert_eq!(baked.get(1, 0), crimson("dark"));
}

#[test]
fn see_through_pixels_are_left_out_and_the_rest_are_opaque() {
    let baked = bake_crimson(&[greys(3, &[(255, 0), (255, 1), (255, 128)])]);
    assert_eq!(baked.get(0, 0), [0; 4]);
    assert_eq!(baked.get(1, 0), crimson("highlight"));
    assert_eq!(baked.get(2, 0), crimson("highlight"));
}

#[test]
fn later_layers_cover_earlier_ones() {
    let below = greys(2, &[(255, 255), (255, 255)]);
    let above = greys(2, &[(255, 0), (0, 255)]);
    let baked = bake_crimson(&[below, above]);
    assert_eq!(baked.get(0, 0), crimson("highlight"));
    assert_eq!(baked.get(1, 0), crimson("dark"));
}

#[test]
#[should_panic(expected = "Values of type ModularSpriteLayer Base were not found to be equal")]
fn layers_of_different_sizes_panic() {
    // The same number of pixels, in another shape.
    let row = [(255, 255), (255, 255)];
    bake_crimson(&[greys(2, &row), greys(1, &row)]);
}

#[test]
#[should_panic(expected = "Vector within ModularSprite was found empty")]
fn no_layers_panics() {
    bake_crimson(&[]);
}

fn bake_missing(base: &str, palette: &str) {
    init_assets();
    let layer = ModularSpriteLayer {
        base: base.to_string(),
        palette: palette.to_string(),
    };
    let sprite = ModularSprite {
        layers: vec![layer],
    };
    let sprites = HashMap::from([("test:base".to_string(), greys(1, &[(255, 255)]))]);
    bake(&sprite, &sprites);
}

#[test]
#[should_panic(expected = "Registry Error: Could not find sprites 'test:gone'.")]
fn a_missing_base_panics() {
    bake_missing("test:gone", CRIMSON);
}

#[test]
#[should_panic(expected = "Registry Error: Could not find palette 'test:gone'.")]
fn a_missing_palette_panics() {
    bake_missing("test:base", "test:gone");
}

// The game's own files.

#[test]
#[should_panic(expected = "Registry Error: Could not decode sprites 'test:broken'")]
fn a_broken_png_panics_with_its_key() {
    decode("test:broken", b"not a PNG");
}

/// Goes away with macroquad. Until then it shows that the game's textures are
/// the ones macroquad's own loader made.
#[test]
fn every_png_decodes_as_macroquad_does() {
    let files = assets::files_with_extension("png");
    assert!(!files.is_empty());
    for (key, bytes) in files {
        let ours = decode(&key, bytes);
        let theirs = Image::from_file_with_format(bytes, Some(ImageFormat::Png)).unwrap();
        let size = (u32::from(theirs.width), u32::from(theirs.height));
        assert_eq!((ours.width, ours.height), size, "{key}");
        assert!(ours.bytes == theirs.bytes, "{key} has other pixels");
    }
}

/// Needs a GPU or a software driver, and fails on a machine with neither.
#[test]
fn every_sprite_draws_its_own_pixels() {
    // As the game will hold them.
    static SPRITES: Registry<Sprite> = Registry::new();
    init_assets();
    let gpu = Gpu::headless().unwrap_or_else(|e| panic!("{e}"));
    let painter = Painter::new(&gpu);
    let images = load();
    let sprites = images.iter();
    let sprites = sprites.map(|(key, pixels)| (key.clone(), painter.sprite(pixels)));
    SPRITES.init(sprites.collect());

    for (key, pixels) in &images {
        let sprite = SPRITES.get(key).unwrap();
        let target = painter.target(pixels.width, pixels.height);
        let mut canvas = Canvas::new(&painter, &target.texture, BLANK);
        let dest = Rect::new(0.0, 0.0, sprite.width(), sprite.height());
        canvas.sprite(sprite, dest, SpriteParams::default());
        canvas.finish();
        let drawn = gpu.read(&target.texture);
        let pairs = drawn
            .bytes
            .chunks_exact(4)
            .zip(pixels.bytes.chunks_exact(4));
        for (drawn, pixel) in pairs {
            match pixel[3] {
                255 => assert_eq!(drawn, pixel, "{key}"),
                0 => assert_eq!(drawn, [0; 4], "{key}"),
                // Mixed with the canvas, which canvas/tests.rs covers.
                _ => {}
            }
        }
    }
}
