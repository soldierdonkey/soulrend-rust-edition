//! The textures, made from the embedded files. They need a graphics device, so
//! `init` runs after there is a `Painter`, and after `data::assets::init`.

#[cfg(test)]
pub(crate) mod tests;

use std::collections::HashMap;

use data::assets::{self, Registry};
use data::palette::{ModularSprite, Palette};
use glam::vec2;

use crate::font;
use crate::hex_to_color::hex_to_color;
use crate::painter::{Painter, Sprite};
use crate::pixels::Pixels;

static SPRITES: Registry<Sprite> = Registry::new();

pub fn get(key: &str) -> Option<&'static Sprite> {
    SPRITES.get(key)
}

/// Panics naming the missing sprite and the closest keys.
pub fn missing(key: &str) -> ! {
    data::global_panic!(missing "sprites", key, SPRITES.find_similar(key, 3))
}

/// The sprites can only be drawn with this `Painter`.
pub fn init(painter: &Painter) {
    let sprites = load()
        .into_iter()
        .map(|(key, pixels)| (key, painter.sprite(&pixels)))
        .collect();
    SPRITES.init(sprites);

    // A missing or broken font stops the game here.
    font::get();
}

pub fn print_counts() {
    println!("  {:<24} {}", "Sprites:", SPRITES.len());
}

pub fn dump_keys() {
    SPRITES.dump_keys("SPRITES");
}

/// The images of all the game's sprites, by key. Needs no window.
fn load() -> HashMap<String, Pixels> {
    load_from(
        assets::files_with_extension("png"),
        assets::modularsprite::iter(),
    )
}

/// Every PNG by its key, then the modular sprites baked from them. A modular
/// sprite replaces a PNG with the same key.
fn load_from<'a>(
    pngs: Vec<(String, &[u8])>,
    modular: impl Iterator<Item = (&'a String, &'a ModularSprite)>,
) -> HashMap<String, Pixels> {
    let mut sprites: HashMap<String, Pixels> = pngs
        .into_iter()
        .map(|(key, bytes)| {
            let pixels = decode(&key, bytes);
            (key, pixels)
        })
        .collect();
    let baked: Vec<(String, Pixels)> = modular
        .map(|(key, sprite)| (key.clone(), bake(sprite, &sprites, assets::palette::get)))
        .collect();
    sprites.extend(baked);
    sprites
}

/// Panics naming the sprite if the file is broken.
fn decode(key: &str, bytes: &[u8]) -> Pixels {
    Pixels::from_png(bytes)
        .unwrap_or_else(|e| panic!("Registry Error: Could not decode sprites '{key}': {e}"))
}

/// Make an image from greyscale layers, each coloured by its palette. Later
/// layers cover earlier ones. `palette` looks a palette up by its key.
fn bake(
    sprite: &ModularSprite,
    sprites: &HashMap<String, Pixels>,
    palette: fn(&str) -> Option<&Palette>,
) -> Pixels {
    let base = |key: &str| {
        sprites
            .get(key)
            .unwrap_or_else(|| panic!("Registry Error: Could not find sprites '{key}'."))
    };
    if sprite.layers.is_empty() {
        data::global_panic!(empty "ModularSprite", sprite)
    }
    let layers: Vec<(&Pixels, &Palette)> = sprite
        .layers
        .iter()
        .map(|layer| {
            (
                base(&layer.base),
                palette(&layer.palette)
                    .unwrap_or_else(|| data::global_panic!(asset palette &layer.palette)),
            )
        })
        .collect();

    let size = |pixels: &Pixels| vec2(pixels.width as f32, pixels.height as f32);
    let first = layers[0].0;
    for (image, _) in &layers {
        if size(image) != size(first) {
            data::global_panic!(mismatch "ModularSpriteLayer Base", size(first) => size(image))
        }
    }

    let mut baked = Pixels::new(first.width, first.height, vec![0; first.bytes.len()]);
    for (image, palette) in layers {
        let pixels = image.bytes.chunks_exact(4);
        for (to, from) in baked.bytes.chunks_exact_mut(4).zip(pixels) {
            let (red, alpha) = (from[0], from[3]);
            if alpha == 0 {
                continue;
            }
            // Grey has the same brightness in every channel, so red will do.
            let color = palette.brightness_to_color(f32::from(red) / 255.0);
            to.copy_from_slice(&hex_to_color(color.hex).to_bytes());
        }
    }
    baked
}
