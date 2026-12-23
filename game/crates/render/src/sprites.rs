//! The textures and the font, made from the embedded files. They need the
//! window's graphics context, so `init` runs after it exists and after
//! `data::assets::init`.

#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::sync::OnceLock;

use data::assets::{self, Registry};
use data::palette::{ModularSprite, Palette};
use glam::vec2;
use macroquad::prelude::{FilterMode, Font, Texture2D, load_ttf_font_from_bytes};

use crate::font;
use crate::hex_to_color::hex_to_color;
use crate::pixels::Pixels;

static SPRITES: Registry<Texture2D> = Registry::new();
static FONT: OnceLock<Font> = OnceLock::new();

pub fn get(key: &str) -> Option<&'static Texture2D> {
    SPRITES.get(key)
}

/// Panics naming the missing sprite and the closest keys.
pub fn missing(key: &str) -> ! {
    data::global_panic!(missing "sprites", key, SPRITES.find_similar(key, 3))
}

/// macroquad's copy of the font, which the game still draws with. It is
/// measured with `font::get`.
pub fn font() -> Option<&'static Font> {
    FONT.get()
}

pub fn init() {
    let sprites = load()
        .into_iter()
        .map(|(key, pixels)| (key, texture(&pixels)))
        .collect();
    SPRITES.init(sprites);

    // A missing or broken font stops the game here.
    font::get();
    match assets::file("config/font.ttf") {
        Some(bytes) => match load_ttf_font_from_bytes(bytes) {
            Ok(mut font) => {
                font.set_filter(FilterMode::Nearest);
                if FONT.set(font).is_err() {
                    eprintln!("Warning: Font registry layer was initialized twice.");
                }
            }
            Err(e) => eprintln!("Error: Failed to parse 'config/font.ttf': {e:?}"),
        },
        None => eprintln!(
            "Warning: Font file 'config/font.ttf' was not found inside the assets directory."
        ),
    }
}

pub fn print_counts() {
    println!("  {:<24} {}", "Sprites:", SPRITES.len());
    println!(
        "  Font Global:             {}",
        if FONT.get().is_some() { "✅" } else { "❌" }
    );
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

/// The one step that is still macroquad's: `Painter::sprite` takes its place.
fn texture(pixels: &Pixels) -> Texture2D {
    let texture = Texture2D::from_rgba8(pixels.width as u16, pixels.height as u16, &pixels.bytes);
    texture.set_filter(FilterMode::Nearest);
    texture
}
