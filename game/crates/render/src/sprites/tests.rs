use std::sync::{LazyLock, Once};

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
    let sprites = bases.iter().enumerate().map(named).collect();
    bake(&sprite, &sprites, assets::palette::get)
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

/// The game's palettes, and `test:swapped`: crimson with its highlight and its
/// dark the other way round.
fn with_swapped(key: &str) -> Option<&Palette> {
    static SWAPPED: LazyLock<Palette> = LazyLock::new(|| {
        let mut palette = assets::palette::get(CRIMSON).unwrap().clone();
        let highlight = palette.colors["highlight"].clone();
        let dark = palette
            .colors
            .insert("dark".to_string(), highlight)
            .unwrap();
        palette.colors.insert("highlight".to_string(), dark);
        palette
    });
    match key {
        "test:swapped" => Some(&SWAPPED),
        _ => assets::palette::get(key),
    }
}

#[test]
fn each_layer_has_its_own_palette() {
    init_assets();
    let layer = |base: &str, palette: &str| ModularSpriteLayer {
        base: base.to_string(),
        palette: palette.to_string(),
    };
    let sprite = ModularSprite {
        layers: vec![layer("left", CRIMSON), layer("right", "test:swapped")],
    };
    let sprites = HashMap::from([
        ("left".to_string(), greys(2, &[(255, 255), (255, 0)])),
        ("right".to_string(), greys(2, &[(255, 0), (255, 255)])),
    ]);
    let baked = bake(&sprite, &sprites, with_swapped);
    assert_eq!(baked.get(0, 0), crimson("highlight"));
    assert_eq!(baked.get(1, 0), crimson("dark"));
}

#[test]
#[should_panic(expected = "Values of type ModularSpriteLayer Base were not found to be equal")]
fn layers_of_different_heights_panic() {
    let pixel = (255, 255);
    bake_crimson(&[greys(2, &[pixel; 2]), greys(2, &[pixel; 4])]);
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
    bake(&sprite, &sprites, assets::palette::get);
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

/// `init` makes the textures from what `load` returns: every PNG, under its own
/// key, with the pixels macroquad's own loader gives. No asset has a modular
/// sprite yet; the first one can add to the number or replace a PNG here.
#[test]
fn every_png_decodes_as_macroquad_does() {
    init_assets();
    let files = assets::files_with_extension("png");
    assert!(!files.is_empty());
    let loaded = load();
    assert_eq!(loaded.len(), files.len());
    for (key, bytes) in files {
        let ours = loaded
            .get(&key)
            .unwrap_or_else(|| panic!("{key} isn't loaded"));
        assert!(*ours == decode(&key, bytes), "{key} has other pixels");

        // The rest of the loop goes away with macroquad.
        let theirs = Image::from_file_with_format(bytes, Some(ImageFormat::Png)).unwrap();
        let size = (u32::from(theirs.width), u32::from(theirs.height));
        assert_eq!((ours.width, ours.height), size, "{key}");
        assert!(ours.bytes == theirs.bytes, "{key} isn't as macroquad's");
    }
}

/// No asset has a modular sprite, so these are made here, from a real PNG.
#[test]
fn baked_sprites_are_added_and_replace_a_png_with_their_key() {
    init_assets();
    let mut files = assets::files_with_extension("png");
    files.truncate(2);
    let [(base, bytes), (other, other_bytes)] = &files[..] else {
        panic!("there are fewer than two PNGs");
    };
    let sprite = ModularSprite {
        layers: vec![ModularSpriteLayer {
            base: base.clone(),
            palette: CRIMSON.to_string(),
        }],
    };
    let baked = bake_crimson(&[decode(base, bytes)]);
    assert!(baked != decode(base, bytes), "baking changes nothing");

    let new = "test:baked".to_string();
    let modular = [(&new, &sprite), (base, &sprite)];
    let loaded = load_from(files.clone(), modular.into_iter());
    assert_eq!(loaded.len(), 3);
    assert!(loaded[&new] == baked, "the new key has other pixels");
    assert!(loaded[base] == baked, "the PNG won");
    assert!(loaded[other] == decode(other, other_bytes));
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
